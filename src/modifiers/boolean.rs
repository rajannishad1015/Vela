// Bounded BSP on convex planar rings. No pointers into scene or live mesh buffers.
use super::*;
struct Poly {
    p: Vec<D>,
    n: D,
}
type Polys = Vec<Poly>;
struct Plane {
    n: D,
    d: f64,
}
struct Node {
    plane: Plane,
    here: Polys,
    front: Option<Box<Node>>,
    back: Option<Box<Node>>,
}
fn spend(work: &mut usize, cost: usize) -> Result<()> {
    *work = work
        .checked_sub(cost)
        .ok_or("MODIFIER_LIMIT simplify Boolean operands")?;
    Ok(())
}
fn polygons(m: &Cage) -> Result<Polys> {
    m.edges(true)?;
    let mut out = vec![];
    let mut volume = 0.;
    let origin = m.v[0];
    for f in &m.f {
        let p = m.points(f);
        let n = normal(&p)?;
        ensure(
            p.iter().all(|&x| (x - p[0]).dot(n).abs() <= EPS),
            "triangulate nonplanar Boolean faces first",
        )?;
        for i in 1..p.len() - 1 {
            volume += (p[0] - origin).dot((p[i] - origin).cross(p[i + 1] - origin))
        }
        out.push(Poly { p, n });
    }
    ensure(volume > 1e-12, "Boolean needs outward solids")?;
    Ok(out)
}
impl Plane {
    fn partition(
        &self,
        ps: Polys,
        mut here: Option<&mut Polys>,
        work: &mut usize,
    ) -> Result<(Polys, Polys)> {
        let (mut a, mut b) = (vec![], vec![]);
        for poly in ps {
            let Poly { p, n } = poly;
            spend(work, p.len())?;
            let dist = |x: D| self.n.dot(x) - self.d;
            let pos = p.iter().any(|&x| dist(x) > EPS);
            let neg = p.iter().any(|&x| dist(x) < -EPS);
            if !pos && !neg {
                if let Some(h) = here.as_mut() {
                    h.push(Poly { p, n })
                } else if self.n.dot(n) > 0. {
                    a.push(Poly { p, n })
                } else {
                    b.push(Poly { p, n })
                }
            } else if !neg {
                a.push(Poly { p, n })
            } else if !pos {
                b.push(Poly { p, n })
            } else {
                let (mut l, mut r) = (vec![], vec![]);
                for (i, &x) in p.iter().enumerate() {
                    let y = p[(i + 1) % p.len()];
                    let d = dist(x);
                    let e = dist(y);
                    if d >= -EPS {
                        l.push(x)
                    }
                    if d <= EPS {
                        r.push(x)
                    }
                    if (d > EPS && e < -EPS) || (e > EPS && d < -EPS) {
                        let q = x + (y - x) * (d / (d - e));
                        l.push(q);
                        r.push(q)
                    }
                }
                a.push(Poly { p: l, n });
                b.push(Poly { p: r, n });
            }
            limit(a.len() + b.len() <= 16000)?;
        }
        Ok((a, b))
    }
}
impl Node {
    fn new(p: &Poly) -> Self {
        Self {
            plane: Plane {
                n: p.n,
                d: p.n.dot(p.p[0]),
            },
            here: vec![],
            front: None,
            back: None,
        }
    }
    fn build(&mut self, p: Polys, depth: usize, w: &mut usize) -> Result<()> {
        limit(depth < 180)?;
        let (a, b) = self.plane.partition(p, Some(&mut self.here), w)?;
        for (slot, list) in [(&mut self.front, a), (&mut self.back, b)] {
            if !list.is_empty() {
                slot.get_or_insert_with(|| Box::new(Self::new(&list[0])))
                    .build(list, depth + 1, w)?
            }
        }
        Ok(())
    }
    fn invert(&mut self) {
        self.plane.n = -self.plane.n;
        self.plane.d = -self.plane.d;
        for p in &mut self.here {
            p.p.reverse();
            p.n = -p.n
        }
        std::mem::swap(&mut self.front, &mut self.back);
        for n in [&mut self.front, &mut self.back].into_iter().flatten() {
            n.invert()
        }
    }
    fn outside(&self, ps: Polys, w: &mut usize) -> Result<Polys> {
        let (a, b) = self.plane.partition(ps, None, w)?;
        let mut out = if let Some(n) = self.front.as_ref().filter(|_| !a.is_empty()) {
            n.outside(a, w)?
        } else {
            a
        };
        if let Some(n) = self.back.as_ref().filter(|_| !b.is_empty()) {
            out.extend(n.outside(b, w)?)
        }
        limit(out.len() <= 16000)?;
        Ok(out)
    }
    fn clip(&mut self, other: &Node, w: &mut usize) -> Result<()> {
        self.here = other.outside(std::mem::take(&mut self.here), w)?;
        for n in [&mut self.front, &mut self.back].into_iter().flatten() {
            n.clip(other, w)?
        }
        Ok(())
    }
    fn collect(self, out: &mut Polys) -> Result<()> {
        out.extend(self.here);
        limit(out.len() <= 16000)?;
        for n in [self.front, self.back].into_iter().flatten() {
            n.collect(out)?
        }
        Ok(())
    }
}
pub(super) fn run(mesh: &Cage, tool: &Tool, mode: Mode, work: &mut usize) -> Result<Cage> {
    let v = serde_json::to_value(tool).map_err(|_| "INVALID_MODIFIER tool")?;
    ensure(
        match tool.kind.as_str() {
            "box" => {
                tool.size_m.is_some()
                    && tool.height_m.is_none()
                    && tool.radius_m.is_none()
                    && tool.segments.is_none()
            }
            "cylinder" => tool.size_m.is_none() && tool.segments.unwrap_or(32) <= 128,
            _ => false,
        },
        "use a box or cylinder cutter",
    )?;
    let mut cutter = Cage::from(&Geometry::create(&v, &tool.kind)?)?;
    cutter.transform(tool.center_m, tool.rotation_deg, D::ONE)?;
    cutter.check()?;
    limit(mesh.f.len() + cutter.f.len() <= 4096)?;
    let pa = polygons(mesh)?;
    let pb = polygons(&cutter)?;
    let mut a = Node::new(&pa[0]);
    let mut b = Node::new(&pb[0]);
    a.build(pa, 0, work)?;
    b.build(pb, 0, work)?;
    if mode == Mode::Intersection {
        a.invert();
        b.clip(&a, work)?;
        b.invert();
        a.clip(&b, work)?;
        b.clip(&a, work)?;
    } else {
        if mode == Mode::Difference {
            a.invert()
        }
        a.clip(&b, work)?;
        b.clip(&a, work)?;
        b.invert();
        b.clip(&a, work)?;
        b.invert()
    }
    let mut other = vec![];
    b.collect(&mut other)?;
    a.build(other, 0, work)?;
    if mode != Mode::Union {
        a.invert()
    }
    let mut raw = vec![];
    a.collect(&mut raw)?;
    let mut m = Cage::new();
    for p in raw {
        let start = m.v.len();
        m.v.extend(p.p);
        limit(m.v.len() <= MAX)?;
        m.f.push((start..m.v.len()).collect())
    }
    m.weld(EPS * 2.)?;
    m.check()?;
    // Stitch split boundary edges back into adjacent rings to avoid T-junctions.
    let edges = m.edges(false)?;
    let ends: Set<_> = edges
        .values()
        .filter(|e| e.right.is_none())
        .flat_map(|e| [e.a, e.b])
        .collect();
    for f in &mut m.f {
        let mut out = vec![];
        for (k, &i) in f.iter().enumerate() {
            let j = f[(k + 1) % f.len()];
            out.push(i);
            if edges[&key(i, j)].right.is_some() {
                continue;
            }
            spend(work, ends.len())?;
            let dir = m.v[j] - m.v[i];
            let len = dir.length();
            let axis = dir / len;
            let mut inner = vec![];
            for &id in &ends {
                if id == i || id == j {
                    continue;
                }
                let v = m.v[id] - m.v[i];
                let d = v.dot(axis);
                if d > EPS && d < len - EPS && (v - axis * d).length() <= EPS * 2. {
                    inner.push((d, id))
                }
            }
            inner.sort_by(|a, b| a.0.total_cmp(&b.0));
            out.extend(inner.into_iter().map(|t| t.1));
            limit(out.len() <= 512)?;
        }
        *f = out;
    }
    m.edges(true)?;
    Ok(m)
}
