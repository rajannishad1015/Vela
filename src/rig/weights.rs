use super::*;
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Influence {
    pub joints: [u8; 4],
    pub weights: [u8; 4],
}
impl Influence {
    pub fn get(&self, k: usize) -> u8 {
        (0..4)
            .find(|&i| self.joints[i] as usize == k && self.weights[i] != 0)
            .map_or(0, |i| self.weights[i])
    }
    pub(super) fn validate(&self, n: usize) -> Result<()> {
        let mut seen = 0u64;
        let mut sum = 0;
        for (&j, &a) in self.joints.iter().zip(&self.weights) {
            check((j as usize) < n, "joint out of range")?;
            if a > 0 {
                check(seen & (1u64 << j) == 0, "repeated joint")?;
                seen |= 1u64 << j;
            }
            sum += a as usize;
        }
        check(sum == 255, "weights must sum to 255")
    }
    // Quantize by largest remainder so normalized bytes always sum to 255.
    fn pack(values: &[f64], reserve: Option<(usize, u8)>) -> Self {
        let mut result = Self::default();
        let mut offset = 0;
        let mut total = 255;
        if let Some((k, a)) = reserve {
            if a > 0 {
                result.joints[0] = k as u8;
                result.weights[0] = a;
                offset = 1;
                total -= a;
            }
        }
        if total == 0 {
            return result;
        }
        let mut best = [(0., 0u8); 4];
        for (i, &x) in values.iter().enumerate() {
            if reserve.is_some_and(|(k, _)| k == i) {
                continue;
            }
            let mut item = (x, i as u8);
            for a in &mut best[offset..] {
                if item.0 > a.0 {
                    std::mem::swap(a, &mut item)
                }
            }
        }
        let sum = best.iter().map(|v| v.0).sum::<f64>();
        if sum == 0. {
            if values.len() == 1 {
                result.weights[0] = 255
            } else {
                result.joints[offset] = u8::from(reserve.is_some_and(|(k, _)| k == 0));
                result.weights[offset] = total
            }
            return result;
        }
        let mut remaining = total;
        for i in offset..4 {
            let f = best[i].0 / sum * total as f64;
            result.joints[i] = best[i].1;
            result.weights[i] = f as u8;
            remaining -= result.weights[i];
            best[i].0 = f.fract();
        }
        for _ in 0..remaining {
            let i = (offset..4)
                .max_by(|&a, &b| best[a].0.total_cmp(&best[b].0))
                .unwrap();
            result.weights[i] += 1;
            best[i].0 = -1.;
        }
        for i in 0..4 {
            if result.weights[i] == 0 {
                result.joints[i] = 0
            }
        }
        result
    }
}
impl Binding {
    pub(super) fn auto(&mut self, v: &V, work: &mut usize) -> Result<()> {
        let smooth = v
            .get("smooth")
            .map_or(Some(1), V::as_u64)
            .filter(|&s| s <= 4)
            .ok_or("INVALID_RIG smooth 0 to 4")? as usize;
        check(self.rest.triangles() <= 100000, "too many triangles")?;
        let m = self.bind_mesh();
        let bones = &self.data.bones;
        let n = bones.len();
        check(m.p.len() <= 65536, "too many vertices")?;
        charge(work, n * (m.p.len() * (1 + smooth) + m.i.len() * smooth))?;
        let mut values = vec![0f32; n * m.p.len()];
        for (&p, row) in m.p.iter().zip(values.chunks_mut(n)) {
            let p = p * self.rest.size;
            let mut total = 0.;
            for (b, x) in bones.iter().zip(row.iter_mut()) {
                let d = b.tail_m - b.head_m;
                let h = d.length_squared();
                let near = b.head_m + d * ((p - b.head_m).dot(d) / h).clamp(0., 1.);
                *x = (1. / (near.distance_squared(p) + 0.035 * h).powi(2)) as f32;
                total += *x;
            }
            for x in row {
                *x /= total
            }
        }
        let mut degree = vec![0usize; m.p.len()];
        for &i in &m.i {
            degree[i as usize] += 2
        }
        for _ in 0..smooth {
            let mut next = vec![0f32; values.len()];
            for t in m.i.chunks_exact(3) {
                for j in 0..3 {
                    let [a, b, c] = [0, 1, 2].map(|k| t[(j + k) % 3] as usize * n);
                    for k in 0..n {
                        next[a + k] += values[b + k] + values[c + k]
                    }
                }
            }
            for (i, x) in values.iter_mut().enumerate() {
                *x = (*x + next[i] / degree[i / n].max(1) as f32) * 0.5;
            }
        }
        // Keep seam duplicates together even where vertex neighborhoods differ.
        let mut seams = std::collections::HashMap::new();
        for (i, &p) in m.p.iter().enumerate() {
            let key = (p * 1e9).round().as_i64vec3().to_array();
            let j = *seams.entry(key).or_insert(i);
            if j != i {
                values.copy_within(j * n..j * n + n, i * n)
            }
        }
        let mut row = [0.; 64];
        self.data.weights = Arc::new(
            values
                .chunks_exact(n)
                .map(|v| {
                    for (a, &b) in row.iter_mut().zip(v) {
                        *a = b as f64
                    }
                    Influence::pack(&row[..n], None)
                })
                .collect(),
        );
        Ok(())
    }
}
impl Rig {
    pub(super) fn paint(&mut self, k: usize, v: &V) -> Result<()> {
        let ids: Vec<usize> =
            serde_json::from_value(v["vertices"].clone()).map_err(|_| "INVALID_RIG vertex list")?;
        let factor = |key: &str| {
            v[key]
                .as_f64()
                .filter(|x| (0.0..=1.).contains(x))
                .ok_or("INVALID_RIG weight or strength")
        };
        let weight = factor("weight")?;
        let strength = if v.get("strength").is_some() {
            factor("strength")?
        } else {
            1.
        };
        check(
            (1..=8192).contains(&ids.len())
                && ids.iter().copied().collect::<BTreeSet<_>>().len() == ids.len(),
            "1 to 8192 distinct vertices",
        )?;
        if strength == 0. {
            check(ids.iter().all(|i| *i < self.weights.len()), "vertex index")?;
            return Ok(());
        }
        let list = Arc::make_mut(&mut self.weights);
        for i in ids {
            let a = list.get_mut(i).ok_or("INVALID_RIG vertex index")?;
            let mut row = [0.; 64];
            for j in 0..4 {
                row[a.joints[j] as usize] += a.weights[j] as f64
            }
            let amount = (row[k] * (1. - strength) + 255. * weight * strength).round() as u8;
            if amount == a.get(k) {
                continue;
            }
            // For a rigid vertex being erased, hand residual weight to the
            // adjacent parent or child first, falling back to another root.
            if row[k] == 255. && self.bones.len() > 1 {
                if let Some(j) = self.bones[k]
                    .parent
                    .or_else(|| self.bones.iter().position(|b| b.parent == Some(k)))
                {
                    row[j] = 1.;
                }
            }
            *a = Influence::pack(&row[..self.bones.len()], Some((k, amount)));
        }
        Ok(())
    }
}
