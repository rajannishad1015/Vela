// Bounded, local-space animation composition. Strips reference editable sources:
// zero selects the base, positive indices select raw layer tracks.
use super::*;
use crate::scene::{good, Nodes};
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Strip {
    pub name: String,
    pub source: usize,
    pub start: u32,
    pub end: u32,
    pub from: u32,
    pub to: u32,
    pub repeat: u32,
    pub reverse: bool,
    pub weight: f64,
    pub fade_in: u32,
    pub fade_out: u32,
    pub additive: bool,
    pub mute: bool,
}
impl Strip {
    fn time(&self, t: f64) -> Option<(f64, f64)> {
        if self.mute
            || self.weight == 0.
            || t < self.start as f64
            || t > self.end as f64
            || self.end <= self.start
        {
            return None;
        }
        let a = t - self.start as f64;
        let b = self.end as f64 - t;
        let cycle = a * self.repeat as f64 / (a + b);
        let u = if b == 0. { 1. } else { cycle.fract() };
        let u = if self.reverse { 1. - u } else { u };
        let fade = |d: f64, n: u32| if n == 0 { 1. } else { (d / n as f64).min(1.) };
        Some((
            self.from as f64 + (self.to as f64 - self.from as f64) * u,
            self.weight * fade(a, self.fade_in) * fade(b, self.fade_out),
        ))
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slot {
    pub channel: Channel,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bone: Option<usize>,
}
impl Track {
    pub fn slot(&self) -> Slot {
        Slot {
            channel: self.channel,
            bone: self.bone,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Rule {
    Limit { min: D, max: D },
    Offset(D),
    Copy { source: Slot, factor: D, offset: D },
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Constraint {
    pub target: Slot,
    pub rule: Rule,
    pub weight: f64,
    pub mute: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pose {
    pub name: String,
    pub values: Vec<(Slot, D)>,
}

fn valid(v: D) -> bool {
    v.is_finite() && v.abs().max_element() <= 1e6
}
impl Clip {
    pub fn sequenced(&self) -> bool {
        !self.strips.is_empty() || !self.poses.is_empty() || !self.constraints.is_empty()
    }
    pub fn extra_units(&self) -> usize {
        self.strips.len() * 2
            + self.constraints.len() * 2
            + self.poses.iter().map(|p| 2 + p.values.len()).sum::<usize>()
    }
    pub(super) fn validate_sequence(&self) -> Result<()> {
        let bad = "INVALID_CLIP invalid strip, pose or constraint";
        if self.strips.len() > 16 || self.constraints.len() > 16 || self.poses.len() > 32 {
            return Err(bad.into());
        }
        let has = |s| self.tracks.iter().any(|k| k.slot() == s);
        for a in &self.strips {
            if !good(&a.name)
                || a.start == 0
                || a.end <= a.start
                || a.end > self.end
                || a.from == 0
                || a.to <= a.from
                || a.to > self.end
                || a.source > self.layers.len()
                || !(1..=32).contains(&a.repeat)
                || !(0.0..=1.).contains(&a.weight)
                || a.fade_in > a.end - a.start
                || a.fade_out > a.end - a.start
                || self.tracks.is_empty()
            {
                return Err(bad.into());
            }
        }
        for c in &self.constraints {
            if !has(c.target)
                || !(0.0..=1.).contains(&c.weight)
                || !match c.rule {
                    Rule::Limit { min, max } => valid(min) && valid(max) && min.cmple(max).all(),
                    Rule::Offset(d) => valid(d),
                    Rule::Copy {
                        source,
                        factor,
                        offset,
                    } => has(source) && valid(factor) && valid(offset),
                }
            {
                return Err(bad.into());
            }
        }
        let mut names = BTreeSet::new();
        for p in &self.poses {
            let mut slots = BTreeSet::new();
            if !good(&p.name)
                || !names.insert(&p.name)
                || p.values.is_empty()
                || p.values.len() > 32
                || p.values.iter().any(|(s, v)| {
                    !has(*s)
                        || !slots.insert((s.channel, s.bone))
                        || !valid(*v)
                        || s.channel == Channel::Scale && v.min_element() < 1e-5
                })
            {
                return Err(bad.into());
            }
        }
        Ok(())
    }
    fn mixed(&self, tr: &Track, t: f64) -> D {
        let mut v = self.layer_value(tr, t);
        for strip in &self.strips {
            let Some((time, w)) = strip.time(t) else {
                continue;
            };
            let source = if strip.source == 0 {
                Some(tr)
            } else {
                self.layers
                    .get(strip.source - 1)
                    .and_then(|l| l.tracks.iter().find(|s| s.slot() == tr.slot()))
            };
            if let Some(src) = source {
                let val = src.sample(time);
                v = if strip.additive {
                    v + val * w
                } else {
                    v.lerp(val, w)
                };
            }
        }
        v
    }
    pub fn value(&self, tr: &Track, t: f64) -> D {
        let mut v = self.mixed(tr, t);
        for c in &self.constraints {
            if c.mute || c.target != tr.slot() || c.weight == 0. {
                continue;
            }
            let goal = match c.rule {
                Rule::Offset(d) => v + d,
                Rule::Limit { min, max } => v.clamp(min, max),
                Rule::Copy {
                    source,
                    factor,
                    offset,
                } => {
                    // Read the pre-constraint mix, so mutual copies cannot recurse.
                    let Some(s) = self.tracks.iter().find(|s| s.slot() == source) else {
                        continue;
                    };
                    self.mixed(s, t) * factor + offset
                }
            };
            v = v.lerp(goal, c.weight);
        }
        v
    }
    pub fn record_pose(&mut self, name: String, f: u32) -> Result<()> {
        if self.tracks.is_empty() || !(1..=self.end).contains(&f) {
            return Err("INVALID_POSE key the channels first".into());
        }
        let values = self
            .tracks
            .iter()
            .map(|tr| (tr.slot(), tr.sample(f as f64)))
            .collect();
        self.poses.push(Pose { name, values });
        self.validate_sequence()
    }
    pub fn insert_pose(&mut self, name: &str, f: u32, weight: f64) -> Result<()> {
        if !(1..=self.end).contains(&f) || !(0.0..=1.).contains(&weight) {
            return Err("INVALID_POSE invalid timing or weight".into());
        }
        let p = self
            .poses
            .iter()
            .find(|p| p.name == name)
            .ok_or("INVALID_POSE missing pose")?;
        for (s, v) in &p.values {
            let tr = self
                .tracks
                .iter_mut()
                .find(|tr| tr.slot() == *s)
                .ok_or("INVALID_POSE missing channel")?;
            let value = tr.sample(f as f64).lerp(*v, weight);
            match tr.keys.binary_search_by_key(&f, |k| k.frame) {
                Ok(i) => tr.keys[i].value = value,
                Err(i) => tr.keys.insert(
                    i,
                    Key {
                        value,
                        frame: f,
                        ease: Ease::Smooth,
                        incoming: None,
                        outgoing: None,
                    },
                ),
            }
        }
        Ok(())
    }
}

fn rig(n: &Node) -> Option<&Rig> {
    n.geo.as_ref()?.rig.as_ref().map(|b| &b.data)
}
fn chain(r: &Rig, i: usize) -> Result<(D, f64)> {
    let goal = r
        .goals
        .iter()
        .find(|g| g.bone == i)
        .ok_or("INVALID_RETARGET missing matching IK goal")?;
    let mut j = i;
    let mut length = 0.;
    for k in 0..goal.length {
        let b = &r.bones[j];
        length += b.head_m.distance(b.tail_m);
        if k + 1 < goal.length {
            j = b.parent.ok_or("INVALID_RETARGET incomplete chain")?
        }
    }
    Ok((r.bones[j].head_m, length))
}
pub fn retarget(src: &Node, dst: &Node, map: &[Option<usize>]) -> Result<Clip> {
    let mut clip = (**src
        .clip
        .as_ref()
        .ok_or("INVALID_RETARGET source has no motion")?)
    .clone();
    let a = rig(src);
    let b = rig(dst);
    if map.len() > 64 || map.len() > a.map_or(0, |r| r.bones.len()) {
        return Err("INVALID_RETARGET invalid bone map".into());
    }
    let convert = |slot: &mut Slot| -> Result<(D, f64)> {
        let Some(i) = slot.bone else {
            return Ok((
                if slot.channel == Channel::Position {
                    dst.pos - src.pos
                } else {
                    D::ZERO
                },
                1.,
            ));
        };
        let (a, b) = a.zip(b).ok_or("INVALID_RETARGET two bound rigs required")?;
        let j = map
            .get(i)
            .copied()
            .flatten()
            .or_else(|| b.bones.iter().position(|d| d.name == a.bones[i].name))
            .filter(|&j| j < b.bones.len())
            .ok_or("INVALID_RETARGET missing destination bone")?;
        slot.bone = Some(j);
        if slot.channel == Channel::Target {
            let (p, l) = chain(a, i)?;
            let (q, m) = chain(b, j)?;
            return Ok((q - p * (m / l), m / l));
        }
        Ok((D::ZERO, 1.))
    };
    for (li, tracks) in std::iter::once(&mut clip.tracks)
        .chain(clip.layers.iter_mut().map(|l| &mut l.tracks))
        .enumerate()
    {
        for tr in tracks {
            let mut slot = tr.slot();
            let (mut d, s) = convert(&mut slot)?;
            tr.bone = slot.bone;
            if li > 0 && src.clip.as_ref().unwrap().layers[li - 1].additive {
                d = D::ZERO
            }
            for k in &mut tr.keys {
                for v in std::iter::once(&mut k.value)
                    .chain(k.incoming.iter_mut())
                    .chain(k.outgoing.iter_mut())
                {
                    *v = *v * s + d;
                }
            }
        }
    }
    for pose in &mut clip.poses {
        for (slot, v) in &mut pose.values {
            let (d, s) = convert(slot)?;
            *v = *v * s + d;
        }
    }
    for c in &mut clip.constraints {
        let (d, s) = convert(&mut c.target)?;
        match &mut c.rule {
            Rule::Limit { min, max } => {
                *min = *min * s + d;
                *max = *max * s + d;
            }
            Rule::Offset(v) => *v *= s,
            Rule::Copy {
                source,
                factor,
                offset,
            } => {
                let (p, l) = convert(source)?;
                *factor *= s / l;
                *offset = *offset * s + d - p * *factor;
            }
        }
    }
    clip.check(dst, b)?;
    Ok(clip)
}

// Sample the selected origin or solved joint tip and animated parents. No skinning.
pub fn motion_path(
    nodes: &Nodes,
    id: u64,
    bone: Option<usize>,
    viewer_rig: Option<&Rig>,
    samples: usize,
) -> Result<Vec<(f64, D)>> {
    let node = nodes.get(&id).ok_or("INVALID_PATH missing object")?;
    let c = node.clip.as_ref().ok_or("INVALID_PATH missing clip")?;
    if !(2..=256).contains(&samples) {
        return Err("INVALID_PATH expected 2 to 256 samples".into());
    }
    let mut rig = viewer_rig.or_else(|| rig(node)).cloned();
    let mut chain = Vec::new();
    let mut next = Some(id);
    while let Some(k) = next {
        if chain.len() >= 32 {
            return Err("INVALID_PATH hierarchy".into());
        }
        let n = (*nodes[&k]).clone();
        next = n.parent;
        chain.push(n);
    }
    let mut points = Vec::with_capacity(samples);
    for i in 0..samples {
        let f = 1. + i as f64 * (c.end - 1) as f64 / (samples - 1) as f64;
        let mut m = glam::DMat4::IDENTITY;
        for n in &mut chain {
            if let Some(a) = n.clip.clone() {
                a.sample(a.at_seconds((f - 1.) / c.fps as f64), n, rig.as_mut())?;
            }
            m = n.local() * m;
        }
        let point = if let Some(i) = bone {
            rig.as_ref()
                .ok_or("INVALID_PATH missing rig")?
                .joints()?
                .get(i)
                .ok_or("INVALID_PATH missing bone")?
                .tail
        } else {
            D::ZERO
        };
        points.push((f, m.transform_point3(point)));
    }
    Ok(points)
}

impl Clip {
    // Bootstrap the first named pose from a static scene without keying on mode entry.
    pub fn seed_pose(&mut self, n: &Node) -> Result<()> {
        if !self.tracks.is_empty() {
            return Ok(());
        }
        let mut push = |channel, bone, value| {
            self.tracks.push(Track {
                channel,
                bone,
                keys: vec![Key {
                    frame: 1,
                    value,
                    ease: Ease::Smooth,
                    incoming: None,
                    outgoing: None,
                }],
            })
        };
        if let Some(r) = rig(n) {
            if r.goals.len() + r.bones.len() > 32 {
                return Err("INVALID_POSE key up to 32 desired channels before saving".into());
            }
            for g in &r.goals {
                push(Channel::Target, Some(g.bone), g.target_m);
            }
            for (i, q) in r.rotations.iter().enumerate() {
                let (x, y, z) = q.to_euler(EulerRot::XYZ);
                push(
                    Channel::Bone,
                    Some(i),
                    D::new(x, y, z) * 180. / std::f64::consts::PI,
                );
            }
        } else {
            let (z, y, x) = n.rot.to_euler(EulerRot::ZYX);
            push(Channel::Position, None, n.pos);
            push(
                Channel::Rotation,
                None,
                D::new(x, y, z) * 180. / std::f64::consts::PI,
            );
            push(Channel::Scale, None, n.scale);
        }
        Ok(())
    }
}
