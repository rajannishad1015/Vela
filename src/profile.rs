// Bounded, local XY profiles. Use separate vertices at sharp face boundaries.
use crate::{geometry::Geometry, scene::Result};
use glam::{DVec2 as P, DVec3 as D};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as V};

pub const KEYS: &[&str] = &[
    "outline_m",
    "height_m",
    "wall_m",
    "bevel_m",
    "count",
    "step_m",
    "mirror_axis",
];
fn one() -> u32 {
    1
}
fn off() -> String {
    "none".into()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    outline_m: Vec<P>,
    height_m: f64,
    #[serde(default)]
    wall_m: f64,
    #[serde(default)]
    bevel_m: f64,
    #[serde(default = "one")]
    count: u32,
    #[serde(default)]
    step_m: D,
    #[serde(default = "off")]
    mirror_axis: String,
}
impl Profile {
    pub fn parse(v: &V, previous: Option<&Self>) -> Result<Self> {
        let mut params = previous.map(|p| json!(p)).unwrap_or(json!({}));
        let mut changed = false;
        for &k in KEYS {
            if let Some(value) = v.get(k) {
                params[k] = value.clone();
                changed = true
            }
        }
        if !changed {
            return Err("INVALID_PROFILE supply profile parameters".into());
        }
        serde_json::from_value(params).map_err(|_| {
            "INVALID_PROFILE use outline_m XY pairs, height_m and valid modifiers".into()
        })
    }
    pub fn bytes(&self) -> usize {
        std::mem::size_of::<Self>() + self.outline_m.capacity() * 16 + self.mirror_axis.len()
    }
    pub fn generate(self, spent: &mut usize) -> Result<Geometry> {
        let points = &self.outline_m;
        let n = points.len();
        let (h, b, t) = (self.height_m, self.bevel_m, self.wall_m);
        let invalid = "INVALID_PROFILE check outline, thickness, bevel, count and step";
        if !(3..=128).contains(&n)
            || !(1..=512).contains(&self.count)
            || !(1e-5..=1e6).contains(&h)
            || !(0.0..=1e6).contains(&t)
            || !(0.0..h * 0.5).contains(&b)
            || (t > 0. && t <= 2. * b)
            || !self.step_m.is_finite()
            || self.step_m.abs().max_element() > 1e6
            || (self.count > 1 && self.step_m.length() < 1e-5)
            || points
                .iter()
                .any(|p| !p.is_finite() || p.abs().max_element() > 1e6)
        {
            return Err(invalid.into());
        }
        let mirror = match self.mirror_axis.as_str() {
            "none" => None,
            "x" => Some(0),
            "y" => Some(1),
            _ => return Err(invalid.into()),
        };
        let copies = self.count as usize * if mirror.is_some() { 2 } else { 1 };
        let strips = 1 + if b > 0. { 2 } else { 0 };
        let vertices = copies
            * n
            * if t > 0. {
                8 * (strips + 1)
            } else {
                4 * strips + 2
            };
        if vertices > 65536 {
            return Err("PROFILE_LIMIT maximum 65536 generated face vertices".into());
        }
        // Every other vertex must lie strictly left of every directed edge.
        // This also excludes concave, repeated and self-intersecting outlines.
        let mut edges = Vec::with_capacity(n);
        for i in 0..n {
            let j = (i + 1) % n;
            let edge = points[j] - points[i];
            if edge.length() < 1e-5 {
                return Err(invalid.into());
            }
            let dir = edge.normalize();
            if points
                .iter()
                .enumerate()
                .any(|(k, p)| k != i && k != j && dir.perp_dot(*p - points[i]) <= 1e-7)
            {
                return Err(
                    "INVALID_PROFILE use a strictly convex counterclockwise polygon".into(),
                );
            }
            edges.push(dir);
        }
        // Intersect successive inward-offset edge lines. Reject offset collapse.
        let mut shifts = Vec::with_capacity(n);
        for i in 0..n {
            let a = edges[(i + n - 1) % n].perp();
            let c = edges[i].perp();
            let denom = 1. + a.dot(c);
            if denom < 1e-8 {
                return Err(invalid.into());
            }
            shifts.push((a + c) / denom);
        }
        let inset = t.max(b);
        for i in 0..n {
            let j = (i + 1) % n;
            if (points[j] - points[i] + (shifts[j] - shifts[i]) * inset).dot(edges[i]) < 1e-5 {
                return Err("INVALID_PROFILE offset collapses an edge".into());
            }
        }
        let ring = |distance: f64, z: f64| {
            (0..n)
                .map(|i| (points[i] + shifts[i] * distance).extend(z))
                .collect::<Vec<_>>()
        };
        let mut rings = vec![ring(b, 0.)];
        if b > 0. {
            rings.extend([ring(0., b), ring(0., h - b)])
        }
        rings.push(ring(b, h));
        if t > 0. {
            rings.push(ring(t - b, h));
            if b > 0. {
                rings.extend([ring(t, h - b), ring(t, b)])
            }
            rings.push(ring(t - b, 0.));
            rings.push(rings[0].clone())
        }
        let mut g = Geometry {
            rig: None,
            kind: "mesh".into(),
            size: D::ONE,
            segments: 0,
            rings: 0,
            vertices: Vec::with_capacity(vertices),
            indices: Vec::with_capacity(vertices * 3),
            profile: None,
            recipe: None,
            uvs: vec![],
        };
        for copy in 0..self.count {
            let delta = self.step_m * copy as f64;
            for flip in [None, mirror]
                .into_iter()
                .take(if mirror.is_some() { 2 } else { 1 })
            {
                let mut face = |poly: &[D], reverse: bool| {
                    let start = g.vertices.len() as u32;
                    for p in poly {
                        let mut q = *p + delta;
                        if let Some(axis) = flip {
                            q[axis] = -q[axis];
                        }
                        g.vertices.push(q)
                    }
                    for k in 1..poly.len() as u32 - 1 {
                        let mut tri = [start, start + k, start + k + 1];
                        if reverse != flip.is_some() {
                            tri.swap(1, 2)
                        }
                        g.indices.extend(tri)
                    }
                };
                if t == 0. {
                    face(&rings[0], true);
                    face(rings.last().unwrap(), false);
                }
                for pair in rings.windows(2) {
                    for i in 0..n {
                        let j = (i + 1) % n;
                        face(&[pair[0][i], pair[0][j], pair[1][j], pair[1][i]], false);
                    }
                }
            }
        }
        debug_assert_eq!(vertices, g.vertices.len());
        g.indices.shrink_to_fit();
        g.profile = Some(Box::new(self));
        *spent += g.bytes();
        if *spent > 16 * 1024 * 1024 {
            return Err("PROFILE_LIMIT maximum 16 MiB generated per transaction or load".into());
        }
        g.validate()?;
        Ok(g)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    #[test]
    fn closed_shells_and_mirrored_winding() {
        for (wall, bevel) in [(0., 0.), (0.25, 0.), (0., 0.05), (0.25, 0.05)] {
            let recipe = json!({"outline_m":[[1,0],[3,0],[3,1],[1,1]],"height_m":2,"count":2,"step_m":[0,3,0],"wall_m":wall,"bevel_m":bevel,"mirror_axis":"x"});
            let mesh = Profile::parse(&recipe, None)
                .unwrap()
                .generate(&mut 0)
                .unwrap()
                .build();
            let mut edges = BTreeMap::new();
            let mut volume = 0.;
            assert_eq!(mesh.uv.len(), mesh.p.len());
            for t in mesh.i.chunks_exact(3) {
                let tri = [t[0], t[1], t[2]].map(|i| mesh.p[i as usize]);
                let [a, b, c] = tri;
                volume += a.dot(b.cross(c)) / 6.;
                let normal = (b - a).cross(c - a).normalize();
                for i in 0..3 {
                    assert!((mesh.n[t[i] as usize] - normal).length() < 1e-8);
                    let key = |p: D| p.to_array().map(|v| (v * 1e8).round() as i64);
                    let (u, v) = (key(tri[i]), key(tri[(i + 1) % 3]));
                    *edges.entry((u, v)).or_insert(0) += 1;
                }
            }
            assert!(edges
                .iter()
                .all(|(&(u, v), &count)| count == 1 && edges.get(&(v, u)) == Some(&1)));
            let expected = if wall > 0. { 10. } else { 16. };
            if bevel == 0. {
                assert!((volume - expected).abs() < 1e-9)
            } else {
                assert!(volume < expected && volume > expected * 0.97)
            }
        }
    }
}
