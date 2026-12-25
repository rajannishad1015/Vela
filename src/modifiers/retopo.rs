// Density from axis-projected surface area. Surface nets generate one face
// per crossing. Restore the four corners before publishing an editable cage.
use super::*;
use crate::transfer::Tree;
use detail::charge;
impl Cage {
    pub(super) fn remesh_quads(
        &mut self,
        target: Option<usize>,
        edge: f64,
        work: &mut usize,
    ) -> Result<()> {
        self.edges(true)?;
        self.ready()?;
        charge(work, self.f.len() * 6)?;
        let h = if let Some(count) = target {
            ensure((24..=16000).contains(&count), "target_faces 24 to 16000")?;
            let area = self
                .f
                .iter()
                .map(|f| {
                    let a = self.v[f[0]];
                    (self.v[f[1]] - a)
                        .cross(self.v[f[2]] - a)
                        .abs()
                        .element_sum()
                        * 0.5
                })
                .sum::<f64>();
            (area / count as f64).sqrt()
        } else {
            edge
        };
        let idx: Vec<_> = self.f.iter().flatten().map(|&i| i as u32).collect();
        let source = self.v.clone();
        self.voxel_remesh(h, 2, work)?;
        limit(self.f.len() <= 40000 && self.v.len() <= 16384)?;
        self.f = self
            .f
            .chunks_exact(2)
            .map(|pair| {
                let (a, b) = (&pair[0], &pair[1]);
                vec![a[0], a[1], a[2], b[2]]
            })
            .collect();
        self.edges(true)?;
        charge(work, self.f.len() * 32)?;
        let tree = Tree::new(&source, &idx)?;
        let mut incident = vec![Vec::new(); self.v.len()];
        for (i, f) in self.f.iter().enumerate() {
            for &k in f {
                incident[k].push(i)
            }
        }
        // Relax along the quad network without bias from triangulation diagonals.
        for _ in 0..2 {
            let mut sum = vec![D::ZERO; self.v.len()];
            for f in &self.f {
                for j in 0..4 {
                    sum[f[j]] += self.v[f[(j + 1) % 4]]
                }
            }
            for (k, p) in self.v.iter_mut().enumerate() {
                *p = p.lerp(sum[k] / incident[k].len() as f64, 0.38);
            }
        }
        let normals: Vec<_> = self
            .f
            .iter()
            .map(|f| normal(&self.points(f)))
            .collect::<Result<_>>()?;
        // Backtrack locally at creases. Require strictly convex projected rings.
        let valid = |v: &[D], i: usize| {
            let f = &self.f[i];
            (0..4).all(|j| {
                let a = v[f[j]];
                let b = v[f[(j + 1) % 4]];
                let c = v[f[(j + 2) % 4]];
                (b - a).cross(c - b).dot(normals[i]) > 1e-11f64.max(h * h * 0.001)
            })
        };
        for (k, faces) in incident.iter().enumerate() {
            let p = self.v[k];
            if let Some(q) = tree.nearest(p, &source, 2. * h, work)? {
                for t in [1., 0.5, 0.25, 0.125] {
                    self.v[k] = p.lerp(q, t);
                    if faces.iter().all(|&i| valid(&self.v, i)) {
                        break;
                    }
                    self.v[k] = p;
                }
            }
        }
        ensure(
            (0..self.f.len()).all(|i| valid(&self.v, i)),
            "folded quad, change target or edge size",
        )
    }
    pub(super) fn optimize_mesh(&mut self, work: &mut usize) -> Result<()> {
        use std::collections::VecDeque;
        let count: usize = self.f.iter().map(Vec::len).sum();
        charge(work, count * 4)?;
        let mut links = vec![vec![]; self.v.len()];
        for (i, f) in self.f.iter().enumerate() {
            for &k in f {
                links[k].push(i)
            }
        }
        let mut queue = VecDeque::new();
        let mut seen = vec![false; self.f.len()];
        let mut order = Vec::with_capacity(self.f.len());
        for seed in 0..self.f.len() {
            if seen[seed] {
                continue;
            }
            queue.push_back(seed);
            seen[seed] = true;
            while let Some(i) = queue.pop_front() {
                order.push(i);
                for &k in &self.f[i] {
                    for j in links[k].drain(..) {
                        if !seen[j] {
                            seen[j] = true;
                            queue.push_back(j)
                        }
                    }
                }
            }
        }
        // Never regress simulated 16-slot post-transform cache locality.
        if misses(&self.f, order.iter().copied()) < misses(&self.f, 0..self.f.len()) {
            self.f = order
                .into_iter()
                .map(|i| std::mem::take(&mut self.f[i]))
                .collect();
        }
        self.compact();
        Ok(())
    }
}
fn misses(f: &[Face], order: impl Iterator<Item = usize>) -> usize {
    let mut cache = Vec::with_capacity(16);
    let mut total = 0;
    for i in order {
        for j in 1..f[i].len() - 1 {
            for k in [f[i][0], f[i][j], f[i][j + 1]] {
                if let Some(a) = cache.iter().position(|&x| x == k) {
                    cache.remove(a);
                } else {
                    total += 1;
                    if cache.len() == 16 {
                        cache.remove(0);
                    }
                }
                cache.push(k);
            }
        }
    }
    total
}
