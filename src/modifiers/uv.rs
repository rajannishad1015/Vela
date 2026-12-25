// Hinge unfolding on developable patches. Keep corner UVs separate from the cage.
use super::*;
use glam::DVec2 as P;
use std::collections::VecDeque;
fn charge(work: &mut usize, n: usize) -> Result<()> {
    *work = work.checked_sub(n).ok_or("MODIFIER_LIMIT UV work budget")?;
    Ok(())
}
fn bounds(points: impl Iterator<Item = P>) -> (P, P) {
    points.fold(
        (P::splat(f64::INFINITY), P::splat(f64::NEG_INFINITY)),
        |(lo, hi), p| (lo.min(p), hi.max(p)),
    )
}
fn separated(a: &[P], b: &[P]) -> bool {
    a.iter().enumerate().any(|(i, &p)| {
        let d = a[(i + 1) % a.len()] - p;
        b.iter().all(|&q| d.perp_dot(q - p) <= 1e-8 * d.length())
    })
}
impl Cage {
    pub(super) fn marks(
        &mut self,
        edges: &[[usize; 2]],
        clear: bool,
        work: &mut usize,
    ) -> Result<()> {
        limit(edges.len() <= 16384)?;
        charge(
            work,
            self.f.iter().map(Vec::len).sum::<usize>() + edges.len(),
        )?;
        let table = self.edges(false)?;
        ensure(!edges.is_empty() || clear, "choose seam edges")?;
        if edges.is_empty() {
            self.seams.clear()
        }
        for &[a, b] in edges {
            let e = key(a, b);
            ensure(table.contains_key(&e), "invalid seam edge")?;
            if clear {
                self.seams.remove(&e);
            } else {
                self.seams.insert(e);
            }
        }
        Ok(())
    }
    fn place(&self, i: usize, a: usize, b: usize, start: P, end: P) -> Result<Vec<P>> {
        let points = self.points(&self.f[i]);
        let u = (self.v[b] - self.v[a]).normalize();
        let v = normal(&points)?.cross(u);
        let x = (end - start).normalize();
        let y = P::new(-x.y, x.x);
        let mut out = Vec::with_capacity(points.len());
        for p in points {
            let q = p - self.v[a];
            ensure(
                (q - u * q.dot(u) - v * q.dot(v)).length() < 1e-6 * q.length().max(1.),
                "unfold needs planar faces",
            )?;
            out.push(start + x * q.dot(u) + y * q.dot(v))
        }
        Ok(out)
    }
    pub(super) fn unfold(&mut self, padding: f64, work: &mut usize) -> Result<()> {
        let n = self.f.len();
        limit(n <= 20000 && self.f.iter().map(Vec::len).sum::<usize>() <= 80000)?;
        let mut links = vec![vec![]; n];
        for (e, h) in self.edges(false)? {
            if let Some(r) = h.right.filter(|_| !self.seams.contains(&e)) {
                links[h.left].push((r, h.a, h.b));
                links[r].push((h.left, h.b, h.a));
            }
        }
        let mut out = vec![vec![]; n];
        self.groups = vec![0; n];
        let mut group = 0;
        for seed in 0..n {
            if !out[seed].is_empty() {
                continue;
            }
            let f = &self.f[seed];
            out[seed] = self.place(seed, f[0], f[1], P::ZERO, P::X)?;
            let mut todo = VecDeque::from([seed]);
            while let Some(i) = todo.pop_front() {
                self.groups[i] = group;
                for &(j, a, b) in &links[i] {
                    charge(work, self.f[i].len() + self.f[j].len() * 3)?;
                    let at = |i: usize, a: usize| {
                        out[i][self.f[i].iter().position(|&k| k == a).unwrap()]
                    };
                    let (x, y) = (at(i, a), at(i, b));
                    if out[j].is_empty() {
                        out[j] = self.place(j, a, b, x, y)?;
                        todo.push_back(j)
                    } else {
                        let tol = x.distance(y).max(1e-5) * 1e-5;
                        if x.distance(at(j, a)) > tol || y.distance(at(j, b)) > tol {
                            return Err(
                                "UV_CONFLICT closed or curved patch, mark more seams".into()
                            );
                        }
                    }
                }
            }
            group += 1;
        }
        self.uv.clear();
        self.pack(out, padding, work)?;
        self.check_uv(work)
    }
    pub(super) fn pack(
        &mut self,
        points: Vec<Vec<P>>,
        padding: f64,
        work: &mut usize,
    ) -> Result<()> {
        ensure(
            !points.is_empty() && (0.005..=0.24).contains(&padding),
            "unwrap first and check gutter",
        )?;
        charge(work, points.iter().map(Vec::len).sum::<usize>() * 3)?;
        let count = self.groups.iter().max().copied().unwrap() + 1;
        let cols = (count as f64).sqrt().ceil() as usize;
        let mut boxes = vec![(P::splat(f64::INFINITY), P::splat(f64::NEG_INFINITY)); count];
        for (f, &g) in points.iter().zip(&self.groups) {
            let (lo, hi) = bounds(f.iter().copied());
            boxes[g] = (boxes[g].0.min(lo), boxes[g].1.max(hi));
        }
        self.charts.clear();
        for (f, &g) in points.into_iter().zip(&self.groups) {
            let (lo, hi) = boxes[g];
            let cell = P::new((g % cols) as f64, (g / cols) as f64) + P::splat(0.5);
            let scale = (1. - 2. * padding) / (hi - lo).max_element();
            ensure(scale.is_finite(), "zero chart extent")?;
            self.charts.push(
                f.into_iter()
                    .map(|p| {
                        ((cell + (p - (lo + hi) * 0.5) * scale) / cols as f64)
                            .as_vec2()
                            .to_array()
                    })
                    .collect(),
            );
        }
        self.free = false;
        Ok(())
    }
    pub(super) fn points_uv(&self) -> Vec<Vec<P>> {
        self.charts
            .iter()
            .map(|f| f.iter().map(|&p| glam::Vec2::from(p).as_dvec2()).collect())
            .collect()
    }
    fn check_uv(&self, work: &mut usize) -> Result<()> {
        let rings = self.points_uv();
        let mut sorted = Vec::new();
        for (i, f) in rings.iter().enumerate() {
            let (lo, hi) = bounds(f.iter().copied());
            ensure(
                lo.min_element() >= 0. && hi.max_element() <= 1.,
                "UV outside tile",
            )?;
            for k in 0..f.len() {
                ensure(
                    (f[(k + 1) % f.len()] - f[k]).perp_dot(f[(k + 2) % f.len()] - f[k]) >= -1e-10,
                    "flipped or concave UV face",
                )?;
            }
            sorted.push((lo, hi, i));
        }
        sorted.sort_by(|a, b| a.0.x.total_cmp(&b.0.x));
        for (k, &(lo, hi, i)) in sorted.iter().enumerate() {
            for &(l, h, j) in &sorted[k + 1..] {
                if l.x >= hi.x {
                    break;
                }
                charge(work, 1)?;
                if l.y >= hi.y || h.y <= lo.y {
                    continue;
                }
                let (a, b) = (&rings[i], &rings[j]);
                charge(work, 2 * a.len() * b.len())?;
                if !separated(a, b) && !separated(b, a) {
                    return Err("UV_OVERLAP separate islands or add seams".into());
                }
            }
        }
        Ok(())
    }
    pub(super) fn edit_uv(
        &mut self,
        faces: &[usize],
        corners: &[[usize; 2]],
        offset: [f64; 2],
        scale: [f64; 2],
        degrees: f64,
        work: &mut usize,
    ) -> Result<()> {
        ensure(
            !self.charts.is_empty() && (!faces.is_empty() || !corners.is_empty()),
            "select islands or UV corners",
        )?;
        ensure(
            scale.iter().all(|s| (0.001..=1000.).contains(s)) && degrees.abs() <= 36000.,
            "UV scale or angle",
        )?;
        limit(faces.len() + corners.len() <= 16384)?;
        charge(
            work,
            faces.len() + corners.len() + self.charts.iter().map(Vec::len).sum::<usize>() * 3,
        )?;
        let mut groups = Set::new();
        for &i in faces {
            groups.insert(*self.groups.get(i).ok_or("INVALID_MODIFIER UV face")?);
        }
        // Same mesh vertex may have multiple UVs even within one unfolded island.
        let weld = |i: usize, k: usize| {
            (
                self.groups[i],
                self.f[i][k],
                self.charts[i][k].map(f32::to_bits),
            )
        };
        let mut targets = Set::new();
        for &[i, k] in corners {
            ensure(i < self.f.len() && k < self.f[i].len(), "UV corner")?;
            targets.insert(weld(i, k));
        }
        let mut selected = vec![];
        for (i, f) in self.charts.iter().enumerate() {
            for (k, &p) in f.iter().enumerate() {
                if groups.contains(&self.groups[i]) || targets.contains(&weld(i, k)) {
                    selected.push((i, k, glam::Vec2::from(p).as_dvec2()))
                }
            }
        }
        let (lo, hi) = bounds(selected.iter().map(|v| v.2));
        let center = (lo + hi) * 0.5;
        let rot = P::from_angle(degrees.to_radians());
        for (i, k, p) in selected {
            let q = center + rot.rotate((p - center) * P::from(scale)) + P::from(offset);
            ensure(
                q.is_finite() && q.min_element() >= -1e-8 && q.max_element() <= 1.00000001,
                "UV outside tile",
            )?;
            self.charts[i][k] = q.clamp(P::ZERO, P::ONE).as_vec2().to_array()
        }
        self.free = true;
        self.check_uv(work)
    }
}
pub(super) fn one() -> [f64; 2] {
    [1., 1.]
}
