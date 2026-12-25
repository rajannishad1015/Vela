// Bind in mesh-local metres. The immutable rest resource is shared by poses.
// The worker can solve and skin a temporary drag without changing scene state.
use crate::{
    geometry::Geometry,
    scene::{good, vector, Result},
};
use glam::{DQuat as Q, DVec3 as D, EulerRot};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as V};
use std::{collections::BTreeSet, sync::Arc};
mod ik;
mod weights;
pub use ik::Goal;
pub use weights::Influence;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bone {
    pub name: String,
    pub parent: Option<usize>,
    pub head_m: D,
    pub tail_m: D,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rig {
    pub bones: Vec<Bone>,
    pub rotations: Vec<Q>,
    pub goals: Vec<Goal>,
    pub weights: Arc<Vec<Influence>>,
}
#[derive(Debug, Clone)]
pub struct Binding {
    pub rest: Arc<Geometry>,
    pub data: Rig,
}
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Joint {
    pub head: D,
    pub tail: D,
    pub rotation: Q,
}
fn check(ok: bool, reason: &str) -> Result<()> {
    if !ok {
        return Err(format!("INVALID_RIG {reason}"));
    }
    Ok(())
}
fn charge(work: &mut usize, n: usize) -> Result<()> {
    *work = work
        .checked_sub(n)
        .ok_or("RIG_LIMIT split the batch or simplify geometry")?;
    Ok(())
}
fn valid(p: D) -> bool {
    p.is_finite() && p.abs().max_element() <= 1e6
}
impl Rig {
    fn structure(&self) -> Result<()> {
        let n = self.bones.len();
        check(
            (1..=64).contains(&n) && self.rotations.len() == n && self.goals.len() <= n,
            "1 to 64 bones, one rotation per bone",
        )?;
        let mut names = BTreeSet::new();
        for (i, b) in self.bones.iter().enumerate() {
            check(
                good(&b.name) && b.name.len() <= 63 && names.insert(&b.name),
                "unique bone names up to 63 bytes",
            )?;
            check(b.parent.is_none_or(|k| k < i), "parent must precede child")?;
            check(
                valid(b.head_m) && valid(b.tail_m) && b.head_m.distance(b.tail_m) >= 1e-5,
                "bone endpoints or length",
            )?;
            let q = self.rotations[i];
            check(
                q.is_finite() && (q.length() - 1.).abs() < 1e-8,
                "unit rotation required",
            )?;
        }
        Ok(())
    }
    pub fn joints(&self) -> Result<Vec<Joint>> {
        self.structure()?;
        let mut local = self.rotations.clone();
        let mut joints = self.fk(&local);
        let mut busy = BTreeSet::new();
        let mut chains = Vec::new();
        for goal in &self.goals {
            let chain = goal.chain(&self.bones)?;
            check(chain.iter().all(|&i| busy.insert(i)), "IK chains overlap")?;
            chains.push((chain, goal));
        }
        chains.sort_by_key(|(ids, _)| ids[0]);
        for (chain, goal) in chains {
            goal.solve(&chain, &self.bones, &mut local, &mut joints);
            joints = self.fk(&local);
        }
        check(
            joints
                .iter()
                .all(|j| valid(j.head) && valid(j.tail) && j.rotation.is_finite()),
            "invalid solved pose",
        )?;
        Ok(joints)
    }
    fn fk(&self, q: &[Q]) -> Vec<Joint> {
        let mut out: Vec<Joint> = Vec::with_capacity(q.len());
        for (i, b) in self.bones.iter().enumerate() {
            let (head, r) = if let Some(k) = b.parent {
                let p = out[k];
                (
                    p.head + p.rotation * (b.head_m - self.bones[k].head_m),
                    p.rotation * q[i],
                )
            } else {
                (b.head_m, q[i])
            };
            let rotation = r.normalize();
            out.push(Joint {
                head,
                tail: head + rotation * (b.tail_m - b.head_m),
                rotation,
            });
        }
        out
    }
    pub fn set_goal(&mut self, goal: Goal) {
        self.goals.retain(|g| g.bone != goal.bone);
        self.goals.push(goal);
    }
    pub fn deform(&self, rest: &[D]) -> Result<Vec<D>> {
        check(rest.len() == self.weights.len(), "skin vertex count")?;
        let joints = self.joints()?;
        let transforms: Vec<_> = self
            .bones
            .iter()
            .zip(joints)
            .map(|(b, j)| (j.rotation, j.head - j.rotation * b.head_m))
            .collect();
        let mut out = Vec::with_capacity(rest.len());
        for (&p, w) in rest.iter().zip(self.weights.iter()) {
            w.validate(transforms.len())?;
            let mut q = p;
            for (&k, &a) in w.joints.iter().zip(&w.weights) {
                if a != 0 {
                    let (r, t) = transforms[k as usize];
                    q += (r * p + t - p) * (a as f64 / 255.);
                }
            }
            out.push(q);
        }
        Ok(out)
    }
    pub fn inspect(&self, start: usize) -> Result<V> {
        let joints = self.joints()?;
        let errors: Vec<_> = self
            .goals
            .iter()
            .map(|g| joints[g.bone].tail.distance(g.target_m))
            .collect();
        let start = start.min(self.weights.len());
        Ok(
            json!({"bones":self.bones,"rotations_xyzw":self.rotations,"posed":joints,"ik":self.goals,"error_m":errors,"vertices":self.weights.len(),"start":start,"weights":&self.weights[start..(start+32).min(self.weights.len())]}),
        )
    }
}
impl Binding {
    pub fn bytes(&self) -> usize {
        self.rest.bytes()
            + self.data.weights.len() * 8
            + self.data.bones.len() * 320
            + self.data.goals.len() * 80
            + 160
    }
    fn bind_mesh(&self) -> crate::geometry::Mesh {
        let mut m = self.rest.build();
        // The primitive sphere includes two unused corners at the pole UV seam.
        if self.rest.kind == "sphere" {
            m.p.pop();
            m.uv.pop();
            m.p.remove(0);
            m.uv.remove(0);
            for i in &mut m.i {
                *i -= 1
            }
        }
        m.n.clear();
        m
    }
    pub fn positions(&self) -> Vec<D> {
        if self.rest.kind == "mesh" {
            self.rest.vertices.clone()
        } else {
            self.bind_mesh()
                .p
                .into_iter()
                .map(|p| p * self.rest.size)
                .collect()
        }
    }
    pub fn evaluate(self, work: &mut usize) -> Result<Geometry> {
        let rest = &self.rest;
        check(
            rest.rig.is_none() && rest.triangles() <= 100_000,
            "source exceeds 100000 triangles",
        )?;
        charge(
            work,
            rest.triangles() * 2 + self.data.weights.len() * 6 + 256,
        )?;
        let (p, indices, uvs) = if rest.kind == "mesh" && rest.profile.is_none() {
            (
                rest.vertices.clone(),
                rest.indices.clone(),
                rest.uvs.clone(),
            )
        } else {
            let m = self.bind_mesh();
            (m.p.into_iter().map(|x| x * rest.size).collect(), m.i, m.uv)
        };
        check(p.len() <= 65536, "maximum 65536 skin vertices")?;
        let vertices = self.data.deform(&p)?;
        let g = Geometry {
            kind: "mesh".into(),
            size: D::ONE,
            segments: 0,
            rings: 0,
            vertices,
            indices,
            uvs,
            profile: None,
            recipe: None,
            rig: Some(Arc::new(self)),
        };
        g.validate()?;
        Ok(g)
    }
}
pub(crate) fn edit(src: &Arc<Geometry>, v: &V, work: &mut usize) -> Result<Arc<Geometry>> {
    let op = v["op"].as_str().unwrap_or_default();
    let mut b = if op == "armature" {
        if v.get("replace").is_some_and(|x| !x.is_boolean()) {
            return Err("INVALID_RIG replace boolean".into());
        }
        if src.rig.is_some() && v["replace"] != true {
            return Err("RIG_CONFLICT use replace=true to rebind".into());
        }
        let bones: Vec<Bone> =
            serde_json::from_value(v["bones"].clone()).map_err(|_| "INVALID_RIG bone list")?;
        let data = Rig {
            rotations: vec![Q::IDENTITY; bones.len()],
            bones,
            weights: Default::default(),
            goals: vec![],
        };
        data.structure()?;
        Binding {
            rest: src
                .rig
                .as_ref()
                .map_or_else(|| src.clone(), |r| r.rest.clone()),
            data,
        }
    } else {
        src.rig
            .as_deref()
            .ok_or("MISSING_RIG bind an armature first")?
            .clone()
    };
    let index = || {
        v["bone"]
            .as_u64()
            .map(|k| k as usize)
            .filter(|&k| k < b.data.bones.len())
            .ok_or("INVALID_RIG bone index")
    };
    match op {
        "armature" | "auto_weights" => b.auto(v, work)?,
        "unbind" => return Ok(b.rest),
        "reset_pose" => {
            b.data.goals.clear();
            b.data.rotations.fill(Q::IDENTITY)
        }
        "pose_bone" => {
            let k = index()?;
            let [x, y, z] = vector(v, "rotation_deg", false)?.map(f64::to_radians);
            b.data.rotations[k] = Q::from_euler(EulerRot::XYZ, x, y, z);
        }
        "ik" => b.data.set_goal(Goal {
            bone: index()?,
            length: v["length"].as_u64().ok_or("INVALID_RIG IK length")? as usize,
            target_m: vector(v, "target_m", false)?.into(),
            pole_m: if v.get("pole_m").is_some() {
                Some(vector(v, "pole_m", false)?.into())
            } else {
                None
            },
        }),
        "clear_ik" => {
            let k = index()?;
            let goal = b
                .data
                .goals
                .iter()
                .find(|g| g.bone == k)
                .ok_or("INVALID_RIG missing target")?;
            let joints = b.data.joints()?;
            for i in goal.chain(&b.data.bones)? {
                let parent = b.data.bones[i]
                    .parent
                    .map_or(Q::IDENTITY, |a| joints[a].rotation);
                b.data.rotations[i] = parent.inverse() * joints[i].rotation;
            }
            b.data.goals.retain(|g| g.bone != k);
        }
        "weight_paint" => {
            let k = index()?;
            b.data.paint(k, v)?;
        }
        _ => return Err("UNKNOWN_OP rig operation".into()),
    }
    Ok(Arc::new(b.evaluate(work)?))
}
