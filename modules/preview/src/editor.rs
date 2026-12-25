mod painting;
mod retopo;
mod rig;
mod sculpt;
mod timeline;
use painting::Painting;
mod modeling;
use modeling::{Modeling, Snap, Tool};
// Active object only. The CPU projects original polygon rings, never GLB seam splits.
use crate::render::Renderer;
use egui::{Color32 as C, Pos2 as P, Rect, RichText as T, Vec2 as V2};
use glam::{Mat4, Vec3 as D};
use sdl2::keyboard::Keycode as K;
use serde_json::{json, Value as V};
use std::collections::{BTreeMap, BTreeSet};
const GOLD: C = C::from_rgb(255, 181, 66);
const MINT: C = C::from_rgb(103, 230, 194);
const DIM: C = C::from_rgb(154, 170, 186);
const INK: C = C::from_rgb(22, 32, 43);
const TYPES: [&str; 3] = ["Vertex", "Edge", "Face"];
const AXES: [&str; 3] = ["X", "Y", "Z"];
const COLORS: [C; 3] = [
    C::from_rgb(248, 88, 99),
    C::from_rgb(96, 221, 135),
    C::from_rgb(67, 154, 255),
];
#[derive(Clone, Copy, Default)]
struct Point {
    p: P,
    w: f32,
}
fn project(m: Mat4, b: Rect, d: D) -> Point {
    let h = m * d.extend(1.);
    if h.w <= 0. || h.z.abs() > h.w {
        return Point::default();
    }
    Point {
        p: b.center() + V2::new(h.x, -h.y) * b.size() * (0.5 / h.w),
        w: 1. / h.w,
    }
}
fn direction(m: Mat4, b: Rect, c: D, axis: D) -> Option<V2> {
    let dir = m * axis.extend(0.);
    let h = m * c.extend(1.);
    let v = dir - h * dir.w / h.w;
    let u = V2::new(v.x, -v.y) * b.size();
    (u.length_sq() >= 0.001).then(|| u.normalized() * 54.)
}
fn cross(a: V2, b: V2) -> f32 {
    a.x * b.y - a.y * b.x
}
#[derive(Default)]
struct Mesh {
    dense: bool,
    bins: Vec<Vec<usize>>,
    uv_edges: Vec<[usize; 2]>,
    v: Vec<D>,
    f: Vec<Vec<usize>>,
    edges: Vec<[usize; 2]>,
    rings: Vec<Vec<usize>>,
    screen: Vec<Point>,
    front: Vec<bool>,
    show_v: Vec<bool>,
    show_e: Vec<bool>,
    cache: Option<(Mat4, Rect, bool)>,
}
impl Mesh {
    fn load(mut data: V) -> Option<Self> {
        let v: Vec<D> = serde_json::from_value(data["v"].take()).ok()?;
        let f: Vec<Vec<usize>> = serde_json::from_value(data["f"].take()).ok()?;
        Self::parts(v, f, data["atlas"] == true)
    }
    fn parts(v: Vec<D>, f: Vec<Vec<usize>>, atlas: bool) -> Option<Self> {
        if v.len() > 16384 || f.len() > 20000 {
            if v.len() > 65536
                || f.len() > 100000
                || !f
                    .iter()
                    .all(|t| t.len() == 3 && t.iter().all(|&i| i < v.len()))
            {
                return None;
            }
            return Some(Self {
                dense: true,
                front: vec![false; f.len()],
                v,
                f,
                ..Default::default()
            });
        }
        let mut ids = BTreeMap::new();
        let mut edges = vec![];
        let mut rings = vec![];
        for face in &f {
            if face.len() < 3 || face.iter().any(|&i| i >= v.len()) {
                return None;
            }
            let mut ring = vec![];
            for (i, &a) in face.iter().enumerate() {
                let b = face[(i + 1) % face.len()];
                let e = [a.min(b), a.max(b)];
                ring.push(*ids.entry(e).or_insert_with(|| {
                    edges.push(e);
                    edges.len() - 1
                }));
            }
            rings.push(ring);
        }
        let mut uv_edges = vec![];
        if atlas {
            let mut offset = 0;
            for face in &f {
                for j in 0..face.len() {
                    uv_edges.push([offset + j, offset + (j + 1) % face.len()])
                }
                offset += face.len();
            }
        }
        Some(Self {
            uv_edges,
            show_v: vec![false; v.len()],
            show_e: vec![false; edges.len()],
            front: vec![false; f.len()],
            v,
            f,
            edges,
            rings,
            ..Default::default()
        })
    }
    fn update(&mut self, m: Mat4, b: Rect, xray: bool) {
        if self.cache == Some((m, b, xray)) {
            return;
        }
        self.cache = Some((m, b, xray));
        self.screen.clear();
        self.screen.extend(self.v.iter().map(|&v| project(m, b, v)));
        self.show_v.fill(false);
        self.bins.clear();
        if self.f.len() > 4096 {
            self.bins.resize_with(32 * 18 + 1, Vec::new)
        }

        self.show_e.fill(false);
        for (i, f) in self.f.iter().enumerate() {
            let p = |j: usize| self.screen[j].p;
            let area: f32 = f[1..]
                .windows(2)
                .map(|t| cross(p(t[0]) - p(f[0]), p(t[1]) - p(f[0])))
                .sum();
            self.front[i] = (xray || area < 0.) && f.iter().all(|&j| self.screen[j].w > 0.);
            if self.front[i] && !self.bins.is_empty() {
                let mut lo = [31, 17];
                let mut hi = [0, 0];
                for &j in f {
                    let z = Self::tile(b, p(j));
                    for k in 0..2 {
                        lo[k] = lo[k].min(z[k]);
                        hi[k] = hi[k].max(z[k]);
                    }
                }
                if (hi[0] - lo[0] + 1) * (hi[1] - lo[1] + 1) > 12 {
                    self.bins[576].push(i)
                } else {
                    for y in lo[1]..=hi[1] {
                        for x in lo[0]..=hi[0] {
                            self.bins[y * 32 + x].push(i)
                        }
                    }
                }
            }
            if self.front[i] && !self.dense {
                for (&v, &e) in f.iter().zip(&self.rings[i]) {
                    self.show_v[v] = true;
                    self.show_e[e] = true
                }
            }
        }
    }
    fn tile(b: Rect, p: P) -> [usize; 2] {
        let q = (p - b.min) / b.size();
        [
            ((q.x * 32.) as usize).min(31),
            ((q.y * 18.) as usize).min(17),
        ]
    }
    fn nearest_face(&self, p: P) -> Option<(usize, f32)> {
        let mut hit = None;
        let mut best = 0.;
        let candidates: Box<dyn Iterator<Item = usize> + '_> = if self.bins.is_empty() {
            Box::new(0..self.f.len())
        } else {
            let [x, y] = Self::tile(self.cache?.1, p);
            Box::new(self.bins[y * 32 + x].iter().chain(&self.bins[576]).copied())
        };
        for i in candidates {
            let f = &self.f[i];
            if !self.front[i] {
                continue;
            }
            let a = self.screen[f[0]];
            for t in f[1..].windows(2) {
                let b = self.screen[t[0]];
                let c = self.screen[t[1]];
                let det = cross(b.p - a.p, c.p - a.p);
                if det.abs() < 1e-6 {
                    continue;
                }
                let u = cross(p - a.p, c.p - a.p) / det;
                let v = cross(b.p - a.p, p - a.p) / det;
                if u >= -0.00001 && v >= -0.00001 && u + v <= 1.00001 {
                    let w = a.w + u * (b.w - a.w) + v * (c.w - a.w);
                    if w > best {
                        best = w;
                        hit = Some((i, w))
                    }
                }
            }
        }
        hit
    }
    fn pick(&self, p: P, mode: usize, xray: bool) -> Option<usize> {
        if mode == 2 {
            return self.nearest_face(p).map(|h| h.0);
        }
        let mut found = None;
        let mut min = if mode == 0 { 11.0 } else { 8.0 };
        let mut depth = 0.;
        let mask = if mode == 0 {
            &self.show_v
        } else {
            &self.show_e
        };
        for (i, &ok) in mask.iter().enumerate() {
            if !ok {
                continue;
            }
            let [a, b] = if mode == 0 { [i, i] } else { self.edges[i] };
            let (x, y) = (self.screen[a], self.screen[b]);
            let d = y.p - x.p;
            let t = ((p - x.p).dot(d) / d.length_sq().max(1e-8)).clamp(0., 1.);
            let q = x.p + d * t;
            let dist = p.distance(q);
            let w = x.w + (y.w - x.w) * t;
            if dist < min || (dist == min && w > depth) {
                found = Some((i, q));
                min = dist;
                depth = w
            }
        }
        let (i, q) = found?;
        if !xray && self.nearest_face(q).is_some_and(|h| h.1 > depth * 1.0002) {
            None
        } else {
            Some(i)
        }
    }
}
struct Drag {
    start: P,
    anchor: D,
    m: Mat4,
    rect: Rect,
    delta: D,
    keyboard: bool,
}
#[derive(Default)]
pub struct Editor {
    pub timeline: Option<timeline::Timeline>,
    rig: rig::RigUi,
    sculpt: sculpt::Sculpt,
    retopo: retopo::Retopo,
    pub ctrl: bool,
    pub(crate) paint: Painting,
    model: Modeling,
    mesh: Mesh,
    id: Option<u64>,
    epoch: u64,
    rev: u64,
    mode: usize,
    picked: BTreeSet<usize>,
    vertices: BTreeSet<usize>,
    drag: Option<Drag>,
    axis: Option<usize>,
    xray: bool,
    step: f32,
    factor: f32,
    pub shift: bool,
    pub pending: bool,
    pub queue: Option<V>,
    pub message: String,
    pub dirty: bool,
    pub confirm: bool,
    pub quit: bool,
    closing: bool,
}
impl Editor {
    pub fn new() -> Self {
        Self {
            step: 0.15,
            factor: 0.75,
            ..Default::default()
        }
    }
    pub fn active(&self) -> bool {
        self.id.is_some()
    }
    pub fn cancel(&mut self) {
        if let Some(t) = &mut self.timeline {
            t.cancel()
        }
        self.rig.cancel();
        self.stop_ink();
        self.abort_stroke();
        self.ctrl = false;
        self.drag = None;
        self.shift = false;
    }
    pub fn dragging(&self) -> bool {
        self.rig.dragging() || self.stroking() || self.inking() || self.drag.is_some()
    }
    fn clear(&mut self) {
        self.model.reset();
        self.picked.clear();
        self.vertices.clear();
        self.drag = None
    }
    fn leave(&mut self) {
        self.timeline = None;
        self.rig = Default::default();
        self.paint.close();
        self.abort_stroke();
        self.sculpt.close();
        self.retopo = Default::default();
        self.id = None;
        self.mesh = Mesh::default();
        self.clear();
        self.axis = None;
    }
    fn send(&mut self, mut v: V) {
        if self.pending {
            return;
        }
        if self.timeline.is_some() {
            v["timeline"] = json!(true)
        }
        v["epoch"] = json!(self.epoch);
        v["revision"] = json!(self.rev);
        if v.get("id").is_none() {
            v["id"] = json!(self.id)
        }
        self.queue = Some(v);
        self.pending = true;
        self.message = "Working…".into();
    }
    pub fn receive(&mut self, r: &Renderer, opts: &mut V, reset: bool) {
        self.dirty = opts["dirty"] == true;
        self.epoch = opts["epoch"].as_u64().unwrap_or(0);
        let changed = r.rev != self.rev;
        self.rev = r.rev;
        let mut fb = opts["feedback"].take();
        if reset || (self.active() && (self.id != r.selected || changed && fb.is_null())) {
            self.leave();
            self.message = "Scene updated  /  reselect mesh".into()
        }
        if self.timeline.is_some() && opts["action"] == "snapshot" {
            self.leave();
        }
        if fb.is_null() {
            return;
        }
        self.pending = false;
        self.message = fb["message"].as_str().unwrap_or("").to_owned();
        if self.closing {
            self.quit = fb["saved"] == true;
            self.closing = false;
        }
        if let Some(e) = fb["error"].as_str() {
            if let Some(t) = &mut self.timeline {
                t.reload(r, &mut fb.clone(), false);
            }
            self.message = e.into();
            return;
        }
        if fb["action"] == "timeline" {
            if let Some(id) = fb["id"]
                .as_u64()
                .filter(|i| r.nodes.get(i).is_some_and(|n| n.kind != "material"))
            {
                self.leave();
                self.id = Some(id);
                let mut t = timeline::Timeline::new(id, r, &mut fb);
                t.restore_row(&fb, r);
                self.timeline = Some(t);
            }
            return;
        }
        if let Some(t) = &mut self.timeline {
            if !r.nodes.contains_key(&t.id) {
                self.leave()
            } else {
                t.reload(r, &mut fb, false);
            }
            return;
        }
        if fb["saved"] == true || fb["exported"] == true || fb["action"] == "paint" {
            return;
        }
        if let Some(id) = fb["id"].as_u64().filter(|&id| Some(id) == r.selected) {
            if self.rig.load(&mut fb) {
                self.clear();
                self.mesh = Mesh::default();
                self.paint.close();
                self.sculpt.close();
                self.retopo = Default::default();
                self.id = Some(id);
                return;
            }
        }
        self.paint.ws.set_layers(fb["layers"].take());
        if fb["action"] == "layer" {
            return;
        }
        self.paint.ws.load(&mut fb);
        let action = fb["action"].take();
        let a = action.as_str().unwrap_or_default();
        let cutting = matches!(a, "loop_cut" | "knife");
        if !matches!(a, "move" | "extrude" | "inset" | "snap") {
            self.clear()
        }
        if let Some(id) = fb["id"].as_u64().filter(|&id| Some(id) == r.selected) {
            self.paint.invalidate();
            self.paint.atlas = fb["cage"]["atlas"] == true;
            self.paint.custom = fb["cage"]["custom_uv"] == true;
            self.abort_stroke();
            if self.paint.custom || self.paint.atlas || !self.paint.ws.seams.is_empty() {
                self.sculpt.open = false
            }
            if a == "unwrap" || a == "unfold" {
                self.paint.open = true
            }
            let mut data = fb["cage"].take();
            let mesh = if data["indexed"] == true {
                r.nodes.get(&id).and_then(|n| n.geo.as_ref()).and_then(|g| {
                    Mesh::parts(
                        g.vertices.iter().map(|v| v.as_vec3()).collect(),
                        g.indices
                            .chunks_exact(3)
                            .map(|t| vec![t[0] as usize, t[1] as usize, t[2] as usize])
                            .collect(),
                        false,
                    )
                })
            } else {
                Mesh::load(data.take())
            };
            if let Some(mesh) = mesh {
                self.sculpt.load(&mut data, &mesh, a);
                self.retopo.texture = None;
                if self.retopo.open {
                    self.sculpt.open = false
                }
                if cutting {
                    self.mode = 0;
                    self.picked = (self.mesh.v.len()..mesh.v.len()).collect();
                    if self.message.is_empty() {
                        self.message =
                            format!("Cut complete   /   {} new vertices", self.picked.len())
                    }
                }
                self.mesh = mesh;
                self.id = Some(id);
                self.expand();
                return;
            }
        }
        self.leave();
    }
    fn toggle(&mut self, r: &Renderer) {
        if self.active() {
            self.leave();
            self.message.clear()
        } else if let Some(id) = r.selected {
            self.send(json!({"ui":"select","id":id}))
        } else {
            self.message = "Pick an object first".into()
        }
    }
    fn set_mode(&mut self, k: usize) {
        if self.mode != k || self.model.tool != Tool::Select {
            self.clear();
            self.mode = k;
        }
    }
    fn expand(&mut self) {
        self.vertices.clear();
        for &i in &self.picked {
            match self.mode {
                0 => {
                    self.vertices.insert(i);
                }
                1 => self.vertices.extend(self.mesh.edges[i]),
                _ => self.vertices.extend(&self.mesh.f[i]),
            }
        }
    }
    fn matrix(&self, r: &Renderer) -> Mat4 {
        r.view().0
            * vela_mcp::scene::world(&r.nodes, self.id.unwrap())
                .unwrap()
                .as_mat4()
    }
    fn center(&self) -> D {
        self.vertices.iter().map(|&i| self.mesh.v[i]).sum::<D>() / self.vertices.len().max(1) as f32
    }
    fn begin(&mut self, r: &Renderer, b: Rect, p: P, keyboard: bool) {
        if self.vertices.is_empty() {
            return;
        }
        self.drag = Some(Drag {
            start: p,
            anchor: self.center(),
            m: self.matrix(r),
            rect: b,
            delta: D::ZERO,
            keyboard,
        });
    }
    pub fn down(&mut self, r: &Renderer, b: Rect, p: P) {
        if self.timeline.is_some() || self.pending || self.confirm || self.retopo.open {
            return;
        }
        if self.rig.open {
            self.rig_down(r, b, p);
            return;
        }
        if self.drag.is_some() {
            self.up(true);
            return;
        }
        let m = self.matrix(r);
        if self.sculpting() {
            self.start_sculpt(m, b, p);
            return;
        }
        self.mesh.update(m, b, self.xray);
        if self.model.tool != Tool::Select {
            self.cut_click(p);
            return;
        }
        if !self.vertices.is_empty() && !self.shift {
            let c = self.center();
            let a = project(m, b, c);
            for (i, axis) in [D::X, D::Y, D::Z].into_iter().enumerate() {
                if let Some(arrow) = direction(m, b, c, axis) {
                    let t = ((p - a.p).dot(arrow) / arrow.length_sq()).clamp(0.4, 1.25);
                    if a.w > 0. && p.distance(a.p + arrow * t) < 10. {
                        self.axis = Some(i);
                        self.begin(r, b, p, false);
                        return;
                    }
                }
            }
        }
        let hit = self.mesh.pick(p, self.mode, self.xray);
        if let Some(i) = hit {
            if self.shift && self.picked.remove(&i) {
                self.expand();
                return;
            }
            if !self.shift && !self.picked.contains(&i) {
                self.clear()
            }
            self.picked.insert(i);
            self.expand();
            self.begin(r, b, p, false)
        } else if !self.shift {
            self.clear()
        }
    }
    pub fn motion(&mut self, p: P) {
        if self.rig.dragging() {
            self.rig.motion(p);
            return;
        }
        if self.stroking() {
            self.sculpt_motion(p);
            return;
        }
        self.model.target = None;
        let Some(t) = &mut self.drag else { return };
        let delta = p - t.start;
        if delta.length() < 2. {
            t.delta = D::ZERO;
            return;
        }
        let h = t.m * t.anchor.extend(1.);
        let clip = delta / t.rect.size() * V2::new(2., -2.) * h.w;
        let free = (t.m.inverse() * glam::Vec4::new(clip.x, clip.y, 0., 0.)).truncate();
        t.delta = if let Some(k) = self.axis {
            let d = [D::X, D::Y, D::Z][k];
            let v = t.m * d.extend(0.);
            let screen = (v - h * (v.w / h.w)) / h.w;
            let axis = V2::new(screen.x, -screen.y) * t.rect.size() * 0.5;
            if axis.length_sq() > 1e-5 {
                d * delta.dot(axis) / axis.length_sq()
            } else {
                D::ZERO
            }
        } else {
            free
        };
        self.snap_drag(p);
    }
    pub fn up(&mut self, keyboard: bool) {
        if self.rig.dragging() {
            self.rig_up();
            return;
        }
        if self.stroking() {
            self.finish_sculpt();
            return;
        }
        if self.drag.as_ref().is_none_or(|t| t.keyboard != keyboard) {
            return;
        }
        let d = self.drag.take().unwrap().delta;
        if d.is_finite() && d.length() > 1e-6 {
            self.translate(d)
        }
    }
    fn translate(&mut self, d: D) {
        if self.model.snap == Snap::Grid {
            self.grid_move(d);
            return;
        }
        self.send(json!({"ui":"move","delta":d,"vertices":self.vertices}))
    }
    fn face(&mut self, a: &str) {
        if self.mode == 2 && self.picked.len() == 1 {
            self.send(json!({"ui":a,"face":self.picked.first(),"value":if a=="inset"{self.factor}else{self.step}}))
        } else {
            self.message = "Choose one face".into()
        }
    }
    pub fn key(&mut self, k: K, ctrl: bool, shift: bool, p: P, b: Rect, r: &Renderer) -> bool {
        if self.pending {
            return true;
        }
        if self.rig.dragging() {
            if k == K::Escape {
                self.rig.cancel()
            }
            return true;
        }
        if self.stroking() {
            if k == K::Escape {
                self.abort_stroke();
                self.message.clear()
            }
            return true;
        }
        if self.inking() {
            if k == K::Escape {
                self.stop_ink()
            }
            return true;
        }
        if !self.confirm && !ctrl && !self.dragging() {
            if k == K::B && (self.simulating() || !self.active()) {
                self.toggle_physics(r);
                return true;
            }
            if k == K::A && (self.timeline.is_some() || !self.active()) {
                self.toggle_time(r);
                return true;
            }
            if self.timeline.is_some() {
                if matches!(k, K::Escape | K::Tab) {
                    self.leave();
                    self.message.clear();
                    return true;
                }
                return self.time_key(k, r);
            }
        }
        if k == K::Escape {
            if self.confirm {
                self.confirm = false
            } else if self.drag.take().is_none() {
                self.clear();
                self.message.clear()
            }
            return true;
        }
        if self.confirm {
            return true;
        }
        if self.drag.is_some() && !matches!(k, K::X | K::Y | K::Z | K::Return) {
            return true;
        }
        match k {
            K::S if ctrl => self.send(json!({"ui":"save"})),
            K::Z | K::Y if ctrl && !self.dragging() => {
                self.send(json!({"ui":if shift||k==K::Y{"redo"}else{"undo"}}))
            }
            K::Tab if self.rig.open => self.toggle(r),
            K::Tab if shift && self.active() && !self.painting() && !self.sculpting() => {
                self.toggle_snap()
            }
            K::Tab => self.toggle(r),
            _ if !self.active() => return false,
            K::R if !ctrl && !self.painting() && !self.retopo.open => self.toggle_rig(),
            _ if self.rig.open => return false,
            K::T if !self.painting() && !self.dragging() => self.toggle_retopo(),
            _ if self.retopo.open => return true,
            K::S if !self.painting() => self.sculpt_mode(),
            _ if self.sculpting() => return self.sculpt_key(k),
            K::P => self.paint_mode(!self.painting()),
            K::U => self.uv_key(r),
            _ if self.painting() => return false,
            K::M if self.mode == 1 => self.mark_seams(shift),
            K::R if ctrl => self.choose_tool(Tool::Loop),
            K::K => self.choose_tool(Tool::Knife),
            K::Num1 => self.set_mode(0),
            K::Num2 => self.set_mode(1),
            K::Num3 => self.set_mode(2),
            _ if self.model.tool != Tool::Select => return false,
            K::X | K::Y | K::Z => {
                let i = if k == K::X {
                    0
                } else if k == K::Y {
                    1
                } else {
                    2
                };
                self.axis = if self.axis == Some(i) { None } else { Some(i) };
                self.motion(p)
            }
            K::G => self.begin(r, b, p, true),
            K::Return => self.up(true),
            K::E => self.face("extrude"),
            K::I => self.face("inset"),
            K::Delete => self.face("delete"),
            K::A => {
                self.picked = (0..[self.mesh.v.len(), self.mesh.edges.len(), self.mesh.f.len()]
                    [self.mode])
                    .collect();
                self.expand()
            }
            _ => return false,
        }
        true
    }
    pub fn toolbar(&mut self, ui: &mut egui::Ui, r: &Renderer) {
        ui.add_enabled_ui(!self.pending && !self.confirm && !self.dragging(), |ui| {
            if ui
                .selectable_label(
                    self.active(),
                    if self.active() {
                        "Exit edit"
                    } else {
                        "Edit mesh"
                    },
                )
                .on_hover_text("Tab")
                .clicked()
            {
                self.toggle(r)
            }
            if (!self.active() || self.simulating())
                && ui
                    .selectable_label(self.simulating(), "Physics")
                    .on_hover_text("B")
                    .clicked()
            {
                self.toggle_physics(r)
            }
            if !self.simulating()
                && (!self.active() || self.timeline.is_some())
                && ui
                    .selectable_label(self.timeline.is_some(), "Animate")
                    .on_hover_text("A")
                    .clicked()
            {
                self.toggle_time(r)
            }
            if ui.button("Undo").on_hover_text("Ctrl Z").clicked() {
                self.send(json!({"ui":"undo"}))
            }
            if ui.button("Redo").clicked() {
                self.send(json!({"ui":"redo"}))
            }
            if ui
                .button(
                    T::new(if self.dirty {
                        "Save copy •"
                    } else {
                        "Save copy"
                    })
                    .color(MINT),
                )
                .clicked()
            {
                self.send(json!({"ui":"save"}))
            }
        });
    }
    pub fn sidebar(&mut self, ui: &mut egui::Ui, r: &mut Renderer) {
        if self.timeline.is_some() {
            self.time_side(ui, r);
            return;
        }
        ui.add_space(12.);
        ui.horizontal(|ui| {
            ui.label(
                T::new(if self.rig.open {
                    "ARMATURE"
                } else if self.retopo.open {
                    "RETOPOLOGY"
                } else if self.sculpting() {
                    "SCULPT"
                } else {
                    "MESH EDIT"
                })
                .monospace()
                .color(MINT),
            );
            ui.separator();
            ui.label(
                T::new(format!("n{}", self.id.unwrap()))
                    .monospace()
                    .color(DIM),
            );
        });
        ui.label(T::new(&r.nodes[&self.id.unwrap()].name).strong().size(19.));
        ui.label(
            T::new(if let Some(rig) = &self.rig.data {
                format!(
                    "{} bones    {} vertices",
                    rig.bones.len(),
                    rig.weights.len()
                )
            } else if self.mesh.dense {
                format!(
                    "{} verts   {} triangles",
                    self.mesh.v.len(),
                    self.mesh.f.len()
                )
            } else {
                format!(
                    "{} verts   {} edges   {} faces",
                    self.mesh.v.len(),
                    self.mesh.edges.len(),
                    self.mesh.f.len()
                )
            })
            .color(DIM),
        );
        ui.separator();
        ui.add_enabled_ui(!self.pending && !self.dragging() && !self.confirm, |ui| {
            if self.rig.open {
                self.rig_panel(ui);
                return;
            }
            if self.retopo.open {
                self.retopo_panel(ui, r);
                return;
            }
            if !self.painting() && ui.button(T::new("Armature    R").color(MINT)).clicked() {
                self.toggle_rig();
                return;
            }
            if !self.painting()
                && ui
                    .button(T::new("Retopo / Bake    T").color(MINT))
                    .clicked()
            {
                self.toggle_retopo();
                return;
            }
            if self.sculpting() {
                self.sculpt_panel(ui);
                return;
            }
            if self.paint.open {
                self.paint_controls(ui, r);
                return;
            }
            if ui
                .button(T::new("UV / Texture Paint     P").color(MINT))
                .clicked()
            {
                self.paint_mode(true);
                return;
            }
            if ui.button(T::new("Sculpt     S").color(MINT)).clicked() {
                self.sculpt_mode();
                return;
            }
            if self.modeling_panel(ui) {
                return;
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.;
                for (i, name) in TYPES.iter().enumerate() {
                    if ui
                        .selectable_label(self.mode == i, *name)
                        .on_hover_text(format!("{}", i + 1))
                        .clicked()
                    {
                        self.set_mode(i)
                    }
                }
            });
            self.seam_panel(ui);
            ui.horizontal(|ui| {
                ui.label(T::new(format!("{} selected", self.picked.len())).color(GOLD));
                ui.checkbox(&mut self.xray, "X-ray");
            });
            ui.horizontal(|ui| {
                if ui.button("All").clicked() {
                    self.picked =
                        (0..[self.mesh.v.len(), self.mesh.edges.len(), self.mesh.f.len()]
                            [self.mode])
                            .collect();
                    self.expand()
                }
                if ui.button("Clear").clicked() {
                    self.clear()
                }
                if ui.button("Focus").clicked() {
                    r.focus()
                }
            });
            ui.add_space(5.);
            ui.separator();
            ui.label(T::new("MOVE   /   LOCAL").color(DIM).monospace());
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.axis, None, "Free");
                for i in 0..3 {
                    ui.selectable_value(&mut self.axis, Some(i), T::new(AXES[i]).color(COLORS[i]));
                }
            });
            ui.add(
                egui::Slider::new(&mut self.step, -2.0..=2.0)
                    .step_by(0.005)
                    .suffix(" m"),
            );
            ui.horizontal(|ui| {
                ui.add_enabled_ui(!self.vertices.is_empty() && self.axis.is_some(), |ui| {
                    for sign in [-1., 1.] {
                        if ui
                            .button(if sign > 0. { "Move +" } else { "Move −" })
                            .clicked()
                        {
                            self.translate(
                                [D::X, D::Y, D::Z][self.axis.unwrap()] * self.step * sign,
                            )
                        }
                    }
                });
            });
            ui.add_space(5.);
            ui.separator();
            ui.label(T::new("FACE TOOLS").color(DIM).monospace());
            ui.add_enabled_ui(self.mode == 2 && self.picked.len() == 1, |ui| {
                if ui
                    .button(format!("Extrude    {:+.3} m    E", self.step))
                    .clicked()
                {
                    self.face("extrude")
                }
                ui.add(
                    egui::Slider::new(&mut self.factor, 0.05..=0.95)
                        .step_by(0.01)
                        .text("Scale"),
                );
                ui.horizontal(|ui| {
                    if ui.button("Inset   I").clicked() {
                        self.face("inset")
                    }
                    if ui.button("Delete").clicked() {
                        self.face("delete")
                    }
                });
            });
            ui.separator();
            ui.label(
                T::new("Drag a selection or press G. Lock an axis with X, Y or Z.").color(DIM),
            );
            ui.label(T::new("Linked copies separate on edit.").small().color(DIM));
        });
    }
    pub fn modal(&mut self, ctx: &egui::Context) {
        if !self.confirm {
            return;
        }
        egui::Window::new("Unsaved changes")
            .anchor(egui::Align2::CENTER_CENTER, [0., 0.])
            .resizable(false)
            .collapsible(false)
            .show(ctx, |ui| {
                ui.label("Save a new .vela copy before closing the window?");
                ui.horizontal(|ui| {
                    if ui.button("Save and close").clicked() {
                        self.closing = true;
                        self.confirm = false;
                        self.send(json!({"ui":"save"}))
                    }
                    if ui.button("Close without saving").clicked() {
                        self.quit = true
                    }
                    if ui.button("Cancel").clicked() {
                        self.confirm = false
                    }
                });
            });
    }
    pub fn overlay(&mut self, p: &egui::Painter, b: Rect, r: &Renderer, cursor: P) {
        if self.retopo.open && (self.retopo.wire == 0 || self.mesh.dense) {
            return;
        }
        let m = self.matrix(r);
        self.mesh.update(m, b, self.xray);
        let p = p.with_clip_rect(if self.retopo.open && self.retopo.wire == 1 {
            Rect::from_min_max(b.min, P::new(b.center().x, b.bottom()))
        } else {
            b
        });
        let d = self.drag.as_ref().map(|t| t.delta).unwrap_or_default();
        let point = |i: usize| {
            if d != D::ZERO && self.vertices.contains(&i) {
                project(m, b, self.mesh.v[i] + d)
            } else {
                self.mesh.screen[i]
            }
        };
        if self.mode == 2 {
            for &i in &self.picked {
                let pts: Vec<_> = self.mesh.f[i].iter().map(|&j| point(j)).collect();
                if pts.iter().all(|v| v.w > 0.) {
                    p.add(egui::Shape::convex_polygon(
                        pts.iter().map(|v| v.p).collect(),
                        C::from_rgba_unmultiplied(255, 157, 24, 94),
                        (2., GOLD),
                    ));
                }
            }
        }
        for (i, &[a, c]) in self.mesh.edges.iter().enumerate() {
            if !self.mesh.show_e[i] {
                continue;
            }
            let (u, v) = (point(a), point(c));
            if u.w * v.w == 0. {
                continue;
            }
            let on = (self.mode == 1 && self.picked.contains(&i))
                || (self.mode == 2 && self.vertices.contains(&a) && self.vertices.contains(&c));
            p.line_segment(
                [u.p, v.p],
                if on {
                    (2.6, GOLD)
                } else if self.paint.ws.seams.contains(&[a, c]) {
                    (2.8, COLORS[0])
                } else {
                    (1.35, INK)
                },
            );
        }
        if self.retopo.open {
            return;
        }
        if self.mode == 0 {
            for (i, &visible) in self.mesh.show_v.iter().enumerate() {
                if !visible {
                    continue;
                }
                let a = point(i);
                if a.w == 0. {
                    continue;
                }
                let on = self.picked.contains(&i);
                let size = if on {
                    5.5
                } else if self.mesh.v.len() > 800 {
                    2.
                } else {
                    3.8
                };
                p.circle_filled(a.p, size, if on { GOLD } else { C::WHITE });
                p.circle_stroke(a.p, size, (1.4, INK));
            }
        }
        if !self.vertices.is_empty() {
            let c = self.center() + d;
            let a = project(m, b, c);
            if a.w > 0. {
                for (i, axis) in [D::X, D::Y, D::Z].into_iter().enumerate() {
                    let Some(arrow) = direction(m, b, c, axis) else {
                        continue;
                    };
                    let col = COLORS[i];
                    p.arrow(
                        a.p,
                        arrow,
                        (if self.axis == Some(i) { 4. } else { 2.5 }, col),
                    );
                    p.circle_filled(a.p + arrow * 1.25, 9., INK);
                    p.text(
                        a.p + arrow * 1.25,
                        egui::Align2::CENTER_CENTER,
                        AXES[i],
                        egui::FontId::monospace(13.),
                        col,
                    );
                }
                p.circle_filled(a.p, 5., GOLD);
                p.circle_stroke(a.p, 5., (1.5, INK));
            }
        }
        self.cut_overlay(&p, b, m, cursor);
        if d != D::ZERO {
            p.text(
                b.left_top() + V2::splat(14.),
                egui::Align2::LEFT_TOP,
                format!("Δ   {:+.3}   {:+.3}   {:+.3} m", d.x, d.y, d.z),
                egui::FontId::monospace(15.),
                INK,
            );
        }
    }
}

#[cfg(test)]
mod tests;
