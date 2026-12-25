mod sequence;
mod simulation;
use super::*;
use glam::{DVec3 as Vec3, EulerRot};
use std::time::Instant;
use vela_mcp::{
    animation::{Channel, Clip, Ease, Key, Track},
    rig::Rig,
};
type Kind = (Channel, Option<usize>);
struct DragKey {
    index: usize,
    original: Key,
    lo: f64,
    hi: f64,
}
pub struct Timeline {
    sim: Option<simulation::Simulation>,
    seq: sequence::State,
    pub id: u64,
    pub clip: Clip,
    rig: Option<Rig>,
    rest: Vec<Vec3>,
    layer: usize,
    sheet: bool,
    retime: Option<(u64, usize, usize, usize)>,
    other: BTreeMap<u64, (Rig, Vec<Vec3>)>,
    kind: Kind,
    axis: usize,
    value: Vec3,
    ease: Ease,
    pub frame: u32,
    graph: bool,
    repeat: bool,
    clock: Option<(Instant, u32)>,
    dirty: bool,
    drag: Option<DragKey>,
    edit_value: bool,
}
impl Timeline {
    pub fn new(id: u64, r: &Renderer, fb: &mut V) -> Self {
        let mut t = Self {
            sim: None,
            seq: Default::default(),
            id,
            clip: Clip::default(),
            rig: None,
            rest: vec![],
            layer: 0,
            sheet: false,
            retime: None,
            other: BTreeMap::new(),
            kind: (Channel::Position, None),
            axis: 2,
            value: Vec3::ZERO,
            ease: Ease::Smooth,
            frame: 1,
            graph: true,
            repeat: true,
            clock: None,
            dirty: true,
            drag: None,
            edit_value: false,
        };
        t.reload(r, fb, true);
        t
    }
    pub fn reload(&mut self, r: &Renderer, fb: &mut V, first: bool) {
        self.clock = None;
        self.drag = None;
        if fb["simulate"] == true || self.sim.is_some() {
            let end = self.sim.as_ref().map_or(150, |_| self.clip.end);
            self.clip = Clip {
                end,
                fps: 30,
                ..Default::default()
            };
            self.sim = Some(simulation::Simulation::new(self.id, r));
            self.frame = 1;
            self.dirty = true;
            return;
        }
        if let Some(a) = fb["ensemble"].as_array_mut() {
            self.other.clear();
            for v in a {
                if let (Some(id), Ok(rig), Ok(rest)) = (
                    v["id"].as_u64(),
                    serde_json::from_value(v["rig"].take()),
                    serde_json::from_value(v["rest"].take()),
                ) {
                    self.other.insert(id, (rig, rest));
                }
            }
        }
        self.retime = None;
        self.seq.clear_cache();
        if fb.get("rig").is_some() {
            self.rig = serde_json::from_value(fb["rig"].take()).ok();
            self.rest = serde_json::from_value(fb["rest"].take()).unwrap_or_default()
        } else if matches!(fb["action"].as_str(), Some("undo" | "redo")) {
            self.rig = None;
            self.rest.clear()
        }
        self.clip = r.nodes[&self.id]
            .clip
            .as_deref()
            .cloned()
            .unwrap_or_default();
        self.layer = self.layer.min(self.clip.layers.len());
        if first || self.choices().iter().all(|(k, _)| *k != self.kind) {
            self.kind = self
                .clip
                .tracks
                .first()
                .map_or((Channel::Position, None), |t| (t.channel, t.bone));
        }
        self.seek(self.frame, r);
    }
    fn choices(&self) -> Vec<(Kind, String)> {
        use Channel::*;
        let mut v = vec![
            ((Position, None), "Position (m)".into()),
            ((Rotation, None), "Rotation (deg)".into()),
            ((Scale, None), "Scale".into()),
        ];
        if let Some(r) = &self.rig {
            for g in &r.goals {
                v.push((
                    (Target, Some(g.bone)),
                    format!("IK / {}", r.bones[g.bone].name),
                ))
            }
            for (i, b) in r.bones.iter().enumerate() {
                v.push(((Bone, Some(i)), format!("FK / {}", b.name)))
            }
        }
        v
    }
    fn index(&self) -> Option<usize> {
        rows(&self.clip, self.layer)
            .iter()
            .position(|t| (t.channel, t.bone) == self.kind)
    }
    fn track(&self) -> Option<&Track> {
        self.index().map(|i| &rows(&self.clip, self.layer)[i])
    }
    fn current(&self) -> Option<usize> {
        self.track()?
            .keys
            .binary_search_by_key(&self.frame, |k| k.frame)
            .ok()
    }
    fn seek(&mut self, f: u32, r: &Renderer) {
        self.frame = f.clamp(1, self.clip.end);
        self.dirty = true;
        self.edit_value = false;
        let n = &r.nodes[&self.id];
        let (a, b, c) = n.rot.to_euler(EulerRot::ZYX);
        self.value = if let Some(tr) = self.track() {
            tr.sample(self.frame as f64)
        } else {
            match self.kind {
                (Channel::Position, _) => n.pos,
                (Channel::Scale, _) => n.scale,
                (Channel::Rotation, _) => Vec3::new(c, b, a) * 180. / std::f64::consts::PI,
                (_, Some(i)) => self.rig.as_ref().map_or(Vec3::ZERO, |v| {
                    if self.kind.0 == Channel::Target {
                        v.goals
                            .iter()
                            .find(|g| g.bone == i)
                            .map_or(Vec3::ZERO, |g| g.target_m)
                    } else {
                        let (x, y, z) = v.rotations[i].to_euler(EulerRot::XYZ);
                        Vec3::new(x, y, z) * 180. / std::f64::consts::PI
                    }
                }),
                _ => Vec3::ZERO,
            }
        };
        if let Some(i) = self.current() {
            self.ease = self.track().unwrap().keys[i].ease
        }
    }
    pub fn cancel(&mut self) {
        self.clock = None;
        self.retime = None;
        if let Some(d) = self.drag.take() {
            if let Some(i) = self.index() {
                rows_mut(&mut self.clip, self.layer)[i].keys[d.index] = d.original;
                self.frame = d.original.frame;
                self.value = d.original.value;
                self.dirty = true
            }
        }
    }
    fn play(&mut self, r: &Renderer) {
        if self.clock.take().is_none() {
            if self.frame == self.clip.end {
                self.seek(1, r)
            }
            self.clock = Some((Instant::now(), self.frame));
        }
    }
    pub fn wait_ms(&self) -> Option<u32> {
        if self.sim.as_ref().is_some_and(|s| s.pending) {
            return Some(1);
        }
        let (now, _) = self.clock?;
        let fps = self.clip.fps as f64;
        Some(((1. - (now.elapsed().as_secs_f64() * fps).fract()) * 1000. / fps).ceil() as u32)
    }
    fn tick(&mut self, r: &Renderer) {
        if let Some((now, start)) = self.clock {
            let passed =
                (now.elapsed().as_secs_f64() * self.clip.fps as f64) as u64 + start as u64 - 1;
            let end = self.clip.end as u64;
            let f = if !self.repeat && passed >= end {
                self.clock = None;
                end
            } else {
                passed % end + 1
            } as u32;
            if f != self.frame {
                self.seek(f, r)
            }
        }
    }
    fn commit(&mut self) -> V {
        self.clock = None;
        json!({"ui":"set_clip","clip":self.clip})
    }
    fn insert(&mut self) -> V {
        let key = Key {
            incoming: None,
            outgoing: None,
            frame: self.frame,
            value: self.value,
            ease: self.ease,
        };
        if let Some(i) = self.index() {
            let a = &mut rows_mut(&mut self.clip, self.layer)[i].keys;
            match a.binary_search_by_key(&self.frame, |k| k.frame) {
                Ok(k) => {
                    a[k].value = key.value;
                    a[k].ease = key.ease;
                }
                Err(k) => a.insert(k, key),
            }
        } else {
            rows_mut(&mut self.clip, self.layer).push(Track {
                channel: self.kind.0,
                bone: self.kind.1,
                keys: vec![key],
            })
        }
        self.commit()
    }
    fn remove(&mut self) -> Option<V> {
        let k = self.current()?;
        let i = self.index()?;
        let tracks = rows_mut(&mut self.clip, self.layer);
        tracks[i].keys.remove(k);
        if tracks[i].keys.is_empty() {
            tracks.remove(i);
        }
        Some(self.commit())
    }
    fn draw(&mut self, r: &mut Renderer) -> Result<bool, String> {
        if !self.dirty {
            return Ok(false);
        }
        self.dirty = false;
        if let Some(s) = &mut self.sim {
            s.render(r, self.frame)?;
            self.dirty = s.pending;
            return Ok(true);
        }
        let mut frames = vec![];
        let seconds = (self.frame - 1) as f64 / self.clip.fps as f64;
        for (&id, node) in &r.nodes {
            let active = id == self.id;
            let mut draft;
            let clip = if !active {
                let Some(c) = node.clip.as_deref() else {
                    continue;
                };
                c
            } else if self.edit_value {
                draft = self.clip.clone();
                let tracks = rows_mut(&mut draft, self.layer);
                if let Some(i) = self.index() {
                    tracks.remove(i);
                }
                tracks.push(Track {
                    channel: self.kind.0,
                    bone: self.kind.1,
                    keys: vec![Key {
                        frame: self.frame,
                        value: self.value,
                        ease: self.ease,
                        incoming: None,
                        outgoing: None,
                    }],
                });
                draft.check(node, self.rig.as_ref())?;
                &draft
            } else {
                &self.clip
            };
            if clip.tracks.is_empty() {
                continue;
            }
            let mut n = (**node).clone();
            let (mut rig, rest) = if !clip.posed() {
                (None, &self.rest)
            } else if active {
                (self.rig.clone(), &self.rest)
            } else {
                let (rig, rest) = self
                    .other
                    .get(&id)
                    .ok_or("Cannot preview additional rig within vertex budget")?;
                (Some(rig.clone()), rest)
            };
            clip.sample(clip.at_seconds(seconds), &mut n, rig.as_mut())?;
            if let Some(rig) = rig {
                let mut g = (**n.geo.as_ref().ok_or("Missing geometry")?).clone();
                g.vertices = rig.deform(rest)?;
                g.validate()?;
                n.geo = Some(std::sync::Arc::new(g));
                n.gid = Some(u64::MAX - 1 - frames.len() as u64);
            }
            frames.push((id, n));
        }
        r.animate(frames)?;
        Ok(true)
    }
}
impl Editor {
    pub fn simulating(&self) -> bool {
        self.timeline.as_ref().is_some_and(|t| t.sim.is_some())
    }
    pub(super) fn toggle_physics(&mut self, r: &Renderer) {
        if self.timeline.is_some() {
            self.leave();
            self.message.clear();
            return;
        }
        if let Some(id) = r
            .selected
            .or_else(|| r.ids.iter().copied().find(|i| r.nodes[i].physics.is_some()))
            .or_else(|| r.ids.first().copied())
        {
            self.send(json!({"ui":"timeline","id":id,"simulate":true}));
        } else {
            self.message = "Add a sphere, box or plane first".into()
        }
    }
    pub(super) fn toggle_time(&mut self, r: &Renderer) {
        if self.timeline.is_some() {
            self.leave();
            self.message.clear();
            return;
        }
        if let Some(id) = r
            .selected
            .or_else(|| r.ids.iter().copied().find(|i| r.nodes[i].clip.is_some()))
        {
            self.send(json!({"ui":"timeline","id":id}));
        } else {
            self.message = "Pick an object to animate".into()
        }
    }
    pub(super) fn time_key(&mut self, k: K, r: &Renderer) -> bool {
        let t = self.timeline.as_mut().unwrap();
        if t.drag.is_some() {
            return true;
        }
        if t.sim.is_some() && !matches!(k, K::Space | K::Left | K::Right) {
            if k == K::Home {
                t.clock = None;
                t.seek(1, r);
            }
            return true;
        }
        match k {
            K::N => {
                t.seq.open = !t.seq.open;
                t.sheet = false;
                t.cancel()
            }
            K::P => t.seq.path = !t.seq.path,
            K::D => {
                t.sheet = !t.sheet;
                t.seq.open = false
            }
            K::Space => t.play(r),
            K::I => {
                let q = t.insert();
                self.send(q)
            }
            K::Delete => {
                if let Some(q) = t.remove() {
                    self.send(q)
                }
            }
            K::Left | K::Right => {
                t.clock = None;
                t.seek(
                    if k == K::Left {
                        t.frame - 1
                    } else {
                        t.frame + 1
                    },
                    r,
                )
            }
            _ => return false,
        }
        true
    }
    pub fn time_draw(&mut self, r: &mut Renderer) -> bool {
        let Some(t) = &mut self.timeline else {
            return false;
        };
        r.selected = Some(t.id);
        match t.draw(r) {
            Ok(b) => b,
            Err(e) => {
                self.message = e;
                t.clock = None;
                r.ghost(None)
            }
        }
    }
    pub fn time_side(&mut self, ui: &mut egui::Ui, r: &Renderer) {
        let t = self.timeline.as_mut().unwrap();
        let mut msg = None;
        if let Some(sim) = &mut t.sim {
            ui.add_enabled_ui(!self.confirm && !self.pending, |ui| {
                msg = sim.sidebar(ui, r, t.frame);
            });
            if let Some(q) = msg {
                t.clock = None;
                self.send(q)
            }
            return;
        }
        ui.add_space(14.);
        ui.label(T::new("ANIMATION").monospace().color(MINT));
        ui.add(egui::Label::new(T::new(&r.nodes[&t.id].name).size(17.).strong()).truncate());
        ui.label(
            T::new(format!(
                "{} tracks   /   {} keys",
                t.clip.tracks.len(),
                t.clip.count()
            ))
            .color(DIM),
        );
        ui.separator();
        if t.seq.open {
            ui.add_enabled_ui(!self.pending && !self.confirm, |ui| {
                msg = t.sequence_side(ui, r);
            });
            if let Some(q) = msg {
                self.send(q)
            }
            return;
        }
        ui.add_enabled_ui(!self.pending && !self.confirm && t.drag.is_none(), |ui| {
            if let Some(q) = t.layer_ui(ui, r) {
                msg = Some(q);
            }
            ui.label(T::new("CHANNEL").monospace().color(DIM));
            let choices = t.choices();
            let before = t.kind;
            egui::ComboBox::from_id_salt("channel")
                .width(201.)
                .selected_text(
                    choices
                        .iter()
                        .find(|a| a.0 == before)
                        .map_or("Choose", |a| &a.1),
                )
                .show_ui(ui, |ui| {
                    for (kind, title) in choices {
                        ui.selectable_value(&mut t.kind, kind, title);
                    }
                });
            if t.kind != before {
                t.clock = None;
                t.seek(t.frame, r)
            }
            ui.add_space(4.);
            for (i, label) in AXES.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut t.axis, i, T::new(*label).color(COLORS[i]).strong());
                    let speed = if matches!(t.kind.0, Channel::Bone | Channel::Rotation) {
                        0.5
                    } else {
                        0.01
                    };
                    if ui
                        .add_sized(
                            [148., 23.],
                            egui::DragValue::new(&mut t.value[i])
                                .speed(speed)
                                .fixed_decimals(3)
                                .range(
                                    if t.kind.0 == Channel::Scale {
                                        0.00001
                                    } else {
                                        -1e6
                                    }..=1e6,
                                ),
                        )
                        .changed()
                    {
                        t.clock = None;
                        t.dirty = true;
                        t.edit_value = true;
                    }
                });
            }
            ui.add_space(5.);
            ui.label(T::new("OUTGOING CURVE").monospace().color(DIM));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 1.;
                for e in [Ease::Hold, Ease::Linear, Ease::Smooth, Ease::Bezier] {
                    if ui
                        .selectable_value(
                            &mut t.ease,
                            e,
                            if e == Ease::Bezier {
                                "Bézier".into()
                            } else {
                                format!("{e:?}")
                            },
                        )
                        .changed()
                    {
                        t.clock = None
                    }
                }
            });
            if t.handle_ui(ui) {
                msg = Some(t.commit());
            }
            ui.add_space(4.);
            ui.horizontal(|ui| {
                if ui
                    .button(
                        T::new(if t.current().is_some() {
                            "Update key  [I]"
                        } else {
                            "Insert key  [I]"
                        })
                        .color(GOLD),
                    )
                    .clicked()
                {
                    msg = Some(t.insert())
                }
                if ui
                    .add_enabled(t.current().is_some(), egui::Button::new("Delete"))
                    .clicked()
                {
                    msg = t.remove()
                }
            });
            ui.separator();
            ui.label(T::new("TRACKS").monospace().color(MINT));
            let mut chosen = None;
            for tr in rows(&t.clip, t.layer) {
                let k = (tr.channel, tr.bone);
                let title = match (&t.rig, tr.bone) {
                    (Some(rig), Some(i)) => format!(
                        "{}   {}",
                        if tr.channel == Channel::Target {
                            "IK"
                        } else {
                            "FK"
                        },
                        rig.bones[i].name
                    ),
                    _ => format!("{:?}", tr.channel),
                };
                if ui
                    .add(
                        egui::Button::new(format!("{}     /    {}", title, tr.keys.len()))
                            .selected(t.kind == k)
                            .frame(false)
                            .truncate(),
                    )
                    .clicked()
                {
                    chosen = Some(k)
                }
            }
            if let Some(k) = chosen {
                t.kind = k;
                t.clock = None;
                t.seek(t.frame, r)
            }
            ui.separator();
            if ui
                .add_enabled(
                    !t.edit_value && r.nodes.values().any(|n| n.clip.is_some()),
                    egui::Button::new("Apply all at playhead"),
                )
                .on_hover_text("Commit all animated nodes in one undo step")
                .clicked()
            {
                t.clock = None;
                msg = Some(json!({"ui":"apply_all","seconds":(t.frame-1) as f64/t.clip.fps as f64}))
            }
            if ui.button("Export animated GLB").clicked() {
                t.clock = None;
                msg = Some(json!({"ui":"export_motion"}));
            }
            ui.label(
                T::new("Drag a value, then press I. Drag a graph point to retime it.")
                    .color(DIM)
                    .small(),
            );
        });
        if let Some(q) = msg {
            self.send(q)
        }
    }
    pub fn time_bar(&mut self, ui: &mut egui::Ui, r: &Renderer) {
        let Some(t) = &mut self.timeline else { return };
        let mut msg = None;
        if self.confirm || self.pending {
            t.clock = None;
            ui.disable()
        }
        t.tick(r);
        if t.sim.is_some() {
            t.physics_bar(ui, r);
            return;
        }
        ui.horizontal_wrapped(|ui| {
            ui.add_space(10.);
            if ui.button("|<").clicked() {
                t.clock = None;
                t.seek(1, r)
            }
            if ui
                .button(if t.clock.is_some() { "Pause" } else { "Play" })
                .clicked()
            {
                t.play(r)
            }
            ui.checkbox(&mut t.repeat, "Loop");
            ui.separator();
            ui.label("Frame");
            let mut f = t.frame;
            if ui
                .add(egui::DragValue::new(&mut f).range(1..=t.clip.end))
                .changed()
            {
                t.clock = None;
                t.seek(f, r)
            }
            let min = t
                .clip
                .all()
                .filter_map(|tr| tr.keys.last().map(|k| k.frame))
                .chain(t.clip.strips.iter().map(|s| s.end.max(s.to)))
                .max()
                .unwrap_or(2)
                .max(2);
            for (label, val, range) in [
                ("End", &mut t.clip.end, min..=10000),
                ("FPS", &mut t.clip.fps, 1..=120),
            ] {
                ui.label(label);
                let response = ui.add(egui::DragValue::new(val).range(range));
                if response.changed() {
                    t.clock = None;
                }
                if response.drag_stopped() || response.changed() && !response.dragged() {
                    msg = Some(V::Null)
                }
            }
            ui.separator();
            if ui.toggle_value(&mut t.seq.open, "NLA [N]").changed() {
                t.sheet = false;
                t.cancel()
            }
            ui.toggle_value(&mut t.seq.path, "Path [P]");
            if ui.toggle_value(&mut t.sheet, "Dope Sheet [D]").changed() {
                t.seq.open = false;
                t.cancel()
            }
            if ui.toggle_value(&mut t.graph, "Graph").clicked() {
                t.seq.open = false;
                t.sheet = false;
            }
            for (i, l) in AXES.iter().enumerate() {
                ui.selectable_value(&mut t.axis, i, T::new(*l).color(COLORS[i]));
            }
            ui.separator();
            ui.label(
                T::new(format!(
                    "{:05.2} s",
                    (t.frame - 1) as f64 / t.clip.fps as f64
                ))
                .color(MINT)
                .monospace(),
            );
        });
        if msg.is_some() {
            t.seek(t.frame, r);
            msg = Some(t.commit())
        }
        if t.seq.open {
            if t.sequence_bar(ui, r) {
                msg = Some(t.commit())
            }
        } else if t.sheet {
            if let Some(q) = t.sheet_ui(ui, r) {
                msg = Some(q)
            }
        } else if t.plot(ui, r) {
            msg = Some(t.commit())
        }
        if let Some(q) = msg {
            self.send(q)
        }
    }
}
impl Timeline {
    fn plot(&mut self, ui: &mut egui::Ui, r: &Renderer) -> bool {
        let (outer, res) = ui.allocate_exact_size(
            ui.available_size().max(V2::new(1., 1.)),
            egui::Sense::click_and_drag(),
        );
        if outer.width() < 160. || outer.height() < 70. {
            return false;
        }
        let p = ui.painter_at(outer);
        p.rect_filled(outer, 2., C::from_rgb(14, 18, 25));
        let b = Rect::from_min_max(outer.min + V2::new(77., 39.), outer.max - V2::new(24., 16.));
        let axis = self.axis;
        let end = self.clip.end;
        let (lo, hi) = if let Some(d) = &self.drag {
            (d.lo, d.hi)
        } else {
            let mut l = f64::INFINITY;
            let mut h = f64::NEG_INFINITY;
            if let Some(tr) = self.track() {
                for k in &tr.keys {
                    for v in [Some(k.value), k.incoming, k.outgoing]
                        .into_iter()
                        .flatten()
                    {
                        l = l.min(v[axis]);
                        h = h.max(v[axis]);
                    }
                }
            }
            if !l.is_finite() {
                l = -1.;
                h = 1.
            }
            let d = ((h - l) * 0.12).max(0.01);
            (l - d, h + d)
        };
        let x = |f: f64| b.left() + b.width() * ((f - 1.) / (end - 1) as f64) as f32;
        let y = |v: f64| {
            if self.graph {
                b.bottom() - b.height() * ((v - lo) / (hi - lo)) as f32
            } else {
                b.center().y
            }
        };
        let loc = |k: &Key| P::new(x(k.frame as f64), y(k.value[axis]));
        let grid = C::from_rgb(44, 54, 66);
        let font = egui::FontId::monospace(11.);
        for i in 0..=4 {
            let a = i as f64 / 4.;
            let v = lo + (hi - lo) * a;
            let py = y(v);
            p.hline(b.x_range(), py, (1., grid));
            if self.graph {
                p.text(
                    P::new(b.left() - 10., py),
                    egui::Align2::RIGHT_CENTER,
                    format!("{v:.2}"),
                    font.clone(),
                    DIM,
                );
            } else {
                break;
            }
        }
        let steps = (b.width() / 90.).floor().max(1.) as u32;
        for i in 0..=steps.min(end - 1) {
            let f = 1 + (end - 1) * i / steps.min(end - 1);
            let px = x(f as f64);
            p.vline(px, b.y_range(), (1., grid));
            p.text(
                P::new(px, outer.top() + 13.),
                egui::Align2::CENTER_CENTER,
                f,
                font.clone(),
                DIM,
            );
        }
        let col = COLORS[axis];
        if let Some(tr) = self.track() {
            if self.graph {
                let mut line = vec![P::new(b.left(), loc(&tr.keys[0]).y)];
                for a in tr.keys.windows(2) {
                    let v = loc(&a[0]);
                    let w = loc(&a[1]);
                    if a[0].ease == Ease::Hold {
                        line.push(P::new(w.x, v.y))
                    }
                    if a[0].ease == Ease::Bezier {
                        for (key, ctrl, pos, x) in [
                            (a[0], a[0].outgoing, v, v.x + (w.x - v.x) / 3.),
                            (a[1], a[1].incoming, w, w.x - (w.x - v.x) / 3.),
                        ] {
                            let pt = P::new(x, y(ctrl.unwrap_or(key.value)[axis]));
                            p.line_segment([pos, pt], (1., MINT));
                            p.circle_filled(pt, 3., MINT);
                        }
                    }
                    if matches!(a[0].ease, Ease::Smooth | Ease::Bezier) {
                        for j in 1..=24 {
                            let u = j as f32 / 25.;
                            line.push(P::new(
                                v.x + (w.x - v.x) * u,
                                y(tr.sample(
                                    a[0].frame as f64 + (a[1].frame - a[0].frame) as f64 * u as f64,
                                )[axis]),
                            ))
                        }
                    }
                    line.push(w)
                }
                line.push(P::new(b.right(), line.last().unwrap().y));
                p.add(egui::Shape::line(line, (2., col)));
            }
            for k in &tr.keys {
                let a = loc(k);
                let c = if k.frame == self.frame {
                    GOLD
                } else {
                    C::WHITE
                };
                let dx = V2::new(5., 0.);
                let dy = V2::new(0., 6.);
                p.add(egui::Shape::convex_polygon(
                    vec![a - dx, a - dy, a + dx, a + dy],
                    c,
                    (1., INK),
                ));
            }
        } else {
            p.text(
                b.center(),
                egui::Align2::CENTER_CENTER,
                "Press I to insert the first key",
                egui::FontId::proportional(16.),
                DIM,
            );
        }
        let px = x(self.frame as f64);
        p.vline(px, outer.y_range(), (1.4, GOLD));
        let top = P::new(px, outer.top() + 13.);
        p.rect_filled(Rect::from_center_size(top, V2::new(44., 21.)), 3., GOLD);
        p.text(top, egui::Align2::CENTER_CENTER, self.frame, font, INK);
        if res.drag_started() {
            self.clock = None;
            if let Some(pt) = ui.input(|i| i.pointer.press_origin()) {
                self.drag = self.track().and_then(|tr| {
                    tr.keys
                        .iter()
                        .enumerate()
                        .find(|(_, k)| pt.distance(loc(k)) <= 10.)
                        .map(|(index, &original)| DragKey {
                            index,
                            original,
                            lo,
                            hi,
                        })
                });
            }
        }
        if res.dragged() || res.clicked() || res.drag_stopped() {
            if let Some(pos) = res.interact_pointer_pos() {
                self.clock = None;
                let mut f = 1
                    + (((pos.x - b.left()) / b.width()).clamp(0., 1.) * (end - 1) as f32).round()
                        as u32;
                if let (Some(d), Some(i)) = (&self.drag, self.index()) {
                    let a = &mut rows_mut(&mut self.clip, self.layer)[i].keys;
                    let j = d.index;
                    f = f.clamp(
                        if j > 0 { a[j - 1].frame + 1 } else { 1 },
                        a.get(j + 1).map_or(end, |k| k.frame - 1),
                    );
                    a[j].frame = f;
                    if self.graph {
                        a[j].value[axis] = (lo
                            + (hi - lo) * ((b.bottom() - pos.y) / b.height()).clamp(0., 1.) as f64)
                            .clamp(
                                if self.kind.0 == Channel::Scale {
                                    1e-5
                                } else {
                                    -1e6
                                },
                                1e6,
                            );
                    }
                }
                self.seek(f, r);
            }
        }
        res.drag_stopped() && self.drag.take().is_some()
    }
}

