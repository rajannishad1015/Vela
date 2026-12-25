use crate::geometry::Geometry;
use glam::{DMat4 as M, DQuat as Q, DVec3 as D, EulerRot};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as V};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;
pub type Result<T> = std::result::Result<T, String>;
type Vec3 = [f64; 3];
pub const LIMIT: usize = 20000;
pub const MAX_BATCH: usize = 1024;
pub const HISTORY: usize = 64;
pub const HISTORY_BYTES: usize = 16 * 1024 * 1024;
const CACHE_LIMIT: usize = 16 * 1024 * 1024;
pub type Nodes = BTreeMap<u64, Arc<Node>>;
type Delta = BTreeMap<u64, Option<Arc<Node>>>;
pub fn nid(n: u64) -> String {
    format!("n{n}")
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    pub name: String,
    pub kind: String,
    pub tags: Vec<String>,
    pub parent: Option<u64>,
    pub pos: D,
    pub rot: Q,
    pub scale: D,
    pub pivot: D,
    pub gid: Option<u64>,
    #[serde(skip)]
    pub geo: Option<Arc<Geometry>>,
    pub mat: Option<u64>,
    pub rgb: [u8; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surface: Option<Arc<crate::surface::Surface>>,
    pub metallic: f64,
    pub roughness: f64,
    pub intensity: f64,
    pub fov: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clip: Option<Arc<crate::animation::Clip>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub physics: Option<Arc<crate::physics::Physics>>,
}
impl Node {
    pub fn origin(&self) -> D {
        self.pos + self.pivot - self.rot * (self.scale * self.pivot)
    }
    pub fn local(&self) -> M {
        M::from_scale_rotation_translation(self.scale, self.rot, self.origin())
    }
    pub fn check(&self) -> Result<()> {
        if let Some(p) = &self.physics {
            p.check(self)?;
        }
        if let Some(c) = &self.clip {
            c.check(
                self,
                self.geo
                    .as_ref()
                    .and_then(|g| g.rig.as_ref())
                    .map(|b| &b.data),
            )?;
        }
        if let Some(surface) = &self.surface {
            if self.kind != "material" {
                return Err("INVALID_SURFACE only material nodes can own textures".into());
            }
            surface.check()?;
        }
        if !good(&self.name) || self.tags.len() > 16 || self.tags.iter().any(|s| !good(s)) {
            return Err("INVALID_NAME check name or tags".into());
        }
        if !self.pos.is_finite()
            || !self.scale.is_finite()
            || !self.pivot.is_finite()
            || self.pos.abs().max_element() > 1e6
            || self.pivot.abs().max_element() > 1e6
            || self.scale.min_element() < 1e-5
            || self.scale.max_element() > 1e6
            || !self.rot.is_finite()
            || (self.rot.length() - 1.).abs() > 1e-8
        {
            return Err("INVALID_TRANSFORM check scale, position or rotation".into());
        }
        if self.kind == "group" && self.scale.min_element() != self.scale.max_element() {
            return Err("SHEAR_RISK use uniform scale on groups".into());
        }
        if !(0.0..=1.).contains(&self.metallic)
            || !(0.0..=1.).contains(&self.roughness)
            || !(1.0..=175.).contains(&self.fov)
            || !(0.0..=1e8).contains(&self.intensity)
        {
            return Err("OUT_OF_RANGE material, camera or light".into());
        }
        match &self.geo {
            Some(g) if self.gid.is_some() && self.kind == g.kind => Ok(()),
            None if self.gid.is_none()
                && self.mat.is_none()
                && matches!(
                    self.kind.as_str(),
                    "group" | "material" | "camera" | "light"
                ) =>
            {
                Ok(())
            }
            _ => Err("INVALID_NODE incompatible geometry or material".into()),
        }
    }
}
pub fn good(s: &str) -> bool {
    !s.trim().is_empty() && s.len() <= 128 && !s.chars().any(char::is_control)
}
pub fn world(nodes: &Nodes, key: u64) -> Result<M> {
    let mut current = Some(key);
    let mut m = M::IDENTITY;
    for depth in 0..32 {
        let Some(i) = current else { break };
        let n = nodes.get(&i).ok_or("INVALID_PARENT missing node")?;
        if depth > 0 && n.kind != "group" {
            return Err("INVALID_PARENT expected group".into());
        }
        m = n.local() * m;
        current = n.parent;
    }
    if current.is_some() {
        return Err("HIERARCHY_CYCLE cycle or depth >32".into());
    }
    let scales = [m.x_axis.length(), m.y_axis.length(), m.z_axis.length()];
    if !m.is_finite()
        || m.w_axis.abs().max_element() > 1e10
        || scales.iter().any(|v| !(1e-8..=1e8).contains(v))
    {
        return Err("INVALID_TRANSFORM world scale or position out of range".into());
    }
    Ok(m)
}
pub fn verify(nodes: &Nodes) -> Result<()> {
    if nodes.len() > LIMIT {
        return Err("NODE_LIMIT too many nodes".into());
    }
    let mut seen = BTreeSet::new();
    let (mut maps, mut stored, mut pixels) = (0, 0, 0);
    let (mut bytes, mut triangles) = (0, 0);
    let mut replay_work = 0;
    let mut joints = 0;
    crate::physics::limits(nodes)?;
    let mut keys = 0;
    for (&i, n) in nodes {
        n.check()?;
        if let Some(c) = &n.clip {
            keys += c.count().max(1) + c.extra_units();
            if keys > 16384 {
                return Err("CLIP_LIMIT max 16384 keys per project".into());
            }
        }
        if let Some(s) = &n.surface {
            for image in s.all_maps() {
                maps += 1;
                stored += image.png.len();
                if image.width > 1024 || image.height > 1024 {
                    return Err("TEXTURE_LIMIT dimensions".into());
                }
                pixels += image.width * image.height;
                if maps > 32 || stored > 8 << 20 || pixels > 8 << 20 {
                    return Err("TEXTURE_LIMIT 32 slots, 8 MiB encoded or 8M pixels".into());
                }
            }
        }
        if n.geo
            .as_ref()
            .is_some_and(|g| g.kind == "mesh" && g.profile.is_none() && g.uvs.is_empty())
            && n.mat
                .and_then(|k| nodes.get(&k))
                .and_then(|m| m.surface.as_ref())
                .is_some_and(|s| s.mapped())
        {
            return Err(format!("MISSING_UV mesh n{i} needs explicit uvs"));
        }
        world(nodes, i)?;
        if let Some(k) = n.mat {
            if nodes.get(&k).is_none_or(|m| m.kind != "material") {
                return Err("INVALID_MATERIAL missing binding".into());
            }
        }
        if let (Some(k), Some(g)) = (n.gid, &n.geo) {
            if let Some(b) = &g.rig {
                joints += b.data.bones.len();
                if joints > 8192 {
                    return Err("RIG_LIMIT max 8192 displayed joints".into());
                }
            }
            if seen.insert(k) {
                bytes += g.bytes();
                if let Some(r) = g
                    .rig
                    .as_ref()
                    .map_or(g.as_ref(), |b| b.rest.as_ref())
                    .recipe
                    .as_ref()
                {
                    replay_work += r.replay_work;
                }
                triangles += g.triangles()
            }
        }
    }
    if replay_work > 12_000_000 {
        return Err("MODIFIER_LIMIT combined stacks exceed project reload budget".into());
    }
    if bytes > 16 * 1024 * 1024 || triangles > 1_000_000 {
        return Err("GEOMETRY_LIMIT max 16 MiB or 1M unique triangles".into());
    }
    Ok(())
}
struct Step {
    diff: Delta,
    cost: usize,
    base: u64,
}
pub struct Scene {
    pub nodes: Nodes,
    pub project: String,
    pub revision: u64,
    pub serial: u64,
    pub saved: Option<u64>,
    undo: VecDeque<Step>,
    redo: Vec<Step>,
    bytes: usize,
    replies: BTreeMap<String, (String, String)>,
    cached: usize,
}
impl Default for Scene {
    fn default() -> Self {
        Self {
            nodes: Nodes::new(),
            project: "p1".into(),
            revision: 0,
            serial: 0,
            saved: Some(0),
            undo: VecDeque::new(),
            redo: vec![],
            bytes: 0,
            replies: BTreeMap::new(),
            cached: 0,
        }
    }
}
pub fn fields(v: &V, keys: &[&str]) -> Result<()> {
    let obj = v.as_object().ok_or("INVALID_ARGUMENT expected an object")?;
    for k in obj.keys() {
        if !keys.contains(&k.as_str()) {
            return Err(format!("UNKNOWN_FIELD {k}"));
        }
    }
    Ok(())
}
pub fn string<'a>(v: &'a V, k: &str) -> Result<&'a str> {
    v[k].as_str()
        .filter(|s| !s.trim().is_empty() && s.len() <= 128 && !s.chars().any(char::is_control))
        .ok_or_else(|| format!("INVALID_ARGUMENT {k} requires 1–128 UTF-8 bytes"))
}
pub fn vector(v: &V, k: &str, size: bool) -> Result<Vec3> {
    let a = v[k]
        .as_array()
        .filter(|a| a.len() == 3)
        .ok_or_else(|| format!("INVALID_VECTOR {k}"))?;
    let mut out = [0.; 3];
    for (x, y) in out.iter_mut().zip(a) {
        *x = y
            .as_f64()
            .filter(|z| z.is_finite() && z.abs() <= 1e6 && (!size || *z >= 0.00001))
            .ok_or_else(|| format!("OUT_OF_RANGE {k}"))?;
    }
    Ok(out)
}
pub(crate) fn rgb(v: &V) -> Result<[u8; 3]> {
    let Some(c) = v.get("color") else {
        return Ok([195, 206, 225]);
    };
    let s = c.as_str().unwrap_or("");
    if s.len() != 7 || !s.starts_with('#') || !s[1..].bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err("INVALID_COLOR expected #RRGGBB".into());
    }
    let mut a = [0; 3];
    for (i, c) in a.iter_mut().enumerate() {
        *c = u8::from_str_radix(&s[1 + i * 2..3 + i * 2], 16).unwrap();
    }
    Ok(a)
}
fn id(s: &str) -> Result<u64> {
    s.strip_prefix('n')
        .and_then(|n| n.parse().ok())
        .filter(|n: &u64| s == format!("n{n}"))
        .ok_or("UNKNOWN_ID use n<number>".into())
}
pub fn resolve(s: &str, refs: &BTreeMap<String, u64>, nodes: &Nodes) -> Result<u64> {
    let n = if let Some(r) = s.strip_prefix('$') {
        *refs.get(r).ok_or("UNKNOWN_REF use an earlier operation")?
    } else {
        id(s)?
    };
    nodes
        .contains_key(&n)
        .then_some(n)
        .ok_or_else(|| format!("UNKNOWN_ID n{n}"))
}

