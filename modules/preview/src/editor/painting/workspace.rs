use super::*;
#[derive(Default)]
pub(crate) struct Workspace {
    pub seams: BTreeSet<[usize; 2]>,
    pub groups: Vec<usize>,
    pub free: bool,
    pub mode: usize,
    selected: BTreeSet<[usize; 2]>,
    moved: BTreeSet<usize>,
    pub drag: Option<(P, V2)>,
    pub layers: V,
    pub erase: bool,
    pub snap: bool,
    pub offsets: Vec<usize>,
    alpha: f32,
    degrees: f32,
    sx: f32,
    sy: f32,
}
impl Workspace {
    pub fn set_layers(&mut self, v: V) {
        self.layers = v;
        let active = self.layers["active"].as_u64().unwrap_or(0) as usize;
        self.alpha = if active == 0 {
            self.erase = false;
            1.
        } else {
            self.layers["items"][active - 1]["opacity"]
                .as_f64()
                .unwrap_or(1.) as f32
        };
    }
    pub fn load(&mut self, fb: &mut V) {
        let data = &mut fb["cage"];
        self.groups = serde_json::from_value(data["islands"].take()).unwrap_or_default();
        self.seams = serde_json::from_value(data["seams"].take()).unwrap_or_default();
        self.free = data["free_uv"] == true;
        self.offsets.clear();
        let mut start = 0;
        if let Some(faces) = data["f"].as_array() {
            for f in faces {
                self.offsets.push(start);
                start += f.as_array().map_or(0, Vec::len)
            }
        }
        self.drag = None;
        if fb["action"] != "uv_edit" {
            self.reset();
            self.mode = if self.groups.is_empty() || fb["action"] == "select" {
                0
            } else {
                self.mode
            };
        }
    }
    fn reset(&mut self) {
        self.selected.clear();
        self.moved.clear();
        self.degrees = 0.;
        self.sx = 1.;
        self.sy = 1.;
    }
    pub fn count(&self) -> usize {
        self.groups.iter().max().map_or(0, |i| i + 1)
    }
    fn choose(&mut self, pt: P, rect: Rect, g: &Geometry, mesh: &Mesh, shift: bool) {
        if !rect.contains(pt) || self.groups.len() != mesh.f.len() {
            return;
        }
        let at = |i| location(rect, g.uvs[i]);
        let mut best = None;
        let mut dist = 11.;
        for (i, face) in mesh.f.iter().enumerate() {
            let start = self.offsets[i];
            if self.mode == 1 {
                if (0..face.len()).all(|k| {
                    let a = at(start + k);
                    let b = at(start + (k + 1) % face.len());
                    cross(b - a, pt - a) <= 0.001
                }) {
                    let first = self
                        .groups
                        .iter()
                        .position(|&x| x == self.groups[i])
                        .unwrap();
                    best = Some([first, 0]);
                    break;
                }
            } else {
                for k in 0..face.len() {
                    let d = at(start + k).distance(pt);
                    if d < dist {
                        best = Some([i, k]);
                        dist = d;
                    }
                }
            }
        }
        let Some(p) = best else {
            if !shift {
                self.reset()
            }
            return;
        };
        if !shift && !self.selected.contains(&p) {
            self.reset()
        }
        if !shift || !self.selected.remove(&p) {
            self.selected.insert(p);
        }
        self.moved.clear();
        let mut groups = BTreeSet::new();
        let mut corners = BTreeSet::new();
        let weld = |i: usize, k: usize| {
            (
                self.groups[i],
                mesh.f[i][k],
                g.uvs[self.offsets[i] + k].map(f32::to_bits),
            )
        };
        for &[i, k] in &self.selected {
            if self.mode == 1 {
                groups.insert(self.groups[i]);
            } else {
                corners.insert(weld(i, k));
            }
        }
        for (i, face) in mesh.f.iter().enumerate() {
            for k in 0..face.len() {
                if groups.contains(&self.groups[i]) || corners.contains(&weld(i, k)) {
                    self.moved.insert(self.offsets[i] + k);
                }
            }
        }
        if !self.selected.is_empty() {
            self.drag = Some((pt, V2::ZERO))
        }
    }
    pub fn draw(&self, p: &Painter, rect: Rect, g: &Geometry, edges: &[[usize; 2]]) {
        let delta = self.drag.map_or(V2::ZERO, |(_, d)| d);
        let at = |i| {
            location(rect, g.uvs[i])
                + if self.moved.contains(&i) {
                    delta
                } else {
                    V2::ZERO
                }
        };
        for &[a, b] in edges {
            let on = self.moved.contains(&a) || self.moved.contains(&b);
            p.line_segment([at(a), at(b)], if on { (2., GOLD) } else { (1.3, MINT) });
            if self.mode == 2 {
                p.circle_filled(at(a), 3.3, INK);
                p.circle_filled(
                    at(a),
                    2.4,
                    if self.moved.contains(&a) {
                        GOLD
                    } else {
                        C::WHITE
                    },
                );
            }
        }
    }
}
impl Editor {
    pub(in crate::editor) fn mark_seams(&mut self, clear: bool) {
        if self.picked.is_empty() {
            self.message = "Select edges first".into();
            return;
        }
        let edges: Vec<_> = self.picked.iter().map(|&i| self.mesh.edges[i]).collect();
        self.send(json!({"ui":"seams","edges":edges,"clear":clear}))
    }
    pub(in crate::editor) fn seam_panel(&mut self, ui: &mut egui::Ui) {
        if self.mode != 1 {
            return;
        }
        ui.horizontal(|ui| {
            if ui.button("Mark seam").clicked() {
                self.mark_seams(false)
            }
            if ui
                .button("Clear")
                .on_hover_text("Clear selected seams")
                .clicked()
            {
                self.mark_seams(true)
            }
            ui.label(T::new(format!("{}", self.paint.ws.seams.len())).color(COLORS[0]));
        });
        if !self.paint.ws.seams.is_empty() && ui.button("Clear all seams").clicked() {
            self.send(json!({"ui":"seams","edges":[],"clear":true}))
        }
    }
    pub(in crate::editor) fn uv_down(&mut self, r: &Renderer, p: P) {
        let id = self.id.unwrap();
        self.paint.ws.choose(
            p,
            self.paint.uv_rect,
            r.nodes[&id].geo.as_ref().unwrap(),
            &self.mesh,
            self.shift,
        );
    }
    pub(in crate::editor) fn uv_motion(&mut self, p: P) {
        if let Some((start, d)) = &mut self.paint.ws.drag {
            *d = p - *start;
            if self.paint.ws.snap {
                let step = self.paint.uv_rect.size() / 64.;
                *d = (*d / step).round() * step;
            }
        }
    }
    pub(in crate::editor) fn uv_finish(&mut self) {
        if let Some((_, d)) = self.paint.ws.drag.take() {
            if d.length() > 1.5 {
                let v = d / self.paint.uv_rect.size();
                self.uv_apply([v.x, -v.y], [1., 1.], 0.)
            }
        }
    }
    fn uv_apply(&mut self, offset: Uv, scale: Uv, angle: f32) {
        let ws = &self.paint.ws;
        let mut faces = vec![];
        let mut corners = vec![];
        for &[i, k] in &ws.selected {
            if ws.mode == 1 {
                faces.push(i)
            } else {
                corners.push([i, k])
            }
        }
        if !ws.selected.is_empty() {
            self.send(json!({"ui":"uv_edit","faces":faces,"corners":corners,"offset":offset,"degrees":angle,"scale_uv":scale}))
        }
    }
    pub(in crate::editor) fn uv_panel(&mut self, ui: &mut egui::Ui, r: &Renderer) -> bool {
        let id = self.id.unwrap();
        let atlas = self.paint.atlas;
        let warn = atlas || self.paint.custom || mapped(r, id);
        let b = &mut self.paint;
        let mut action = None;
        if atlas {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.;
                for (i, name) in ["Paint", "Island", "UV point"].iter().enumerate() {
                    if ui.selectable_label(b.ws.mode == i, *name).clicked() {
                        b.ws.mode = i;
                        b.ws.reset()
                    }
                }
            });
        }
        if !atlas || b.ws.mode != 0 {
            ui.add(egui::Slider::new(&mut b.padding, 0.01..=0.24).text("Gutter"));
            ui.horizontal(|ui| {
                if ui
                    .button(if warn { "Auto replace" } else { "Auto   U" })
                    .on_hover_text("One island per polygon")
                    .clicked()
                {
                    action = Some("unwrap")
                }
                if ui
                    .button("Unfold seams")
                    .on_hover_text("Unfold along marked edges")
                    .clicked()
                {
                    action = Some("unfold")
                }
            });
            ui.label(T::new(format!("{} marked seams", b.ws.seams.len())).color(DIM));
            if warn {
                ui.label(T::new("Changing UVs moves the design. Images stay fixed.").color(GOLD));
            }
            if atlas && ui.button("Pack islands").clicked() {
                action = Some("uv_pack")
            }
        }
        if let Some(a) = action {
            let padding = b.padding;
            self.send(json!({"ui":a,"padding":padding,"replace_uv":warn}));
            return true;
        }
        if !atlas || b.ws.mode == 0 {
            return false;
        }
        if mapping(r, id) != (V2::splat(1.), V2::ZERO) {
            ui.label("Reset material UV scale and offset to edit.");
            return true;
        }
        ui.separator();
        ui.label(T::new(format!("{} selected", b.ws.selected.len())).color(MINT));
        ui.label("Drag on the map. Shift-click to select more. Esc cancels a drag.");
        ui.checkbox(&mut b.ws.snap, "Snap moves to 1/64");
        let mut transform = None;
        ui.add_enabled_ui(!b.ws.selected.is_empty(), |ui| {
            ui.horizontal(|ui| {
                if ui.button("−90°").clicked() {
                    transform = Some(([1.; 2], -90.))
                }
                if ui.button("+90°").clicked() {
                    transform = Some(([1.; 2], 90.))
                }
                if ui.button("Shrink").clicked() {
                    transform = Some(([0.9; 2], 0.))
                }
            });
            ui.add(egui::Slider::new(&mut b.ws.degrees, -180.0..=180.).text("Angle"));
            ui.add(egui::Slider::new(&mut b.ws.sx, 0.05..=3.).text("U scale"));
            ui.add(egui::Slider::new(&mut b.ws.sy, 0.05..=3.).text("V scale"));
            if ui.button("Apply transform").clicked() {
                transform = Some(([b.ws.sx, b.ws.sy], b.ws.degrees))
            }
            if ui.button("Clear selection").clicked() {
                b.ws.reset()
            }
        });
        if let Some((scale, angle)) = transform {
            self.uv_apply([0.; 2], scale, angle)
        }
        true
    }
    pub(in crate::editor) fn layer_panel(&mut self, ui: &mut egui::Ui, has_map: bool) {
        let ws = &mut self.paint.ws;
        let active = ws.layers["active"].as_u64().unwrap_or(0) as usize;
        let items = ws.layers["items"].as_array().map_or(&[][..], Vec::as_slice);
        let mut send = None;
        ui.horizontal(|ui| {
            ui.label(T::new("LAYERS").monospace().color(MINT));
            if ui
                .add_enabled(items.len() < 6, egui::Button::new("+ New"))
                .clicked()
            {
                let mut q = json!({"action":"add"});
                if !has_map {
                    q["resolution"] = json!(self.paint.size)
                }
                send = Some(q);
            }
            if active > 0 {
                ui.checkbox(&mut ws.erase, "Erase");
            }
        });
        if !items.is_empty() {
            for (i, l) in items.iter().enumerate().rev() {
                let k = i + 1;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.;
                    ui.spacing_mut().interact_size.y = 19.;
                    ui.spacing_mut().button_padding.y = 1.;
                    let mut visible = l["visible"] == true;
                    if ui
                        .checkbox(&mut visible, "")
                        .on_hover_text("Show layer")
                        .changed()
                    {
                        send = Some(json!({"action":"set","layer":k,"visible":visible}));
                    }
                    let name = l["name"].as_str().unwrap_or("Layer");
                    if ui
                        .add(
                            egui::Button::new(format!("{k}   {name}"))
                                .selected(k == active)
                                .truncate(),
                        )
                        .clicked()
                    {
                        send = Some(json!({"action":"select","layer":k}))
                    }
                });
            }
            ui.horizontal(|ui| {
                if ui.selectable_label(active == 0, "Base").clicked() {
                    send = Some(json!({"action":"select","layer":0}))
                }
                if active > 0 {
                    for (name, idx) in [("Up", active + 1), ("Down", active - 1)] {
                        if ui
                            .add_enabled(idx > 0 && idx <= items.len(), egui::Button::new(name))
                            .clicked()
                        {
                            send = Some(json!({"action":"move","layer":active,"to_index":idx}))
                        }
                    }
                    if ui.button("Delete").clicked() {
                        send = Some(json!({"action":"delete","layer":active}))
                    }
                }
            });
            if active > 0 && active <= items.len() {
                let l = &items[active - 1];
                let response = ui.add(egui::Slider::new(&mut ws.alpha, 0.0..=1.).text("Layer"));
                if response.drag_stopped() || response.changed() && !response.dragged() {
                    send = Some(json!({"action":"set","layer":active,"opacity":ws.alpha}))
                }
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.;
                    for (label, name) in [
                        ("Normal", "normal"),
                        ("Multiply", "multiply"),
                        ("Screen", "screen"),
                    ] {
                        if ui.selectable_label(l["blend"] == name, label).clicked() {
                            send = Some(json!({"action":"set","layer":active,"blend":name}))
                        }
                    }
                });
            }
        }
        if let Some(mut q) = send {
            q["ui"] = json!("layer");
            self.send(q)
        }
    }
}