fn rows(c: &Clip, l: usize) -> &[Track] {
    if l == 0 {
        &c.tracks
    } else {
        &c.layers[l - 1].tracks
    }
}
fn rows_mut(c: &mut Clip, l: usize) -> &mut Vec<Track> {
    if l == 0 {
        &mut c.tracks
    } else {
        &mut c.layers[l - 1].tracks
    }
}
impl Timeline {
    pub(super) fn restore_row(&mut self, fb: &V, r: &Renderer) {
        if let Ok((l, i, f)) = serde_json::from_value::<(usize, usize, u32)>(fb["row"].clone()) {
            self.sheet = true;
            self.select_row(l, i, f, r);
        }
    }
    fn select_row(&mut self, l: usize, i: usize, f: u32, r: &Renderer) {
        self.layer = l.min(self.clip.layers.len());
        if let Some(t) = rows(&self.clip, self.layer).get(i) {
            self.kind = (t.channel, t.bone);
        }
        self.clock = None;
        self.seek(f, r);
    }
    fn layer_ui(&mut self, ui: &mut egui::Ui, r: &Renderer) -> Option<V> {
        let mut edited = false;
        let mut layer = self.layer;
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("layers")
                .width(125.)
                .selected_text(if layer == 0 {
                    "Base motion"
                } else {
                    &self.clip.layers[layer - 1].name
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut layer, 0, "Base motion");
                    for (i, l) in self.clip.layers.iter().enumerate() {
                        ui.selectable_value(&mut layer, i + 1, &l.name);
                    }
                });
            if ui
                .add_enabled(
                    self.clip.layers.len() < 8 && !self.clip.tracks.is_empty(),
                    egui::Button::new("+ Layer"),
                )
                .on_hover_text("Copy base tracks into a new override layer")
                .clicked()
            {
                layer = self.clip.layers.len() + 1;
                self.clip.layers.push(vela_mcp::animation::Layer {
                    name: format!("Layer {layer}"),
                    weight: 1.,
                    mute: false,
                    additive: false,
                    tracks: self.clip.tracks.clone(),
                });
                edited = true;
            }
        });
        if layer != self.layer {
            self.select_row(layer, 0, self.frame, r);
        }
        if layer > 0 {
            let l = &mut self.clip.layers[layer - 1];
            let s = ui.add(egui::Slider::new(&mut l.weight, 0.0..=1.0).text("Weight"));
            if s.changed() {
                self.dirty = true;
            }
            edited |= s.drag_stopped() || s.changed() && !s.dragged();
            let mut del = false;
            ui.horizontal(|ui| {
                edited |= ui.checkbox(&mut l.additive, "Add").changed();
                edited |= ui.checkbox(&mut l.mute, "Mute").changed();
                del = ui
                    .add_enabled(
                        !self.clip.strips.iter().any(|s| s.source == layer),
                        egui::Button::new("Remove"),
                    )
                    .on_disabled_hover_text("Remove strips using this layer first")
                    .clicked();
            });
            if del {
                self.clip.layers.remove(layer - 1);
                for s in &mut self.clip.strips {
                    if s.source > layer {
                        s.source -= 1;
                    }
                }
                self.select_row(0, 0, self.frame, r);
                edited = true;
            }
        }
        edited.then(|| self.commit())
    }
    fn handle_ui(&mut self, ui: &mut egui::Ui) -> bool {
        let (Some(i), Some(k)) = (self.index(), self.current()) else {
            return false;
        };
        let a = &mut rows_mut(&mut self.clip, self.layer)[i].keys;
        let incoming = k > 0 && a[k - 1].ease == Ease::Bezier;
        let outgoing = self.ease == Ease::Bezier && k + 1 < a.len();
        let key = &mut a[k];
        let mut change = false;
        for (show, label, control) in [
            (incoming, "In", &mut key.incoming),
            (outgoing, "Out", &mut key.outgoing),
        ] {
            if !show {
                continue;
            }
            let mut v = control.unwrap_or(key.value);
            ui.horizontal(|ui| {
                ui.label(format!("{} {}", label, AXES[self.axis]));
                let res = ui.add(egui::DragValue::new(&mut v[self.axis]).speed(0.01));
                if res.changed() {
                    *control = Some(v);
                    self.dirty = true;
                }
                change |= res.drag_stopped() || res.changed() && !res.dragged();
                if ui.small_button("Reset").clicked() {
                    *control = None;
                    change = true;
                }
            });
        }
        if change {
            key.ease = self.ease;
        }
        change
    }
    fn sheet_ui(&mut self, ui: &mut egui::Ui, r: &Renderer) -> Option<V> {
        let mut msg = None;
        let mut list = vec![];
        let mut duration = (self.clip.end - 1) as f64 / self.clip.fps as f64;
        for (&id, n) in &r.nodes {
            let Some(c) = n.clip.as_deref() else { continue };
            duration = duration.max((c.end - 1) as f64 / c.fps as f64);
            for l in 0..=c.layers.len() {
                for i in 0..rows(c, l).len() {
                    list.push((id, l, i));
                }
            }
        }
        if list.is_empty() {
            ui.label("Insert a key to start the Dope Sheet.");
            return None;
        }
        let seconds = (self.frame - 1) as f64 / self.clip.fps as f64;
        egui::ScrollArea::vertical().id_salt("dopetrack").show_rows(
            ui,
            19.,
            list.len(),
            |ui, range| {
                for row in range {
                    let (id, l, i) = list[row];
                    let n = &r.nodes[&id];
                    let c = n.clip.as_ref().unwrap();
                    let tr = &rows(c, l)[i];
                    let active =
                        self.id == id && self.layer == l && self.kind == (tr.channel, tr.bone);
                    let (b, res) = ui.allocate_exact_size(
                        V2::new(ui.available_width(), 19.),
                        egui::Sense::click_and_drag(),
                    );
                    let p = ui.painter_at(b);
                    p.rect_filled(
                        b,
                        1.,
                        if active {
                            C::from_rgb(30, 62, 71)
                        } else if row % 2 == 0 {
                            C::from_rgb(25, 31, 41)
                        } else {
                            C::from_rgb(18, 23, 31)
                        },
                    );
                    let start = b.left() + b.width().min(480.) * 0.5;
                    let width = (b.right() - start - 10.).max(1.);
                    let x = |sec: f64| start + width * (sec / duration) as f32;
                    let pos = |f: u32| P::new(x((f - 1) as f64 / c.fps as f64), b.center().y);
                    let ft = |xx: f32| {
                        c.at_seconds(((xx - start) / width) as f64 * duration)
                            .round() as u32
                    };
                    let color = if l == 0 {
                        MINT
                    } else if c.layers[l - 1].mute {
                        DIM
                    } else {
                        GOLD
                    };
                    let label = if l == 0 {
                        n.name.split(" /").next().unwrap_or("").trim()
                    } else {
                        &c.layers[l - 1].name
                    };
                    let channel = format!(
                        "{:?}{}",
                        tr.channel,
                        tr.bone.map_or(String::new(), |b| format!(" {b}"))
                    );
                    let font = egui::FontId::monospace(11.);
                    p.text(
                        b.left_center() + V2::new(6., 0.),
                        egui::Align2::LEFT_CENTER,
                        label.chars().take(15).collect::<String>(),
                        font.clone(),
                        color,
                    );
                    p.text(
                        P::new(start - 12., b.center().y),
                        egui::Align2::RIGHT_CENTER,
                        channel,
                        font,
                        if active { C::WHITE } else { DIM },
                    );
                    for k in 0..=10 {
                        let xx = x(duration * k as f64 / 10.);
                        p.vline(xx, b.y_range(), (1., C::from_rgb(49, 58, 70)));
                    }
                    p.line_segment(
                        [pos(tr.keys[0].frame), pos(tr.keys.last().unwrap().frame)],
                        (1., DIM),
                    );
                    let hit = |xx: f32| {
                        tr.keys
                            .iter()
                            .position(|k| (pos(k.frame).x - xx).abs() < 7.)
                    };
                    if res.drag_started() {
                        self.clock = None;
                        self.retime = ui
                            .input(|a| a.pointer.press_origin())
                            .and_then(|v| hit(v.x))
                            .map(|j| (id, l, i, j));
                    }
                    let mouse = ui.input(|a| a.pointer.latest_pos());
                    for (j, k) in tr.keys.iter().enumerate() {
                        let mut f = k.frame;
                        let moving = self.retime == Some((id, l, i, j));
                        if moving {
                            if let Some(m) = mouse {
                                let low = if j > 0 { tr.keys[j - 1].frame + 1 } else { 1 };
                                let high = tr.keys.get(j + 1).map_or(c.end, |k| k.frame - 1);
                                f = ft(m.x).clamp(low, high);
                                if res.drag_stopped() && f != k.frame {
                                    let mut v = (**c).clone();
                                    rows_mut(&mut v, l)[i].keys[j].frame = f;
                                    msg = Some(json!({"ui":"set_clip","id":id,"clip":v}));
                                }
                            }
                        }
                        let a = pos(f);
                        let dx = V2::new(4.5, 0.);
                        let dy = V2::new(0., 5.);
                        p.add(egui::Shape::convex_polygon(
                            vec![a - dx, a - dy, a + dx, a + dy],
                            if moving || active { C::WHITE } else { color },
                            (1., INK),
                        ));
                    }
                    p.vline(x(seconds), b.y_range(), (1.6, GOLD));
                    if res.drag_stopped() {
                        self.retime = None;
                    }
                    if let Some(m) = res.interact_pointer_pos() {
                        if res.clicked() {
                            let f = if m.x < start - 6. {
                                c.at_seconds(seconds).round() as u32
                            } else {
                                hit(m.x).map_or_else(|| ft(m.x), |j| tr.keys[j].frame)
                            };
                            if self.id == id {
                                self.select_row(l, i, f, r);
                            } else {
                                msg = Some(json!({"ui":"timeline","id":id,"row":[l,i,f]}));
                            }
                        } else if res.dragged() && self.retime.is_none() {
                            let f = self
                                .clip
                                .at_seconds(((m.x - start) / width) as f64 * duration)
                                .round() as u32;
                            self.seek(f, r);
                        }
                    }
                }
            },
        );
        msg
    }
}
