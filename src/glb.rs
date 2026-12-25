mod motion;
use crate::geometry::{Geometry, Mesh};
use crate::scene::*;
use glam::{DQuat, DVec3};
use serde_json::{json, Value as V};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
struct Binary {
    bin: Vec<u8>,
    views: Vec<V>,
    accessors: Vec<V>,
}
impl Binary {
    // The skinned draw node must stay at the scene root. Its object transform
    // is inherited through the skeleton, otherwise some readers apply it twice.
    fn skin(&mut self, r: &crate::rig::Rig, root: usize, items: &mut Vec<V>) -> Result<V> {
        use glam::DMat4 as M;
        let solved = r.joints()?;
        let q = DQuat::from_rotation_x(-std::f64::consts::FRAC_PI_2);
        let start = self.bin.len();
        let mut matrices = vec![];
        let first = items.len();
        let mut roots = vec![];
        let mut children = vec![vec![]; solved.len()];
        for (i, b) in r.bones.iter().enumerate() {
            let head = DVec3::from_array(basis(b.head_m));
            let axis = DVec3::from_array(basis((b.tail_m - b.head_m).normalize()));
            let frame = DQuat::from_rotation_arc(DVec3::Y, axis).normalize();
            let rest = M::from_rotation_translation(frame, head);
            for x in rest.inverse().to_cols_array() {
                self.bin.extend((x as f32).to_le_bytes())
            }
            let j = solved[i];
            matrices.push(M::from_rotation_translation(
                (q * j.rotation * q.inverse() * frame).normalize(),
                DVec3::from_array(basis(j.head)),
            ));
            if let Some(p) = b.parent {
                children[p].push(first + i)
            } else {
                roots.push(first + i)
            }
        }
        items[root]["children"] = json!(roots);
        for (i, b) in r.bones.iter().enumerate() {
            let local = b
                .parent
                .map_or(matrices[i], |p| matrices[p].inverse() * matrices[i]);
            let (_, rot, pos) = local.to_scale_rotation_translation();
            let mut obj = json!({"name":b.name,"translation":pos,"rotation":rot.normalize(),"extras":{"vela_length_m":b.tail_m.distance(b.head_m)}});
            if !children[i].is_empty() {
                obj["children"] = json!(children[i])
            }
            items.push(obj);
        }
        let a = self.accessor(start, solved.len(), "MAT4");
        self.views[a].as_object_mut().unwrap().remove("target");
        let joints: Vec<_> = (first..items.len()).collect();
        Ok(json!({"joints":joints,"skeleton":root,"inverseBindMatrices":a}))
    }
    fn attributes(&mut self, primitive: &mut V, r: &crate::rig::Rig) {
        for (name, weights) in [("JOINTS_0", false), ("WEIGHTS_0", true)] {
            let start = self.bin.len();
            for w in r.weights.iter() {
                self.bin.extend(if weights { w.weights } else { w.joints })
            }
            let k = self.accessor(start, r.weights.len(), "VEC4");
            self.accessors[k]["componentType"] = json!(5121);
            if weights {
                self.accessors[k]["normalized"] = json!(true)
            }
            primitive["attributes"][name] = json!(k);
        }
    }