fn update_transform(n: &mut Node, v: &V) -> Result<()> {
    if v.get("position_m").is_some() {
        n.pos = vector(v, "position_m", false)?.into()
    }
    if v.get("scale").is_some() {
        n.scale = vector(v, "scale", true)?.into()
    }
    if v.get("pivot_m").is_some() {
        n.pivot = vector(v, "pivot_m", false)?.into()
    }
    if v.get("rotation_deg").is_some() {
        let [x, y, z] = vector(v, "rotation_deg", false)?.map(f64::to_radians);
        n.rot = Q::from_euler(EulerRot::ZYX, z, y, x).normalize()
    }
    Ok(())
}
fn tags(v: &V) -> Result<Vec<String>> {
    serde_json::from_value(v["tags"].clone())
        .map_err(|_| "INVALID_TAGS use a list of strings".into())
}
fn num(v: &V, key: &str, default: f64) -> Result<f64> {
    v.get(key).map_or(Ok(default), |a| {
        a.as_f64().ok_or(format!("INVALID_NUMBER {key}"))
    })
}
fn swap_delta(nodes: &mut Nodes, delta: &mut Delta) {
    for (&i, n) in delta.iter_mut() {
        *n = match n.take() {
            Some(node) => nodes.insert(i, node),
            None => nodes.remove(&i),
        }
    }
}
fn charge(delta: &Delta, nodes: &Nodes) -> usize {
    let mut size = delta.len() * 160;
    let mut seen = BTreeSet::new();
    for (&i, prev) in delta {
        for n in prev.iter().chain(nodes.get(&i)) {
            size += n.physics.as_ref().map_or(0, |p| p.cost());
            size += n.clip.as_ref().map_or(0, |c| {
                64 + c.all().count() * 64
                    + c.layers.len() * 224
                    + c.count() * 128
                    + c.extra_units() * 128
            });
            size += n.surface.as_ref().map_or(0, |s| s.cost());
            size += 384 + n.name.len() + n.tags.iter().map(|s| s.len() + 24).sum::<usize>();
            if let Some(g) = &n.geo {
                if seen.insert(Arc::as_ptr(g)) {
                    size += g.bytes()
                }
            }
        }
    }
    size
}
// The server serializes calls. Keep each original node once so validation
// failure and dry runs can restore the scene without cloning unrelated data.
struct Edit<'a> {
    nodes: &'a mut Nodes,
    serial: u64,
    old: Delta,
    refs: BTreeMap<String, u64>,
    full_check: bool,
    generated: usize,
    modifier_work: usize,
    map_imports: usize,
    paint_work: usize,
    transfer_work: usize,
    source_work: usize,
    rig_work: usize,
}
impl Edit<'_> {
    fn put(&mut self, id: u64, n: Option<Node>) {
        let before = match n {
            Some(a) => self.nodes.insert(id, Arc::new(a)),
            None => self.nodes.remove(&id),
        };
        self.old.entry(id).or_insert(before);
    }
    fn get(&self, v: &V, k: &str) -> Result<u64> {
        resolve(string(v, k)?, &self.refs, self.nodes)
    }
    fn optional(&self, v: &V, k: &str) -> Result<Option<u64>> {
        if v[k].is_null() {
            Ok(None)
        } else {
            self.get(v, k).map(Some)
        }
    }
    fn insert(&mut self, n: Node) -> Result<u64> {
        if self.nodes.len() >= LIMIT {
            return Err("NODE_LIMIT reached".into());
        }
        n.check()?;
        self.serial += 1;
        let k = self.serial;
        self.put(k, Some(n));
        world(self.nodes, k)?;
        Ok(k)
    }
    fn apply(&mut self, v: &V) -> Result<()> {
        let op = string(v, "op")?;
        let extra = crate::schema::keys(op).ok_or("UNKNOWN_OP see vela_status")?;
        fields(v, &extra)?;
        if op == "bake_physics" {
            let f = crate::physics::frame(&v["frame"])?;
            let motion = v.get("motion").map_or(Ok(false), |a| {
                a.as_bool().ok_or("INVALID_PHYSICS motion must be boolean")
            })?;
            for (k, mut n) in crate::physics::World::bake(self.nodes, f, motion)? {
                if n.kind == "mesh" {
                    self.serial += 1;
                    n.gid = Some(self.serial);
                }
                n.check()?;
                self.put(k, Some(n));
            }
            self.full_check = true;
            return Ok(());
        }
        if crate::schema::creation(op) {
            let mut n = Node {
                name: if v.get("name").is_some() {
                    string(v, "name")?
                } else {
                    op
                }
                .into(),
                kind: op.into(),
                tags: if v.get("tags").is_some() {
                    tags(v)?
                } else {
                    vec![]
                },
                parent: self.optional(v, "parent")?,
                pos: D::ZERO,
                scale: D::ONE,
                pivot: D::ZERO,
                rot: Q::IDENTITY,
                gid: None,
                geo: None,
                mat: self.optional(v, "material")?,
                rgb: rgb(v)?,
                surface: None,
                metallic: num(v, "metallic", 0.)?,
                roughness: num(v, "roughness", 0.65)?,
                intensity: num(v, "intensity", 100.)?,
                clip: None,
                physics: None,
                fov: num(v, "fov_deg", 50.)?,
            };
            if op == "material" {
                crate::surface::Surface::patch(&mut n.surface, v, &mut self.map_imports)?;
                self.full_check |= n.surface.is_some();
            }
            update_transform(&mut n, v)?;
            if op == "instance" {
                let src = &self.nodes[&self.get(v, "source")?];
                if src.geo.is_none() {
                    return Err("INVALID_SOURCE expected geometry".into());
                }
                n.geo = src.geo.clone();
                n.kind = src.kind.clone();
                n.gid = src.gid;
                self.full_check |=
                    v.get("material").is_some() || n.geo.as_ref().is_some_and(|g| g.rig.is_some());
                n.rgb = src.rgb;
                if v.get("material").is_none() {
                    n.mat = src.mat
                }
            } else if op == "profile" {
                n.kind = "mesh".into();
                n.geo = Some(Arc::new(
                    crate::profile::Profile::parse(v, None)?.generate(&mut self.generated)?,
                ));
                n.gid = Some(self.serial + 1);
                self.full_check = true;
            } else if !matches!(op, "group" | "material" | "camera" | "light") {
                n.geo = Some(Arc::new(Geometry::create(v, op)?));
                n.gid = Some(self.serial + 1);
                self.full_check = true;
            }
            if n.mat.is_some_and(|m| self.nodes[&m].kind != "material") {
                return Err("INVALID_MATERIAL use material ID".into());
            }
            let k = self.insert(n)?;
            if v.get("ref").is_some() {
                let alias = string(v, "ref")?;
                if !alias
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
                {
                    return Err("INVALID_REF use letters, digits, _ or -".into());
                }
                if self.refs.insert(alias.into(), k).is_some() {
                    return Err("DUPLICATE_REF choose unique aliases".into());
                }
            }
            return Ok(());
        }
        let key = self.get(v, "id")?;
        let mut n = (*self.nodes[&key]).clone();
        if matches!(
            op,
            "modify_mesh" | "set_profile" | "replace_linked" | "resize"
        ) && n.geo.as_ref().is_some_and(|g| g.rig.is_some())
        {
            return Err("RIG_CONFLICT unbind before changing geometry".into());
        }
        match op {
            "set_physics" => {
                n.physics = serde_json::from_value(
                    v.get("physics")
                        .ok_or("INVALID_PHYSICS provide recipe or null")?
                        .clone(),
                )
                .map_err(|_| "INVALID_PHYSICS invalid recipe")?;
                self.full_check = true;
            }
            "set_clip" => {
                let data = v.get("clip").ok_or("INVALID_CLIP provide clip or null")?;
                n.clip = serde_json::from_value(data.clone())
                    .map_err(|_| "INVALID_CLIP malformed clip")?;
                self.full_check = true;
            }
            "retarget" => {
                let src = self.get(v, "source")?;
                if src == key {
                    return Err("INVALID_RETARGET choose another source".into());
                }
                if n.clip.is_some() && v["replace"] != true {
                    return Err("INVALID_RETARGET destination already animated, set replace".into());
                }
                let map: Vec<Option<usize>> =
                    serde_json::from_value(v.get("bone_map").cloned().unwrap_or(json!([])))
                        .map_err(|_| "INVALID_RETARGET invalid bone map")?;
                let a = &self.nodes[&src];
                a.check()?;
                n.clip = Some(Arc::new(crate::animation::retarget(a, &n, &map)?));
                self.full_check = true;
            }
            "save_pose" | "key_pose" | "delete_pose" => {
                n.check()?;
                if op == "save_pose" && n.clip.as_ref().is_none_or(|c| c.tracks.is_empty()) {
                    let mut seed = n.clip.as_deref().cloned().unwrap_or_default();
                    seed.seed_pose(&n)?;
                    n.clip = Some(Arc::new(seed));
                }
                let c = Arc::make_mut(n.clip.as_mut().ok_or("INVALID_POSE insert keys first")?);
                let name = string(v, "name")?;
                if op == "delete_pose" {
                    let i = c
                        .poses
                        .iter()
                        .position(|p| p.name == name)
                        .ok_or("INVALID_POSE missing pose")?;
                    c.poses.remove(i);
                } else {
                    let f = v["frame"]
                        .as_u64()
                        .filter(|&x| x <= 10000)
                        .ok_or("INVALID_POSE expected integer frame")?
                        as u32;
                    if op == "save_pose" {
                        c.record_pose(name.to_string(), f)?;
                    } else {
                        let weight = v
                            .get("weight")
                            .map_or(Ok(1.), |x| x.as_f64().ok_or("INVALID_POSE weight"))?;
                        c.insert_pose(name, f, weight)?;
                    }
                }
                self.full_check = true;
            }
            "apply_frame" => {
                n.check()?;
                let c = n.clip.clone().ok_or("INVALID_CLIP missing clip")?;
                let t = v["frame"].as_f64().ok_or("INVALID_FRAME supply frame")?;
                let mut b = if c.posed() {
                    n.geo.as_ref().and_then(|g| g.rig.as_deref()).cloned()
                } else {
                    None
                };
                c.sample(t, &mut n, b.as_mut().map(|b| &mut b.data))?;
                if let Some(b) = b {
                    n.geo = Some(Arc::new(b.evaluate(&mut self.rig_work)?));
                    self.serial += 1;
                    n.gid = Some(self.serial);
                    self.full_check = true;
                }
            }
            "armature" | "auto_weights" | "weight_paint" | "pose_bone" | "ik" | "clear_ik"
            | "reset_pose" | "unbind" => {
                let src = n.geo.as_ref().ok_or("INVALID_SOURCE select geometry")?;
                let g = crate::rig::edit(src, v, &mut self.rig_work)?;
                self.serial += 1;
                n.kind = g.kind.clone();
                n.gid = Some(self.serial);
                n.geo = Some(g);
                self.full_check = true;
            }
            "set_material" => {
                if n.kind != "material" || extra.iter().skip(2).all(|k| v.get(*k).is_none()) {
                    return Err("INVALID_MATERIAL supply a material ID and finish fields".into());
                }
                if v.get("color").is_some() {
                    n.rgb = rgb(v)?
                }
                if v.get("tags").is_some() {
                    n.tags = tags(v)?
                }
                crate::surface::Surface::patch(&mut n.surface, v, &mut self.map_imports)?;
                self.full_check |= n.surface.is_some();
                n.metallic = num(v, "metallic", n.metallic)?;
                n.roughness = num(v, "roughness", n.roughness)?;
                n.check()?;
            }
            "bake_normals" | "paint_texture" | "paint_layer" => {
                let g = n.geo.as_ref().ok_or("INVALID_SOURCE choose a mesh")?;
                if g.uvs.is_empty() || g.profile.is_some() {
                    return Err("MISSING_UV unwrap the mesh first".into());
                }
                if op == "paint_texture" && v.get("color").is_none() {
                    return Err("INVALID_COLOR choose a brush color".into());
                }
                self.map_imports = self
                    .map_imports
                    .checked_sub(1)
                    .ok_or("TEXTURE_LIMIT 16 map edits per batch")?;
                let mut mat = if let Some(k) = n.mat {
                    (*self.nodes[&k]).clone()
                } else {
                    let mut m = n.clone();
                    m.kind = "material".into();
                    m.parent = None;
                    m.geo = None;
                    m.gid = None;
                    m.mat = None;
                    m.pos = D::ZERO;
                    m.scale = D::ONE;
                    m.pivot = D::ZERO;
                    m.rot = Q::IDENTITY;
                    m.tags.clear();
                    m
                };
                let surf = Arc::make_mut(mat.surface.get_or_insert_with(Default::default));
                if op == "bake_normals" {
                    let replace = v
                        .get("replace")
                        .map_or(Some(false), V::as_bool)
                        .ok_or("INVALID_BAKE replace boolean")?;
                    if surf.normal_map.is_some() && !replace {
                        return Err(
                            "MAP_CONFLICT set replace=true to replace the normal map".into()
                        );
                    }
                    if surf.uv_scale != [1.; 2] || surf.uv_offset != [0.; 2] {
                        return Err("INVALID_UV reset material UV transform".into());
                    }
                    let (high, transform) = if v.get("source").is_some() {
                        let id = self.get(v, "source")?;
                        if id == key {
                            return Err("INVALID_SOURCE choose a separate mesh".into());
                        }
                        (
                            self.nodes[&id]
                                .geo
                                .clone()
                                .ok_or("INVALID_SOURCE choose geometry")?,
                            world(&self.nodes, key)?.inverse() * world(&self.nodes, id)?,
                        )
                    } else {
                        (
                            Arc::new(
                                g.recipe
                                    .as_ref()
                                    .ok_or("MISSING_SOURCE specify source or remesh first")?
                                    .bake_source(&mut self.generated, &mut self.source_work)?,
                            ),
                            M::IDENTITY,
                        )
                    };
                    surf.normal_map = Some(crate::transfer::bake(
                        g,
                        &high,
                        transform,
                        v,
                        &mut self.transfer_work,
                    )?);
                    surf.normal_strength = 1.;
                } else {
                    let existing = surf.base_map.is_some();
                    let grid = if surf.uv_scale == [1.; 2] && surf.uv_offset == [0.; 2] {
                        g.recipe.as_ref().map_or(0, |r| r.grid)
                    } else {
                        0
                    };
                    crate::layers::change(surf, v, mat.rgb, grid, &mut self.paint_work)?;
                    if !existing {
                        mat.rgb = [255; 3]
                    }
                    surf.pattern = "none".into();
                }
                mat.check()?;
                self.full_check = true;
                if let Some(k) = n.mat.filter(|&id| {
                    !self
                        .nodes
                        .iter()
                        .any(|(&i, m)| i != key && m.mat == Some(id))
                }) {
                    self.put(k, Some(mat));
                    return Ok(());
                }
                mat.name = if op == "bake_normals" {
                    format!("Bake n{key}")
                } else {
                    format!("Paint n{key}")
                };
                n.mat = Some(self.insert(mat)?);
            }
            "modify_mesh" => {
                let src = n.geo.as_ref().ok_or("INVALID_SOURCE expected geometry")?;
                let geo = Arc::new(crate::modifiers::Recipe::edit(
                    src,
                    v,
                    &mut self.generated,
                    &mut self.modifier_work,
                )?);
                self.serial += 1;
                let linked: Vec<_> = self
                    .nodes
                    .iter()
                    .filter(|(_, a)| a.gid == n.gid)
                    .map(|(&id, _)| id)
                    .collect();
                for id in linked {
                    let mut node = (*self.nodes[&id]).clone();
                    node.gid = Some(self.serial);
                    node.kind = "mesh".into();
                    node.geo = Some(geo.clone());
                    self.put(id, Some(node));
                }
                self.full_check = true;
                return Ok(());
            }
            "set_profile" => {
                let previous = n
                    .geo
                    .as_ref()
                    .and_then(|g| g.profile.as_deref())
                    .ok_or("INVALID_PROFILE target must be an editable profile")?;
                let next = crate::profile::Profile::parse(v, Some(previous))?;
                if &next == previous {
                    return Err("INVALID_PROFILE no parameter changed".into());
                }
                let geometry = Arc::new(next.generate(&mut self.generated)?);
                self.serial += 1;
                let linked: Vec<_> = self
                    .nodes
                    .iter()
                    .filter(|(_, a)| a.gid == n.gid)
                    .map(|(&id, _)| id)
                    .collect();
                for id in linked {
                    let mut node = (*self.nodes[&id]).clone();
                    node.gid = Some(self.serial);
                    node.geo = Some(geometry.clone());
                    self.put(id, Some(node));
                }
                self.full_check = true;
                return Ok(());
            }
            "transform" => {
                if extra.iter().skip(2).all(|k| v.get(*k).is_none()) {
                    return Err("INVALID_TRANSFORM supply a transform field".into());
                }
                update_transform(&mut n, v)?;
            }
            "rename" => n.name = string(v, "name")?.into(),
            "tag" => n.tags = tags(v)?,
            "parent" => {
                if v.get("parent").is_none() {
                    return Err("INVALID_PARENT use null to detach".into());
                }
                n.parent = self.optional(v, "parent")?;
                self.full_check = true
            }
            "snap" => {
                let step = num(v, "step_m", 0.)?;
                if step < 1e-6 || step > 1e6 {
                    return Err("INVALID_STEP choose a positive step".into());
                }
                n.pos = (n.pos / step).round() * step
            }
            "align" => {
                let target = &self.nodes[&self.get(v, "target")?];
                if n.parent != target.parent {
                    return Err("PARENT_MISMATCH align siblings".into());
                }
                let axis = match string(v, "axis")? {
                    "x" => 0,
                    "y" => 1,
                    "z" => 2,
                    _ => return Err("INVALID_AXIS use x, y or z".into()),
                };
                n.pos[axis] = target.pos[axis]
            }
            "bind_material" => {
                if n.geo.is_none() || v.get("material").is_none() {
                    return Err("INVALID_MATERIAL use geometry ID and material or null".into());
                }
                n.mat = self.optional(v, "material")?;
                self.full_check = true
            }
            "make_unique" => {
                if n.geo.is_none() {
                    return Err("INVALID_SOURCE expected geometry".into());
                }
                self.serial += 1;
                n.gid = Some(self.serial);
                self.full_check = true
            }
            "replace_linked" => {
                let src = self.nodes[&self.get(v, "source")?].clone();
                if n.geo.is_none() || src.geo.is_none() || src.gid == n.gid {
                    return Err("INVALID_SOURCE use two distinct geometries".into());
                }
                let linked: Vec<_> = self
                    .nodes
                    .iter()
                    .filter(|(_, a)| a.gid == n.gid)
                    .map(|(&id, _)| id)
                    .collect();
                for id in linked {
                    let mut a = (*self.nodes[&id]).clone();
                    a.geo = src.geo.clone();
                    a.gid = src.gid;
                    a.kind = src.kind.clone();
                    self.put(id, Some(a))
                }
                self.full_check = true;
                return Ok(());
            }
            "resize" => {
                let src = n.geo.as_ref().ok_or("INVALID_SOURCE expected geometry")?;
                if src.kind == "mesh" {
                    return Err("INVALID_SHAPE use transform scale on indexed meshes".into());
                }
                let mut g = (**src).clone();
                g.size = vector(v, "size_m", true)?.into();
                g.validate()?;
                let g = Arc::new(g);
                let linked = self
                    .nodes
                    .iter()
                    .filter(|(_, a)| a.gid == n.gid)
                    .map(|(&i, _)| i)
                    .collect::<Vec<_>>();
                for i in linked {
                    let mut a = (*self.nodes[&i]).clone();
                    a.geo = Some(g.clone());
                    self.put(i, Some(a))
                }
                self.full_check = true;
                return Ok(());
            }
            "array" => {
                self.full_check |= n.geo.as_ref().is_some_and(|g| g.rig.is_some());
                if n.geo.is_none() {
                    return Err("INVALID_SOURCE expected geometry".into());
                }
                let count = v["count"]
                    .as_u64()
                    .filter(|i| (1..=10000).contains(i))
                    .ok_or("INVALID_COUNT use 1..10000 copies")?;
                let step = D::from(vector(v, "step_m", false)?);
                for i in 1..=count {
                    let mut a = n.clone();
                    a.clip = None;
                    a.physics = None;
                    a.pos += step * i as f64;
                    self.insert(a)?;
                }
                return Ok(());
            }
            "remove" => {
                let mut gone = BTreeSet::from([key]);
                if v.get("cascade").is_some() && !v["cascade"].is_boolean() {
                    return Err("INVALID_ARGUMENT cascade must be boolean".into());
                }
                loop {
                    let len = gone.len();
                    for (&i, c) in self.nodes.iter() {
                        if c.parent.is_some_and(|p| gone.contains(&p)) {
                            gone.insert(i);
                        }
                    }
                    if gone.len() == len {
                        break;
                    }
                    if v["cascade"] != true {
                        return Err("HAS_CHILDREN use cascade=true after dry run".into());
                    }
                }
                for i in gone {
                    self.put(i, None)
                }
                self.full_check = true;
                return Ok(());
            }
            _ => return Err("UNKNOWN_OP".into()),
        }
        n.check()?;
        self.full_check |= n.kind == "group";
        self.put(key, Some(n));
        world(self.nodes, key)?;
        Ok(())
    }
}
impl Scene {
    pub fn check_revision(&self, v: &V, key: &str) -> Result<()> {
        if v["project"] != self.project {
            return Err("PROJECT_MISMATCH refresh status".into());
        }
        if v[key].as_u64() != Some(self.revision) {
            return Err(format!(
                "REVISION_CONFLICT current revision {}. Refresh status and inspect targets.",
                self.revision
            ));
        }
        Ok(())
    }
    pub fn status(&self) -> V {
        json!({"version":env!("CARGO_PKG_VERSION"),"project":self.project,"revision":self.revision,"saved_revision":self.saved,"dirty":self.saved!=Some(self.revision),"node_count":self.nodes.len(),"units":"metres","up":"Z","physics":{"schema":15,"fps":30,"substeps":4,"max_frame":300,"rigid":96,"cloth_points":3200,"particles":4096},"animation":{"schema":14,"max_strips":16,"max_constraints":16,"max_poses":32,"max_path_samples":256,"layers":8,"bezier":true,"animated_glb":true,"max_keys":1024,"max_tracks":32,"max_end":10000},"rigging":{"schema":11,"bones":64,"ik_length":16,"vertices":65536,"influences":4,"weight_page":32},"mesh_modifiers":{"schema":10,"retopology":true,"quad_remesh":true,"optimize_mesh":true,"bake_normals":true,"multires_levels":4,"sculpt_faces":100000,"sculpt_vertices":65536,"mask":true,"voxel_remesh":true,"decimate":true,"sculpt":true,"max_dabs":64,"dynamic_topology":true,"manual_seams":true,"max_loop_cuts":16,"steps":64,"boolean_input_faces":4096,"cage_page":32},"surface_limits":{"paint_layers":6,"paint_points":2048,"png_side":1024,"max_slots":32,"encoded_mib":8,"schema":3},"max_nodes":LIMIT,"max_batch":MAX_BATCH,"history_depth":self.undo.len(),"redo_depth":self.redo.len(),"history_budget":HISTORY_BYTES,"history_bytes":self.bytes,"earliest_undo_base":self.undo.front().map(|s|s.base),"history_limit":HISTORY,"replay_bytes":self.cached,"replay_limit":CACHE_LIMIT,"operations":crate::schema::OPS,"output":["glb","vela"],"renderer":false,"preview":false,"blender_bridge":false})
    }
    pub fn edit(&mut self, v: &V, history: bool) -> Result<V> {
        if history {
            fields(v, &["project", "expected_revision", "request_id", "action"])?
        } else {
            fields(
                v,
                &[
                    "project",
                    "expected_revision",
                    "request_id",
                    "operations",
                    "dry_run",
                ],
            )?
        }
        let req = string(v, "request_id")?;
        let payload = v.to_string();
        if let Some((original, reply)) = self.replies.get(req) {
            if original != &payload {
                return Err("REQUEST_ID_REUSED choose fresh ID".into());
            }
            return serde_json::from_str(reply).map_err(|_| "CACHE_ERROR".into());
        }
        self.check_revision(v, "expected_revision")?;
        let dry = v.get("dry_run").map_or(Ok(false), |x| {
            x.as_bool()
                .ok_or("INVALID_ARGUMENT dry_run must be boolean")
        })?;
        let before = self.nodes.len();
        let mut edit = Edit {
            nodes: &mut self.nodes,
            serial: self.serial,
            old: Delta::new(),
            refs: BTreeMap::new(),
            full_check: false,
            generated: 0,
            modifier_work: 12_000_000,
            map_imports: 16,
            paint_work: 24_000_000,
            transfer_work: 120_000_000,
            source_work: 12_000_000,
            rig_work: 32_000_000,
        };
        let mut undo = false;
        let mut charge_bytes = 0;
        let result = (|| -> Result<(V, String, usize)> {
            let changes = if history {
                undo = match string(v, "action")? {
                    "undo" => true,
                    "redo" => false,
                    _ => return Err("UNKNOWN_ACTION undo or redo".into()),
                };
                &if undo {
                    self.undo.back()
                } else {
                    self.redo.last()
                }
                .ok_or("HISTORY_BOUNDARY no matching step")?
                .diff
            } else {
                let ops = v["operations"]
                    .as_array()
                    .filter(|a| !a.is_empty() && a.len() <= MAX_BATCH)
                    .ok_or("BATCH_LIMIT expected 1–1024 operations")?;
                if ops.len() > 1 && ops.iter().any(|o| o["op"] == "bake_physics") {
                    return Err("INVALID_PHYSICS bake must be the only operation".into());
                }
                for (i, o) in ops.iter().enumerate() {
                    edit.apply(o).map_err(|e| format!("{e} at operation {i}"))?;
                }
                if edit.full_check {
                    verify(edit.nodes)?
                }
                charge_bytes = charge(&edit.old, edit.nodes);
                if charge_bytes > HISTORY_BYTES {
                    return Err("HISTORY_LIMIT split the edit".into());
                }
                &edit.old
            };
            let after = if history {
                let mut len = before;
                for (i, x) in changes {
                    if x.is_some() {
                        len += 1
                    }
                    if edit.nodes.contains_key(i) {
                        len -= 1
                    }
                }
                len
            } else {
                edit.nodes.len()
            };
            let affected = changes
                .keys()
                .take(1024)
                .map(|&i| nid(i))
                .collect::<Vec<_>>();
            let refs: BTreeMap<_, _> = edit.refs.iter().map(|(k, &i)| (k, nid(i))).collect();
            let mut reply = json!({"project":self.project,"revision":self.revision+u64::from(!dry),"before_revision":self.revision,"before_nodes":before,"nodes":after,"affected":affected,"affected_count":changes.len(),"truncated":changes.len()>1024,"refs":refs,"dry_run":dry});
            if history {
                reply["action"] = v["action"].clone()
            }
            if changes.len() <= 8 {
                reply["changes"]=V::Array(changes.iter().map(|(&k,other)|{
 let now=edit.nodes.get(&k);let (a,b)=if history{(now,other.as_ref())}else{(other.as_ref(),now)};
 let mut diff=json!({"id":nid(k),"before_m":a.map(|n|n.pos),"after_m":b.map(|n|n.pos)});
 if let (Some(old),Some(new))=(a,b) {
 macro_rules! change {($key:literal,$field:ident)=>{if old.$field!=new.$field {diff[$key]=json!([old.$field,new.$field]);}}}
 change!("scale",scale);change!("rotation_xyzw",rot);change!("pivot_m",pivot);
 let surfaces=[old.surface.as_ref().map(|s|s.summary()),new.surface.as_ref().map(|s|s.summary())];
 if surfaces[0]!=surfaces[1]{diff["surface"]=json!(surfaces)}
 change!("rgb",rgb);change!("metallic",metallic);change!("roughness",roughness);
 change!("name",name);change!("tags",tags);
 if old.gid!=new.gid{diff["resource"]=json!([old.gid,new.gid])}
 if old.parent!=new.parent{diff["parent"]=json!([old.parent.map(nid),new.parent.map(nid)])}
 if old.mat!=new.mat{diff["material"]=json!([old.mat.map(nid),new.mat.map(nid)])}
 if let (Some(x),Some(y))=(&old.geo,&new.geo){if old.gid!=new.gid&&(x.recipe.is_some()||y.recipe.is_some()){diff["triangles"]=json!([x.triangles(),y.triangles()]);} if x.profile!=y.profile{diff["profile"]=json!([x.profile,y.profile])} if x.size!=y.size{diff["size_m"]=json!([x.size,y.size])}}
 }diff
 }).collect())
            }
            let packed = reply.to_string();
            let cost = payload.len() + packed.len() + req.len() + 160;
            if !dry && self.cached + cost > CACHE_LIMIT {
                return Err("SESSION_LIMIT save_copy then reopen in a fresh session".into());
            }
            Ok((reply, packed, cost))
        })();
        if result.is_err() || dry {
            swap_delta(edit.nodes, &mut edit.old);
            return result.map(|a| a.0);
        }
        let (reply, mut packed, cost) = result?;
        let mut payload = payload;
        payload.shrink_to_fit();
        packed.shrink_to_fit();
        if history {
            let mut step = if undo {
                self.undo.pop_back()
            } else {
                self.redo.pop()
            }
            .unwrap();
            swap_delta(edit.nodes, &mut step.diff);
            if undo {
                self.redo.push(step)
            } else {
                self.undo.push_back(step)
            }
        } else {
            self.serial = edit.serial;
            for step in self.redo.drain(..) {
                self.bytes -= step.cost
            }
            self.undo.push_back(Step {
                base: self.revision,
                diff: edit.old,
                cost: charge_bytes,
            });
            self.bytes += charge_bytes;
            while self.undo.len() > HISTORY || self.bytes > HISTORY_BYTES {
                self.bytes -= self.undo.pop_front().unwrap().cost
            }
        }
        self.revision += 1;
        self.cached += cost;
        self.replies.insert(req.into(), (payload, packed));
        Ok(reply)
    }
    pub fn inspect(&self, v: &V) -> Result<V> {
        fields(
            v,
            &[
                "id",
                "ids",
                "after",
                "limit",
                "tag",
                "kind",
                "name",
                "fields",
                "cage_start",
                "physics_frame",
                "path_samples",
                "path_bone",
            ],
        )?;
        let limit = match v.get("limit") {
            Some(x) => x
                .as_u64()
                .filter(|n| (1..=100).contains(n))
                .ok_or("INVALID_LIMIT use 1–100")? as usize,
            None => 25,
        };
        let offset = if v.get("after").is_some() {
            id(string(v, "after")?)?
        } else {
            0
        };
        let mut selection = BTreeSet::new();
        if v.get("id").is_some() {
            selection.insert(resolve(string(v, "id")?, &BTreeMap::new(), &self.nodes)?);
        }
        if let Some(a) = v.get("ids") {
            for s in a
                .as_array()
                .filter(|x| !x.is_empty() && x.len() <= 100)
                .ok_or("INVALID_IDS use 1–100 IDs")?
            {
                selection.insert(resolve(
                    s.as_str().ok_or("INVALID_IDS")?,
                    &BTreeMap::new(),
                    &self.nodes,
                )?);
            }
        }
        let wanted: Option<Vec<String>> = v
            .get("fields")
            .map(|a| serde_json::from_value(a.clone()))
            .transpose()
            .map_err(|_| "INVALID_FIELDS use a list")?;
        let cage = v
            .get("cage_start")
            .map(|s| {
                s.as_u64()
                    .filter(|&n| n <= 100000)
                    .ok_or("INVALID_LIMIT cage_start")
            })
            .transpose()?;
        if (cage.is_some()
            || wanted.as_ref().is_some_and(|k| {
                k.iter().any(|x| {
                    x == "stack"
                        || x == "rig"
                        || x == "clip"
                        || x == "motion_path"
                        || x == "simulation"
                })
            }))
            && selection.len() != 1
        {
            return Err("INVALID_IDS inspect one mesh for stack or cage".into());
        }
        let mut out = vec![];
        let mut next = V::Null;
        for (&i, n) in self.nodes.range((
            std::ops::Bound::Excluded(offset),
            std::ops::Bound::Unbounded,
        )) {
            if (!selection.is_empty() && !selection.contains(&i))
                || v.get("tag").is_some_and(|t| !n.tags.iter().any(|s| s == t))
                || v.get("kind").is_some_and(|t| t != &n.kind)
                || v.get("name").is_some_and(|t| t != &n.name)
            {
                continue;
            }
            if out.len() == limit {
                next = json!(out.last().map(|r: &V| &r["id"]));
                break;
            }
            let m = world(&self.nodes, i)?;
            let mut val = json!({"id":nid(i),"name":n.name,"kind":n.kind,"tags":n.tags,"parent":n.parent.map(nid),"position_m":n.pos,"pivot_m":n.pivot,"rotation_xyzw":n.rot,"scale":n.scale,"world_m":m.transform_point3(D::ZERO),"world_matrix":m.to_cols_array(),"material":n.mat.map(nid)});
            if wanted
                .as_ref()
                .is_some_and(|a| a.iter().any(|k| k == "motion_path"))
            {
                let samples = v
                    .get("path_samples")
                    .map_or(Ok(64), |x| x.as_u64().ok_or("INVALID_PATH sample count"))?
                    as usize;
                let bone = v
                    .get("path_bone")
                    .map(|x| x.as_u64().map(|n| n as usize).ok_or("INVALID_PATH bone"))
                    .transpose()?;
                val["motion_path"] = json!(crate::animation::motion_path(
                    &self.nodes,
                    i,
                    bone,
                    None,
                    samples
                )?);
            }
            if let Some(c) = &n.clip {
                val["animation"] = json!({"fps":c.fps,"end":c.end,"keys":c.count()});
                if wanted
                    .as_ref()
                    .is_some_and(|a| a.iter().any(|k| k == "clip"))
                {
                    val["clip"] = json!(c)
                }
            }
            if let Some(p) = &n.physics {
                val["physics"] = json!(p);
            }
            if wanted
                .as_ref()
                .is_some_and(|a| a.iter().any(|k| k == "simulation"))
            {
                let f = crate::physics::frame(&v["physics_frame"])?;
                let mut sim = crate::physics::World::new(&self.nodes)?;
                sim.seek(&self.nodes, f)?;
                let mut detail = sim.stats();
                detail["object"] = sim.inspect(i)?;
                val["simulation"] = detail;
            }
            let mat = n.mat.map(|k| &self.nodes[&k]).unwrap_or(n);
            let [r, g, b] = mat.rgb;
            val["color"] = json!(format!("#{r:02X}{g:02X}{b:02X}"));
            if let Some(s) = &mat.surface {
                val["surface"] = s.summary();
            }
            val["metallic"] = json!(mat.metallic);
            val["roughness"] = json!(mat.roughness);
            if n.kind == "camera" {
                val["fov_deg"] = json!(n.fov)
            }
            if n.kind == "light" {
                val["intensity"] = json!(n.intensity)
            }
            if let Some(g) = &n.geo {
                let (lo, hi) = g.bounds();
                if let Some(b) = &g.rig {
                    val["armature"] = json!({"bones":b.data.bones.len(),"ik":b.data.goals.len(),"vertices":b.data.weights.len()});
                    if wanted
                        .as_ref()
                        .is_some_and(|a| a.iter().any(|x| x == "rig"))
                    {
                        val["rig"] = b.data.inspect(cage.unwrap_or(0) as usize)?;
                    }
                }
                let mut min = D::splat(f64::INFINITY);
                let mut max = -min;
                for x in [lo.x, hi.x] {
                    for y in [lo.y, hi.y] {
                        for z in [lo.z, hi.z] {
                            let p = m.transform_point3(D::new(x, y, z));
                            min = min.min(p);
                            max = max.max(p)
                        }
                    }
                }
                if let Some(r) = &g.recipe {
                    val["modifiers"] = r.summary(false);
                    if wanted
                        .as_ref()
                        .is_some_and(|k| k.iter().any(|x| x == "stack"))
                    {
                        val["stack"] = r.summary(true)["stack"].take();
                    }
                }
                if let Some(at) = cage {
                    val["cage"] = crate::modifiers::page(g, at as usize)?;
                }
                if let Some(profile) = &g.profile {
                    val["profile"] = json!(profile);
                }
                val["resource"] = json!(format!("g{}", n.gid.unwrap()));
                val["size_m"] = json!(hi - lo);
                val["bounds_m"] = json!([min, max]);
                val["triangles"] = json!(g.triangles());
            }
            if let Some(keys) = &wanted {
                val.as_object_mut()
                    .unwrap()
                    .retain(|k, _| k == "id" || keys.contains(k))
            }
            out.push(val);
        }
        Ok(json!({"revision":self.revision,"nodes":out,"next_after":next}))
    }
}
