use super::*;
use vela_mcp::physics::{Physics, World, END};
pub(super) struct Simulation {
    pub pending: bool,
    id: u64,
    config: Option<Physics>,
    world: Option<World>,
    motion: bool,
    history: Vec<usize>,
}
fn title(s: &Physics) -> &'static str {
    match s {
        Physics::Rigid { mass, .. } if *mass == 0. => "Collider",
        Physics::Rigid { .. } => "Rigid body",
        Physics::Cloth { .. } => "Cloth",
        Physics::Particles { .. } => "Particles",
    }
}
fn vector(ui: &mut egui::Ui, name: &str, v: &mut Vec3, limit: f64) {
    ui.label(name);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.;
        for i in 0..3 {
            ui.add(
                egui::DragValue::new(&mut v[i])
                    .prefix(AXES[i])
                    .range(-limit..=limit)
                    .speed(0.05),
            );
        }
    });
}
impl Simulation {
    pub fn new(id: u64, r: &Renderer) -> Self {
        Self {
            pending: false,
            id,
            config: r.nodes[&id].physics.as_deref().cloned(),
            world: None,
            motion: false,
            history: vec![0; END as usize + 1],
        }
    }
    pub fn render(&mut self, r: &mut Renderer, target: u32) -> Result<(), String> {
        self.pending = false;
        if self.world.as_ref().is_none_or(|w| w.frame > target) {
            self.world = Some(World::new(&r.nodes)?)
        }
        let w = self.world.as_mut().unwrap();
        let next = target.min(w.frame + 6);
        for f in w.frame + 1..=next {
            w.seek(&r.nodes, f)?;
            self.history[f as usize] = w.contacts;
        }
        r.animate(w.snapshot(&r.nodes)?)?;
        self.pending = w.frame < target;
        Ok(())
    }
    pub fn sidebar(&mut self, ui: &mut egui::Ui, r: &Renderer, frame: u32) -> Option<V> {
        let mut msg = None;
        let n = &r.nodes[&self.id];
        ui.add_space(12.);
        ui.label(T::new("PHYSICS").monospace().color(MINT));
        egui::ComboBox::from_id_salt("physics_node")
            .width(187.)
            .selected_text(&n.name)
            .show_ui(ui, |ui| {
                for k in &r.ids {
                    let node = &r.nodes[k];
                    if ui
                        .selectable_label(*k == self.id, format!("{}   · n{k}", node.name))
                        .clicked()
                    {
                        msg = Some(json!({"ui":"timeline","id":k,"simulate":true}));
                    }
                }
            });
        ui.small(format!(
            "{}   /   {}",
            n.kind,
            n.physics.as_deref().map_or("Off", title)
        ));
        ui.separator();
        let mut change = None;
        ui.horizontal_wrapped(|ui| {
            if matches!(n.kind.as_str(), "box" | "sphere" | "plane") {
                for (label, mass) in [("Collider", 0.), ("Rigid body", 1.)] {
                    if mass != 0. && n.kind == "plane" {
                        continue;
                    }
                    if ui
                        .selectable_label(
                            self.config.as_ref().is_some_and(|s| title(s) == label),
                            label,
                        )
                        .clicked()
                    {
                        change = Some(Physics::Rigid {
                            mass,
                            velocity: Vec3::ZERO,
                            spin: Vec3::ZERO,
                            bounce: 0.25,
                            friction: 0.5,
                        });
                    }
                }
            }
            if n.kind == "plane"
                && ui
                    .selectable_label(matches!(self.config, Some(Physics::Cloth { .. })), "Cloth")
                    .clicked()
            {
                change = Some(Physics::Cloth {
                    cols: 16,
                    rows: 12,
                    pins: vec![0, 16],
                    stiffness: 0.9,
                    wind: Vec3::new(0., 5., 1.),
                })
            }
            if n.kind == "sphere"
                && ui
                    .selectable_label(
                        matches!(self.config, Some(Physics::Particles { .. })),
                        "Particles",
                    )
                    .clicked()
            {
                change = Some(Physics::Particles {
                    velocity: Vec3::Z * 5.,
                    spread: 1.1,
                    capacity: 256,
                    life: 2.,
                    rate: 100.,
                    radius: 0.025,
                    seed: 42,
                })
            }
        });
        if let Some(p) = change {
            self.config = Some(p);
        }
        if let Some(s) = &mut self.config {
            match s {
                Physics::Rigid {
                    mass,
                    velocity,
                    spin,
                    bounce,
                    friction,
                } => {
                    if *mass > 0. {
                        ui.add(
                            egui::DragValue::new(mass)
                                .range(0.01..=10000.)
                                .speed(0.1)
                                .suffix(" kg"),
                        );
                        vector(ui, "Launch  /  m/s", velocity, 60.);
                        vector(ui, "Spin  /  deg/s", spin, 1440.);
                    } else {
                        ui.small("Fixed collision surface");
                    }
                    ui.add(egui::Slider::new(bounce, 0.0..=1.).text("Bounce"));
                    ui.add(egui::Slider::new(friction, 0.0..=1.).text("Friction"));
                }
                Physics::Cloth {
                    cols,
                    rows,
                    pins,
                    wind,
                    stiffness,
                } => {
                    ui.horizontal(|ui| {
                        let old = (*cols, *rows);
                        ui.add(egui::DragValue::new(cols).prefix("Cols ").range(2..=40));
                        ui.add(egui::DragValue::new(rows).prefix("Rows ").range(2..=40));
                        if (*cols, *rows) != old {
                            *pins = vec![0, *cols];
                        }
                    });
                    ui.label(format!("Pins   /   {} fixed points", pins.len()));
                    ui.horizontal_wrapped(|ui| {
                        if ui.small_button("Corners").clicked() {
                            *pins = vec![0, *cols];
                        }
                        if ui.small_button("Top edge").clicked() {
                            *pins = (0..=*cols).collect();
                        }
                        if ui.small_button("Free").clicked() {
                            pins.clear();
                        }
                    });
                    ui.add(egui::Slider::new(stiffness, 0.01..=1.).text("Stiffness"));
                    vector(ui, "Wind  /  m/s²", wind, 60.);
                }
                Physics::Particles {
                    velocity,
                    spread,
                    rate,
                    capacity,
                    life,
                    radius,
                    seed,
                } => {
                    vector(ui, "Local launch  /  m/s", velocity, 60.);
                    ui.add(egui::Slider::new(spread, 0.0..=30.).text("Spread"));
                    ui.add(
                        egui::DragValue::new(rate)
                            .range(1.0..=2000.)
                            .suffix(" / sec"),
                    );
                    ui.add(
                        egui::DragValue::new(capacity)
                            .range(1..=2048)
                            .suffix(" max"),
                    );
                    ui.add(
                        egui::DragValue::new(life)
                            .speed(0.05)
                            .range(0.05..=10.)
                            .suffix(" s life"),
                    );
                    ui.add(
                        egui::DragValue::new(radius)
                            .speed(0.001)
                            .range(0.002..=1.)
                            .suffix(" m radius"),
                    );
                    ui.add(egui::DragValue::new(seed).prefix("Seed "));
                }
            }
            if ui.button(T::new("Apply settings").color(MINT)).clicked() {
                msg = Some(json!({"ui":"set_physics","physics":s}));
            }
        } else {
            ui.small("Choose a role on a box, plane or sphere.");
        }
        if n.physics.is_some() && ui.small_button("Remove physics").clicked() {
            msg = Some(json!({"ui":"set_physics","physics":null}));
        }
        ui.separator();
        ui.label(T::new("BAKE SCENE").monospace().color(GOLD));
        ui.checkbox(&mut self.motion, "Key rigid motion");
        ui.small("Cloth and particles freeze as meshes. Undo restores the setup.");
        if ui
            .add_enabled(
                !self.pending && (!self.motion || frame >= 2),
                egui::Button::new(format!("Bake through frame {frame}")),
            )
            .clicked()
        {
            msg = Some(json!({"ui":"bake_physics","frame":frame,"motion":self.motion}));
        }
        if ui.button("Export committed GLB").clicked() {
            msg = Some(json!({"ui":"export_motion"}));
        }
        msg
    }
}
impl Timeline {
    pub(super) fn physics_bar(&mut self, ui: &mut egui::Ui, r: &Renderer) {
        ui.horizontal_wrapped(|ui| {
            ui.add_space(8.);
            if ui.button("Reset").clicked() {
                self.clock = None;
                self.seek(1, r)
            }
            if ui
                .button(if self.clock.is_some() {
                    "Pause"
                } else {
                    "Play"
                })
                .clicked()
            {
                self.play(r)
            }
            ui.checkbox(&mut self.repeat, "Loop");
            let mut f = self.frame;
            if ui
                .add(
                    egui::DragValue::new(&mut f)
                        .range(1..=self.clip.end)
                        .prefix("Frame "),
                )
                .changed()
            {
                self.clock = None;
                self.seek(f, r);
            }
            if ui
                .add(
                    egui::DragValue::new(&mut self.clip.end)
                        .range(2..=END)
                        .prefix("End "),
                )
                .changed()
            {
                self.clock = None;
                self.seek(self.frame, r);
            }
            ui.label(
                T::new("30 FPS    /    120 Hz    /    Gravity  -9.81 m/s²")
                    .monospace()
                    .color(DIM),
            );
        });
        let (b, res) = ui.allocate_exact_size(
            V2::new(ui.available_width(), 68.),
            egui::Sense::click_and_drag(),
        );
        let left = b.left() + 20.;
        let width = (b.width() - 40.).max(1.);
        let end = self.clip.end;
        let x = |f: u32| left + (f - 1) as f32 * width / (end - 1) as f32;
        if res.clicked() || res.dragged() {
            if let Some(pt) = res.interact_pointer_pos() {
                self.clock = None;
                self.seek(
                    1 + (((pt.x - left) / width).clamp(0., 1.) * (end - 1) as f32).round() as u32,
                    r,
                );
            }
        }
        let sim = self.sim.as_ref().unwrap();
        let p = ui.painter_at(b);
        p.rect_filled(b, 3., C::from_rgb(15, 20, 28));
        let font = egui::FontId::monospace(11.);
        for i in 0..=10 {
            let f = 1 + (end - 1) * i / 10;
            p.vline(x(f), b.y_range(), (1., C::from_gray(48)));
            p.text(
                P::new(x(f), b.top() + 11.),
                egui::Align2::CENTER_CENTER,
                f.to_string(),
                font.clone(),
                DIM,
            );
        }
        let top = sim.history.iter().max().copied().unwrap_or(1).max(1) as f32;
        for f in 1..=end {
            let count = sim.history[f as usize];
            if count > 0 {
                p.vline(
                    x(f),
                    b.bottom() - 40. * count as f32 / top..=b.bottom(),
                    (3., MINT),
                );
            }
        }
        p.vline(x(self.frame), b.y_range(), (2., GOLD));
        if let Some(w) = &sim.world {
            let stats = w.stats();
            ui.horizontal_wrapped(|ui| {
                for (label, field) in [
                    ("FRAME", "frame"),
                    ("BODIES", "rigid"),
                    ("CLOTH VERTICES", "cloth_points"),
                    ("PARTICLES", "particles"),
                    ("CONTACTS", "contacts"),
                ] {
                    ui.add_space(10.);
                    ui.label(T::new(label).monospace().color(DIM));
                    ui.label(T::new(stats[field].to_string()).size(17.).color(MINT));
                }
                if sim.pending {
                    ui.label("Seeking…");
                }
            });
            ui.add_space(5.);
            ui.small("Bars show rigid contacts per frame. Drag the ruler to scrub. Playback is temporary until baked.");
        }
    }
}
