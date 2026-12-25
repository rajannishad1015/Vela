mod sequencer;
pub use sequencer::*;
// Local-space curves shared by the headless evaluator and viewport.
use crate::{
    rig::Rig,
    scene::{Node, Result},
};
use glam::{DQuat as Q, DVec3 as D, EulerRot};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Channel {
    Position,
    Rotation,
    Scale,
    Target,
    Bone,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Ease {
    Hold,
    Linear,
    Smooth,
    Bezier,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Key {
    pub frame: u32,
    pub value: D,
    pub ease: Ease,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub incoming: Option<D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outgoing: Option<D>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Track {
    pub channel: Channel,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bone: Option<usize>,
    pub keys: Vec<Key>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layer {
    pub name: String,
    pub weight: f64,
    pub mute: bool,
    pub additive: bool,
    pub tracks: Vec<Track>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Clip {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub strips: Vec<Strip>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub poses: Vec<Pose>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub constraints: Vec<Constraint>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub layers: Vec<Layer>,
    pub fps: u32,
    pub end: u32,
    pub tracks: Vec<Track>,
}
impl Default for Clip {
    fn default() -> Self {
        Self {
            layers: vec![],
            strips: vec![],
            poses: vec![],
            constraints: vec![],
            fps: 24,
            end: 120,
            tracks: vec![],
        }
    }
}
impl Track {
    pub fn sample(&self, t: f64) -> D {
        let i = self.keys.partition_point(|k| k.frame as f64 <= t);
        if i == 0 {
            return self.keys[0].value;
        }
        let a = self.keys[i - 1];
        let Some(b) = self.keys.get(i) else {
            return a.value;
        };
        let x = (t - a.frame as f64) / (b.frame - a.frame) as f64;
        let f = match a.ease {
            Ease::Bezier => {
                // Fixed time handles at 1/3 and 2/3 make x linear, with no root solver.
                let p = a.outgoing.unwrap_or(a.value);
                let q = b.incoming.unwrap_or(b.value);
                let u = 1. - x;
                return a.value * (u * u * u)
                    + p * (3. * u * u * x)
                    + q * (3. * u * x * x)
                    + b.value * (x * x * x);
            }
            Ease::Hold => 0.,
            Ease::Linear => x,
            Ease::Smooth => x * x * (3. - 2. * x),
        };
        a.value.lerp(b.value, f)
    }
}
impl Clip {
    pub fn all(&self) -> impl Iterator<Item = &Track> {
        self.tracks
            .iter()
            .chain(self.layers.iter().flat_map(|l| &l.tracks))
    }
    pub fn extended(&self) -> bool {
        !self.layers.is_empty()
            || self.tracks.iter().any(|t| {
                t.keys
                    .iter()
                    .any(|k| k.ease == Ease::Bezier || k.incoming.is_some() || k.outgoing.is_some())
            })
    }
    pub fn count(&self) -> usize {
        self.all().map(|t| t.keys.len()).sum()
    }
    pub fn at_seconds(&self, s: f64) -> f64 {
        (1. + s * self.fps as f64).clamp(1., self.end as f64)
    }
    fn layer_value(&self, base: &Track, t: f64) -> D {
        let mut v = base.sample(t);
        for layer in &self.layers {
            if layer.mute || layer.weight == 0. {
                continue;
            }
            if let Some(track) = layer
                .tracks
                .iter()
                .find(|k| k.channel == base.channel && k.bone == base.bone)
            {
                let w = track.sample(t);
                v = if layer.additive {
                    v + w * layer.weight
                } else {
                    v.lerp(w, layer.weight)
                }
            }
        }
        v
    }
    pub fn check(&self, n: &Node, rig: Option<&Rig>) -> Result<()> {
        use Channel::*;
        let bad = "INVALID_CLIP check tracks, handles, layers or timing";
        if n.kind == "material"
            || !(1..=120).contains(&self.fps)
            || !(2..=10000).contains(&self.end)
            || self.layers.len() > 8
            || self.tracks.len() > 32
            || self.count() > 1024
        {
            return Err(bad.into());
        }
        for l in &self.layers {
            if !crate::scene::good(&l.name)
                || !(0.0..=1.0).contains(&l.weight)
                || l.tracks.len() > 32
            {
                return Err(bad.into());
            }
        }
        for (li, tracks) in std::iter::once(&self.tracks)
            .chain(self.layers.iter().map(|l| &l.tracks))
            .enumerate()
        {
            let mut seen = BTreeSet::new();
            for tr in tracks {
                if !seen.insert((tr.channel, tr.bone)) || tr.keys.is_empty() {
                    return Err(bad.into());
                }
                if li > 0
                    && !self
                        .tracks
                        .iter()
                        .any(|t| t.channel == tr.channel && t.bone == tr.bone)
                {
                    return Err("INVALID_CLIP layer needs matching base track".into());
                }
                match (tr.channel,tr.bone){
 (Position|Rotation|Scale,None)=>{},
 (Target,Some(i)) if rig.is_some_and(|r|r.goals.iter().any(|g|g.bone==i))=>{},
 (Bone,Some(i)) if rig.is_some_and(|r|i<r.bones.len())=>{},
 _=>return Err("INVALID_CLIP check bone or live IK goal. Remove dependent tracks before unbinding".into())}
                let mut prev = 0;
                for k in &tr.keys {
                    if k.frame <= prev || k.frame > self.end {
                        return Err(bad.into());
                    }
                    prev = k.frame;
                    for v in [Some(k.value), k.incoming, k.outgoing]
                        .into_iter()
                        .flatten()
                    {
                        if !v.is_finite()
                            || v.abs().max_element() > 1e6
                            || tr.channel == Scale
                                && ((li == 0 || !self.layers[li - 1].additive)
                                    && v.min_element() < 1e-5
                                    || n.kind == "group" && v.min_element() != v.max_element())
                        {
                            return Err(bad.into());
                        }
                    }
                }
            }
        }
        self.validate_sequence()
    }
    pub fn posed(&self) -> bool {
        self.tracks.iter().any(|t| t.bone.is_some())
    }
    pub fn sample(&self, t: f64, n: &mut Node, mut rig: Option<&mut Rig>) -> Result<()> {
        if !(1.0..=self.end as f64).contains(&t) {
            return Err("INVALID_FRAME outside clip".into());
        }
        for tr in &self.tracks {
            let v = self.value(tr, t);
            if !v.is_finite()
                || v.abs().max_element() > 1e6 + 1e-8
                || tr.channel == Channel::Scale && v.min_element() < 1e-5
            {
                return Err("INVALID_CLIP combined transform outside bounds".into());
            }
            let [x, y, z] = v.to_array().map(f64::to_radians);
            match tr.channel {
                Channel::Position => n.pos = v,
                Channel::Scale => n.scale = v,
                Channel::Rotation => n.rot = Q::from_euler(EulerRot::ZYX, z, y, x).normalize(),
                Channel::Bone | Channel::Target => {
                    let r = rig.as_deref_mut().ok_or("INVALID_CLIP missing rig")?;
                    let i = tr.bone.ok_or("INVALID_CLIP missing bone")?;
                    if tr.channel == Channel::Bone {
                        *r.rotations.get_mut(i).ok_or("INVALID_CLIP missing joint")? =
                            Q::from_euler(EulerRot::XYZ, x, y, z)
                    } else {
                        r.goals
                            .iter_mut()
                            .find(|g| g.bone == i)
                            .ok_or("INVALID_CLIP missing goal")?
                            .target_m = v
                    }
                }
            }
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timing() {
        let mut a = Track {
            channel: Channel::Position,
            bone: None,
            keys: vec![
                Key {
                    frame: 3,
                    value: D::ZERO,
                    incoming: None,
                    outgoing: None,
                    ease: Ease::Hold,
                },
                Key {
                    frame: 7,
                    value: D::ONE,
                    incoming: None,
                    outgoing: None,
                    ease: Ease::Smooth,
                },
            ],
        };
        assert_eq!(a.sample(1.), D::ZERO);
        assert_eq!(a.sample(6.99), D::ZERO);
        assert_eq!(a.sample(7.), D::ONE);
        assert_eq!(a.sample(10.), D::ONE);
        a.keys[0].ease = Ease::Linear;
        assert_eq!(a.sample(4.).x, 0.25);
        a.keys[0].ease = Ease::Smooth;
        assert_eq!(a.sample(4.).x, 0.15625);
    }
}
