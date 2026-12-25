use crate::scene::{vector, Result};
use glam::DVec3 as D;
use serde::{Deserialize, Serialize};
use serde_json::Value as V;
use std::f64::consts::{PI, TAU};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Geometry {
    #[serde(skip)]
    pub rig: Option<std::sync::Arc<crate::rig::Binding>>,
    pub kind: String,
    pub size: D,
    pub segments: u32,
    pub rings: u32,
    pub vertices: Vec<D>,
    pub indices: Vec<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub uvs: Vec<[f32; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<Box<crate::profile::Profile>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipe: Option<Box<crate::modifiers::Recipe>>,
}
fn count(v: &V, k: &str, default: u32) -> Result<u32> {
    match v.get(k) {
        Some(x) => x
            .as_u64()
            .filter(|x| (3..=512).contains(x))
            .map(|x| x as u32)
            .ok_or(format!("OUT_OF_RANGE {k} expects 3..512")),
        None => Ok(default),
    }
}
impl Geometry {
    pub fn create(v: &V, kind: &str) -> Result<Self> {
        let mut g = Self {
            rig: None,
            kind: kind.into(),
            size: D::ONE,
            segments: 0,
            rings: 0,
            vertices: vec![],
            indices: vec![],
            profile: None,
            recipe: None,
            uvs: vec![],
        };
        match kind {
            "mesh" => {
                if let Some(uv) = v.get("uvs") {
                    g.uvs = serde_json::from_value(uv.clone())
                        .map_err(|_| "INVALID_UV use one UV pair per vertex")?
                }
                g.vertices = serde_json::from_value(v["vertices_m"].clone())
                    .map_err(|_| "INVALID_MESH vertices_m must be XYZ triples")?;
                g.indices = serde_json::from_value(v["indices"].clone())
                    .map_err(|_| "INVALID_MESH use flat triangle indices")?;
            }
            "box" | "plane" => {
                g.size = vector(v, "size_m", true)?.into();
                if kind == "plane" && g.size.z != 1. {
                    return Err("INVALID_PLANE size_m must be [width,depth,1]".into());
                }
            }
            "cylinder" | "sphere" => {
                let d = 2.
                    * v["radius_m"]
                        .as_f64()
                        .ok_or("INVALID_RADIUS radius_m required")?;
                g.size = D::new(
                    d,
                    d,
                    if kind == "sphere" {
                        d
                    } else {
                        v["height_m"]
                            .as_f64()
                            .ok_or("INVALID_HEIGHT height_m required")?
                    },
                );
                g.segments = count(v, "segments", 32)?;
                if kind == "sphere" {
                    g.rings = count(v, "rings", 16)?
                }
            }
            _ => return Err("INVALID_SHAPE unknown primitive".into()),
        }
        g.validate()?;
        Ok(g)
    }
    pub fn triangles(&self) -> usize {
        match self.kind.as_str() {
            "box" => 12,
            "plane" => 2,
            "cylinder" => 4 * self.segments as usize,
            "sphere" => 2 * (self.rings as usize - 1) * self.segments as usize,
            _ => self.indices.len() / 3,
        }
    }
    pub fn bytes(&self) -> usize {
        176 + self.rig.as_ref().map_or(0, |r| r.bytes())
            + self.recipe.as_ref().map_or(0, |r| r.bytes())
            + self.uvs.len() * 8
            + self.vertices.len() * 24
            + self.indices.len() * 4
            + self.profile.as_ref().map_or(0, |p| p.bytes())
    }
    pub fn validate(&self) -> Result<()> {
        if !self.uvs.is_empty()
            && (self.kind != "mesh"
                || self.uvs.len() != self.vertices.len()
                || !self.uvs.iter().flatten().all(|x| x.abs() <= 1e5))
        {
            return Err("INVALID_UV require one finite UV pair per mesh vertex".into());
        }
        if !self.size.is_finite()
            || self.size.min_element() < 0.00001
            || self.size.max_element() > 1e6
        {
            return Err("OUT_OF_RANGE invalid dimension".into());
        }
        let circ = (3..=512).contains(&self.segments);
        let valid = match self.kind.as_str() {
            "sphere" => {
                circ && (3..=512).contains(&self.rings) && self.size == D::splat(self.size.x)
            }
            "cylinder" => circ && self.rings == 0 && self.size.x == self.size.y,
            "plane" | "box" => {
                self.segments == 0 && self.rings == 0 && (self.kind != "plane" || self.size.z == 1.)
            }
            "mesh" => {
                if self.size != D::ONE
                    || self.indices.is_empty()
                    || self.indices.len() % 3 != 0
                    || self.vertices.len() > 100000
                    || self.indices.len() > 600000
                    || self
                        .vertices
                        .iter()
                        .any(|p| !p.is_finite() || p.abs().max_element() > 1e6)
                {
                    return Err("INVALID_MESH size or index count".into());
                }
                let mut normals = vec![D::ZERO; self.vertices.len()];
                let mut tris = self.indices.chunks_exact(3);
                for t in &mut tris {
                    let (a, b, c) = (t[0] as usize, t[1] as usize, t[2] as usize);
                    if a.max(b).max(c) >= self.vertices.len() {
                        return Err("INVALID_MESH index out of bounds".into());
                    }
                    let v = &self.vertices;
                    let normal = (v[b] - v[a]).cross(v[c] - v[a]);
                    if normal.length_squared() < 1e-28 {
                        return Err("INVALID_MESH degenerate triangle".into());
                    }
                    for i in [a, b, c] {
                        normals[i] += normal
                    }
                }
                if normals.iter().any(|n| n.length_squared() < 1e-28) {
                    return Err("INVALID_MESH unused vertex or cancelling winding".into());
                }
                return Ok(());
            }
            _ => false,
        };
        if !valid || !self.indices.is_empty() || !self.vertices.is_empty() {
            return Err("INVALID_GEOMETRY inconsistent fields".into());
        }
        Ok(())
    }
    pub fn bounds(&self) -> (D, D) {
        if self.kind == "mesh" {
            let mut lo = D::splat(f64::INFINITY);
            let mut hi = -lo;
            for &p in &self.vertices {
                lo = lo.min(p);
                hi = hi.max(p)
            }
            return (lo, hi);
        }
        let mut d = self.size * 0.5;
        if self.kind == "plane" {
            d.z = 0.
        }
        (-d, d)
    }
    // Primitive buffers use unit dimensions and are shared by all matching tessellations.
    pub fn build(&self) -> Mesh {
        let mut m = Mesh::default();
        let (s, r) = (self.segments, self.rings);
        match self.kind.as_str() {
            "mesh" => {
                m.uv = self.uvs.clone();
                m.p = self.vertices.clone();
                m.i = self.indices.clone();
                m.n = vec![D::ZERO; m.p.len()];
                for t in m.i.chunks_exact(3) {
                    let a = m.p[t[0] as usize];
                    let normal = (m.p[t[1] as usize] - a).cross(m.p[t[2] as usize] - a);
                    for &i in t {
                        m.n[i as usize] += normal
                    }
                }
                for n in &mut m.n {
                    *n = n.normalize()
                }
                if self.profile.is_some() {
                    for (p, n) in m.p.iter().zip(&m.n) {
                        let a = n.abs();
                        let (u, v) = if a.z >= a.x.max(a.y) {
                            (p.x, p.y)
                        } else if a.x >= a.y {
                            (p.y, p.z)
                        } else {
                            (p.x, p.z)
                        };
                        m.uv.push([u as f32, v as f32]);
                    }
                }
            }
            "box" | "plane" => {
                for (n, u, v) in [
                    (D::Z, D::X, D::Y),
                    (-D::Z, D::X, -D::Y),
                    (D::X, D::Y, D::Z),
                    (-D::X, -D::Y, D::Z),
                    (D::Y, -D::X, D::Z),
                    (-D::Y, D::X, D::Z),
                ] {
                    let h = m.p.len() as u32;
                    for (x, y) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
                        m.add(
                            u * (x - 0.5)
                                + v * (y - 0.5)
                                + if self.kind == "box" { n * 0.5 } else { D::ZERO },
                            n,
                            x,
                            y,
                        )
                    }
                    m.i.extend([h, h + 1, h + 2, h, h + 2, h + 3]);
                    if self.kind == "plane" {
                        break;
                    }
                }
            }
            "sphere" => {
                for j in 0..=r {
                    let v = j as f64 / r as f64;
                    let (z, rad) = ((v - 0.5) * PI).sin_cos();
                    for i in 0..=s {
                        let u = i as f64 / s as f64;
                        let (y, x) = (u * TAU).sin_cos();
                        let n = D::new(x * rad, y * rad, z);
                        m.add(n * 0.5, n, u, 1. - v);
                        if j < r && i < s {
                            let a = j * (s + 1) + i;
                            let b = a + s + 1;
                            if j > 0 {
                                m.i.extend([a, a + 1, b])
                            }
                            if j + 1 < r {
                                m.i.extend([a + 1, b + 1, b])
                            }
                        }
                    }
                }
            }
            "cylinder" => {
                for i in 0..=s {
                    let u = i as f64 / s as f64;
                    let (y, x) = (u * TAU).sin_cos();
                    let n = D::new(x, y, 0.);
                    for z in [-0.5, 0.5] {
                        m.add(n * 0.5 + D::Z * z, n, u, 0.5 - z)
                    }
                    if i < s {
                        let a = i * 2;
                        m.i.extend([a, a + 2, a + 1, a + 2, a + 3, a + 1])
                    }
                }
                for sign in [-1., 1.] {
                    let c = m.p.len() as u32;
                    let n = D::Z * sign;
                    m.add(n * 0.5, n, 0.5, 0.5);
                    for i in 0..s {
                        let (y, x) = (i as f64 / s as f64 * TAU * sign).sin_cos();
                        m.add(D::new(x, y, sign) * 0.5, n, x * 0.5 + 0.5, y * 0.5 + 0.5);
                        m.i.extend([c, c + 1 + i, c + 1 + (i + 1) % s])
                    }
                }
            }
            _ => unreachable!(),
        }
        m
    }
}
#[derive(Default)]
pub struct Mesh {
    pub p: Vec<D>,
    pub n: Vec<D>,
    pub uv: Vec<[f32; 2]>,
    pub i: Vec<u32>,
}
impl Mesh {
    fn add(&mut self, p: D, n: D, u: f64, v: f64) {
        self.p.push(p);
        self.n.push(n);
        self.uv.push([u as f32, v as f32])
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn winding_and_normals() {
        for k in ["box", "plane", "sphere", "cylinder"] {
            let g = Geometry::create(
                &serde_json::json!({"size_m":[1,1,1],"radius_m":0.5,"height_m":1}),
                k,
            )
            .unwrap();
            let m = g.build();
            assert_eq!(m.i.len(), 3 * g.triangles());
            for n in &m.n {
                assert!((n.length() - 1.).abs() < 1e-8)
            }
            for t in m.i.chunks_exact(3) {
                let a = m.p[t[0] as usize];
                let n = (m.p[t[1] as usize] - a).cross(m.p[t[2] as usize] - a);
                assert!(n.dot(m.n[t[0] as usize]) > 0., "{}", k)
            }
        }
    }
}