    fn accessor(&mut self, start: usize, count: usize, kind: &str) -> usize {
        let index = self.views.len();
        let indices = kind == "SCALAR";
        self.views.push(json!({"buffer":0,"byteOffset":start,"byteLength":self.bin.len()-start,"target":if indices{34963}else{34962}}));
        self.accessors.push(json!({"bufferView":index,"componentType":if indices{5125}else{5126},"count":count,"type":kind}));
        index
    }
    fn mesh(&mut self, m: Mesh, mapped: bool, normal: bool) -> V {
        let mut start = self.bin.len();
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        for p in &m.p {
            for (i, f) in basis(*p).into_iter().enumerate() {
                let v = f as f32;
                min[i] = min[i].min(v);
                max[i] = max[i].max(v);
                self.bin.extend(v.to_le_bytes())
            }
        }
        let pi = self.accessor(start, m.p.len(), "VEC3");
        self.accessors[pi]["min"] = json!(min);
        self.accessors[pi]["max"] = json!(max);
        start = self.bin.len();
        for n in &m.n {
            for f in basis(*n) {
                self.bin.extend((f as f32).to_le_bytes())
            }
        }
        let ni = self.accessor(start, m.n.len(), "VEC3");
        let mut attrs = json!({"POSITION":pi,"NORMAL":ni});
        if !m.uv.is_empty() {
            start = self.bin.len();
            for uv in &m.uv {
                self.bin.extend(uv[0].to_le_bytes());
                self.bin
                    .extend(if mapped { 1. - uv[1] } else { uv[1] }.to_le_bytes());
            }
            attrs["TEXCOORD_0"] = json!(self.accessor(start, m.uv.len(), "VEC2"))
        }
        if normal {
            start = self.bin.len();
            let mut tangents = vec![(DVec3::ZERO, DVec3::ZERO); m.p.len()];
            for t in m.i.chunks_exact(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| i as usize);
                let [u, v, w] = [a, b, c].map(|i| glam::Vec2::from_array(m.uv[i]).as_dvec2());
                let (q, r) = (v - u, w - u);
                let det = q.perp_dot(r);
                if det.abs() < 1e-12 {
                    continue;
                }
                let (e, f) = (m.p[b] - m.p[a], m.p[c] - m.p[a]);
                for i in [a, b, c] {
                    tangents[i].0 += (e * r.y - f * q.y) / det;
                    tangents[i].1 += (f * q.x - e * r.x) / det;
                }
            }
            for ((a, b), n) in tangents.into_iter().zip(&m.n) {
                let x = (a - *n * n.dot(a))
                    .try_normalize()
                    .unwrap_or_else(|| n.any_orthonormal_vector());
                for f in basis(x) {
                    self.bin.extend((f as f32).to_le_bytes())
                }
                let sign: f32 = if n.cross(x).dot(b) < 0. { -1. } else { 1. };
                self.bin.extend(sign.to_le_bytes())
            }
            attrs["TANGENT"] = json!(self.accessor(start, m.p.len(), "VEC4"));
        }
        start = self.bin.len();
        for i in &m.i {
            self.bin.extend(i.to_le_bytes())
        }
        let ii = self.accessor(start, m.i.len(), "SCALAR");
        json!({"attributes":attrs,"indices":ii})
    }
}
fn basis(v: DVec3) -> [f64; 3] {
    [v.x, v.z, -v.y]
}
fn linear(v: u8) -> f64 {
    let s = v as f64 / 255.;
    if s <= 0.04045 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}
