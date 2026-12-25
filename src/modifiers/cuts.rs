// A directed edge determines the side from which the slide is measured.
// Reuse this walk for interactive previews and authoritative stack evaluation.
use super::*;
type Pair = [usize; 2];
#[derive(Debug, Clone, Copy)]
pub struct Crossing {
    pub face: usize,
    pub start: Pair,
    pub end: Pair,
}
pub fn loop_path(faces: &[Face], seed: Pair) -> Result<Vec<Crossing>> {
    let mut adj = Map::<_, Vec<(usize, usize)>>::new();
    for (i, f) in faces.iter().enumerate() {
        for (j, &a) in f.iter().enumerate() {
            let b = f[(j + 1) % f.len()];
            let incident = adj.entry(key(a, b)).or_default();
            ensure(
                incident.len() < 2 && incident.first().is_none_or(|&(k, l)| faces[k][l] == b),
                "nonmanifold or inconsistent winding",
            )?;
            incident.push((i, j));
        }
    }
    let mut crossed = Map::new();
    let mut edges = Map::new();
    let mut stack = vec![seed];
    while let Some([a, b]) = stack.pop() {
        let id = key(a, b);
        if let Some(prev) = edges.insert(id, a) {
            ensure(prev == a, "twisted loop")?;
            continue;
        }
        for &(i, j) in adj.get(&id).ok_or("INVALID_MODIFIER choose a mesh edge")? {
            let f = &faces[i];
            if f.len() != 4 {
                continue;
            }
            if let Some(pair) = crossed.get(&i) {
                let prev: &Crossing = pair;
                ensure(
                    prev.start == [a, b] || prev.end == [a, b],
                    "self-crossing loop",
                )?;
                continue;
            }
            let mut other = [f[(j + 3) % 4], f[(j + 2) % 4]];
            if f[j] != a {
                other.reverse()
            }
            crossed.insert(
                i,
                Crossing {
                    face: i,
                    start: [a, b],
                    end: other,
                },
            );
            stack.push(other);
        }
    }
    ensure(!crossed.is_empty(), "choose an edge of a quad")?;
    Ok(crossed.into_values().collect())
}
pub fn cut_fraction(i: usize, cuts: usize, factor: f64) -> f64 {
    (i as f64 + 2. * factor) / (cuts + 1) as f64
}
type Insertions = Map<(usize, usize), Face>;
impl Cage {
    fn cut_budget(&self, work: &mut usize) -> Result<()> {
        let corners: usize = self.f.iter().map(Vec::len).sum();
        *work = work
            .checked_sub(3 * corners)
            .ok_or("MODIFIER_LIMIT cut work")?;
        limit(corners <= 200_000)
    }
    // Insert each shared point once, also on non-quad faces at the end of a strip.
    fn stitch(&mut self, added: &Insertions, skip: &Set<usize>) -> Result<()> {
        for (i, f) in self.f.iter_mut().enumerate() {
            if skip.contains(&i) {
                continue;
            }
            let mut ring = vec![];
            for (j, &a) in f.iter().enumerate() {
                let b = f[(j + 1) % f.len()];
                if let Some(v) = added.get(&key(a, b)) {
                    if ring.is_empty() {
                        ring.extend_from_slice(&f[..=j])
                    } else {
                        ring.push(a)
                    }
                    if a < b {
                        ring.extend(v)
                    } else {
                        ring.extend(v.iter().rev())
                    }
                } else if !ring.is_empty() {
                    ring.push(a)
                }
            }
            if !ring.is_empty() {
                limit(ring.len() <= 512)?;
                *f = ring
            }
        }
        Ok(())
    }
    pub(super) fn loop_cut(
        &mut self,
        edge: Pair,
        factor: f64,
        cuts: usize,
        work: &mut usize,
    ) -> Result<()> {
        ensure(
            (1..=16).contains(&cuts) && (0.001..=0.999).contains(&factor),
            "cuts 1 to 16 and factor 0.001 to 0.999",
        )?;
        self.cut_budget(work)?;
        let path = loop_path(&self.f, edge)?;
        limit(
            self.f.len() + path.len() * cuts <= MAX
                && self.v.len() + (path.len() + 1) * cuts <= MAX,
        )?;
        let mut added = Insertions::new();
        let mut skip = Set::new();
        let original_len = self.f.len();
        for Crossing { face, start, end } in path {
            skip.insert(face);
            for [a, b] in [start, end] {
                if added.contains_key(&key(a, b)) {
                    continue;
                }
                let mut ids = Vec::with_capacity(cuts);
                for i in 0..cuts {
                    let p = self.v[a].lerp(self.v[b], cut_fraction(i, cuts, factor));
                    ids.push(self.v.len());
                    self.v.push(p)
                }
                if a > b {
                    ids.reverse()
                }
                added.insert(key(a, b), ids);
            }
            let points = |[a, b]: Pair| {
                let mut row = added[&key(a, b)].clone();
                if a > b {
                    row.reverse()
                }
                row.insert(0, a);
                row.push(b);
                row
            };
            let l = points(start);
            let r = points(end);
            let f = &self.f[face];
            let reverse = f[(f.iter().position(|&x| x == start[0]).unwrap() + 1) % 4] != start[1];
            for j in 0..=cuts {
                let mut q = vec![l[j], l[j + 1], r[j + 1], r[j]];
                if reverse {
                    q.reverse()
                }
                if j == 0 {
                    self.f[face] = q
                } else {
                    self.f.push(q)
                }
            }
        }
        // Fresh quads have no unsplit crossed edges.
        if skip.len() != original_len {
            self.stitch(&added, &skip)?
        }
        Ok(())
    }
    pub(super) fn knife(
        &mut self,
        face: usize,
        from: Pair,
        to: Pair,
        factors: [f64; 2],
        work: &mut usize,
    ) -> Result<()> {
        self.cut_budget(work)?;
        let f = self.f.get(face).ok_or("INVALID_MODIFIER select a face")?;
        ensure(
            key(from[0], from[1]) != key(to[0], to[1]),
            "choose two distinct edges",
        )?;
        let mut added = Insertions::new();
        let mut ends = [0; 2];
        for (i, [a, b]) in [from, to].into_iter().enumerate() {
            let t = factors[i];
            ensure(
                (0.0..=1.).contains(&t)
                    && f.iter()
                        .enumerate()
                        .any(|(j, &x)| key(x, f[(j + 1) % f.len()]) == key(a, b)),
                "knife endpoints must lie on the same face",
            )?;
            ends[i] = if t == 0. {
                a
            } else if t == 1. {
                b
            } else {
                let p = self.v[a].lerp(self.v[b], t);
                ensure(
                    p.distance(self.v[a]).min(p.distance(self.v[b])) > EPS,
                    "knife endpoint too close to corner",
                )?;
                added.insert(key(a, b), vec![self.v.len()]);
                self.v.push(p);
                self.v.len() - 1
            };
        }
        let existing = self.edges(false)?;
        ensure(
            ends[0] != ends[1] && !existing.contains_key(&key(ends[0], ends[1])),
            "choose a new diagonal",
        )?;
        self.stitch(&added, &Set::new())?;
        let f = &mut self.f[face];
        let [a, b] = ends.map(|v| f.iter().position(|&i| i == v).unwrap());
        let (lo, hi) = key(a, b);
        ensure(
            hi - lo >= 2 && f.len() + lo - hi >= 2,
            "cut must cross the face interior",
        )?;
        let other = f[lo..=hi].to_vec();
        f.drain(lo + 1..hi);
        self.f.push(other);
        Ok(())
    }
    pub(super) fn snap(
        &mut self,
        vertices: &[usize],
        step: f64,
        axis: Option<&str>,
        delta: D,
    ) -> Result<()> {
        ensure(
            !vertices.is_empty()
                && vertices.len() <= self.v.len()
                && (1e-6..=1e6).contains(&step)
                && delta.is_finite(),
            "choose vertices and a positive grid spacing",
        )?;
        let mut seen = Set::new();
        let mut center = D::ZERO;
        for &v in vertices {
            ensure(
                v < self.v.len() && seen.insert(v),
                "vertex missing or repeated",
            )?;
            center += self.v[v]
        }
        center /= vertices.len() as f64;
        let mask = match axis {
            None => D::ONE,
            Some("x") => D::X,
            Some("y") => D::Y,
            Some("z") => D::Z,
            _ => return Err("INVALID_MODIFIER axis x, y or z".into()),
        };
        let movement = (((center + delta) / step).round() * step - center) * mask;
        ensure(movement.length() > 1e-12, "already on grid")?;
        for &v in vertices {
            self.v[v] += movement
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cube() -> Cage {
        Cage::from(&Geometry::create(&json!({"size_m":[2,2,2]}), "box").unwrap()).unwrap()
    }
    fn solid(m: &Cage) {
        m.check().unwrap();
        let edges = m.edges(true).unwrap();
        assert_eq!(m.v.len() + m.f.len(), edges.len() + 2);
        let mut volume = 0.;
        for f in &m.f {
            let p = m.points(f);
            for j in 1..p.len() - 1 {
                volume += p[0].dot(p[j].cross(p[j + 1])) / 6.
            }
        }
        assert!((volume - 8.).abs() < 1e-8);
    }
    #[test]
    fn directed_loop_and_open_strip() {
        for n in [1, 3, 16] {
            let mut m = cube();
            m.loop_cut([1, 0], 0.25, n, &mut 12000000).unwrap();
            solid(&m);
            assert_eq!(m.v.len(), 8 + 4 * n);
            assert_eq!(m.f.len(), 6 + 4 * n);
            assert!(m.f.iter().all(|f| f.len() == 4));
            for p in &m.v[8..] {
                assert!((0..n).any(|i| (p.x - (1. - 2. * cut_fraction(i, n, 0.25))).abs() < 1e-9))
            }
        }
        let mut m = cube();
        m.f = vec![vec![0, 1, 5, 4], vec![1, 2, 6, 5]];
        m.loop_cut([1, 5], 0.4, 2, &mut 12000000).unwrap();
        assert_eq!((m.v.len(), m.f.len()), (14, 6));
        m.check().unwrap();
        m.edges(false).unwrap();
    }
    #[test]
    fn shared_knife_edges_and_ngon_termination() {
        let mut m = cube();
        m.knife(1, [4, 5], [7, 6], [0.33, 0.72], &mut 12000000)
            .unwrap();
        assert_eq!((m.v.len(), m.f.len()), (10, 7));
        solid(&m);
        assert_eq!(m.f[2].len(), 5);
        m.loop_cut([0, 1], 0.5, 1, &mut 12000000).unwrap();
        solid(&m);
        let mut d = cube();
        d.knife(1, [4, 5], [6, 7], [0., 0.], &mut 12000000).unwrap();
        assert_eq!((d.v.len(), d.f.len()), (8, 7));
        solid(&d);
    }
    #[test]
    fn grid_keeps_offsets_and_axis() {
        let mut m = cube();
        let before = m.v.clone();
        m.snap(&[4, 5, 6, 7], 0.25, Some("z"), D::splat(0.19))
            .unwrap();
        for (i, p) in m.v.iter().enumerate() {
            assert_eq!(*p, before[i] + if i >= 4 { D::Z * 0.25 } else { D::ZERO })
        }
        assert!(m.snap(&[0, 0], 0.1, None, D::ZERO).is_err());
    }
}
