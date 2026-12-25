// Temporary median BVH. Both remeshing and baking query the original surface.
// Keep triangle indices stable for deterministic equidistant samples.
use crate::{geometry::Geometry, scene::Result, surface::Image};
use glam::{DMat4, DVec2, DVec3 as D};
use std::sync::Arc;
struct Node {
    lo: D,
    hi: D,
    start: usize,
    end: usize,
    right: usize,
}
impl Node {
    fn distance(&self, p: D) -> f64 {
        p.distance_squared(p.clamp(self.lo, self.hi))
    }
}
pub(crate) struct Tree<'a> {
    p: &'a [D],
    idx: &'a [u32],
    order: Vec<usize>,
    nodes: Vec<Node>,
}
struct Hit {
    d: f64,
    face: usize,
    weights: D,
}
fn bary(p: D, [a, b, c]: [D; 3]) -> D {
    let (ab, ac, ap) = (b - a, c - a, p - a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0. && d2 <= 0. {
        return D::X;
    }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0. && d4 <= d3 {
        return D::Y;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0. && d1 >= 0. && d3 <= 0. {
        return D::X.lerp(D::Y, d1 / (d1 - d3));
    }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0. && d5 <= d6 {
        return D::Z;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0. && d2 >= 0. && d6 <= 0. {
        return D::X.lerp(D::Z, d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0. && d4 >= d3 && d5 >= d6 {
        return D::Y.lerp(D::Z, (d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    D::new(va, vb, vc) / (va + vb + vc)
}
fn mix([a, b, c]: [D; 3], w: D) -> D {
    a * w.x + b * w.y + c * w.z
}
fn charge(work: &mut usize, n: usize) -> Result<()> {
    *work = work
        .checked_sub(n)
        .ok_or("TRANSFER_LIMIT reduce resolution or source density")?;
    Ok(())
}
impl<'a> Tree<'a> {
    pub fn new(p: &'a [D], idx: &'a [u32]) -> Result<Self> {
        let count = idx.len() / 3;
        if !(1..=100_000).contains(&count) {
            return Err("TRANSFER_LIMIT source 1 to 100000 triangles".into());
        }
        let mut tree = Self {
            p,
            idx,
            order: (0..count).collect(),
            nodes: Vec::with_capacity(count / 2 + 1),
        };
        let centers: Vec<_> = (0..count)
            .map(|i| tree.values(i, p).into_iter().sum::<D>() / 3.)
            .collect();
        tree.split(0, count, &centers);
        Ok(tree)
    }
    fn values(&self, i: usize, data: &[D]) -> [D; 3] {
        [0, 1, 2].map(|j| data[self.idx[3 * i + j] as usize])
    }
    fn split(&mut self, start: usize, end: usize, c: &[D]) {
        let mut lo = D::splat(f64::INFINITY);
        let mut hi = -lo;
        for &i in &self.order[start..end] {
            for v in self.values(i, self.p) {
                lo = lo.min(v);
                hi = hi.max(v)
            }
        }
        let k = self.nodes.len();
        self.nodes.push(Node {
            lo,
            hi,
            start,
            end,
            right: 0,
        });
        if end - start > 6 {
            let s = hi - lo;
            let axis = if s.x >= s.y.max(s.z) {
                0
            } else if s.y >= s.z {
                1
            } else {
                2
            };
            let mid = (end + start) / 2;
            self.order[start..end].select_nth_unstable_by(mid - start, |&a, &b| {
                c[a][axis].total_cmp(&c[b][axis]).then(a.cmp(&b))
            });
            self.split(start, mid, c);
            self.nodes[k].right = self.nodes.len();
            self.split(mid, end, c)
        }
    }
    fn visit(&self, k: usize, p: D, best: &mut Hit, work: &mut usize) -> Result<()> {
        let n = &self.nodes[k];
        charge(work, 1)?;
        if n.right == 0 {
            charge(work, n.end - n.start)?;
            for &i in &self.order[n.start..n.end] {
                let pts = self.values(i, self.p);
                let w = bary(p, pts);
                let d = mix(pts, w).distance_squared(p);
                if d < best.d || (d == best.d && i < best.face) {
                    *best = Hit {
                        d,
                        face: i,
                        weights: w,
                    }
                }
            }
        } else {
            let mut a = (self.nodes[k + 1].distance(p), k + 1);
            let mut b = (self.nodes[n.right].distance(p), n.right);
            if b.0 < a.0 {
                std::mem::swap(&mut a, &mut b)
            }
            for (d, i) in [a, b] {
                if d <= best.d {
                    self.visit(i, p, best, work)?
                }
            }
        }
        Ok(())
    }
    pub fn nearest(&self, p: D, values: &[D], radius: f64, work: &mut usize) -> Result<Option<D>> {
        let mut hit = Hit {
            d: radius * radius,
            face: usize::MAX,
            weights: D::ZERO,
        };
        self.visit(0, p, &mut hit, work)?;
        Ok((hit.face != usize::MAX).then(|| mix(self.values(hit.face, values), hit.weights)))
    }
}
// Rasterize texel centres in bottom-up Vela UV space, write top-down PNG rows.
// The green channel follows +V, matching the viewport and GLB tangent basis.
pub(crate) fn bake(
    low: &Geometry,
    high: &Geometry,
    transform: DMat4,
    v: &serde_json::Value,
    work: &mut usize,
) -> Result<Arc<Image>> {
    if low.recipe.as_ref().is_some_and(|r| !r.has_uv()) {
        return Err("MISSING_UV unwrap before baking".into());
    }
    let size = v
        .get("resolution")
        .map_or(Some(512), |x| x.as_u64())
        .filter(|n| matches!(n, 128 | 256 | 512 | 1024))
        .ok_or("INVALID_BAKE resolution")? as usize;
    let radius = v
        .get("max_distance_m")
        .map_or(Some(1e5), |x| x.as_f64())
        .filter(|&r| r > 0. && r <= 1e5)
        .ok_or("INVALID_BAKE max_distance_m")?;
    if high.triangles() > 100000 || low.triangles() > 100000 {
        return Err("TRANSFER_LIMIT 100000 triangles".into());
    }
    charge(
        work,
        size * size * 6 + high.triangles() * 10 + low.triangles() * 4,
    )?;
    let mut h = high.build();
    let x = transform * DMat4::from_scale(high.size);
    let nx = x.inverse().transpose();
    if !nx.is_finite() {
        return Err("INVALID_BAKE source transform".into());
    }
    for p in &mut h.p {
        *p = x.transform_point3(*p)
    }
    for n in &mut h.n {
        *n = nx.transform_vector3(*n).normalize()
    }
    let tree = Tree::new(&h.p, &h.i)?;
    let m = low.build();
    if m.uv.iter().flatten().any(|x| !(0.0..=1.0).contains(x)) {
        return Err("INVALID_UV pack in unit square before baking".into());
    }
    let mut pixels = vec![[128, 128, 255, 255]; size * size];
    let mut state = vec![0u8; pixels.len()];
    let mut samples = 0;
    for t in m.i.chunks_exact(3) {
        let ids = [t[0], t[1], t[2]].map(|i| i as usize);
        let pts = ids.map(|i| m.p[i] * low.size);
        let ns = ids.map(|i| m.n[i]);
        let [a, b, c] = ids
            .map(|i| glam::Vec2::from_array(m.uv[i]).as_dvec2() * size as f64 - DVec2::splat(0.5));
        let (u, w) = (b - a, c - a);
        let det = u.perp_dot(w);
        if det.abs() < 1e-12 * size.pow(2) as f64 {
            return Err("INVALID_UV degenerate triangle".into());
        }
        let tangent = ((pts[1] - pts[0]) * w.y - (pts[2] - pts[0]) * u.y) / det;
        let lo = a.min(b).min(c).ceil().as_usizevec2();
        let hi = a.max(b).max(c).floor().as_usizevec2();
        charge(work, (hi.x + 1 - lo.x) * (hi.y + 1 - lo.y))?;
        for y in lo.y..=hi.y {
            for x in lo.x..=hi.x {
                let d = DVec2::new(x as f64, y as f64) - a;
                let (j, k) = (d.perp_dot(w) / det, u.perp_dot(d) / det);
                let bary = D::new(1. - j - k, j, k);
                let test = bary.min_element();
                if test < -1e-9 {
                    continue;
                }
                let index = (size - 1 - y) * size + x;
                if state[index] != 0 {
                    if state[index] == 2 && test > 1e-9 {
                        return Err("UV_OVERLAP unwrap without stacking".into());
                    }
                    continue;
                }
                let normal = tree
                    .nearest(mix(pts, bary), &h.n, radius, work)?
                    .ok_or("BAKE_MISS increase max_distance_m or align source")?;
                let n = mix(ns, bary).normalize();
                let tx = (tangent - n * n.dot(tangent)).normalize();
                let ty = n.cross(tx) * det.signum();
                let local =
                    D::new(normal.dot(tx), normal.dot(ty), normal.dot(n).max(0.001)).normalize();
                if !local.is_finite() {
                    return Err("INVALID_BAKE singular tangent basis".into());
                }
                let [r, g, b] = local.to_array().map(|q| ((q + 1.) * 127.5).round() as u8);
                pixels[index] = [r, g, b, 255];
                state[index] = if test > 1e-9 { 2 } else { 1 };
                samples += 1;
            }
        }
    }
    if samples == 0 {
        return Err("INVALID_UV no texel coverage".into());
    }
    // Two simultaneous one-pixel dilations without an extra image buffer.
    for pass in 3..=4 {
        for i in 0..state.len() {
            if state[i] != 0 {
                continue;
            }
            for j in [i.wrapping_sub(size), i + size, i.wrapping_sub(1), i + 1] {
                if j < state.len()
                    && (j.abs_diff(i) == size || i / size == j / size)
                    && state[j] != 0
                    && state[j] < pass
                {
                    state[i] = pass;
                    pixels[i] = pixels[j];
                    break;
                }
            }
        }
    }
    let mut image = crate::paint::encode(size as u32, size as u32, pixels.as_flattened())?;
    Arc::make_mut(&mut image).name = "VelaNormal.png".into();
    Ok(image)
}