fn shape_key(g: &Geometry, gid: u64) -> String {
    if g.kind == "mesh" {
        format!("mesh-{gid}")
    } else {
        format!("{}-{}-{}", g.kind, g.segments, g.rings)
    }
}
fn select(nodes: &Nodes, v: &V) -> Result<BTreeSet<u64>> {
    let Some(list) = v.get("ids") else {
        return Ok(nodes.keys().copied().collect());
    };
    let mut keep = BTreeSet::new();
    for a in list
        .as_array()
        .filter(|a| !a.is_empty() && a.len() <= 100)
        .ok_or("INVALID_IDS choose 1–100 IDs")?
    {
        let id = resolve(a.as_str().ok_or("INVALID_IDS")?, &BTreeMap::new(), nodes)?;
        keep.insert(id);
    }
    let requested = keep.clone();
    for (&id, n) in nodes {
        let mut p = n.parent;
        while let Some(k) = p {
            if requested.contains(&k) {
                keep.insert(id);
                break;
            }
            p = nodes[&k].parent
        }
    }
    for id in requested {
        let mut p = nodes[&id].parent;
        while let Some(k) = p {
            keep.insert(k);
            p = nodes[&k].parent
        }
    }
    Ok(keep)
}
pub fn export(scene: &Scene, v: &V) -> Result<V> {
    fields(
        v,
        &[
            "project", "revision", "filename", "format", "ids", "animated",
        ],
    )?;
    let animated = v
        .get("animated")
        .map_or(Ok(true), |x| x.as_bool().ok_or("INVALID animated"))?;
    scene.check_revision(v, "revision")?;
    if v.get("format").is_some() && v["format"] != "glb" {
        return Err("UNSUPPORTED_FORMAT use glb".into());
    }
    let filename = string(v, "filename")?;
    let nodes = &scene.nodes;
    let keep = select(nodes, v)?;
    let mut roots = vec![];
    let mut skins = vec![];
    let mut pending = vec![];
    let mut items: Vec<V> = vec![];
    let mut meshes = vec![];
    let mut materials = vec![];
    let mut lights = vec![];
    let mut extensions = BTreeSet::new();
    let mut maps = Vec::new();
    let mut map_ids = BTreeMap::new();
    let mut patterns = BTreeSet::new();
    let mut cameras = vec![];
    let mut palette = BTreeMap::new();
    let mut children: BTreeMap<u64, Vec<usize>> = BTreeMap::new();
    let mut buffers = Binary::default();
    let mut geometries = BTreeMap::new();
    let mut mesh_map = BTreeMap::new();
    let mut ids = vec![];
    let mut profile_ids = vec![];
    let mut triangles = 0usize;
    let q = DQuat::from_rotation_x(-std::f64::consts::FRAC_PI_2);
    for &id in &keep {
        let n = &nodes[&id];
        if n.kind == "material" {
            continue;
        }
        let idx = items.len();
        ids.push(id);
        if let Some(parent) = n.parent {
            children.entry(parent).or_default().push(idx)
        } else {
            roots.push(idx)
        }
        let rot = if n.kind == "camera" {
            q * n.rot
        } else {
            q * n.rot * q.conjugate()
        };
        let mut size = n.scale;
        let mut obj = json!({"name":n.name,"translation":basis(n.origin()),"rotation":rot.normalize().to_array(),"extras":{"vela_id":nid(id),"tags":n.tags}});
        if let Some(g) = &n.geo {
            if g.profile.is_some() {
                profile_ids.push(nid(id));
            }
            let gid = n.gid.unwrap();
            let mut key = shape_key(g, gid);
            let mat = n.mat.map(|i| &nodes[&i]).unwrap_or(n);
            let mapped = mat.surface.as_ref().is_some_and(|s| s.mapped());
            let normal = mat.surface.as_ref().is_some_and(|s| s.normal_map.is_some());
            if mapped {
                key.push_str(if normal { "-normal" } else { "-mapped" })
            }
            let mi=*palette.entry((n.mat,mat.rgb,mat.metallic.to_bits(),mat.roughness.to_bits(),g.kind=="plane")).or_insert_with(||{
                let [r,gc,b]=mat.rgb;
                let index=materials.len();
                let mut material=json!({"name":if n.mat.is_some(){mat.name.clone()}else{format!("#{r:02X}{gc:02X}{b:02X}")},"doubleSided":g.kind=="plane","pbrMetallicRoughness":{"baseColorFactor":[linear(r),linear(gc),linear(b),1],"metallicFactor":mat.metallic,"roughnessFactor":mat.roughness}});
                if let Some(s)=&mat.surface{
                    let mut slot=|image:&std::sync::Arc<crate::surface::Image>|{
                        let idx=*map_ids.entry(std::sync::Arc::as_ptr(image)).or_insert_with(||{
                            maps.push(image.clone());maps.len()-1
                        });
                        let mut info=json!({"index":idx});
                        if s.uv_scale!=[1.;2]||s.uv_offset!=[0.;2]{
                            extensions.insert("KHR_texture_transform");
                            info["extensions"]=json!({"KHR_texture_transform":{"scale":s.uv_scale,"offset":[s.uv_offset[0],1.-s.uv_offset[1]-s.uv_scale[1]]}});
                        }
                        info
                    };
                    if let Some(t)=&s.base_map{material["pbrMetallicRoughness"]["baseColorTexture"]=slot(t);}
                    if let Some(t)=&s.normal_map{
                        let mut info=slot(t);info["scale"]=json!(s.normal_strength);material["normalTexture"]=info;
                    }
                    if s.pattern!="none"{patterns.insert(nid(n.mat.unwrap()));}
                    if s.transmission>0.{
                        material["pbrMetallicRoughness"]["metallicFactor"]=json!(0.);
                        extensions.extend(["KHR_materials_transmission","KHR_materials_ior"]);
                        material["extensions"]=json!({"KHR_materials_transmission":{"transmissionFactor":s.transmission},"KHR_materials_ior":{"ior":s.ior}});
                    }
                }
                materials.push(material);index
            });
            let mesh = *mesh_map.entry((key.clone(), mi)).or_insert_with(|| {
                let mut primitive = geometries
                    .entry(key)
                    .or_insert_with(|| {
                        if let Some(binding) = &g.rig {
                            let mut rest = (**g).clone();
                            rest.vertices = binding.positions();
                            let mut primitive = buffers.mesh(rest.build(), mapped, normal);
                            buffers.attributes(&mut primitive, &binding.data);
                            primitive
                        } else {
                            buffers.mesh(g.build(), mapped, normal)
                        }
                    })
                    .clone();
                primitive["material"] = json!(mi);
                let idx = meshes.len();
                meshes.push(json!({"name":format!("{}-{idx}",g.kind),"primitives":[primitive]}));
                idx
            });
            if let Some(binding) = &g.rig {
                pending.push((idx, id, mesh, binding));
                obj["name"] = json!(format!("{} Armature", n.name));
                obj.as_object_mut().unwrap().remove("extras");
            } else {
                obj["mesh"] = json!(mesh);
            }
            obj["extras"]["vela_resource"] = json!(format!("g{gid}"));
            size *= g.size;
            triangles += g.triangles();
        } else if n.kind == "camera" {
            obj["camera"] = json!(cameras.len());
            cameras.push(json!({"name":n.name,"type":"perspective","perspective":{"yfov":n.fov.to_radians(),"znear":0.01}}));
        } else if n.kind == "light" {
            obj["extensions"] = json!({"KHR_lights_punctual":{"light":lights.len()}});
            lights.push(json!({"name":n.name,"type":"point","color":n.rgb.map(linear),"intensity":n.intensity}));
        }
        obj["scale"] = json!([size.x, size.z, size.y]);
        items.push(obj)
    }
    if meshes.is_empty() {
        return Err("EMPTY_SCENE include at least one geometry".into());
    }
    for (obj, key) in items.iter_mut().zip(&ids) {
        if let Some(v) = children.remove(key) {
            obj["children"] = json!(v)
        }
    }
    let mut joints = BTreeMap::new();
    for (root, id, mesh, binding) in pending {
        joints.insert(id, items.len());
        let n = &nodes[&id];
        let skin = buffers.skin(&binding.data, root, &mut items)?;
        roots.push(items.len());
        items.push(json!({"name":n.name,"skin":skins.len(),"mesh":mesh,"extras":{"vela_id":nid(id),"tags":n.tags,"vela_resource":format!("g{}",n.gid.unwrap())}}));
        skins.push(skin);
    }
    let motion = if animated {
        motion::bake(&mut buffers, nodes, &ids, &joints)?
    } else {
        None
    };
    let mut images = vec![];
    let mut textures = vec![];
    for map in &maps {
        let bytes = map.bytes()?;
        textures.push(json!({"source":images.len()}));
        images
            .push(json!({"name":map.name,"mimeType":"image/png","bufferView":buffers.views.len()}));
        buffers
            .views
            .push(json!({"buffer":0,"byteOffset":buffers.bin.len(),"byteLength":bytes.len()}));
        buffers.bin.extend(bytes);
        while buffers.bin.len() % 4 != 0 {
            buffers.bin.push(0)
        }
    }
    let bin = buffers.bin;
    let mut doc = json!({"asset":{"version":"2.0","generator":"Vela MCP 0.2","extras":{"revision":scene.revision}},"scene":0,"scenes":[{"name":"Vela","nodes":roots}],"nodes":items,"materials":materials,"meshes":meshes,"buffers":[{"byteLength":bin.len()}],"bufferViews":buffers.views,"accessors":buffers.accessors});
    if let Some(a) = motion {
        doc["asset"]["generator"] = json!(concat!("Vela MCP ", env!("CARGO_PKG_VERSION")));
        doc["animations"] = json!([a]);
    }
    if !skins.is_empty() {
        doc["skins"] = json!(skins)
    }
    if !lights.is_empty() {
        extensions.insert("KHR_lights_punctual");
        doc["extensions"] = json!({"KHR_lights_punctual":{"lights":lights}})
    }
    if !extensions.is_empty() {
        doc["extensionsUsed"] = json!(extensions)
    }
    if !images.is_empty() {
        doc["images"] = V::Array(images);
        doc["textures"] = V::Array(textures)
    }
    if !cameras.is_empty() {
        doc["cameras"] = json!(cameras)
    }
    let mut body = doc.to_string().into_bytes();
    while body.len() % 4 != 0 {
        body.push(b' ')
    }
    let total = (28 + body.len() + bin.len()) as u32;
    let mut out = vec![];
    for u in [0x46546c67, 2, total, body.len() as u32, 0x4e4f534a] {
        out.extend(u.to_le_bytes())
    }
    out.extend(body);
    out.extend((bin.len() as u32).to_le_bytes());
    out.extend(b"BIN\0");
    out.extend(bin);
    crate::project::publish(filename, ".glb", &out)?;
    let mut losses=vec!["Curves and layers stay in .vela. Animated GLB bakes motion at whole frames. Paint layers are composited. Pivot baked into local translation. Procedural parameters, unbound materials and undo history are not editable in GLB. Use .vela to retain authoring data."];
    if !skins.is_empty() {
        losses
            .push("Skin and solved joint transforms exported. Keep .vela for live IK constraints.")
    }
    Ok(
        json!({"format":"glb","filename":filename,"animated":doc.get("animations").is_some(),"nodes":items.len(),"revision":scene.revision,"triangles":triangles,"embedded_maps":maps.len(),"baked_patterns":patterns,"baked_profiles":profile_ids,"bytes":out.len(),"losses":losses}),
    )
}
