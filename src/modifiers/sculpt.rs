// Object-space strokes. A single evaluator serves replay, MCP and temporary GPU previews.
use super::*;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Brush {
    Draw,
    Clay,
    Inflate,
    Smooth,
    Pinch,
    Crease,
    Flatten,
    Grab,
    Simplify,
    Mask,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stroke {
    pub brush: Brush,
    pub points_m: Vec<D>,
    pub radius_m: f64,
    pub strength: f64,
    #[serde(default = "middle")]
    pub hardness: f64,
    #[serde(default)]
    pub mirror_x: bool,
    #[serde(default)]
    pub invert: bool,
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail_m: Option<f64>,
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delta_m: Option<D>,
}
fn charge(work: &mut usize, n: usize) -> Result<()> {
    *work = work
        .checked_sub(n)
        .ok_or("MODIFIER_LIMIT sculpt replay budget")?;
    Ok(())
}
fn tri(f: &[usize]) -> [usize; 3] {
    [f[0], f[1], f[2]]
}
fn cycle([a, b, c]: [usize; 3]) -> [(usize, usize); 3] {
    [(a, b), (b, c), (c, a)]
}
fn area(v: &[D], [a, b, c]: [usize; 3]) -> D {
    (v[b] - v[a]).cross(v[c] - v[a])
}
fn reflect(mut x: D) -> D {
    x.x = -x.x;
    x
}
impl Stroke {
    fn samples(&self) -> Vec<(D, D)> {
        let mut points = Vec::new();
        let d = self.delta_m.unwrap_or_default();
        for &p in &self.points_m {
            if self.mirror_x && p.x.abs() <= self.radius_m * 1e-6 {
                points.push((p, D::new(0., d.y, d.z)));
                continue;
            }
            points.push((p, d));
            if self.mirror_x {
                points.push((reflect(p), reflect(d)))
            }
        }
        points
    }
    fn validate(&self) -> Result<()> {
        ensure(
            (1..=64).contains(&self.points_m.len())
                && self.points_m.iter().all(|p| p.abs().max_element() <= 1e6)
                && (1e-5..=1e5).contains(&self.radius_m)
                && self.strength > 0.
                && self.strength <= 1.
                && (0.0..=1.).contains(&self.hardness),
            "sculpt radius, strength, hardness or point count",
        )?;
        if let Some(d) = self.detail_m {
            ensure(
                d >= self.radius_m / 32. && d <= self.radius_m,
                "detail_m must be radius/32 through radius",
            )?;
        }
        if self.brush == Brush::Grab {
            ensure(
                self.points_m.len() == 1
                    && self
                        .delta_m
                        .is_some_and(|d| d.length() > EPS && d.length() <= self.radius_m * 4.),
                "grab requires one point and delta up to four radii",
            )?
        } else {
            ensure(self.delta_m.is_none(), "delta_m is only for grab")?
        }
        ensure(
            self.brush != Brush::Simplify || self.detail_m.is_some(),
            "simplify requires detail_m",
        )
    }
}
impl Cage {
    // Mark long edges in the swept brush footprint. Split both incident triangles
    // using a single midpoint ID. Green transitions preserve the unsplit perimeter.
    fn refine(
        &mut self,
        points: &[(D, D)],
        radius: f64,
        detail: f64,
        work: &mut usize,
    ) -> Result<()> {
        for _ in 0..8 {
            charge(work, self.f.len() * (2 + points.len()))?;
            let mut mid = std::collections::HashMap::new();
            for f in &self.f {
                let [a, b, c] = tri(f).map(|i| self.v[i]);
                let lo = a.min(b).min(c);
                let hi = a.max(b).max(c);
                if !points
                    .iter()
                    .any(|(p, _)| p.distance_squared(p.clamp(lo, hi)) < radius * radius)
                {
                    continue;
                }
                for (i, j) in cycle(tri(f)) {
                    if self.v[i].distance_squared(self.v[j]) > detail * detail * 1.000001 {
                        mid.entry(key(i, j)).or_insert_with(|| {
                            self.v.push((self.v[i] + self.v[j]) * 0.5);
                            self.v.len() - 1
                        });
                        limit(self.v.len() <= detail::VERTS)?;
                    }
                }
            }
            if mid.is_empty() {
                break;
            }
            let mut next = Vec::with_capacity(self.f.len() + mid.len() * 2);
            for f in self.f.drain(..) {
                let mut t = tri(&f);
                let mut m = cycle(t).map(|(a, b)| mid.get(&key(a, b)).copied());
                let count = m.iter().flatten().count();
                if count == 0 {
                    next.push(f);
                    continue;
                }
                while m[0].is_none() || count == 2 && m[1].is_none() {
                    t.rotate_left(1);
                    m.rotate_left(1)
                }
                let [a, b, c] = t;
                let x = m[0].unwrap();
                match count {
                    1 => next.extend([vec![a, x, c], vec![x, b, c]]),
                    2 => {
                        let y = m[1].unwrap();
                        next.push(vec![x, b, y]);
                        if self.v[a].distance_squared(self.v[y])
                            < self.v[x].distance_squared(self.v[c])
                        {
                            next.extend([vec![a, x, y], vec![a, y, c]])
                        } else {
                            next.extend([vec![a, x, c], vec![x, y, c]])
                        }
                    }
                    _ => {
                        let y = m[1].unwrap();
                        let z = m[2].unwrap();
                        next.extend([vec![a, x, z], vec![x, b, y], vec![z, y, c], vec![x, y, z]])
                    }
                }
            }
            limit(next.len() <= detail::FACES)?;
            self.f = next;
        }
        Ok(())
    }
    // One deterministic pass of disjoint interior collapses. Require the edge link
    // condition, reject flipped neighbors, protect boundaries and tetrahedra.
    pub(super) fn decimate(&mut self, ratio: f64, work: &mut usize) -> Result<()> {
        ensure((0.1..=0.99).contains(&ratio), "decimate ratio 0.1..0.99")?;
        self.ready()?;
        let initial = self.f.len();
        let target = ((initial as f64 * ratio).ceil() as usize).max(4);
        for _ in 0..10 {
            if self.f.len() <= target + 1 {
                break;
            }
            let cap = (self.f.len() - target) / 2;
            if self.collapse(&[], None, cap, work)? == 0 {
                break;
            }
        }
        ensure(
            self.f.len() < initial,
            "no collapsible edges at requested ratio",
        )
    }
    fn collapse(
        &mut self,
        points: &[(D, D)],
        brush: Option<&Stroke>,
        cap: usize,
        work: &mut usize,
    ) -> Result<usize> {
        charge(work, self.f.len() * (5 + points.len()))?;
        let edges = self.edges(false)?;
        let mut incident = vec![vec![]; self.v.len()];
        for (i, f) in self.f.iter().enumerate() {
            for &j in f {
                incident[j].push(i)
            }
        }
        let mut locked = vec![false; self.v.len()];
        let mut choices = vec![];
        for (&(a, b), e) in &edges {
            if e.right.is_none() {
                locked[a] = true;
                locked[b] = true;
                continue;
            }
            let len = self.v[a].distance(self.v[b]);
            let p = (self.v[a] + self.v[b]) * 0.5;
            if brush.is_none_or(|s| {
                len < s.detail_m.unwrap() && points.iter().any(|(q, _)| q.distance(p) < s.radius_m)
            }) {
                let mut cost = len;
                if brush.is_none() {
                    let n = |i: usize| area(&self.v, tri(&self.f[i])).normalize_or_zero();
                    let flat = n(e.left).dot(n(e.right.unwrap()));
                    if flat < 0.4 {
                        continue;
                    }
                    cost *= 1. + 8. * (1. - flat);
                }
                choices.push((cost, a, b))
            }
        }
        choices.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut removed = vec![false; self.f.len()];
        let mut count = 0;
        let cap = brush.map_or(cap, |s| (choices.len() as f64 * s.strength).ceil() as usize);
        for (_, a, b) in choices {
            if locked[a] || locked[b] || count >= cap {
                continue;
            }
            charge(work, incident[a].len() + incident[b].len())?;
            let neighbors = |i: usize| {
                incident[i]
                    .iter()
                    .flat_map(|&k| self.f[k].iter().copied())
                    .filter(|&j| j != a && j != b)
                    .collect::<Set<_>>()
            };
            let u = neighbors(a);
            let v = neighbors(b);
            let common: Vec<_> = u.intersection(&v).copied().collect();
            if common.len() != 2
                || edges.contains_key(&key(common[0], common[1])) && u.len() == 2 && v.len() == 2
            {
                continue;
            }
            let p = (self.v[a] + self.v[b]) * 0.5;
            let faces = incident[a].iter().chain(&incident[b]);
            if faces.clone().any(|&i| {
                let t = tri(&self.f[i]);
                if t.contains(&a) && t.contains(&b) {
                    return false;
                }
                let [x, y, z] = t.map(|j| if j == a || j == b { p } else { self.v[j] });
                let n = area(&self.v, t);
                (y - x).cross(z - x).dot(n) <= n.length_squared() * 0.05
            }) {
                continue;
            }
            self.v[a] = p;
            for &i in faces {
                let f = &mut self.f[i];
                if f.contains(&a) && f.contains(&b) {
                    removed[i] = true
                }
                for j in f {
                    locked[*j] = true;
                    if *j == b {
                        *j = a
                    }
                }
            }
            count += 1;
        }
        if count == 0 {
            return Ok(0);
        }
        let mut iter = removed.into_iter();
        self.f.retain(|_| !iter.next().unwrap());
        self.compact();
        self.edges(false)?;
        Ok(count)
    }
    pub(super) fn sculpt(&mut self, s: &Stroke, work: &mut usize) -> Result<()> {
        use Brush::*;
        s.validate()?;
        limit(self.v.len() <= detail::VERTS && self.f.len() <= detail::FACES)?;
        if self.f.iter().any(|f| f.len() != 3) {
            self.f = self.triangles()?
        }
        limit(self.v.len() <= detail::VERTS && self.f.len() <= detail::FACES)?;
        let pts = s.samples();
        if s.brush == Mask {
            ensure(s.detail_m.is_none(), "mask uses existing vertices")?;
            charge(work, self.v.len() * pts.len())?;
            let weights = &mut self.detail.mask;
            weights.resize(self.v.len(), 0);
            let mut changed = false;
            for (i, v) in self.v.iter().enumerate() {
                let d = pts
                    .iter()
                    .map(|(p, _)| v.distance_squared(*p))
                    .fold(f64::INFINITY, f64::min);
                if d >= s.radius_m * s.radius_m {
                    continue;
                }
                let t = ((1. - d.sqrt() / s.radius_m) / (1. - s.hardness * 0.85)).clamp(0., 1.);
                let a = (t * t * (3. - 2. * t) * s.strength * 255.).round() as u8;
                let old = weights[i];
                weights[i] = if s.invert {
                    old.saturating_sub(a)
                } else {
                    old.saturating_add(a)
                };
                changed |= old != weights[i]
            }
            if weights.iter().all(|&x| x == 0) {
                weights.clear()
            }
            return ensure(changed, "mask unchanged, enlarge the brush or invert");
        }
        if s.detail_m.is_some() && self.detail.highest != 0 {
            return Err("MULTIRES_CONFLICT disable dynamic topology".into());
        }
        if s.detail_m.is_some() && !self.detail.mask.is_empty() {
            return Err("MASK_CONFLICT disable dynamic topology".into());
        }
        if s.brush == Simplify {
            return ensure(
                self.collapse(&pts, Some(s), 0, work)? > 0,
                "no safe short edge here, increase detail_m",
            );
        }
        if let Some(d) = s.detail_m {
            self.refine(&pts, s.radius_m, d, work)?
        }
        charge(work, self.f.len() * 2 + self.v.len() * pts.len())?;
        let mut normals = vec![D::ZERO; self.v.len()];
        let mut avg = vec![D::ZERO; self.v.len()];
        let mut degree = vec![0u32; self.v.len()];
        for f in &self.f {
            let t = tri(f);
            let n = area(&self.v, t);
            for (i, j) in cycle(t) {
                normals[i] += n;
                if s.brush == Smooth {
                    avg[i] += self.v[j];
                    avg[j] += self.v[i];
                    degree[i] += 1;
                    degree[j] += 1
                }
            }
        }
        let r = s.radius_m;
        let sign = if s.invert { -1. } else { 1. };
        let mut hits = Vec::new();
        let mut delta = vec![D::ZERO; self.v.len()];
        let mut weights = vec![0.0f64; self.v.len()];
        for (p, drag) in pts {
            hits.clear();
            let mut axis = D::ZERO;
            for (i, &v) in self.v.iter().enumerate() {
                let q = v - p;
                let d = q.length_squared() / (r * r);
                if d >= 1. {
                    continue;
                }
                let t = ((1. - d.sqrt()) / (1. - s.hardness * 0.85)).min(1.);
                let w = t * t * (3. - 2. * t);
                axis += normals[i] * w;
                hits.push((i, q, w));
            }
            let axis = axis.normalize_or_zero();
            for &(i, q, w) in &hits {
                let normal = normals[i].normalize_or_zero();
                let depth = q.dot(axis);
                let tangent = q - axis * depth;
                let offset = match s.brush {
                    Draw => axis * r * 0.28,
                    Clay => axis * (r * 0.18 - sign * depth).clamp(0., r * 0.36),
                    Inflate => normal * r * 0.25,
                    Pinch => -tangent * 0.55,
                    Crease => -axis * r * 0.14 * w - tangent * 0.36,
                    Flatten => -axis * depth,
                    Smooth => avg[i] / degree[i].max(1) as f64 - self.v[i],
                    Grab => drag,
                    Simplify | Mask => unreachable!(),
                };
                if degree[i] == 0 && s.brush == Smooth {
                    continue;
                }
                delta[i] += offset * w;
                weights[i] += w;
            }
        }
        let mut next = self.v.clone();
        let mut changed = false;
        for (i, d) in delta.iter().enumerate() {
            let mut movement = *d * (s.strength * sign / weights[i].max(1.));
            if s.mirror_x && self.v[i].x.abs() < EPS {
                movement.x = 0.
            }
            if let Some(&w) = self.detail.mask.get(i) {
                movement *= 1. - w as f64 / 255.;
            }
            next[i] += movement;
            changed |= movement.length_squared() > 1e-24;
        }
        ensure(
            changed,
            "no deformation here, enlarge brush or enable dynamic topology",
        )?;
        for f in &self.f {
            let t = tri(f);
            let n = area(&self.v, t);
            ensure(
                area(&next, t).dot(n) > n.length_squared() * 0.005,
                "stroke folds a triangle, reduce strength or drag",
            )?
        }
        self.v = next;
        Ok(())
    }
}
pub fn preview(
    vertices: &[glam::Vec3],
    faces: &[Vec<usize>],
    s: &Stroke,
    mask: &[u8],
) -> Result<(Geometry, Vec<u8>)> {
    let mut c = Cage::new();
    c.v = vertices.iter().map(|v| v.as_dvec3()).collect();
    c.f = faces.to_vec();
    ensure(
        mask.is_empty() || mask.len() == vertices.len(),
        "mask length",
    )?;
    c.detail.mask = mask.to_vec();
    c.check()?;
    c.sculpt(s, &mut 12_000_000)?;
    c.check()?;
    let g = Geometry {
        rig: None,
        kind: "mesh".into(),
        size: D::ONE,
        segments: 0,
        rings: 0,
        uvs: vec![],
        vertices: c.v,
        indices: c.f.into_iter().flatten().map(|i| i as u32).collect(),
        profile: None,
        recipe: None,
    };
    g.validate()?;
    Ok((g, c.detail.mask))
}
