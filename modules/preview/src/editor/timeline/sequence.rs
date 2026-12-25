use super::*;
use vela_mcp::animation::{motion_path, Constraint, Rule, Slot, Strip};
#[derive(Default)]
pub(super) struct State {
    pub open: bool,
    pub path: bool,
    tab: usize,
    strip: usize,
    source: Option<u64>,
    replace: bool,
    label: String,
    mix: Option<f64>,
    constraint: usize,
    channel: usize,
    cached: Option<(Option<usize>, Vec<(f64, Vec3)>)>,
    drag: Option<(usize, u32, u32)>,
    map: String,
}
impl State {
    pub fn clear_cache(&mut self) {
        self.cached = None;
        self.drag = None;
    }
}
fn done(x: egui::Response) -> bool {
    x.drag_stopped() || x.changed() && !x.dragged()
}
fn slot_name(s: Slot) -> String {
    if let Some(i) = s.bone {
        format!("{:?} {i}", s.channel)
    } else {
        format!("{:?}", s.channel)
    }
}
fn xyz(ui: &mut egui::Ui, label: &str, val: &mut Vec3) -> bool {
    let mut change = false;
    ui.label(label);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.;
        for i in 0..3 {
            change |= done(
                ui.add(
                    egui::DragValue::new(&mut val[i])
                        .prefix(AXES[i])
                        .speed(0.01),
                ),
            );
        }
    });
    change
}
impl Timeline {
    pub fn path_overlay(&mut self, p: &egui::Painter, b: Rect, r: &Renderer) {
        if !self.seq.path || self.clip.tracks.is_empty() {
            return;
        }
        let bone = self.kind.1;
        if self.seq.cached.as_ref().is_none_or(|v| v.0 != bone) {
            let Ok(points) = motion_path(
                &r.nodes,
                self.id,
                bone,
                self.rig.as_ref(),
                (self.clip.end as usize).min(161),
            ) else {
                return;
            };
            self.seq.cached = Some((bone, points));
        }
        let points = &self.seq.cached.as_ref().unwrap().1;
        let p = p.with_clip_rect(b);
        let m = r.view().0;
        let at = |v: Vec3| project(m, b, v.as_vec3());
        let mut prev = None;
        let mut marker = None;
        for (i, (f, v)) in points.iter().enumerate() {
            let a = at(*v);
            if a.w <= 0. {
                prev = None;
                continue;
            }
            let col = if *f <= self.frame as f64 { GOLD } else { MINT };
            if let Some(last) = prev {
                p.line_segment([last, a.p], (3.5, C::from_black_alpha(140)));
                p.line_segment([last, a.p], (1.65, col));
            }
            if i % 10 == 0 || i + 1 == points.len() {
                p.circle_filled(a.p, 2.7, col);
            }
            if *f <= self.frame as f64 {
                marker = Some(a.p)
            }
            prev = Some(a.p);
        }
        if let Some(pt) = marker {
            p.circle_filled(pt, 5., GOLD);
            p.circle_stroke(pt, 7., (1., C::WHITE));
        }
    }
    pub(super) fn sequence_side(&mut self, ui: &mut egui::Ui, r: &Renderer) -> Option<V> {
        ui.horizontal_wrapped(|ui| {
            for (i, name) in ["Strips", "Poses", "Constraints", "Retarget"]
                .iter()
                .enumerate()
            {
                ui.selectable_value(&mut self.seq.tab, i, *name);
            }
        });
        ui.separator();
        let mut msg = None;
        match self.seq.tab {
            0 => {
                if self.strip_controls(ui) {
                    msg = Some(self.commit())
                }
            }
            1 => {
                ui.label(T::new("POSE LIBRARY").monospace().color(MINT));
                ui.add(
                    egui::TextEdit::singleline(&mut self.seq.label)
                        .hint_text("Pose name")
                        .desired_width(184.)
                        .char_limit(60),
                );
                if ui
                    .add_enabled(
                        !self.seq.label.trim().is_empty() && self.clip.poses.len() < 32,
                        egui::Button::new("Save base pose"),
                    )
                    .on_hover_text("Capture base channel values at the playhead")
                    .clicked()
                {
                    self.clock = None;
                    msg = Some(json!({"ui":"save_pose","name":self.seq.label,"frame":self.frame}));
                }
                ui.add(egui::Slider::new(self.seq.mix.get_or_insert(1.), 0.0..=1.).text("Mix"));
                if self.clip.poses.is_empty() {
                    ui.small("Save this pose, then insert it at another frame.");
                }
                for pose in &self.clip.poses {
                    ui.push_id(&pose.name,|ui|{
 ui.label(T::new(&pose.name).strong());
 ui.horizontal(|ui|{
 if ui.button("Insert at frame").clicked(){self.clock=None;msg=Some(json!({"ui":"key_pose","frame":self.frame,"name":pose.name,"weight":self.seq.mix}));}
 if ui.button("Delete").clicked(){msg=Some(json!({"ui":"delete_pose","name":pose.name}));}
 });
 });
                }
            }
            2 => {
                if self.constraint_controls(ui) {
                    msg = Some(self.commit())
                }
            }
            _ => {
                ui.label(T::new("RETARGET TO SELECTION").monospace().color(MINT));
                let ids: Vec<_> = r
                    .nodes
                    .iter()
                    .filter(|(k, n)| {
                        **k != self.id && n.clip.as_ref().is_some_and(|c| !c.tracks.is_empty())
                    })
                    .map(|(&k, _)| k)
                    .collect();
                if ids.is_empty() {
                    ui.small("Animate another object first.");
                    return None;
                }
                let src = self.seq.source.get_or_insert(ids[0]);
                if !ids.contains(src) {
                    *src = ids[0]
                }
                egui::ComboBox::from_id_salt("retarget")
                    .width(186.)
                    .selected_text(&r.nodes[src].name)
                    .show_ui(ui, |ui| {
                        for i in ids {
                            ui.selectable_value(src, i, format!("{} · n{i}", r.nodes[&i].name));
                        }
                    });
                ui.label("Bone indices by source order");
                ui.add(
                    egui::TextEdit::singleline(&mut self.seq.map)
                        .desired_width(184.)
                        .hint_text("Auto by name, or 0,1,3,2"),
                );
                let mapping = if self.seq.map.trim().is_empty() {
                    Ok(vec![])
                } else {
                    self.seq
                        .map
                        .split(',')
                        .map(|s| s.trim().parse::<usize>())
                        .collect::<Result<Vec<_>, _>>()
                };
                if r.nodes[&self.id].clip.is_some() {
                    ui.checkbox(&mut self.seq.replace, "Replace selected clip");
                } else {
                    self.seq.replace = false;
                }
                if ui
                    .add_enabled(
                        mapping.is_ok() && (self.seq.replace || r.nodes[&self.id].clip.is_none()),
                        egui::Button::new("Transfer animation"),
                    )
                    .clicked()
                {
                    self.clock = None;
                    msg = Some(
                        json!({"ui":"retarget","source":format!("n{src}"),"replace":self.seq.replace,"bone_map":mapping.unwrap()}),
                    );
                    self.seq.replace = false;
                }
                ui.small("Copies the source clip. Match local axes and set up destination IK goals first.");
            }
        }
        ui.separator();
        if ui.button("Export animated GLB").clicked() {
            self.clock = None;
            msg = Some(json!({"ui":"export_motion"}));
        }
        msg
    }
    fn strip_controls(&mut self, ui: &mut egui::Ui) -> bool {
        let c = &mut self.clip;
        let mut edit = false;
        if ui
            .add_enabled(
                c.strips.len() < 16 && !c.tracks.is_empty(),
                egui::Button::new("+ Add strip"),
            )
            .clicked()
        {
            let index = c.strips.len();
            self.seq.strip = index;
            c.strips.push(Strip {
                name: format!("Action {}", index + 1),
                source: self.layer,
                start: self.frame.min(c.end - 1),
                end: c.end,
                from: 1,
                to: c.end,
                repeat: 1,
                weight: 1.,
                fade_in: 0,
                fade_out: 0,
                reverse: false,
                additive: false,
                mute: false,
            });
            edit = true;
        }
        if c.strips.is_empty() {
            ui.label("Insert base keys and add a strip. Drag its body to shift it in time.");
            return false;
        }
        let i = self.seq.strip.min(c.strips.len() - 1);
        self.seq.strip = i;
        let s = &mut c.strips[i];
        let name = ui.add(
            egui::TextEdit::singleline(&mut s.name)
                .desired_width(188.)
                .char_limit(60),
        );
        edit |= name.lost_focus();
        egui::ComboBox::from_id_salt("strip_src")
            .width(172.)
            .selected_text(if s.source == 0 {
                "Base keys"
            } else {
                &c.layers[s.source - 1].name
            })
            .show_ui(ui, |ui| {
                edit |= ui.selectable_value(&mut s.source, 0, "Base keys").changed();
                for (j, l) in c.layers.iter().enumerate() {
                    edit |= ui.selectable_value(&mut s.source, j + 1, &l.name).changed();
                }
            });
        for (label, a, b) in [
            ("Scene", &mut s.start, &mut s.end),
            ("Source", &mut s.from, &mut s.to),
        ] {
            ui.horizontal(|ui| {
                ui.label(label);
                edit |= done(ui.add(egui::DragValue::new(a).range(1..=*b - 1)));
                ui.label("to");
                edit |= done(ui.add(egui::DragValue::new(b).range(*a + 1..=c.end)));
            });
        }
        let len = s.end - s.start;
        s.fade_in = s.fade_in.min(len);
        s.fade_out = s.fade_out.min(len);
        ui.horizontal(|ui| {
            ui.label("Fade");
            edit |= done(
                ui.add(
                    egui::DragValue::new(&mut s.fade_in)
                        .prefix("In ")
                        .range(0..=len),
                ),
            );
            edit |= done(
                ui.add(
                    egui::DragValue::new(&mut s.fade_out)
                        .prefix("Out ")
                        .range(0..=len),
                ),
            );
        });
        ui.horizontal(|ui| {
            edit |= done(
                ui.add(
                    egui::DragValue::new(&mut s.repeat)
                        .prefix("Repeat ")
                        .range(1..=32),
                ),
            );
            edit |= ui.checkbox(&mut s.reverse, "Reverse").changed();
        });
        edit |= done(ui.add(egui::Slider::new(&mut s.weight, 0.0..=1.).text("Weight")));
        ui.horizontal(|ui| {
            edit |= ui.checkbox(&mut s.mute, "Mute").changed();
            edit |= ui.checkbox(&mut s.additive, "Add").changed();
        });
        ui.horizontal(|ui| {
            if ui.add_enabled(i > 0, egui::Button::new("Up")).clicked() {
                c.strips.swap(i, i - 1);
                self.seq.strip -= 1;
                edit = true;
            }
            if ui
                .add_enabled(i + 1 < c.strips.len(), egui::Button::new("Down"))
                .clicked()
            {
                c.strips.swap(i, i + 1);
                self.seq.strip += 1;
                edit = true;
            }
            if ui.button("Remove").clicked() {
                c.strips.remove(i);
                edit = true;
            }
        });
        edit
    }
    fn constraint_controls(&mut self, ui: &mut egui::Ui) -> bool {
        let c = &mut self.clip;
        if c.tracks.is_empty() {
            ui.small("Insert a base key for the driven channel.");
            return false;
        }
        let mut edit = false;
        self.seq.channel = self.seq.channel.min(c.tracks.len() - 1);
        egui::ComboBox::from_id_salt("driven")
            .selected_text(slot_name(c.tracks[self.seq.channel].slot()))
            .show_ui(ui, |ui| {
                for (j, t) in c.tracks.iter().enumerate() {
                    ui.selectable_value(&mut self.seq.channel, j, slot_name(t.slot()));
                }
            });
        let target = c.tracks[self.seq.channel].slot();
        ui.add_enabled_ui(c.constraints.len() < 16, |ui| {
            ui.horizontal(|ui| {
                for (name, rule) in [
                    (
                        "+ Limit",
                        Rule::Limit {
                            min: Vec3::splat(-1000.),
                            max: Vec3::splat(1000.),
                        },
                    ),
                    ("+ Offset", Rule::Offset(Vec3::ZERO)),
                    (
                        "+ Copy",
                        Rule::Copy {
                            source: c.tracks[0].slot(),
                            factor: Vec3::ONE,
                            offset: Vec3::ZERO,
                        },
                    ),
                ] {
                    if ui.small_button(name).clicked() {
                        self.seq.constraint = c.constraints.len();
                        c.constraints.push(Constraint {
                            target,
                            rule,
                            weight: 1.,
                            mute: false,
                        });
                        edit = true;
                    }
                }
            });
        });
        if c.constraints.is_empty() {
            return edit;
        }
        self.seq.constraint = self.seq.constraint.min(c.constraints.len() - 1);
        for (j, k) in c.constraints.iter().enumerate() {
            let tag = match k.rule {
                Rule::Limit { .. } => "Limit",
                Rule::Offset(_) => "Offset",
                Rule::Copy { .. } => "Copy",
            };
            ui.selectable_value(
                &mut self.seq.constraint,
                j,
                format!("{}  {tag} · {}", j + 1, slot_name(k.target)),
            );
        }
        let i = self.seq.constraint;
        let k = &mut c.constraints[i];
        edit |= done(ui.add(egui::Slider::new(&mut k.weight, 0.0..=1.).text("Weight")));
        match &mut k.rule {
            Rule::Limit { min, max } => {
                edit |= xyz(ui, "Minimum", min);
                edit |= xyz(ui, "Maximum", max);
            }
            Rule::Offset(offset) => edit |= xyz(ui, "Offset", offset),
            Rule::Copy {
                source,
                factor,
                offset,
            } => {
                egui::ComboBox::from_id_salt("copy_src")
                    .selected_text(slot_name(*source))
                    .show_ui(ui, |ui| {
                        for t in &c.tracks {
                            edit |= ui
                                .selectable_value(source, t.slot(), slot_name(t.slot()))
                                .changed();
                        }
                    });
                edit |= xyz(ui, "Factor", factor);
                edit |= xyz(ui, "Offset", offset);
            }
        }
        ui.horizontal(|ui| {
            edit |= ui.checkbox(&mut k.mute, "Mute").changed();
        });
        ui.horizontal(|ui| {
            if ui.add_enabled(i > 0, egui::Button::new("Up")).clicked() {
                c.constraints.swap(i, i - 1);
                self.seq.constraint -= 1;
                edit = true;
            }
            if ui
                .add_enabled(i + 1 < c.constraints.len(), egui::Button::new("Down"))
                .clicked()
            {
                c.constraints.swap(i, i + 1);
                self.seq.constraint += 1;
                edit = true;
            }
            if ui.button("Remove").clicked() {
                c.constraints.remove(i);
                edit = true;
            }
        });
        edit
    }
    pub(super) fn sequence_bar(&mut self, ui: &mut egui::Ui, r: &Renderer) -> bool {
        let mut change = false;
        let end = self.clip.end;
        let start = ui.min_rect().left() + 160.;
        let w = (ui.available_width() - 184.).max(1.);
        let x = |f: u32| start + (f - 1) as f32 / (end - 1) as f32 * w;
        let at = |x: f32| 1 + (((x - start) / w).clamp(0., 1.) * (end - 1) as f32).round() as u32;
        let font = egui::FontId::monospace(11.);
        let (b, res) = ui.allocate_exact_size(
            V2::new(ui.available_width(), 24.),
            egui::Sense::click_and_drag(),
        );
        if (res.clicked() || res.dragged()) && res.interact_pointer_pos().is_some() {
            self.clock = None;
            self.seek(at(res.interact_pointer_pos().unwrap().x), r);
        }
        let p = ui.painter_at(b);
        p.text(
            b.left_center() + V2::new(8., 0.),
            egui::Align2::LEFT_CENTER,
            "NLA   /   ACTIONS",
            font.clone(),
            MINT,
        );
        for j in 0..=10 {
            let f = 1 + j * (end - 1) / 10;
            let pt = P::new(x(f), b.center().y);
            p.text(
                pt,
                egui::Align2::CENTER_CENTER,
                f.to_string(),
                font.clone(),
                DIM,
            );
        }
        p.vline(x(self.frame), b.y_range(), (2., GOLD));
        if self.clip.strips.is_empty() {
            ui.label("Add a strip to sequence this object's base or layer keys.");
        }
        egui::ScrollArea::vertical()
            .id_salt("nlalist")
            .show(ui, |ui| {
                for (i, s) in self.clip.strips.iter_mut().enumerate() {
                    let (b, res) = ui.allocate_exact_size(
                        V2::new(ui.available_width(), 29.),
                        egui::Sense::click_and_drag(),
                    );
                    let p = ui.painter_at(b);
                    let color = if s.mute {
                        DIM
                    } else if i == self.seq.strip {
                        GOLD
                    } else {
                        MINT
                    };
                    p.rect_filled(b, 2., C::from_rgb(20, 26, 36));
                    p.text(
                        b.left_center() + V2::new(8., 0.),
                        egui::Align2::LEFT_CENTER,
                        format!(
                            "{:02}   {}",
                            i + 1,
                            s.name.chars().take(14).collect::<String>()
                        ),
                        font.clone(),
                        color,
                    );
                    for j in 0..=10 {
                        p.vline(
                            x(1 + j * (end - 1) / 10),
                            b.y_range(),
                            (1., C::from_gray(46)),
                        );
                    }
                    if res.clicked() {
                        self.seq.strip = i;
                        self.seq.tab = 0;
                    }
                    if res.drag_started() {
                        self.clock = None;
                        self.seq.strip = i;
                        self.seq.tab = 0;
                        self.seq.drag = Some((i, s.start, s.end));
                    }
                    let (mut a, mut z) = (s.start, s.end);
                    if let Some((index, lo, hi)) = self.seq.drag {
                        if i == index {
                            let delta = ui.input(|d| {
                                d.pointer
                                    .latest_pos()
                                    .zip(d.pointer.press_origin())
                                    .map(|(a, b)| a.x - b.x)
                            });
                            let fallback = res
                                .interact_pointer_pos()
                                .zip(res.ctx.data(|d| d.get_temp::<P>(res.id)));
                            if res.drag_started() {
                                if let Some(origin) = ui.input(|d| d.pointer.press_origin()) {
                                    res.ctx.data_mut(|d| d.insert_temp(res.id, origin));
                                }
                            }
                            let dx = delta
                                .or_else(|| fallback.map(|(a, b)| a.x - b.x))
                                .unwrap_or(0.);
                            let shift = (dx * (end - 1) as f32 / w).round() as i32;
                            a = (lo as i32 + shift).clamp(1, (end - (hi - lo)) as i32) as u32;
                            z = a + hi - lo;
                            if res.drag_stopped() {
                                self.seq.drag = None;
                                if a != s.start {
                                    s.start = a;
                                    s.end = z;
                                    change = true;
                                }
                            }
                        }
                    }
                    let rect = Rect::from_min_max(
                        P::new(x(a), b.top() + 2.),
                        P::new(x(z).max(x(a) + 2.), b.bottom() - 2.),
                    );
                    p.rect_filled(
                        rect,
                        3.,
                        color.gamma_multiply(if s.mute { 0.25 } else { 0.7 }),
                    );
                    let fill = p.with_clip_rect(rect);
                    let left = rect.left_bottom();
                    let right = rect.right_bottom();
                    let high = rect.bottom() - rect.height() * s.weight as f32;
                    let v = P::new(x(a + s.fade_in), high);
                    let u = P::new(x(z - s.fade_out), high);
                    fill.add(egui::Shape::line(vec![left, v, u, right], (1.5, color)));
                    for k in 1..s.repeat {
                        fill.vline(
                            rect.left() + rect.width() * k as f32 / s.repeat as f32,
                            rect.y_range(),
                            (1., INK),
                        );
                    }
                    fill.text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        format!(
                            "{} — {}    {}×  {}   {:.0}%",
                            a,
                            z,
                            s.repeat,
                            if s.reverse { "REV" } else { "FWD" },
                            100. * s.weight
                        ),
                        font.clone(),
                        C::WHITE,
                    );
                    p.vline(x(self.frame), b.y_range(), (2., GOLD));
                }
            });
        change
    }
}
