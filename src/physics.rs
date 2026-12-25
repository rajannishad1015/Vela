// Fixed 120 Hz integration and a 30 Hz presentation clock. The scene owns
// only the recipe. Simulation state belongs to a preview or one bake.
mod contact;
mod soft;
use crate::{
    animation::{Channel, Clip, Ease, Key, Track},
    scene::{Node, Nodes, Result},
};
use contact::Body;
use glam::{DQuat as Q, DVec3 as D, EulerRot};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as V};
use soft::{Fabric, Spray};
use std::sync::Arc;
pub const FPS: u32 = 30;
pub const END: u32 = 300;
const DT: f64 = 1. / 120.;
const G: D = D::new(0., 0., -9.81);

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Physics {
    Rigid {
        mass: f64,
        velocity: D,
        spin: D,
        bounce: f64,
        friction: f64,
    },
    Cloth {
        cols: usize,
        rows: usize,
        pins: Vec<usize>,
        stiffness: f64,
        wind: D,
    },
    Particles {
        velocity: D,
        spread: f64,
        rate: f64,
        seed: u32,
        capacity: usize,
        radius: f64,
        life: f64,
    },
}
impl Physics {
    pub fn check(&self, n: &Node) -> Result<()> {
        let g = n.geo.as_ref().ok_or("INVALID_PHYSICS choose a primitive")?;
        if n.parent.is_some() || n.pivot != D::ZERO || n.clip.is_some() || g.rig.is_some() {
            return Err(
                "INVALID_PHYSICS use an unparented primitive with zero pivot and no animation"
                    .into(),
            );
        }
        let size = n.scale * g.size;
        let valid = match self {
            Self::Rigid {
                mass,
                velocity,
                spin,
                bounce,
                friction,
            } => {
                matches!(n.kind.as_str(), "box" | "sphere" | "plane")
                    && (n.kind != "sphere" || size.min_element() == size.max_element())
                    && size.min_element() >= 0.02
                    && size.max_element() <= 10000.
                    && (*mass == 0. && *velocity == D::ZERO && *spin == D::ZERO
                        || n.kind != "plane" && (0.01..=10000.).contains(mass))
                    && velocity.length() <= 60.
                    && spin.length() <= 1440.
                    && (0.0..=1.).contains(bounce)
                    && (0.0..=1.).contains(friction)
            }
            Self::Cloth {
                cols,
                rows,
                pins,
                stiffness,
                wind,
            } => {
                n.kind == "plane"
                    && (2..=40).contains(cols)
                    && (2..=40).contains(rows)
                    && pins.len() <= 128
                    && pins.iter().all(|&i| i < (cols + 1) * (rows + 1))
                    && (0.01..=1.).contains(stiffness)
                    && wind.length() <= 60.
                    && size.min_element() >= 0.05
                    && size.max_element() <= 100.
            }
            Self::Particles {
                velocity,
                spread,
                rate,
                capacity,
                radius,
                life,
                ..
            } => {
                n.kind == "sphere"
                    && velocity.length() <= 60.
                    && (0.0..=30.).contains(spread)
                    && (1.0..=2000.).contains(rate)
                    && (1..=2048).contains(capacity)
                    && (0.002..=1.).contains(radius)
                    && (0.05..=10.).contains(life)
            }
        };
        if !valid {
            return Err("INVALID_PHYSICS check shape, ranges, pins and static velocities".into());
        }
        Ok(())
    }
    pub fn cost(&self) -> usize {
        192 + match self {
            Self::Cloth { pins, .. } => pins.len() * 8,
            _ => 0,
        }
    }
}
pub fn limits(nodes: &Nodes) -> Result<()> {
    let (mut b, mut c, mut p, mut objects) = (0, 0, 0, 0);
    for n in nodes.values() {
        if let Some(s) = n.physics.as_deref() {
            objects += 1;
            s.check(n)?;
            match s {
                Physics::Rigid { .. } => b += 1,
                Physics::Cloth { cols, rows, .. } => c += (cols + 1) * (rows + 1),
                Physics::Particles { capacity, .. } => p += capacity,
            }
        }
    }
    if objects > 128 || b > 96 || c > 3200 || p > 4096 || b * (c * 5 + p) > 160000 {
        return Err("PHYSICS_LIMIT reduce bodies, cloth resolution or particles".into());
    }
    Ok(())
}
pub struct World {
    bodies: Vec<Body>,
    order: Vec<usize>,
    fabrics: Vec<Fabric>,
    sprays: Vec<Spray>,
    pub frame: u32,
    pub contacts: usize,
}
impl World {
    pub fn new(nodes: &Nodes) -> Result<Self> {
        limits(nodes)?;
        let mut w = Self {
            bodies: vec![],
            order: vec![],
            fabrics: vec![],
            sprays: vec![],
            frame: 1,
            contacts: 0,
        };
        for (&id, n) in nodes {
            let Some(s) = n.physics.as_deref() else {
                continue;
            };
            match *s {
                Physics::Rigid {
                    mass,
                    velocity,
                    spin,
                    bounce,
                    friction,
                } => w
                    .bodies
                    .push(Body::new(id, n, mass, velocity, spin, bounce, friction)),
                Physics::Cloth {
                    cols,
                    rows,
                    ref pins,
                    stiffness,
                    wind,
                } => w
                    .fabrics
                    .push(Fabric::new(id, n, cols, rows, pins, stiffness, wind)),
                Physics::Particles { .. } => w.sprays.push(Spray::new(id, n, s)),
            }
        }
        w.order = (0..w.bodies.len()).collect();
        Ok(w)
    }
    pub fn seek(&mut self, nodes: &Nodes, f: u32) -> Result<()> {
        if !(1..=END).contains(&f) {
            return Err("INVALID_FRAME physics uses 1 to 300".into());
        }
        if f < self.frame {
            *self = Self::new(nodes)?;
        }
        while self.frame < f {
            self.contacts = 0;
            for sub in 0..4 {
                let t = ((self.frame - 1) * 4 + sub) as f64 * DT;
                self.contacts += contact::step(&mut self.bodies, &mut self.order);
                for cloth in &mut self.fabrics {
                    cloth.step(&self.bodies, t)
                }
                for particles in &mut self.sprays {
                    particles.step(&self.bodies)
                }
            }
            self.frame += 1;
            if self.bodies.iter().any(|b| {
                !b.p.is_finite()
                    || !b.q.is_finite()
                    || b.v.length() > 500.
                    || b.w.length() > 5000.
                    || b.p.abs().max_element() > 1e6
            }) {
                return Err("PHYSICS_UNSTABLE reduce speed or initial overlap".into());
            }
        }
        Ok(())
    }
    pub fn stats(&self) -> V {
        json!({"frame":self.frame,"contacts":self.contacts,"rigid":self.bodies.len(),"cloth_points":self.fabrics.iter().map(|c|c.p.len()).sum::<usize>(),"particles":self.sprays.iter().map(|s|s.live.len()).sum::<usize>()})
    }
    pub fn inspect(&self, id: u64) -> Result<V> {
        if let Some(b) = self.bodies.iter().find(|b| b.id == id) {
            return Ok(json!({"position_m":b.p,"rotation_xyzw":b.q,"velocity":b.v,"spin_rad":b.w}));
        }
        if let Some(c) = self.fabrics.iter().find(|c| c.id == id) {
            return Ok(json!({"points":c.p}));
        }
        if let Some(s) = self.sprays.iter().find(|s| s.id == id) {
            return Ok(
                json!({"alive":s.live.len(),"positions":s.live.iter().take(128).map(|a|a.p).collect::<Vec<_>>()}),
            );
        }
        Err("INVALID_PHYSICS select a simulated object".into())
    }
    pub fn snapshot(&self, nodes: &Nodes) -> Result<Vec<(u64, Node)>> {
        let mut frames = vec![];
        for b in &self.bodies {
            if b.inv == 0. {
                continue;
            }
            let mut n = (*nodes[&b.id]).clone();
            n.pos = b.p;
            n.rot = b.q;
            n.physics = None;
            frames.push((b.id, n));
        }
        for (id, g) in self
            .fabrics
            .iter()
            .map(|c| (c.id, c.geometry()))
            .chain(self.sprays.iter().map(|s| (s.id, s.geometry())))
        {
            g.validate()?;
            let mut n = (*nodes[&id]).clone();
            n.physics = None;
            n.kind = "mesh".into();
            n.gid = Some(u64::MAX - 1 - frames.len() as u64);
            n.geo = Some(Arc::new(g));
            n.pos = D::ZERO;
            n.rot = Q::IDENTITY;
            n.scale = D::ONE;
            frames.push((id, n));
        }
        Ok(frames)
    }
    pub fn bake(nodes: &Nodes, frame: u32, motion: bool) -> Result<Vec<(u64, Node)>> {
        let mut world = Self::new(nodes)?;
        if !(1..=END).contains(&frame) || motion && frame < 2 {
            return Err("INVALID_FRAME choose 1 to 300 or at least two frames for motion".into());
        }
        let dynamic = world.bodies.iter().filter(|b| b.inv > 0.).count();
        if motion && dynamic * frame as usize * 2 > 16384 {
            return Err("PHYSICS_LIMIT shorten the bake".into());
        }
        let mut clips = std::collections::BTreeMap::new();
        if motion {
            for f in 1..=frame {
                world.seek(nodes, f)?;
                for b in world.bodies.iter().filter(|b| b.inv > 0.) {
                    let c = clips.entry(b.id).or_insert_with(|| Clip {
                        fps: FPS,
                        end: frame,
                        tracks: [Channel::Position, Channel::Rotation]
                            .into_iter()
                            .map(|channel| Track {
                                channel,
                                bone: None,
                                keys: vec![],
                            })
                            .collect(),
                        ..Default::default()
                    });
                    let (z, y, x) = b.q.to_euler(EulerRot::ZYX);
                    for (i, mut value) in [b.p, D::new(x, y, z) * 180. / std::f64::consts::PI]
                        .into_iter()
                        .enumerate()
                    {
                        let keys = &mut c.tracks[i].keys;
                        if let (1, Some(last)) = (i, keys.last()) {
                            value -= ((value - last.value) / 360.).round() * 360.;
                        }
                        keys.push(Key {
                            frame: f,
                            value,
                            ease: Ease::Linear,
                            incoming: None,
                            outgoing: None,
                        });
                    }
                }
            }
        } else {
            world.seek(nodes, frame)?;
        }
        let mut frames = world.snapshot(nodes)?;
        if frames.is_empty() {
            return Err("INVALID_PHYSICS add a dynamic object first".into());
        }
        for (id, n) in &mut frames {
            n.clip = clips.remove(id).map(Arc::new);
        }
        Ok(frames)
    }
}

pub fn frame(x: &V) -> Result<u32> {
    x.as_u64()
        .filter(|&f| (1..=END as u64).contains(&f))
        .map(|f| f as u32)
        .ok_or_else(|| "INVALID_FRAME physics uses integer frames 1 to 300".into())
}
