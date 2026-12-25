use super::*;
use vela_mcp::modifiers::cuts::{cut_fraction, loop_path, Crossing};
const CYAN: C = C::from_rgb(41, 246, 211);
const PINK: C = C::from_rgb(255, 104, 161);
type Edge = [usize; 2];
#[derive(Default, Clone, Copy, PartialEq)]
pub(super) enum Tool {
    #[default]
    Select,
    Loop,
    Knife,
}
#[derive(Default, Clone, Copy, PartialEq)]
pub(super) enum Snap {
    #[default]
    Off,
    Grid,
    Vertex,
    Midpoint,
    Center,
}
#[derive(Clone, Copy)]
struct Mark {
    edge: Edge,
    t: f32,
}
impl Mark {
    fn at(self, mesh: &Mesh) -> D {
        mesh.v[self.edge[0]].lerp(mesh.v[self.edge[1]], self.t)
    }
    fn vertex(self) -> Option<usize> {
        if self.t == 0. {
            Some(self.edge[0])
        } else if self.t == 1. {
            Some(self.edge[1])
        } else {
            None
        }
    }
    fn on(self, f: &[usize]) -> Option<Self> {
        if let Some(v) = self.vertex() {
            let j = f.iter().position(|&i| i == v)?;
            return Some(Self {
                edge: [v, f[(j + 1) % f.len()]],
                t: 0.,
            });
        }
        f.iter()
            .enumerate()
            .any(|(i, &a)| {
                let b = f[(i + 1) % f.len()];
                [a, b] == self.edge || [b, a] == self.edge
            })
            .then_some(self)
    }
}
pub(super) struct Modeling {
    pub tool: Tool,
    pub snap: Snap,
    pub step: f64,
    pub cuts: usize,
    first: Option<Mark>,
    seed: Option<Edge>,
    path: Vec<Crossing>,
    hint: String,
    pub(super) target: Option<D>,
}
impl Default for Modeling {
    fn default() -> Self {
        Self {
            tool: Tool::Select,
            snap: Snap::Off,
            step: 0.1,
            cuts: 1,
            first: None,
            seed: None,
            path: vec![],
            hint: String::new(),
            target: None,
        }
    }
}
impl Modeling {
    pub fn reset(&mut self) {
        self.tool = Tool::Select;
        self.first = None;
        self.seed = None;
        self.path = vec![];
        self.hint.clear();
        self.target = None;
    }
}
impl Editor {
    pub fn wheel_cuts(&mut self, y: i32) -> bool {
        if self.model.tool != Tool::Loop {
            return false;
        }
        self.model.cuts = (self.model.cuts as i32 + y.signum()).clamp(1, 16) as usize;
        true
    }
    pub(super) fn choose_tool(&mut self, tool: Tool) {
        self.clear();
        self.message.clear();
        self.model.tool = tool;
        if tool != Tool::Select {
            self.mode = 1;
            self.axis = None
        }
    }
    pub(super) fn toggle_snap(&mut self) {
        self.model.snap = if self.model.snap == Snap::Off {
            Snap::Grid
        } else {
            Snap::Off
        };
    }
    pub(super) fn grid_move(&mut self, delta: D) {
        self.send(json!({"ui":"snap","vertices":self.vertices,"delta":delta,"step_m":self.model.step,"axis":self.axis.map(|k|["x","y","z"][k])}))
    }
    pub(super) fn snap_drag(&mut self, p: P) {
        self.model.target = None;
        let Some(t) = &mut self.drag else { return };
        let mut near = 15.;
        let mut best = None;
        let mut candidate = |d: D| {
            let q = project(t.m, t.rect, d);
            if q.w == 0. {
                return;
            }
            let dist = q.p.distance(p);
            if dist < near {
                near = dist;
                best = Some(d)
            }
        };
        match self.model.snap {
            Snap::Off => return,
            Snap::Grid => {
                let step = self.model.step as f32;
                best = Some(((t.anchor + t.delta) / step).round() * step)
            }
            Snap::Vertex => {
                for (i, &v) in self.mesh.v.iter().enumerate() {
                    if self.mesh.show_v[i] && !self.vertices.contains(&i) {
                        candidate(v)
                    }
                }
            }
            Snap::Midpoint => {
                for (i, &[a, b]) in self.mesh.edges.iter().enumerate() {
                    if self.mesh.show_e[i]
                        && !self.vertices.contains(&a)
                        && !self.vertices.contains(&b)
                    {
                        candidate((self.mesh.v[a] + self.mesh.v[b]) * 0.5)
                    }
                }
            }
            Snap::Center => {
                for (i, f) in self.mesh.f.iter().enumerate() {
                    if self.mesh.front[i] && !f.iter().any(|j| self.vertices.contains(j)) {
                        candidate(f.iter().map(|&j| self.mesh.v[j]).sum::<D>() / f.len() as f32)
                    }
                }
            }
        }
        if let Some(d) = best {
            t.delta = d - t.anchor;
            if let Some(i) = self.axis {
                t.delta *= [D::X, D::Y, D::Z][i]
            }
            self.model.target = Some(t.anchor + t.delta)
        }
    }
    // Perspective-correct edge parameter. A screen midpoint need not be a local midpoint.
    fn mark(&self, p: P) -> Option<Mark> {
        if self.model.tool == Tool::Knife {
            if let Some(i) = self.mesh.pick(p, 0, self.xray) {
                return Some(Mark {
                    edge: [i, i],
                    t: 0.,
                });
            }
        }
        let edge = self.mesh.edges[self.mesh.pick(p, 1, self.xray)?];
        let [a, b] = edge.map(|i| self.mesh.screen[i]);
        let d = b.p - a.p;
        let s = ((p - a.p).dot(d) / d.length_sq().max(1e-8)).clamp(0., 1.);
        let t = if self.shift || self.model.snap == Snap::Midpoint {
            0.5
        } else {
            (s * b.w / ((1. - s) * a.w + s * b.w)).clamp(0.005, 0.995)
        };
        Some(Mark { edge, t })
    }
    fn knife_pair(&self, a: Mark, b: Mark) -> Option<(usize, Mark, Mark)> {
        self.mesh
            .f
            .iter()
            .enumerate()
            .filter(|(i, _)| self.mesh.front[*i])
            .find_map(|(i, f)| {
                let x = a.on(f)?;
                let y = b.on(f)?;
                if x.edge == y.edge || x.edge == [y.edge[1], y.edge[0]] {
                    return None;
                }
                if x.vertex().is_some_and(|v| y.edge.contains(&v))
                    || y.vertex().is_some_and(|v| x.edge.contains(&v))
                {
                    return None;
                }
                Some((i, x, y))
            })
    }
    fn trace(&mut self, e: Edge) {
        if self.model.seed == Some(e) {
            return;
        }
        self.model.seed = Some(e);
        self.model.hint.clear();
        self.model.path = loop_path(&self.mesh.f, e).unwrap_or_else(|e| {
            self.model.hint = e;
            vec![]
        });
    }
    pub(super) fn cut_click(&mut self, p: P) {
        let Some(q) = self.mark(p) else {
            self.message = "Point at a visible edge".into();
            return;
        };
        self.message.clear();
        match self.model.tool {
            Tool::Loop => {
                self.trace(q.edge);
                if self.model.path.is_empty() {
                    self.message = self.model.hint.clone();
                    return;
                }
                self.send(
                    json!({"ui":"loop_cut","edge":q.edge,"factor":q.t,"cuts":self.model.cuts}),
                )
            }
            Tool::Knife => {
                if let Some(a) = self.model.first {
                    if let Some((face, x, y)) = self.knife_pair(a, q) {
                        self.send(json!({"ui":"knife","face":face,"from":x.edge,"to":y.edge,"factors":[x.t,y.t]}))
                    } else {
                        self.message = "Pick another edge across the same face".into()
                    }
                } else {
                    self.model.first = Some(q)
                }
            }
            Tool::Select => {}
        }
    }
    pub(super) fn modeling_panel(&mut self, ui: &mut egui::Ui) -> bool {
        ui.label(T::new("MODELING").monospace().color(DIM));
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.;
            for (tool, label) in [
                (Tool::Select, "Select"),
                (Tool::Loop, "Loop Cut"),
                (Tool::Knife, "Knife"),
            ] {
                if ui
                    .selectable_label(self.model.tool == tool, label)
                    .clicked()
                {
                    self.choose_tool(tool)
                }
            }
        });
        if self.model.tool == Tool::Loop {
            ui.add(egui::Slider::new(&mut self.model.cuts, 1..=16).text("Cuts"));
            ui.label(T::new("Hover an edge to slide the loop. Click to cut.").color(GOLD));
            ui.label("Wheel    Change count\nShift      Center cuts\nEsc         Cancel");
        } else if self.model.tool == Tool::Knife {
            ui.label(
                T::new(if self.model.first.is_none() {
                    "Pick a corner or a point on an edge."
                } else {
                    "Pick a second point across the same face."
                })
                .color(GOLD),
            );
            ui.label("Shift      Edge midpoint\nEsc         Cancel");
        }
        ui.separator();
        ui.horizontal(|ui| {
            ui.label(T::new("SNAP").monospace().color(DIM));
            egui::ComboBox::from_id_salt("snap mode")
                .selected_text(match self.model.snap {
                    Snap::Off => "Off",
                    Snap::Grid => "Grid",
                    Snap::Vertex => "Vertex",
                    Snap::Midpoint => "Edge midpoint",
                    Snap::Center => "Face center",
                })
                .show_ui(ui, |ui| {
                    for (mode, s) in [
                        (Snap::Off, "Off"),
                        (Snap::Grid, "Grid"),
                        (Snap::Vertex, "Vertex"),
                        (Snap::Midpoint, "Edge midpoint"),
                        (Snap::Center, "Face center"),
                    ] {
                        ui.selectable_value(&mut self.model.snap, mode, s);
                    }
                });
        });
        if self.model.snap == Snap::Grid {
            ui.horizontal(|ui| {
                ui.add(
                    egui::DragValue::new(&mut self.model.step)
                        .range(0.001..=10.)
                        .speed(0.005)
                        .suffix(" m"),
                );
                if ui
                    .add_enabled(!self.vertices.is_empty(), egui::Button::new("To grid"))
                    .clicked()
                {
                    self.grid_move(D::ZERO)
                }
            });
        }
        ui.separator();
        if self.model.tool != Tool::Select {
            ui.checkbox(&mut self.xray, "X-ray");
            ui.label(
                T::new("Ctrl R     Loop Cut\nK             Knife\nShift Tab   Grid snap")
                    .monospace()
                    .color(DIM),
            );
            return true;
        }
        false
    }
    pub(super) fn cut_overlay(&mut self, p: &egui::Painter, b: Rect, m: Mat4, cursor: P) {
        let dot = |a: P, color: C| {
            p.circle_filled(a, 5., color);
            p.circle_stroke(a, 5., (1.6, INK));
        };
        if self.drag.is_some() {
            if let Some(v) = self.model.target {
                let a = project(m, b, v);
                if a.w > 0. {
                    p.circle_stroke(a.p, 10., (2., CYAN));
                }
            }
        }
        if self.model.tool == Tool::Select {
            return;
        }
        let mark = if b.contains(cursor) {
            self.mark(cursor)
        } else {
            None
        };
        let mut label = "LOOP CUT    /    Hover a quad edge".to_owned();
        if self.model.tool == Tool::Loop {
            if let Some(q) = mark {
                self.trace(q.edge);
                let n = self.model.cuts;
                label = if self.model.path.is_empty() {
                    self.model.hint.clone()
                } else {
                    format!(
                        "LOOP CUT    /    {} cuts    /    {} quads    /    {:.1}%",
                        n,
                        self.model.path.len(),
                        100. * q.t
                    )
                };
                for cross in &self.model.path {
                    if !self.mesh.front[cross.face] {
                        continue;
                    }
                    for j in 0..n {
                        let t = cut_fraction(j, n, q.t as f64) as f32;
                        let [a, z] = [cross.start, cross.end]
                            .map(|edge| project(m, b, Mark { edge, t }.at(&self.mesh)));
                        if a.w * z.w > 0. {
                            p.line_segment([a.p, z.p], (4.2, INK));
                            p.line_segment([a.p, z.p], (2.4, GOLD));
                        }
                    }
                }
                dot(project(m, b, q.at(&self.mesh)).p, GOLD);
            }
        } else {
            label = "KNIFE    /    Pick a start point".into();
            if let Some(a) = self.model.first {
                let start = project(m, b, a.at(&self.mesh));
                let valid = mark.and_then(|q| self.knife_pair(a, q)).is_some();
                label = if valid {
                    "KNIFE    /    Click to split this face"
                } else {
                    "KNIFE    /    Pick a second edge"
                }
                .into();
                let end = mark
                    .map(|q| project(m, b, q.at(&self.mesh)).p)
                    .unwrap_or(cursor);
                if start.w > 0. {
                    p.line_segment([start.p, end], (4., INK));
                    p.line_segment([start.p, end], (2., if valid { GOLD } else { PINK }));
                    dot(start.p, GOLD);
                }
            }
            if let Some(q) = mark {
                dot(project(m, b, q.at(&self.mesh)).p, CYAN)
            }
        }
        let galley = p.layout_no_wrap(label, egui::FontId::monospace(13.), GOLD);
        let pos = b.left_top() + V2::new(20., 18.);
        p.rect_filled(Rect::from_min_size(pos, galley.size()).expand(8.), 5., INK);
        p.galley(pos, galley, GOLD);
    }
}
