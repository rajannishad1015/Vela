use super::*;
pub(super) struct Retopo {
    pub open: bool,
    pub wire: usize,
    target: usize,
    edge: f64,
    res: usize,
    source: u64,
    pub texture: Option<egui::TextureHandle>,
}
impl Default for Retopo {
    fn default() -> Self {
        Self {
            open: false,
            wire: 1,
            target: 768,
            edge: 0.12,
            res: 512,
            source: 0,
            texture: None,
        }
    }
}
impl Editor {
    pub(super) fn toggle_retopo(&mut self) {
        self.clear();
        self.message.clear();
        let t = &mut self.retopo;
        t.open = !t.open;
        if !t.open {
            t.texture = None
        }
        self.sculpt.open = !t.open && (self.mesh.dense || self.sculpt.locked());
    }
    pub(super) fn retopo_panel(&mut self, ui: &mut egui::Ui, r: &Renderer) {
        let id = self.id.unwrap();
        let img = r.nodes[&id]
            .mat
            .and_then(|k| r.nodes[&k].surface.as_ref())
            .and_then(|s| s.normal_map.as_deref());
        let uv = self.paint.atlas || self.paint.custom;
        let protected = self.sculpt.locked() || !self.paint.ws.seams.is_empty();
        if ui.button("Back to edit    T").clicked() {
            self.toggle_retopo();
            return;
        }
        let t = &mut self.retopo;
        let mut command = None;
        if !self.mesh.dense {
            ui.horizontal(|ui| {
                for (i, label) in ["Surface", "Split", "Cage"].iter().enumerate() {
                    ui.selectable_value(&mut t.wire, i, *label);
                }
            });
        }
        if protected {
            ui.label(
                T::new("Apply levels and clear masks or manual seams before remeshing.")
                    .color(GOLD),
            );
        }
        if !uv {
            ui.add_enabled_ui(!protected, |ui| {
                ui.label(T::new("QUAD SURFACE").monospace().color(MINT));
                ui.horizontal(|ui| {
                    ui.add(
                        egui::DragValue::new(&mut t.target)
                            .speed(10.)
                            .range(24..=16000),
                    );
                    ui.label("target faces");
                });
                if ui.button("Auto retopology").clicked() {
                    command = Some(json!({"ui":"retopology","target_faces":t.target}))
                }
                ui.horizontal(|ui| {
                    ui.add(
                        egui::DragValue::new(&mut t.edge)
                            .speed(0.001)
                            .range(0.00001..=1e5)
                            .suffix(" m"),
                    );
                    if ui.button("Quad remesh").clicked() {
                        command = Some(json!({"ui":"quad_remesh","edge_m":t.edge}))
                    }
                });
                if ui.button("Optimize mesh order").clicked() {
                    command = Some(json!({"ui":"optimize_mesh"}))
                }
                ui.separator();
            });
        }
        ui.label(T::new("NORMAL TRANSFER").monospace().color(MINT));
        ui.horizontal(|ui| {
            ui.label("Source");
            ui.add(
                egui::DragValue::new(&mut t.source)
                    .range(0..=u64::MAX)
                    .custom_formatter(|x, _| {
                        if x == 0. {
                            "Stack".into()
                        } else {
                            format!("n{x:.0}")
                        }
                    }),
            );
        });
        ui.label(
            T::new("0 uses the surface before reduction")
                .small()
                .color(DIM),
        );
        ui.horizontal(|ui| {
            for n in [128, 256, 512, 1024] {
                ui.selectable_value(&mut t.res, n, n.to_string());
            }
        });
        if ui
            .add_enabled(
                uv || !protected,
                egui::Button::new(if img.is_some() {
                    "Rebake & replace map"
                } else if uv {
                    "Bake normal map"
                } else {
                    "Unwrap & bake"
                }),
            )
            .clicked()
        {
            command = Some(
                json!({"ui":"bake_normals","resolution":t.res,"source":t.source,"unwrap":!uv,"replace":img.is_some()}),
            );
        }
        if let Some(img) = img {
            if t.texture.is_none() {
                if let Ok(p) = img.pixels() {
                    t.texture = Some(ui.ctx().load_texture(
                        "Baked normals",
                        egui::ColorImage::from_rgba_unmultiplied(
                            [img.width as usize, img.height as usize],
                            &p,
                        ),
                        egui::TextureOptions::LINEAR,
                    ))
                }
            }
            ui.separator();
            if let Some(tex) = &t.texture {
                ui.image((
                    tex.id(),
                    tex.size_vec2() * (ui.available_width().min(163.) / tex.size_vec2().max_elem()),
                ));
            }
            ui.horizontal(|ui| {
                ui.label(T::new(format!("{} × {}", img.width, img.height)).color(DIM));
                if ui.button("Export PNG").clicked() {
                    command = Some(json!({"ui":"export_normal"}))
                }
            });
        }
        if let Some(msg) = command {
            self.send(msg)
        }
    }
}
