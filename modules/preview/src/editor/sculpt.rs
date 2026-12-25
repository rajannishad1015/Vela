use super::*;
use vela_mcp::modifiers::sculpt::{preview, Brush, Stroke};
use Brush::*;
const BRUSHES: [(Brush, &str); 9] = [
    (Draw, "Draw"),
    (Clay, "Clay"),
    (Inflate, "Inflate"),
    (Smooth, "Smooth"),
    (Pinch, "Pinch"),
    (Crease, "Crease"),
    (Flatten, "Flatten"),
    (Grab, "Grab"),
    (Simplify, "Simplify"),
];
struct Gesture {
    stroke: Stroke,
    m: Mat4,
    rect: Rect,
    origin: P,
    last: P,
    changed: bool,
}
pub(super) struct Sculpt {
    pub open: bool,
    weights: Vec<u8>,
    level: usize,
    highest: usize,
    tools: bool,
    ratio: f64,
    voxel: f64,
    smoothing: u8,
    brush: Brush,
    radius: f32,
    strength: f64,
    hardness: f64,
    dynamic: bool,
    divisions: usize,
    mirror: bool,
    invert: bool,
    active: Option<Gesture>,
}
impl Default for Sculpt {
    fn default() -> Self {
        Self {
            open: false,
            weights: vec![],
            level: 0,
            highest: 0,
            tools: false,
            ratio: 0.6,
            voxel: 0.05,
            smoothing: 2,
            brush: Draw,
            radius: 52.,
            strength: 0.42,
            hardness: 0.36,
            dynamic: true,
            divisions: 5,
            mirror: false,
            invert: false,
            active: None,
        }
    }
}
fn offset(m: Mat4, b: Rect, p: D, d: V2) -> D {
    let v = d / b.size() * V2::new(2., -2.) * (m * p.extend(1.)).w;
    (m.inverse() * glam::Vec4::new(v.x, v.y, 0., 0.)).truncate()
}
// Perspective-correct interpolation on the original surface avoids feedback drift.
fn hit(mesh: &Mesh, p: P) -> Option<D> {
    let (i, _) = mesh.nearest_face(p)?;
    let f = &mesh.f[i];
    let a = mesh.screen[f[0]];
    for t in f[1..].windows(2) {
        let b = mesh.screen[t[0]];
        let c = mesh.screen[t[1]];
        let det = cross(b.p - a.p, c.p - a.p);
        if det.abs() < 1e-6 {
            continue;
        }
        let u = cross(p - a.p, c.p - a.p) / det;
        let v = cross(b.p - a.p, p - a.p) / det;
        if u >= -1e-5 && v >= -1e-5 && u + v <= 1.00001 {
            let weights = V2::new(b.w * u, c.w * v);
            let base = a.w * (1. - u - v);
            return Some(
                (mesh.v[f[0]] * base + mesh.v[t[0]] * weights.x + mesh.v[t[1]] * weights.y)
                    / (base + weights.x + weights.y),
            );
        }
    }
    None
}
impl Sculpt {
    pub(super) fn close(&mut self) {
        self.open = false;
        self.weights.clear();
        self.level = 0;
        self.highest = 0;
        self.tools = false;
    }
    pub(super) fn load(&mut self, data: &mut V, mesh: &Mesh, a: &str) {
        self.weights = serde_json::from_value(data.get_mut("mask").map_or(V::Null, V::take))
            .unwrap_or_default();
        self.level = data["level"].as_u64().unwrap_or(0) as usize;
        self.highest = data["highest"].as_u64().unwrap_or(0) as usize;
        if mesh.dense || self.locked() {
            self.open = true;
            if a == "select" {
                self.tools = true
            }
        }
        if a == "select" {
            let (lo, hi) = mesh.v.iter().fold(
                (D::splat(f32::INFINITY), D::splat(f32::NEG_INFINITY)),
                |(l, h), &p| (l.min(p), h.max(p)),
            );
            self.voxel = (((hi - lo).max_element() as f64 / 36.) * 10000.)
                .round()
                .max(1.)
                / 10000.;
        }
    }
    pub(super) fn locked(&self) -> bool {
        self.highest != 0 || !self.weights.is_empty()
    }
}
impl Editor {
    pub fn sculpting(&self) -> bool {
        self.sculpt.open
    }
    pub fn stroking(&self) -> bool {
        self.sculpt.active.is_some()
    }
    pub(super) fn sculpt_mode(&mut self) {
        self.clear();
        self.message.clear();
        if self.sculpt.open {
            if self.mesh.dense || self.sculpt.locked() {
                self.message="Tab exits. Apply levels, clear masks and reduce dense meshes for polygon editing.".into();
                return;
            }
            self.sculpt.open = false;
            return;
        }
        if self.paint.atlas || self.paint.custom || !self.paint.ws.seams.is_empty() {
            self.message = "Sculpt before UVs and seams. Undo unwrap or use a clean mesh.".into();
            return;
        }
        self.sculpt.open = true;
    }
    pub(super) fn abort_stroke(&mut self) {
        self.sculpt.active = None
    }
    pub(super) fn sculpt_key(&mut self, k: K) -> bool {
        match k {
            K::LeftBracket => self.sculpt.radius = (self.sculpt.radius - 5.).max(8.),
            K::RightBracket => self.sculpt.radius = (self.sculpt.radius + 5.).min(180.),
            K::D if !self.sculpt.locked() => self.sculpt.dynamic = !self.sculpt.dynamic,
            K::M => {
                self.sculpt.brush = if self.sculpt.brush == Mask {
                    Draw
                } else {
                    Mask
                };
                self.sculpt.tools = true
            }
            K::PageUp if self.sculpt.level < 4 => {
                self.send(json!({"ui":"multires","level":self.sculpt.level+1}))
            }
            K::PageDown if self.sculpt.level > 0 => {
                self.send(json!({"ui":"multires","level":self.sculpt.level-1}))
            }
            K::X => self.sculpt.mirror = !self.sculpt.mirror,
            K::G => self.sculpt.brush = Grab,
            K::F | K::Home | K::V => return false,
            _ => {}
        }
        true
    }
    pub(super) fn start_sculpt(&mut self, m: Mat4, b: Rect, p: P) {
        self.mesh.update(m, b, false);
        let Some(q) = hit(&self.mesh, p) else {
            self.message = "Start on the selected surface".into();
            return;
        };
        let s = &mut self.sculpt;
        let r = offset(m, b, q, V2::new(s.radius, 0.)).length() as f64;
        let brush = if self.shift { Smooth } else { s.brush };
        if s.locked() && brush == Simplify {
            self.message = "Apply levels and clear masks before Simplify".into();
            return;
        }
        let detail = (!s.locked() && brush != Mask && (s.dynamic || brush == Simplify))
            .then_some(r / s.divisions as f64);
        self.message.clear();
        s.active = Some(Gesture {
            stroke: Stroke {
                brush,
                radius_m: r,
                points_m: vec![q.as_dvec3()],
                mirror_x: s.mirror,
                detail_m: detail,
                hardness: s.hardness,
                strength: s.strength,
                invert: (s.invert ^ self.ctrl) && brush != Smooth && brush != Simplify,
                delta_m: (brush == Grab).then_some(glam::DVec3::ZERO),
            },
            m,
            rect: b,
            origin: p,
            last: p,
            changed: true,
        });
    }
    pub(super) fn sculpt_motion(&mut self, p: P) {
        let s = &mut self.sculpt;
        let Some(g) = s.active.as_mut() else { return };
        let t = &mut g.stroke;
        if t.brush == Grab {
            t.delta_m = Some(
                offset(g.m, g.rect, t.points_m[0].as_vec3(), p - g.origin)
                    .as_dvec3()
                    .clamp_length_max(4. * t.radius_m),
            );
            g.changed = true;
            g.last = p;
            return;
        }
        let spacing = (s.radius * 0.24).max(3.);
        let n = (p.distance(g.last) / spacing) as usize;
        if n == 0 {
            return;
        }
        let dir = (p - g.last).normalized();
        for _ in 0..n.min(64) {
            if t.points_m.len() >= 64 {
                self.message = "64 dabs reached • release to commit".into();
                break;
            }
            g.last += dir * spacing;
            if g.rect.contains(g.last) {
                if let Some(q) = hit(&self.mesh, g.last) {
                    t.points_m.push(q.as_dvec3());
                    g.changed = true
                }
            }
        }
    }
    pub(super) fn finish_sculpt(&mut self) {
        if let Some(g) = self.sculpt.active.take() {
            if g.stroke.delta_m.is_some_and(|d| d.length() < 1e-7) {
                return;
            }
            self.send(json!({"ui":"sculpt","stroke":g.stroke}))
        }
    }
    pub fn live_sculpt(&mut self, r: &mut Renderer) -> bool {
        let Some(g) = self.sculpt.active.as_mut() else {
            return r.ghost(None)
                | r.show_mask(if self.sculpt.open {
                    &self.sculpt.weights
                } else {
                    &[]
                });
        };
        if !std::mem::take(&mut g.changed) {
            return false;
        }
        if g.stroke.delta_m.is_some_and(|d| d.length() < 1e-7) {
            return r.ghost(None)
                | r.show_mask(if self.sculpt.open {
                    &self.sculpt.weights
                } else {
                    &[]
                });
        }
        match preview(&self.mesh.v, &self.mesh.f, &g.stroke, &self.sculpt.weights) {
            Ok((geo, w)) => {
                if g.stroke.points_m.len() < 64 {
                    self.message.clear()
                }
                r.ghost(Some((self.id.unwrap(), geo))) | r.show_mask(&w)
            }
            Err(e) => {
                self.message = e;
                r.ghost(None) | r.show_mask(&self.sculpt.weights)
            }
        }
    }
    pub fn sculpt_overlay(&self, p: &egui::Painter, b: Rect, cursor: P) {
        if !b.contains(cursor) {
            return;
        }
        let s = &self.sculpt;
        let color = if s.brush == Mask && !self.shift {
            C::from_rgb(209, 156, 255)
        } else if self.shift {
            MINT
        } else if self.ctrl ^ s.invert {
            COLORS[0]
        } else {
            GOLD
        };
        let p = p.with_clip_rect(b);
        p.circle_stroke(cursor, s.radius, (3., C::from_black_alpha(88)));
        p.circle_stroke(cursor, s.radius, (1.5, color));
        p.circle_stroke(
            cursor,
            s.radius * s.hardness as f32 * 0.85,
            (1., color.gamma_multiply(0.7)),
        );
        p.circle_filled(cursor, 2., color);
        if let Some(g) = &s.active {
            if g.stroke.mirror_x {
                let mut q = g.stroke.points_m.last().unwrap().as_vec3();
                q.x = -q.x;
                let mirror = project(g.m, b, q);
                if mirror.w > 0. {
                    p.circle_stroke(mirror.p, s.radius, (1., MINT));
                }
            }
            if g.stroke.brush == Grab {
                p.line_segment([g.origin, cursor], (1.5, color));
            }
        }
    }
    pub(super) fn sculpt_panel(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("Back   S").clicked() {
                self.sculpt_mode()
            }
            ui.selectable_value(&mut self.sculpt.tools, false, "Brushes");
            ui.selectable_value(&mut self.sculpt.tools, true, "Detail");
        });
        let s = &mut self.sculpt;
        if s.tools {
            if let Some(msg) = s.detail_panel(ui, self.mesh.f.len()) {
                self.send(msg)
            }
            return;
        }
        egui::Grid::new("brushes").spacing([4., 4.]).show(ui, |ui| {
            for (i, (brush, name)) in BRUSHES.iter().enumerate() {
                ui.scope(|ui| {
                    ui.set_min_width(59.);
                    ui.selectable_value(&mut s.brush, *brush, *name);
                });
                if i % 3 == 2 {
                    ui.end_row()
                }
            }
        });
        ui.add_space(6.);
        for label in ["Radius   [  ]", "Strength", "Hardness"] {
            ui.label(T::new(label).color(DIM));
            if label.starts_with("Radius") {
                ui.add(egui::Slider::new(&mut s.radius, 8.0..=180.).suffix(" px"));
            } else {
                ui.add(
                    egui::Slider::new(
                        if label == "Strength" {
                            &mut s.strength
                        } else {
                            &mut s.hardness
                        },
                        if label == "Strength" {
                            0.01..=1.
                        } else {
                            0.0..=1.
                        },
                    )
                    .fixed_decimals(2),
                );
            }
        }
        ui.horizontal(|ui| {
            ui.checkbox(&mut s.mirror, "Mirror X");
            ui.add_enabled(
                !matches!(s.brush, Smooth | Simplify),
                egui::Checkbox::new(&mut s.invert, "Invert"),
            );
        });
        ui.separator();
        ui.label(T::new("TOPOLOGY").monospace().color(MINT));
        if s.locked() || s.brush == Mask {
            ui.label("Fixed topology • Detail controls");
        } else if s.brush == Simplify {
            ui.label("Merge short interior edges");
        } else {
            ui.checkbox(&mut s.dynamic, "Dynamic topology    D");
        }
        if !s.locked() && s.brush != Mask && (s.dynamic || s.brush == Simplify) {
            ui.label(T::new("Edges per radius").color(DIM));
            ui.add(egui::Slider::new(&mut s.divisions, 2..=14));
        }
        ui.separator();
        ui.label(T::new("Shift   Smooth     Ctrl   Invert").color(DIM));
        ui.label(T::new("X   Mirror     G   Grab     M   Mask").color(DIM));
    }
}

