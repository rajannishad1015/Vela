use super::*;
use glam::{DVec3 as Vec3d, EulerRot};
use vela_mcp::rig::{Bone, Goal, Rig};

struct DragRig {
    start: P,
    m: Mat4,
    rect: Rect,
    tip: Vec3d,
    goal: Option<Goal>,
    points: Vec<P>,
    painted: BTreeSet<usize>,
    changed: bool,
}
pub(super) struct RigUi {
    pub open: bool,
    pub data: Option<Rig>,
    rest: Vec<Vec3d>,
    active: usize,
    length: usize,
    pub paint: bool,
    brush: f32,
    weight: f32,
    count: usize,
    axis: usize,
    smooth: usize,
    draft: Option<DragRig>,
    rotation: [f64; 3],
    tail: Vec3d,
    pub heat: Vec<u8>,
    refresh: bool,
    show: bool,
    pole: Option<Vec3d>,
}
impl Default for RigUi {
    fn default() -> Self {
        Self {
            open: false,
            data: None,
            rest: vec![],
            active: 0,
            length: 2,
            paint: false,
            brush: 35.,
            weight: 1.,
            count: 3,
            axis: 2,
            smooth: 1,
            draft: None,
            rotation: [0.; 3],
            tail: Vec3d::ZERO,
            heat: vec![],
            refresh: true,
            show: true,
            pole: None,
        }
    }
}
impl RigUi {
    pub fn dragging(&self) -> bool {
        self.draft.is_some()
    }
    pub fn cancel(&mut self) {
        self.draft = None;
        self.refresh = true;
    }
    fn select(&mut self, k: usize) {
        let rig = self.data.as_ref().unwrap();
        self.active = k;
        self.refresh = true;
        self.tail = rig.bones[k].tail_m;
        let (x, y, z) = rig.rotations[k].to_euler(EulerRot::XYZ);
        self.rotation = [x, y, z].map(|x| if x.abs() < 1e-10 { 0. } else { x.to_degrees() });
        if let Some(g) = rig.goals.iter().find(|g| g.bone == k) {
            self.length = g.length;
            self.pole = g.pole_m;
        } else {
            self.length = self.length.min(self.max_chain()).max(1);
            self.pole = None;
        }
    }
    fn max_chain(&self) -> usize {
        let bones = &self.data.as_ref().unwrap().bones;
        let mut k = self.active;
        let mut len = 1;
        while let Some(i) = bones[k].parent {
            if len >= 16 || bones[i].tail_m.distance(bones[k].head_m) > 1e-7 {
                break;
            }
            len += 1;
            k = i
        }
        len
    }
    pub fn load(&mut self, fb: &mut V) -> bool {
        let initial = self.data.is_none();
        if let Some(v) = fb.get_mut("rig") {
            self.data = serde_json::from_value(v.take()).ok();
            self.rest = serde_json::from_value(fb["rest"].take()).unwrap_or_default();
        } else if let (Some(rig), Some(pose)) = (&mut self.data, fb.get_mut("pose")) {
            rig.rotations = serde_json::from_value(pose["rotations"].take()).unwrap();
            rig.goals = serde_json::from_value(pose["goals"].take()).unwrap();
        } else {
            *self = Self::default();
            return false;
        }
        let Some(rig) = &self.data else { return false };
        self.open = true;
        self.draft = None;
        let k = if initial {
            rig.goals.first().map_or(rig.bones.len() - 1, |g| g.bone)
        } else {
            self.active.min(rig.bones.len() - 1)
        };
        self.select(k);
        true
    }
    pub fn motion(&mut self, p: P) {
        let Some(d) = &mut self.draft else { return };
        let delta = p - d.start;
        d.changed = true;
        if self.paint {
            let last = d.points.last().copied().unwrap_or(d.start);
            let steps = (p.distance(last) / (self.brush * 0.4))
                .ceil()
                .clamp(1., 32.) as usize;
            for i in 1..=steps {
                d.points.push(last.lerp(p, i as f32 / steps as f32))
            }
            return;
        }
        if delta.length() < 2. {
            d.goal = None;
            return;
        }
        let h = d.m * d.tip.as_vec3().extend(1.);
        let offset = delta / d.rect.size() * V2::new(2., -2.) * h.w;
        let target = d.tip
            + (d.m.inverse() * glam::Vec4::new(offset.x, offset.y, 0., 0.))
                .truncate()
                .as_dvec3();
        d.goal = Some(Goal {
            bone: self.active,
            length: self.length,
            target_m: target,
            pole_m: self.pole,
        });
    }
    fn dab(&mut self) {
        let Some(d) = &mut self.draft else { return };
        if !self.paint || d.points.is_empty() {
            return;
        }
        let mut points = std::mem::take(&mut d.points);
        if points.len() > 32 {
            points.drain(..points.len() - 32);
        }
        let Some(rig) = &self.data else { return };
        if let Ok(pos) = rig.deform(&self.rest) {
            for (i, v) in pos.iter().enumerate() {
                if d.painted.len() >= 8192 {
                    break;
                }
                let z = project(d.m, d.rect, v.as_vec3());
                if z.w > 0.
                    && points
                        .iter()
                        .any(|p| p.distance_sq(z.p) <= self.brush * self.brush)
                {
                    d.painted.insert(i);
                }
            }
        }
        self.refresh = true
    }
    fn setup(&mut self, ui: &mut egui::Ui, mesh: &Mesh) -> Option<V> {
        ui.label("Build a connected chain");
        ui.horizontal(|ui| {
            for (i, s) in ["X", "Y", "Z"].iter().enumerate() {
                ui.selectable_value(&mut self.axis, i, *s);
            }
        });
        ui.add(egui::Slider::new(&mut self.count, 1..=16).text("Bones"));
        ui.add(egui::Slider::new(&mut self.smooth, 0..=4).text("Smooth"));
        ui.label(T::new("Bind with automatic weights along the chosen local axis.").color(DIM));
        if ui.button("Create armature").clicked() {
            let lo = mesh.v.iter().copied().reduce(D::min)?.as_dvec3();
            let hi = mesh.v.iter().copied().reduce(D::max)?.as_dvec3();
            let mut a = (lo + hi) * 0.5;
            a[self.axis] = lo[self.axis];
            let mut delta = Vec3d::ZERO;
            delta[self.axis] = (hi[self.axis] - lo[self.axis]) / self.count as f64;
            let bones: Vec<_> = (0..self.count)
                .map(|i| Bone {
                    name: format!("Bone.{:03}", i + 1),
                    parent: i.checked_sub(1),
                    head_m: a + delta * i as f64,
                    tail_m: a + delta * (i + 1) as f64,
                })
                .collect();
            return Some(json!({"ui":"armature","bones":bones,"smooth":self.smooth}));
        }
        if ui.button("Back    R").clicked() {
            self.open = false
        }
        None
    }
    fn panel(&mut self, ui: &mut egui::Ui, mesh: &Mesh) -> Option<V> {
        let Some(r) = &self.data else {
            return self.setup(ui, mesh);
        };
        let mut k = self.active;
        let mut command = None;
        ui.horizontal(|ui| {
            for (value, caption) in [(false, "Pose"), (true, "Weight Paint")] {
                if ui
                    .selectable_value(&mut self.paint, value, caption)
                    .changed()
                {
                    self.refresh = true;
                }
            }
        });
        ui.add_space(5.);
        ui.label(T::new("BONE HIERARCHY").monospace().color(MINT));
        egui::ScrollArea::vertical()
            .max_height(153.)
            .show(ui, |ui| {
                for (i, b) in r.bones.iter().enumerate() {
                    let mut p = b.parent;
                    let mut depth = 0;
                    while let Some(j) = p {
                        depth += 1;
                        p = r.bones[j].parent
                    }
                    ui.horizontal(|ui| {
                        ui.add_space(depth.min(6) as f32 * 10.);
                        ui.selectable_value(&mut k, i, format!("{i:02}   {}", b.name));
                    });
                }
            });
        if k != self.active {
            self.select(k);
            return None;
        }
        ui.checkbox(&mut self.show, "Show bones");
        ui.separator();
        if self.paint {
            ui.label(T::new("BONE INFLUENCE").color(MINT).monospace());
            ui.add(egui::Slider::new(&mut self.weight, 0.0..=1.).text("Weight"));
            ui.add(egui::Slider::new(&mut self.brush, 5.0..=120.).text("Radius"));
            ui.label(T::new("Drag through mesh • Ctrl erases").small().color(DIM));
            let (rect, _) =
                ui.allocate_exact_size(V2::new(ui.available_width(), 9.), egui::Sense::hover());
            for i in 0..50 {
                let t = i as f32 / 49.;
                let c = [
                    1.5 - (4. * t - 3.).abs(),
                    1.5 - (4. * t - 2.).abs(),
                    1.5 - (4. * t - 1.).abs(),
                ]
                .map(|a| (255. * a.clamp(0., 1.)) as u8);
                ui.painter().rect_filled(
                    Rect::from_min_size(
                        rect.min + V2::new(i as f32 * rect.width() / 50., 0.),
                        V2::new(rect.width() / 50. + 1., 9.),
                    ),
                    0.,
                    C::from_rgb(c[0], c[1], c[2]),
                );
            }
            ui.horizontal(|ui| {
                ui.label("0   Free");
                ui.add_space(64.);
                ui.label("Full   1");
            });
            ui.add(egui::Slider::new(&mut self.smooth, 0..=4).text("Smooth"));
            if ui.button("Rebuild automatic weights").clicked() {
                command = Some(json!({"ui":"auto_weights","smooth":self.smooth}))
            }
        } else {
            ui.label(T::new("INVERSE KINEMATICS").monospace().color(MINT));
            let max = self.max_chain();
            ui.add(egui::Slider::new(&mut self.length, 1..=max).text("Chain"));
            ui.label(
                T::new("Drag a bone tip to set its target")
                    .color(DIM)
                    .small(),
            );
            if let Some(g) = r.goals.iter().find(|g| g.bone == k) {
                let e = r.joints().ok()?[k].tail.distance(g.target_m);
                ui.label(format!("Target error   {:.3} m", e));
                if ui.button("Release IK • keep pose").clicked() {
                    command = Some(json!({"ui":"clear_ik","bone":k}))
                }
            }
            if self.length >= 2 {
                ui.horizontal(|ui|{
                    ui.label("Pole");
                    let j=r.joints().ok();
                    for (d,t) in [(-1.,"−X"),(1.,"+X"),(0.,"Auto")]{
                        if ui.button(t).clicked(){
                            if let Some(js)=&j{
                                let mut root=k;
                                for _ in 1..self.length{root=r.bones[root].parent.unwrap()}
                                self.pole=(d!=0.).then_some(js[root].head+Vec3d::X*d);
                                command=Some(json!({"ui":"ik","bone":k,"length":self.length,"target_m":js[k].tail,"pole_m":self.pole}));
                            }
                        }
                    }
                });
            }
            ui.separator();
            ui.label(T::new("LOCAL ROTATION").monospace().color(MINT));
            ui.horizontal(|ui| {
                for x in &mut self.rotation {
                    ui.add(egui::DragValue::new(x).speed(0.5).suffix("°"));
                }
            });
            ui.horizontal(|ui| {
                if ui.button("Apply XYZ").clicked() {
                    command = Some(json!({"ui":"pose_bone","bone":k,"rotation_deg":self.rotation}))
                }
                if ui.button("Reset pose").clicked() {
                    command = Some(json!({"ui":"reset_pose"}))
                }
            });
        }
        ui.separator();
        ui.collapsing("Edit armature", |ui| {
            ui.label("Rest tip XYZ • metres");
            ui.horizontal(|ui| {
                for i in 0..3 {
                    ui.add(egui::DragValue::new(&mut self.tail[i]).speed(0.01));
                }
            });
            ui.label(
                T::new("Rebinding resets pose and weights.")
                    .small()
                    .color(GOLD),
            );
            let mut bones = r.bones.clone();
            if ui.button("Move tip & rebind").clicked() {
                let old = bones[k].tail_m;
                for b in &mut bones {
                    if b.parent == Some(k) && b.head_m.distance(old) < 1e-7 {
                        b.head_m = self.tail
                    }
                }
                bones[k].tail_m = self.tail;
                command = Some(json!({"ui":"armature","bones":bones,"replace":true}))
            }
            if bones.len() < 64 && ui.button("Extrude child & rebind").clicked() {
                let b = &bones[k];
                let child = Bone {
                    name: format!("Bone.{:03}", bones.len() + 1),
                    parent: Some(k),
                    head_m: b.tail_m,
                    tail_m: b.tail_m + (b.tail_m - b.head_m) * 0.7,
                };
                bones.push(child);
                command = Some(json!({"ui":"armature","bones":bones,"replace":true}))
            }
            if ui.button("Unbind to rest").clicked() {
                command = Some(json!({"ui":"unbind"}))
            }
        });
        command
    }
}
impl Editor {
    pub fn rigging(&self) -> bool {
        self.rig.open
    }
    pub(super) fn toggle_rig(&mut self) {
        self.clear();
        self.message.clear();
        if self.rig.data.is_some() {
            return;
        }
        self.rig.open = !self.rig.open;
        self.sculpt.open = !self.rig.open && (self.mesh.dense || self.sculpt.locked());
        if self.rig.open {
            if let (Some(lo), Some(hi)) = (
                self.mesh.v.iter().copied().reduce(D::min),
                self.mesh.v.iter().copied().reduce(D::max),
            ) {
                let s = hi - lo;
                self.rig.axis = if s.z >= s.x.max(s.y) {
                    2
                } else {
                    usize::from(s.y > s.x)
                };
            }
        }
    }
    pub(super) fn rig_down(&mut self, r: &Renderer, b: Rect, p: P) {
        let m = self.matrix(r);
        let t = &mut self.rig;
        let Some(rig) = &t.data else { return };
        let Ok(joints) = rig.joints() else { return };
        let mut tip = Vec3d::ZERO;
        if !t.paint {
            let mut nearest = 20.;
            let mut pick = None;
            for (i, j) in joints.iter().enumerate() {
                let (a, c) = (
                    project(m, b, j.head.as_vec3()),
                    project(m, b, j.tail.as_vec3()),
                );
                if a.w * c.w <= 0. {
                    continue;
                }
                let d = c.p - a.p;
                let dist = p.distance(
                    a.p + d * ((p - a.p).dot(d) / d.length_sq().max(1e-8)).clamp(0.12, 1.),
                );
                if dist < nearest {
                    nearest = dist;
                    pick = Some(i)
                }
            }
            let Some(k) = pick else { return };
            if k != t.active {
                t.select(k)
            }
            tip = joints[k].tail;
        }
        t.draft = Some(DragRig {
            start: p,
            m,
            rect: b,
            tip,
            goal: None,
            points: vec![p],
            painted: BTreeSet::new(),
            changed: true,
        });
    }
    pub(super) fn rig_up(&mut self) {
        let t = &mut self.rig;
        t.dab();
        if let Some(d) = t.draft.take() {
            t.refresh = true;
            if t.paint && !d.painted.is_empty() {
                let msg = json!({"ui":"weight_paint","bone":t.active,"vertices":d.painted,"weight":if self.ctrl{0.}else{t.weight}});
                self.send(msg)
            } else if let Some(goal) = d.goal {
                let mut msg = json!(goal);
                msg["ui"] = json!("ik");
                if goal.pole_m.is_none() {
                    msg.as_object_mut().unwrap().remove("pole_m");
                }
                self.send(msg)
            }
        }
    }
    pub fn rig_live(&mut self, r: &mut Renderer) -> bool {
        let t = &mut self.rig;
        let heat = t.paint && t.data.is_some();
        let changed = r.weight_mode(if heat { 1 } else { 2 });
        if heat {
            t.dab();
            if std::mem::take(&mut t.refresh) {
                t.heat = t
                    .data
                    .as_ref()
                    .unwrap()
                    .weights
                    .iter()
                    .map(|a| a.get(t.active))
                    .collect();
                if let Some(d) = &t.draft {
                    for &i in &d.painted {
                        t.heat[i] = if self.ctrl {
                            0
                        } else {
                            (t.weight * 255.) as u8
                        }
                    }
                }
            }
            return changed | r.ghost(None) | r.show_mask(&t.heat);
        }
        let changed = changed | r.show_mask(&[]);
        if let Some(d) = &mut t.draft {
            if !std::mem::take(&mut d.changed) {
                return changed;
            }
            if let Some(g) = &d.goal {
                let mut rig = t.data.clone().unwrap();
                rig.set_goal(g.clone());
                match rig.deform(&t.rest) {
                    Ok(v) => {
                        let id = self.id.unwrap();
                        let mut geo = (**r.nodes[&id].geo.as_ref().unwrap()).clone();
                        geo.vertices = v;
                        if geo.validate().is_ok() {
                            self.message.clear();
                            return changed | r.ghost(Some((id, geo)));
                        }
                    }
                    Err(e) => self.message = e,
                }
            }
        }
        changed | r.ghost(None)
    }
    pub fn rig_overlay(&self, p: &egui::Painter, b: Rect, r: &Renderer, cursor: P) {
        let t = &self.rig;
        let Some(mut rig) = t.data.clone() else {
            return;
        };
        if let Some(goal) = t.draft.as_ref().and_then(|d| d.goal.as_ref()) {
            rig.set_goal(goal.clone())
        }
        let Ok(joints) = rig.joints() else { return };
        let m = self.matrix(r);
        let p = p.with_clip_rect(b);
        let at = |a: Vec3d| project(m, b, a.as_vec3());
        if t.paint && b.contains(cursor) {
            p.circle_stroke(cursor, t.brush, (1.6, C::WHITE));
        }
        if !t.show {
            return;
        }
        for (i, j) in joints.iter().enumerate() {
            let (a, c) = (at(j.head), at(j.tail));
            if a.w * c.w == 0. {
                continue;
            }
            let (a, c) = (a.p, c.p);
            let col = if i == t.active { GOLD } else { MINT };
            let v = c - a;
            let side = V2::new(-v.y, v.x).normalized() * (v.length() * 0.09).clamp(4., 12.);
            let base = a + v * 0.23;
            let outline = vec![a, base + side, c, base - side];
            p.add(egui::Shape::convex_polygon(
                outline.clone(),
                INK.gamma_multiply(0.75),
                (4., INK),
            ));
            p.add(egui::Shape::convex_polygon(
                outline,
                col.gamma_multiply(0.35),
                (1.7, col),
            ));
            p.line_segment([a, c], (1., col));
            for q in [a, c] {
                p.circle_filled(q, 5.5, INK);
                p.circle_stroke(q, 4., (2., col));
            }
            if let Some(k) = rig.bones[i].parent {
                let end = at(joints[k].tail);
                if end.w > 0. && a.distance(end.p) > 2. {
                    p.line_segment([end.p, a], (1., DIM));
                }
            }
        }
        for goal in &rig.goals {
            let a = at(goal.target_m);
            if a.w <= 0. {
                continue;
            }
            let tip = at(joints[goal.bone].tail);
            if tip.w > 0. {
                p.line_segment([tip.p, a.p], (1.5, GOLD));
            }
            p.circle_stroke(a.p, 13., (4., INK));
            p.circle_stroke(a.p, 13., (2., GOLD));
            let q = a.p + V2::new(17., -28.);
            p.rect_filled(Rect::from_min_size(q, V2::new(34., 22.)), 4., INK);
            p.text(
                q + V2::new(17., 11.),
                egui::Align2::CENTER_CENTER,
                "IK",
                egui::FontId::monospace(14.),
                GOLD,
            );
        }
    }
    pub(super) fn rig_panel(&mut self, ui: &mut egui::Ui) {
        if let Some(mut v) = self.rig.panel(ui, &self.mesh) {
            if v["pole_m"].is_null() {
                v.as_object_mut().unwrap().remove("pole_m");
            }
            self.send(v)
        }
    }
}
