mod damage;
#[path = "lighting.rs"]
mod lighting;
use base64::{engine::general_purpose::STANDARD, Engine};
use glam::{Mat4 as M, Vec3 as D};
use glow::{self as gl, Context as Gl, HasContext};
use serde_json::{json, Value as V};
use std::{collections::BTreeMap, sync::Arc};
use vela_mcp::{
    geometry::Geometry,
    scene::{world, Nodes},
    Frame,
};
pub const W: i32 = 960;
pub const H: i32 = 540;
const RES: i32 = 1536;
pub const MODES: [&str; 4] = ["studio", "clay", "wire", "dusk"];
type Key = (String, u32, u32, u64, bool, u64);
type Maps = BTreeMap<(u64, u32), (Arc<vela_mcp::surface::Image>, gl::Texture)>;
unsafe fn allocate(g: &Gl, srgb: bool, w: i32, h: i32, bytes: Option<&[u8]>) -> gl::Texture {
    let texture = g.create_texture().unwrap();
    g.bind_texture(gl::TEXTURE_2D, Some(texture));
    g.tex_image_2d(
        gl::TEXTURE_2D,
        0,
        if srgb { gl::SRGB8_ALPHA8 } else { gl::RGBA8 } as i32,
        w,
        h,
        0,
        gl::RGBA,
        gl::UNSIGNED_BYTE,
        gl::PixelUnpackData::Slice(bytes),
    );
    let tiled = bytes.is_some();
    for key in [gl::TEXTURE_WRAP_S, gl::TEXTURE_WRAP_T] {
        g.tex_parameter_i32(
            gl::TEXTURE_2D,
            key,
            if tiled { gl::REPEAT } else { gl::CLAMP_TO_EDGE } as _,
        )
    }
    if tiled {
        g.generate_mipmap(gl::TEXTURE_2D);
    }
    g.tex_parameter_i32(
        gl::TEXTURE_2D,
        gl::TEXTURE_MIN_FILTER,
        if tiled {
            gl::LINEAR_MIPMAP_LINEAR
        } else {
            gl::LINEAR
        } as _,
    );
    texture
}
type Instances = BTreeMap<Key, (Arc<Geometry>, Vec<f32>)>;
struct Batch {
    vao: gl::VertexArray,
    buffers: [gl::Buffer; 3],
    count: i32,
    num: i32,
    instances: Vec<f32>,
}
#[derive(Clone, Copy)]
struct Bounds(D, D);
impl Bounds {
    fn empty() -> Self {
        Self(D::splat(f32::INFINITY), D::splat(f32::NEG_INFINITY))
    }
    fn add(&mut self, p: D) {
        self.0 = self.0.min(p);
        self.1 = self.1.max(p)
    }
    fn center(self) -> D {
        (self.0 + self.1) * 0.5
    }
    fn radius(self) -> f32 {
        (self.1 - self.0).length().max(0.001) * 0.5
    }
}
fn transmits(mat: &vela_mcp::scene::Node) -> bool {
    mat.surface.as_ref().map_or_else(
        || mat.tags.iter().any(|s| s == "glass"),
        |s| s.transmission > 0.,
    )
}
pub struct Renderer {
    pub gl: Arc<Gl>,
    pub lighting: lighting::Lighting,
    pub nodes: Nodes,
    pub rev: u64,
    pub ids: Vec<u64>,
    bounds: Bounds,
    individual: BTreeMap<u64, Bounds>,
    lights: Vec<(D, D)>,
    pub mode: usize,
    pub selected: Option<u64>,
    pub painting: bool,
    pub camera: String,
    pub moving: bool,
    adaptive: bool,
    yaw: f32,
    pitch: f32,
    center: D,
    distance: f32,
    batches: BTreeMap<Key, Batch>,
    maps: Maps,
    background: Option<gl::Texture>,
    uploads: usize,
    pub texture: gl::Texture,
    framebuffer: gl::Framebuffer,
    shadow: gl::Framebuffer,
    depth: gl::Texture,
    shader: gl::Program,
    depth_shader: gl::Program,
    shadow_vp: M,
    dirty: bool,
    shadow_updates: u64,
    damage: damage::Damage,
    heat: i32,
    mask: Option<(gl::Buffer, Vec<u8>)>,
    animated: bool,
    motion_camera: Option<M>,
    ghost_mesh: Option<(u64, Arc<Geometry>)>,
    receiver_z: f32,
}
unsafe fn program(g: &Gl, frag: &str) -> gl::Program {
    compile(g, include_str!("surface.vert"), frag)
}
unsafe fn compile(g: &Gl, vert: &str, frag: &str) -> gl::Program {
    let p = g.create_program().unwrap();
    for (t, src) in [(gl::VERTEX_SHADER, vert), (gl::FRAGMENT_SHADER, frag)] {
        let s = g.create_shader(t).unwrap();
        g.shader_source(s, src);
        g.compile_shader(s);
        assert!(
            g.get_shader_compile_status(s),
            "{}",
            g.get_shader_info_log(s)
        );
        g.attach_shader(p, s);
        g.delete_shader(s);
    }
    g.link_program(p);
    assert!(
        g.get_program_link_status(p),
        "{}",
        g.get_program_info_log(p)
    );
    p
}
unsafe fn target(g: &Gl, depth: bool) -> (gl::Framebuffer, gl::Texture) {
    let f = g.create_framebuffer().unwrap();
    g.bind_framebuffer(gl::FRAMEBUFFER, Some(f));
    let t = g.create_texture().unwrap();
    g.bind_texture(gl::TEXTURE_2D, Some(t));
    for p in [gl::TEXTURE_MIN_FILTER, gl::TEXTURE_MAG_FILTER] {
        g.tex_parameter_i32(gl::TEXTURE_2D, p, gl::LINEAR as _);
    }
    for p in [gl::TEXTURE_WRAP_S, gl::TEXTURE_WRAP_T] {
        g.tex_parameter_i32(gl::TEXTURE_2D, p, gl::CLAMP_TO_EDGE as _);
    }
    let none = gl::PixelUnpackData::Slice(None);
    if depth {
        g.tex_image_2d(
            gl::TEXTURE_2D,
            0,
            gl::DEPTH_COMPONENT24 as _,
            RES,
            RES,
            0,
            gl::DEPTH_COMPONENT,
            gl::UNSIGNED_INT,
            none,
        );
        g.tex_parameter_i32(
            gl::TEXTURE_2D,
            gl::TEXTURE_COMPARE_MODE,
            gl::COMPARE_REF_TO_TEXTURE as _,
        );
        g.framebuffer_texture_2d(
            gl::FRAMEBUFFER,
            gl::DEPTH_ATTACHMENT,
            gl::TEXTURE_2D,
            Some(t),
            0,
        );
        g.draw_buffer(gl::NONE);
        g.read_buffer(gl::NONE);
    } else {
        g.tex_image_2d(
            gl::TEXTURE_2D,
            0,
            gl::SRGB8_ALPHA8 as _,
            W,
            H,
            0,
            gl::RGBA,
            gl::UNSIGNED_BYTE,
            none,
        );
        g.framebuffer_texture_2d(
            gl::FRAMEBUFFER,
            gl::COLOR_ATTACHMENT0,
            gl::TEXTURE_2D,
            Some(t),
            0,
        );
        let rb = g.create_renderbuffer().unwrap();
        g.bind_renderbuffer(gl::RENDERBUFFER, Some(rb));
        g.renderbuffer_storage(gl::RENDERBUFFER, gl::DEPTH_COMPONENT24, W, H);
        g.framebuffer_renderbuffer(
            gl::FRAMEBUFFER,
            gl::DEPTH_ATTACHMENT,
            gl::RENDERBUFFER,
            Some(rb),
        );
    }
    assert_eq!(
        g.check_framebuffer_status(gl::FRAMEBUFFER),
        gl::FRAMEBUFFER_COMPLETE
    );
    g.bind_framebuffer(gl::FRAMEBUFFER, None);
    (f, t)
}
// Only tightly packed f32 and u32 buffers are uploaded. GL copies on submission.
unsafe fn upload<T: Copy>(g: &Gl, b: gl::Buffer, kind: u32, data: &[T], usage: u32) {
    g.bind_buffer(kind, Some(b));
    g.buffer_data_u8_slice(
        kind,
        std::slice::from_raw_parts(data.as_ptr().cast(), std::mem::size_of_val(data)),
        usage,
    )
}
impl Batch {
    unsafe fn new(g: &Gl, geo: &Geometry) -> Self {
        let m = geo.build();
        let vao = g.create_vertex_array().unwrap();
        g.bind_vertex_array(Some(vao));
        let buffers = std::array::from_fn(|_| g.create_buffer().unwrap());
        let mut v = Vec::with_capacity(m.p.len() * 8);
        for (i, (p, n)) in m.p.iter().zip(&m.n).enumerate() {
            v.extend(p.as_vec3().to_array());
            v.extend(n.as_vec3().to_array());
            v.extend(m.uv.get(i).copied().unwrap_or([0., 0.]));
        }
        upload(g, buffers[0], gl::ARRAY_BUFFER, &v, gl::STATIC_DRAW);
        upload(
            g,
            buffers[1],
            gl::ELEMENT_ARRAY_BUFFER,
            &m.i,
            gl::STATIC_DRAW,
        );
        for i in 0..2 {
            g.enable_vertex_attrib_array(i);
            g.vertex_attrib_pointer_f32(i, 3, gl::FLOAT, false, 32, i as i32 * 12);
        }
        g.enable_vertex_attrib_array(8);
        g.vertex_attrib_pointer_f32(8, 2, gl::FLOAT, false, 32, 24);
        g.bind_buffer(gl::ARRAY_BUFFER, Some(buffers[2]));
        for i in 2..8 {
            g.enable_vertex_attrib_array(i);
            g.vertex_attrib_pointer_f32(i, 4, gl::FLOAT, false, 96, (i as i32 - 2) * 16);
            g.vertex_attrib_divisor(i, 1);
        }
        Self {
            vao,
            buffers,
            count: m.i.len() as _,
            num: 0,
            instances: vec![],
        }
    }
}
impl Renderer {
    pub unsafe fn new(gl: Arc<Gl>) -> Self {
        let (framebuffer, texture) = target(&gl, false);
        let (shadow, depth) = target(&gl, true);
        let shader = program(&gl, include_str!("surface.frag"));
        let depth_shader = program(&gl, "#version 330 core\nvoid main(){}");
        Self {
            gl,
            lighting: Default::default(),
            nodes: Nodes::new(),
            rev: 0,
            ids: vec![],
            bounds: Bounds(-D::ONE, D::ONE),
            individual: Default::default(),
            lights: vec![],
            mode: 0,
            selected: None,
            painting: false,
            camera: "fit".into(),
            moving: false,
            adaptive: std::env::var_os("VELA_FULL_RES").is_none(),
            yaw: 0.52,
            pitch: 0.36,
            center: D::ZERO,
            distance: 4.,
            batches: Default::default(),
            maps: Default::default(),
            background: None,
            uploads: 0,
            texture,
            framebuffer,
            shadow,
            depth,
            shader,
            depth_shader,
            shadow_vp: M::IDENTITY,
            dirty: true,
            shadow_updates: 0,
            damage: damage::Damage::new(),
            heat: 0,
            mask: None,
            animated: false,
            motion_camera: None,
            ghost_mesh: None,
            receiver_z: 0.,
        }
    }
    // Temporary geometry exists only while dragging. Never mutate the authoritative
    // node, its linked instances, or the buffers used for an MCP snapshot.
    #[cfg(test)]
    pub fn has_draft(&self) -> bool {
        self.animated || self.ghost_mesh.is_some()
    }
    pub fn weight_mode(&mut self, active: i32) -> bool {
        if self.heat == active {
            return false;
        }
        self.heat = active;
        self.accumulate(None);
        true
    }
    pub fn show_mask(&mut self, w: &[u8]) -> bool {
        if self.mask.as_ref().map_or(&[][..], |(_, v)| v.as_slice()) == w {
            return false;
        }
        self.accumulate(None);
        let g = &self.gl;
        unsafe {
            if w.is_empty() {
                if let Some((b, _)) = self.mask.take() {
                    g.delete_buffer(b)
                }
            } else {
                let (b, old) = self
                    .mask
                    .get_or_insert_with(|| (g.create_buffer().unwrap(), vec![]));
                upload(g, *b, gl::ARRAY_BUFFER, w, gl::DYNAMIC_DRAW);
                old.clear();
                old.extend_from_slice(w);
            }
        }
        true
    }
    // A transient transform affects only the rebuilt instance buffers.
    pub fn animate(&mut self, frames: Vec<(u64, vela_mcp::scene::Node)>) -> Result<(), String> {
        let mut old = Vec::with_capacity(frames.len());
        for (id, n) in frames {
            old.push((id, self.nodes.insert(id, Arc::new(n)).unwrap()));
        }
        let check = self
            .nodes
            .keys()
            .try_for_each(|&id| world(&self.nodes, id).map(|_| ()));
        if check.is_ok() {
            self.animated = true;
            self.ghost(None);
            self.motion_camera = parse_id(&self.camera)
                .and_then(|i| world(&self.nodes, i).ok())
                .map(|m| m.as_mat4());
            self.animated = true;
            self.moving = false;
        }
        for (id, n) in old {
            self.nodes.insert(id, n);
        }
        check
    }
    pub fn ghost(&mut self, next: Option<(u64, Geometry)>) -> bool {
        if !std::mem::take(&mut self.animated) && next.is_none() && self.ghost_mesh.is_none() {
            return false;
        }
        self.motion_camera = None;
        self.moving = self.adaptive && next.is_some();
        self.ghost_mesh = next.map(|(i, g)| (i, Arc::new(g)));
        self.accumulate(None);
        self.dirty = true;
        unsafe { self.rebuild(false) }
        true
    }
    pub fn apply(&mut self, f: Frame) {
        self.uploads = 0;
        if f.reset {
            self.nodes.clear();
            self.selected = None;
            self.camera = "fit".into();
        }
        let changed = f.reset || !f.removed.is_empty() || !f.changed.is_empty();
        let old_area = if changed {
            self.affected(&f)
                .and_then(|ids| self.extent(&ids).map(|b| (ids, b)))
        } else {
            None
        };
        // Only opaque geometry contributes to the cached directional shadow.
        // Material edits invalidate it when crossing the transmission boundary.
        self.dirty |= f.reset
            || !f.removed.is_empty()
            || f.changed.iter().any(|(id, n)| {
                n.kind != "material"
                    || self.nodes.get(id).is_none_or(|prev| {
                        prev.parent != n.parent
                            || prev.local() != n.local()
                            || transmits(n) != transmits(prev)
                    })
            });
        for k in f.removed {
            self.nodes.remove(&k);
        }
        let mut geo = f.geometry;
        if !f.changed.is_empty() {
            for n in self.nodes.values() {
                if let Some(id) = n.gid {
                    geo.entry(id).or_insert_with(|| n.geo.clone().unwrap());
                }
            }
        }
        for (k, mut n) in f.changed {
            if let Some(&mask) = f.reuse_maps.get(&k) {
                let old = self.nodes[&k].surface.as_ref().unwrap();
                let s = Arc::make_mut(Arc::make_mut(&mut n).surface.as_mut().unwrap());
                if mask & 1 != 0 {
                    s.base_map = old.base_map.clone();
                }
                if mask & 2 != 0 {
                    s.normal_map = old.normal_map.clone();
                }
            }
            if let Some(id) = n.gid {
                Arc::make_mut(&mut n).geo = Some(geo[&id].clone());
            }
            self.nodes.insert(k, n);
        }
        self.rev = f.revision;
        if changed {
            unsafe { self.rebuild(f.reset) };
            self.accumulate(old_area);
        }
        let opts = f.options;
        self.lighting.apply(&self.gl, &opts);
        if let Some(s) = opts["preset"].as_str() {
            self.mode = MODES.iter().position(|m| *m == s).unwrap();
        }
        if opts.get("selected").is_some() {
            self.selected = opts["selected"].as_str().and_then(parse_id);
        }
        self.selected = self.selected.filter(|id| self.individual.contains_key(id));
        if let Some(s) = opts["camera"].as_str() {
            if s != "current" {
                self.set_view(s);
            }
        }
        if f.reset || parse_id(&self.camera).is_some_and(|id| !self.nodes.contains_key(&id)) {
            self.set_view("fit");
        }
    }
    unsafe fn rebuild(&mut self, reset: bool) {
        self.ids.clear();
        self.individual.clear();
        self.lights.clear();
        let mut all = Bounds::empty();
        let mut solids = Bounds::empty();
        let mut groups = Instances::new();
        for (&id, n) in &self.nodes {
            let m = world(&self.nodes, id).unwrap().as_mat4();
            if n.kind == "light" && self.lights.len() < 4 {
                self.lights.push((
                    m.w_axis.truncate(),
                    D::from_array(n.rgb.map(|x| (x as f32 / 255.).powf(2.2)))
                        * n.intensity as f32
                        * 0.016,
                ));
            }
            let Some(geo) = &n.geo else { continue };
            let draft = self.ghost_mesh.as_ref().filter(|(i, _)| *i == id);
            let geo = draft.map_or(geo, |(_, g)| g);
            self.ids.push(id);
            let (lo, hi) = geo.bounds();
            let mut b = Bounds::empty();
            for x in [lo.x, hi.x] {
                for y in [lo.y, hi.y] {
                    for z in [lo.z, hi.z] {
                        let p = m.transform_point3(D::new(x as _, y as _, z as _));
                        all.add(p);
                        b.add(p);
                        if geo.kind != "plane" {
                            solids.add(p)
                        }
                    }
                }
            }
            self.individual.insert(id, b);
            let mat = n.mat.map(|i| &self.nodes[&i]).unwrap_or(n);
            let glass = transmits(mat);
            let slot = if mat.surface.is_some() {
                n.mat.unwrap()
            } else {
                0
            };
            let key = (
                geo.kind.clone(),
                geo.segments,
                geo.rings,
                if draft.is_some() {
                    u64::MAX
                } else if geo.kind == "mesh" {
                    n.gid.unwrap()
                } else {
                    0
                },
                glass,
                slot,
            );
            let v = &mut groups.entry(key).or_insert_with(|| (geo.clone(), vec![])).1;
            v.extend((m * M::from_scale(geo.size.as_vec3())).to_cols_array());
            v.extend(mat.rgb.map(|x| x as f32 / 255.));
            v.extend([
                mat.metallic as f32,
                mat.roughness as f32,
                self.ids.len() as f32,
                if mat.tags.iter().any(|s| s == "emissive") {
                    2.
                } else {
                    0.
                },
                if glass { 1. } else { 0. },
            ]);
        }
        self.receiver_z = all.0.z;
        self.bounds = if solids.0.is_finite() {
            solids
        } else if all.0.is_finite() {
            all
        } else {
            Bounds(-D::ONE, D::ONE)
        };
        let g = &self.gl;
        let mut active = BTreeMap::new();
        let mut refract = false;
        for k in groups.keys().filter(|k| k.5 != 0) {
            let surface = self.nodes[&k.5].surface.as_ref().unwrap();
            refract |= surface.transmission > 0.;
            for (unit, slot) in [(1, &surface.base_map), (2, &surface.normal_map)] {
                if let Some(img) = slot {
                    active.insert((k.5, unit), img.clone());
                }
            }
        }
        self.maps.retain(|k, (img, texture)| {
            if active
                .get(k)
                .is_some_and(|next| Arc::ptr_eq(img, next) || img.png == next.png)
            {
                true
            } else {
                g.delete_texture(*texture);
                false
            }
        });
        g.active_texture(gl::TEXTURE0);
        for (k, img) in active {
            if self.maps.contains_key(&k) {
                continue;
            }
            let bytes = img.pixels().expect("prevalidated texture");
            let t = allocate(g, k.1 == 1, img.width as _, img.height as _, Some(&bytes));
            self.maps.insert(k, (img, t));
            self.uploads += 1;
        }
        if refract && self.background.is_none() {
            self.background = Some(allocate(g, false, W, H, None))
        }
        if !refract {
            if let Some(tex) = self.background.take() {
                g.delete_texture(tex)
            }
        }
        self.batches.retain(|k, b| {
            if !reset && k.3 < u64::MAX - 20001 && groups.contains_key(k) {
                return true;
            }
            g.delete_vertex_array(b.vao);
            for buf in b.buffers {
                g.delete_buffer(buf);
            }
            false
        });
        for (k, (geom, data)) in groups {
            let batch = self
                .batches
                .entry(k)
                .or_insert_with(|| Batch::new(g, &geom));
            if batch.instances != data {
                batch.num = (data.len() / 24) as _;
                upload(
                    g,
                    batch.buffers[2],
                    gl::ARRAY_BUFFER,
                    &data,
                    gl::DYNAMIC_DRAW,
                );
                batch.instances = data;
            }
        }
        g.bind_vertex_array(None);
    }
    pub fn resolution(&self) -> (i32, i32) {
        if self.moving {
            (640, 360)
        } else {
            (W, H)
        }
    }
    pub fn set_view(&mut self, s: &str) {
        self.moving = false;
        self.camera = s.into();
        self.center = self.bounds.center();
        self.distance = self.bounds.radius() * 2.75;
        (self.yaw, self.pitch) = match s {
            "front" => (0., 0.),
            "side" => (1.5707963, 0.),
            "top" => (0., 1.5707),
            "iso" => (0.7854, 0.61548),
            _ => (0.48, 0.34),
        };
        if let Some(i) = parse_id(s) {
            let m = self
                .motion_camera
                .unwrap_or_else(|| world(&self.nodes, i).unwrap().as_mat4());
            let d = m.z_axis.truncate().normalize();
            self.yaw = d.x.atan2(-d.y);
            self.pitch = d.z.clamp(-1., 1.).asin();
            self.distance = m.w_axis.truncate().distance(self.center).max(0.001);
            self.center = m.w_axis.truncate() - d * self.distance;
        }
    }
    pub fn focus(&mut self) {
        if let Some(b) = self.selected.and_then(|k| self.individual.get(&k)) {
            self.camera = "orbit".into();
            self.center = b.center();
            self.distance = b.radius() * 3.05;
        }
    }
    pub fn drag(&mut self, dx: f32, dy: f32, pan: bool, zoom: f32) {
        self.moving = self.adaptive;
        self.camera = "orbit".into();
        if pan {
            let right = D::new(self.yaw.cos(), self.yaw.sin(), 0.);
            self.center += (-dx * right + dy * self.dir().cross(right)) * self.distance * 0.0015;
        } else {
            self.yaw -= dx * 0.007;
            self.pitch = (self.pitch + dy * 0.007).clamp(-1.569, 1.569);
        }
        self.distance = (self.distance * (-zoom * 0.13).exp()).clamp(0.00001, 1e9);
    }
    fn dir(&self) -> D {
        D::new(
            self.yaw.sin() * self.pitch.cos(),
            -self.yaw.cos() * self.pitch.cos(),
            self.pitch.sin(),
        )
    }
    pub(crate) fn view(&self) -> (M, D) {
        let mut eye = self.center + self.dir() * self.distance;
        let mut view = M::look_at_rh(eye, self.center, D::Z);
        let mut fov = 42.;
        if let Some(i) = parse_id(&self.camera) {
            let m = self
                .motion_camera
                .unwrap_or_else(|| world(&self.nodes, i).unwrap().as_mat4());
            eye = m.w_axis.truncate();
            view = M::look_to_rh(
                eye,
                -m.z_axis.truncate().normalize(),
                m.y_axis.truncate().normalize(),
            );
            fov = self.nodes[&i].fov as f32;
        }
        (
            M::perspective_rh_gl(
                fov.to_radians(),
                W as f32 / H as f32,
                self.distance * 0.001,
                self.distance + self.bounds.radius() * 100.,
            ) * view,
            eye,
        )
    }
    unsafe fn draw(&self, p: gl::Program, vp: M) {
        let g = &self.gl;
        g.uniform_matrix_4_f32_slice(
            g.get_uniform_location(p, "vp").as_ref(),
            false,
            &vp.to_cols_array(),
        );
        let shading = p != self.depth_shader;
        let set = |key: &str, i: i32| g.uniform_1_i32(g.get_uniform_location(p, key).as_ref(), i);
        if shading {
            set("albedoMap", 1);
            set("normalMap", 2);
            set("opaqueFrame", 3);
            let (w, h) = self.resolution();
            g.uniform_2_f32(
                g.get_uniform_location(p, "activeSize").as_ref(),
                w as _,
                h as _,
            );
        }
        for glass in [false, true] {
            if glass && p == self.depth_shader {
                break;
            }
            if glass {
                if let Some(bg) = self.background {
                    g.active_texture(gl::TEXTURE3);
                    g.bind_texture(gl::TEXTURE_2D, Some(bg));
                    let (w, h) = self.resolution();
                    g.copy_tex_sub_image_2d(gl::TEXTURE_2D, 0, 0, 0, 0, 0, w, h);
                }
                g.enable(gl::CULL_FACE);
                g.enable(gl::BLEND);
                g.blend_func(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA);
            }
            for (k, b) in &self.batches {
                if k.4 != glass {
                    continue;
                }
                if shading {
                    if k.5 == 0 {
                        set("features", 0)
                    } else {
                        let s = self.nodes[&k.5].surface.as_ref().unwrap();
                        let mut flags = if s.transmission > 0. { 4 } else { 0 };
                        for unit in [1, 2] {
                            if let Some((_, tex)) = self.maps.get(&(k.5, unit)) {
                                g.active_texture(gl::TEXTURE0 + unit);
                                g.bind_texture(gl::TEXTURE_2D, Some(*tex));
                                flags |= unit;
                            }
                        }
                        set("features", flags as i32);
                        g.uniform_4_f32(
                            g.get_uniform_location(p, "mapping").as_ref(),
                            s.uv_scale[0],
                            s.uv_scale[1],
                            s.uv_offset[0],
                            s.uv_offset[1],
                        );
                        g.uniform_3_f32(
                            g.get_uniform_location(p, "optics").as_ref(),
                            s.normal_strength,
                            s.transmission,
                            s.ior,
                        );
                    }
                }
                g.bind_vertex_array(Some(b.vao));
                let weights = self.mask.as_ref().filter(|(_, w)| {
                    shading
                        && self.selected.is_some_and(|id| {
                            if let Some((active, geo)) = &self.ghost_mesh {
                                return *active == id
                                    && k.3 == u64::MAX
                                    && w.len() == geo.vertices.len();
                            }
                            self.nodes.get(&id).is_some_and(|n| {
                                n.gid == Some(k.3)
                                    && n.geo.as_ref().is_some_and(|geo| {
                                        geo.kind == "mesh" && w.len() == geo.vertices.len()
                                    })
                            })
                        })
                });
                if let Some((buf, _)) = weights {
                    g.bind_buffer(gl::ARRAY_BUFFER, Some(*buf));
                    g.enable_vertex_attrib_array(9);
                    g.vertex_attrib_pointer_f32(9, 1, gl::UNSIGNED_BYTE, true, 1, 0);
                }
                g.draw_elements_instanced(gl::TRIANGLES, b.count, gl::UNSIGNED_INT, 0, b.num);
                if weights.is_some() {
                    g.disable_vertex_attrib_array(9)
                }
            }
        }
        g.disable(gl::CULL_FACE);
        g.disable(gl::BLEND);
        g.active_texture(gl::TEXTURE0);
        g.bind_vertex_array(None);
    }
    pub unsafe fn render(&mut self, pick: Option<(i32, i32)>) {
        let sun = D::new(-0.65, -0.48, 1.).normalize();
        if self.dirty {
            let c = self.bounds.center();
            let r = self.bounds.radius() * 1.1;
            self.shadow_vp = M::orthographic_rh_gl(-r, r, -r, r, 0.01 * r, 6. * r)
                * M::look_at_rh(c + sun * 3. * r, c, D::Z);
        }
        let regions = self.regions(pick.is_some(), sun);
        let g = &self.gl;
        g.disable(gl::SCISSOR_TEST);
        g.disable(gl::BLEND);
        g.disable(gl::CULL_FACE);
        g.enable(gl::DEPTH_TEST);
        g.depth_mask(true);
        g.disable(gl::FRAMEBUFFER_SRGB);
        g.disable(gl::DITHER);
        if self.dirty {
            if let Some((_, Some(depth))) = regions {
                depth.set(g)
            }
            g.bind_framebuffer(gl::FRAMEBUFFER, Some(self.shadow));
            g.viewport(0, 0, RES, RES);
            g.clear(gl::DEPTH_BUFFER_BIT);
            g.use_program(Some(self.depth_shader));
            self.draw(self.depth_shader, self.shadow_vp);
            self.dirty = false;
            self.shadow_updates += 1;
            g.disable(gl::SCISSOR_TEST);
        }
        let (vp, eye) = self.view();
        g.bind_framebuffer(gl::FRAMEBUFFER, Some(self.framebuffer));
        // Reuse the full-size attachment. Picking always uses native coordinates.
        let (w, h) = if pick.is_some() {
            (W, H)
        } else {
            self.resolution()
        };
        g.viewport(0, 0, w, h);
        if let Some((x, y)) = pick {
            g.enable(gl::SCISSOR_TEST);
            g.scissor(x, H - 1 - y, 1, 1);
            g.clear_color(0., 0., 0., 1.);
        } else if self.mode == 3 {
            g.clear_color(0.23, 0.27, 0.43, 1.);
        } else {
            g.clear_color(0.815, 0.85, 0.88, 1.);
        }
        if let Some((rect, _)) = regions {
            rect.set(g)
        }
        let lit = self.lighting.enabled && matches!(self.mode, 0 | 3) && pick.is_none();
        let p = if lit {
            self.lighting.start(g, self.mode == 3)
        } else {
            self.shader
        };
        g.viewport(0, 0, w, h);
        g.clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);
        g.use_program(Some(p));
        for (name, d) in [("sun", sun), ("eye", eye)] {
            g.uniform_3_f32_slice(g.get_uniform_location(p, name).as_ref(), &d.to_array());
        }
        g.uniform_1_i32(
            g.get_uniform_location(p, "count").as_ref(),
            self.lights.len() as _,
        );
        for (i, (l, e)) in self.lights.iter().enumerate() {
            for (name, d) in [("light", l), ("energy", e)] {
                g.uniform_3_f32_slice(
                    g.get_uniform_location(p, &format!("{name}[{i}]")).as_ref(),
                    &d.to_array(),
                );
            }
        }
        g.uniform_matrix_4_f32_slice(
            g.get_uniform_location(p, "shadowVP").as_ref(),
            false,
            &self.shadow_vp.to_cols_array(),
        );
        g.active_texture(gl::TEXTURE0);
        g.bind_texture(gl::TEXTURE_2D, Some(self.depth));
        g.uniform_1_i32(g.get_uniform_location(p, "shadow").as_ref(), 0);
        g.uniform_1_i32(
            g.get_uniform_location(p, "preset").as_ref(),
            if pick.is_some() { 4 } else { self.mode as i32 },
        );
        let index = self
            .ids
            .iter()
            .position(|k| Some(*k) == self.selected && !self.painting)
            .map_or(0, |i| i + 1);
        g.uniform_1_i32(g.get_uniform_location(p, "selected").as_ref(), index as _);
        g.uniform_1_i32(g.get_uniform_location(p, "weightMode").as_ref(), self.heat);
        if self.mode == 2 && pick.is_none() {
            g.polygon_mode(gl::FRONT_AND_BACK, gl::LINE);
        }
        self.draw(p, vp);
        g.disable(gl::SCISSOR_TEST);
        if lit {
            self.lighting.finish(
                g,
                vp,
                eye,
                self.moving,
                self.mode == 3,
                (w, h),
                self.framebuffer,
            )
        }
        g.polygon_mode(gl::FRONT_AND_BACK, gl::FILL);
        if let Some((x, y)) = pick {
            let mut pixel = [0; 4];
            g.read_pixels(
                x,
                H - 1 - y,
                1,
                1,
                gl::RGBA,
                gl::UNSIGNED_BYTE,
                gl::PixelPackData::Slice(Some(&mut pixel)),
            );
            let index = u16::from_le_bytes([pixel[0], pixel[1]]) as usize;
            self.selected = index.checked_sub(1).and_then(|i| self.ids.get(i).copied());
            g.disable(gl::SCISSOR_TEST);
        }
        g.bind_framebuffer(gl::FRAMEBUFFER, None);
        g.disable(gl::DEPTH_TEST);
        g.use_program(None);
    }
    pub unsafe fn pin(&self) -> egui::ColorImage {
        let mut pixels = vec![0u8; (W * H * 4) as usize];
        self.gl
            .bind_framebuffer(gl::FRAMEBUFFER, Some(self.framebuffer));
        self.gl.read_pixels(
            0,
            0,
            W,
            H,
            gl::RGBA,
            gl::UNSIGNED_BYTE,
            gl::PixelPackData::Slice(Some(&mut pixels)),
        );
        self.gl.bind_framebuffer(gl::FRAMEBUFFER, None);
        egui::ColorImage::from_rgba_unmultiplied([W as _, H as _], &pixels)
    }
    pub unsafe fn report(&self, opts: &V) -> V {
        let g = &self.gl;
        let mut r = json!({"renderer":g.get_parameter_string(gl::RENDERER),"revision":self.rev,"camera":self.camera,"preset":MODES[self.mode],"selected":self.selected.map(|id|format!("n{id}")),"draw_batches":self.batches.len(),"objects":self.ids.len(),"triangles":self.batches.values().map(|b|b.count as u64/3*b.num as u64).sum::<u64>(),"lights":self.lights.len(),"width":W,"height":H});
        if self.lighting.enabled && matches!(self.mode, 0 | 3) {
            let l = &self.lighting;
            r["lighting"] = json!({"hdri":l.config["hdri"],"rotation_deg":l.rotation,"strength":l.strength,"softness":l.softness,"ao":l.effects[0],"ssr":l.effects[1],"gi":l.effects[2],"hdr_width":l.width,"hdr_uploaded":l.hdr_uploaded,"method":"RGB16F IBL, filtered shadow map, SSAO, screen reflection and one diffuse bounce"});
        }
        r["redraw_pixels"] = json!(self.damage.pixels);
        r["shadow_updates"] = json!(self.shadow_updates);
        r["texture_uploads"] = json!(self.uploads);
        r["texture_count"] = json!(self.maps.len());
        r["texture_bytes"] = json!(self
            .maps
            .values()
            .map(|(a, _)| a.width * a.height * 4)
            .sum::<u32>());
        if opts["action"] == "snapshot" {
            g.bind_framebuffer(gl::FRAMEBUFFER, Some(self.framebuffer));
            let [x, y, w, h] = if opts.get("crop").is_some() {
                std::array::from_fn(|i| opts["crop"][i].as_i64().unwrap() as i32)
            } else {
                [0, 0, W, H]
            };
            r["width"] = json!(w);
            r["height"] = json!(h);
            let jpg = opts.get("filename").is_none() && w * h > 140000;
            r["mime"] = json!(if jpg { "image/jpeg" } else { "image/png" });
            r["image"] = json!(capture(g, x, H - y - h, w, h, jpg));
            g.bind_framebuffer(gl::FRAMEBUFFER, None);
        }
        r
    }
}
fn parse_id(s: &str) -> Option<u64> {
    s.strip_prefix('n')?.parse().ok()
}
pub unsafe fn capture(g: &Gl, x: i32, y: i32, w: i32, h: i32, jpg: bool) -> String {
    let mut rgb = vec![0u8; (w * h * 3) as usize];
    g.pixel_store_i32(gl::PACK_ALIGNMENT, 1);
    g.read_pixels(
        x,
        y,
        w,
        h,
        gl::RGB,
        gl::UNSIGNED_BYTE,
        gl::PixelPackData::Slice(Some(&mut rgb)),
    );
    let mut rows = rgb.chunks_exact_mut(3 * w as usize);
    for _ in 0..h / 2 {
        rows.next()
            .unwrap()
            .swap_with_slice(rows.next_back().unwrap());
    }
    let mut bytes = vec![];
    if jpg {
        for quality in [90, 70, 45] {
            bytes.clear();
            jpeg_encoder::Encoder::new(&mut bytes, quality)
                .encode(&rgb, w as u16, h as u16, jpeg_encoder::ColorType::Rgb)
                .unwrap();
            if bytes.len() <= 192 * 1024 {
                break;
            }
        }
    } else {
        let mut e = png::Encoder::new(&mut bytes, w as _, h as _);
        e.set_color(png::ColorType::Rgb);
        e.set_compression(png::Compression::Fast);
        e.set_filter(png::FilterType::Sub);
        e.write_header().unwrap().write_image_data(&rgb).unwrap();
    }
    STANDARD.encode(bytes)
}
