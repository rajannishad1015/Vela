use super::*;
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Goal {
    pub bone: usize,
    pub length: usize,
    pub target_m: D,
    pub pole_m: Option<D>,
}
fn unit(v: D, fallback: D) -> D {
    v.try_normalize().unwrap_or(fallback)
}
impl Goal {
    pub(super) fn chain(&self, bones: &[Bone]) -> Result<Vec<usize>> {
        check(
            self.bone < bones.len()
                && (1..=16).contains(&self.length)
                && valid(self.target_m)
                && self.pole_m.is_none_or(valid),
            "IK target, bone or length",
        )?;
        let mut ids = vec![self.bone];
        let mut k = self.bone;
        while ids.len() < self.length {
            let p = bones[k]
                .parent
                .ok_or("INVALID_RIG chain extends beyond root")?;
            check(
                bones[p].tail_m.distance(bones[k].head_m) < 1e-7,
                "IK requires connected joints",
            )?;
            ids.push(p);
            k = p;
        }
        ids.reverse();
        Ok(ids)
    }
    pub(super) fn solve(
        &self,
        ids: &[usize],
        bones: &[Bone],
        local: &mut [Q],
        joints: &mut [Joint],
    ) {
        let root = joints[ids[0]].head;
        let mut p = vec![root];
        let mut lengths = vec![];
        for &i in ids {
            p.push(joints[i].tail);
            lengths.push(bones[i].tail_m.distance(bones[i].head_m))
        }
        let n = ids.len();
        let span = lengths.iter().sum::<f64>();
        let d = self.target_m.distance(root);
        let axis = unit(self.target_m - root, unit(p[n] - root, D::Z));
        let proj = |x: D| x - axis * axis.dot(x);
        let hint = proj(self.pole_m.unwrap_or(p[1]) - root);
        let side = if hint.length_squared() > 1e-18 {
            hint.normalize()
        } else {
            unit(proj(D::X), D::Y)
        };
        if n == 1 || d >= span {
            for i in 0..n {
                p[i + 1] = p[i] + axis * lengths[i]
            }
        } else if n == 2 {
            // Cosine rule with an explicit bend plane. Clamp both reach limits.
            let (a, b) = (lengths[0], lengths[1]);
            let x = d.max((a - b).abs());
            let along = if x < 1e-12 {
                0.
            } else {
                0.5 * (x + (a - b) * (a + b) / x)
            };
            p[1] = root + axis * along + side * (a * a - along * along).max(0.).sqrt();
            p[2] = root + axis * x;
        } else {
            // FABRIK. Seed an arc for straight chains and retain the best iterate.
            if self.pole_m.is_some() || p[1..n].iter().all(|&v| proj(v - root).length() < 1e-8) {
                for (i, x) in p.iter_mut().enumerate().take(n).skip(1) {
                    let f = i as f64 / n as f64;
                    *x = root.lerp(self.target_m, f)
                        + side * (f * std::f64::consts::PI).sin() * span * 0.25;
                }
            }
            let mut best = p.clone();
            let mut err = f64::INFINITY;
            for _ in 0..32 {
                p[n] = self.target_m;
                for i in (0..n).rev() {
                    p[i] = p[i + 1] + unit(p[i] - p[i + 1], -axis) * lengths[i]
                }
                p[0] = root;
                for i in 0..n {
                    p[i + 1] = p[i] + unit(p[i + 1] - p[i], axis) * lengths[i]
                }
                let e = p[n].distance_squared(self.target_m);
                if e < err {
                    best.copy_from_slice(&p);
                    err = e
                }
                if e < 1e-14 * span * span {
                    break;
                }
            }
            p = best;
        }
        for (j, &i) in ids.iter().enumerate() {
            let old = joints[i];
            let from = (old.tail - old.head).normalize();
            let to = unit(p[j + 1] - p[j], from);
            // Use atan2 near full extension so tiny corrections do not snap to zero.
            let cross = from.cross(to);
            let angle = cross.length().atan2(from.dot(to));
            let axis = unit(cross, from.any_orthonormal_vector());
            let r = (Q::from_axis_angle(axis, angle) * old.rotation).normalize();
            let parent = bones[i].parent.map_or(Q::IDENTITY, |k| joints[k].rotation);
            local[i] = (parent.inverse() * r).normalize();
            joints[i].rotation = r;
        }
    }
}