impl Sculpt {
    fn detail_panel(&mut self, ui: &mut egui::Ui, faces: usize) -> Option<V> {
        let mut op = None;
        ui.add_space(6.);
        ui.horizontal(|ui| {
            ui.label(T::new("MULTIRES").color(MINT).monospace());
            ui.label(T::new(format!("Level {} / {}", self.level, self.highest)).color(GOLD));
        });
        ui.horizontal(|ui| {
            if ui
                .add_enabled(self.level > 0, egui::Button::new("Lower"))
                .on_hover_text("Page Down")
                .clicked()
            {
                op = Some(json!({"ui":"multires","level":self.level-1}))
            }
            if ui
                .add_enabled(
                    self.level < 4 && faces <= 25000,
                    egui::Button::new(if self.level < self.highest {
                        "Higher"
                    } else {
                        "Subdivide"
                    }),
                )
                .on_hover_text("Page Up")
                .clicked()
            {
                op = Some(json!({"ui":"multires","level":self.level+1}))
            }
            if ui
                .add_enabled(self.highest > 0, egui::Button::new("Apply"))
                .on_hover_text("Keep this level and release the other levels. Undo to restore.")
                .clicked()
            {
                op = Some(json!({"ui":"apply_multires"}))
            }
        });
        ui.label(
            T::new(if faces > 25000 {
                "Next level exceeds 100k faces".into()
            } else {
                format!("Next level   {} triangles", faces * 4)
            })
            .color(DIM),
        );
        ui.separator();
        ui.horizontal(|ui| {
            ui.label(T::new("MASK").color(MINT).monospace());
            if ui
                .selectable_label(self.brush == Mask, "Paint   M")
                .clicked()
            {
                self.brush = if self.brush == Mask { Draw } else { Mask }
            }
            ui.label(
                T::new(format!(
                    "{} verts",
                    self.weights.iter().filter(|&&v| v != 0).count()
                ))
                .color(DIM),
            );
        });
        ui.horizontal(|ui| {
            for (a, name) in [
                ("invert", "Invert"),
                ("blur", "Blur"),
                ("fill", "Fill"),
                ("clear", "Clear"),
            ] {
                if ui.button(name).clicked() {
                    op = Some(json!({"ui":"mask","action":a}))
                }
            }
        });
        ui.label(T::new("Purple protects   /   Ctrl erases").color(DIM));
        if self.brush == Mask {
            ui.horizontal(|ui| {
                ui.label("Radius");
                ui.add(egui::Slider::new(&mut self.radius, 8.0..=180.).suffix(" px"));
            });
            ui.horizontal(|ui| {
                ui.label("Weight");
                ui.add(egui::Slider::new(&mut self.strength, 0.01..=1.).fixed_decimals(2));
            });
            ui.checkbox(&mut self.mirror, "Mirror X");
        }
        ui.separator();
        ui.label(T::new("VOXEL REMESH").color(MINT).monospace());
        ui.add_enabled_ui(!self.locked(), |ui| {
            ui.horizontal(|ui| {
                ui.label("Size");
                ui.add(
                    egui::DragValue::new(&mut self.voxel)
                        .speed(0.001)
                        .range(0.00001..=1e5)
                        .suffix(" m"),
                );
            });
            ui.horizontal(|ui| {
                ui.label("Smooth");
                ui.add(egui::Slider::new(&mut self.smoothing, 0..=4));
            });
            if ui.button("Remesh solid").clicked() {
                op = Some(
                    json!({"ui":"voxel_remesh","voxel_m":self.voxel,"smoothing":self.smoothing}),
                )
            }
            ui.separator();
            ui.label(T::new("DECIMATE").color(MINT).monospace());
            ui.add(
                egui::Slider::new(&mut self.ratio, 0.1..=0.99)
                    .fixed_decimals(2)
                    .text("Keep"),
            );
            if ui
                .button(format!(
                    "Reduce to ~{} faces",
                    (faces as f64 * self.ratio).ceil() as usize
                ))
                .clicked()
            {
                op = Some(json!({"ui":"decimate","ratio":self.ratio}))
            }
        });
        if self.locked() {
            ui.label(
                T::new("Apply the active level and clear the mask to change topology.").color(GOLD),
            );
        }
        op
    }
}
