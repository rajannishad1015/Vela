// Polygon cages in local metres (+Z up). Geometry is immutable once published.
// Save the original cage and typed operations, never a second copy of the result.
use crate::{geometry::Geometry, scene::Result};
use glam::{DQuat, DVec3 as D, EulerRot};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as V};
use std::collections::{BTreeMap as Map, BTreeSet as Set};
mod atlas;
mod boolean;
pub mod cuts;
mod detail;
mod retopo;
pub mod sculpt;
mod uv;
mod voxel;
type Face = Vec<usize>;
const EPS: f64 = 1e-7;
const MAX: usize = 100_000;
fn ensure(ok: bool, msg: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(format!("INVALID_MODIFIER {msg}"))
    }
}
fn limit(ok: bool) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err("MODIFIER_LIMIT reduce input, levels or steps".into())
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Cage {
    #[serde(skip)]
    detail: detail::State,
    #[serde(skip)]
    charts: Vec<Vec<[f32; 2]>>,
    #[serde(skip)]
    seams: Set<(usize, usize)>,
    #[serde(skip)]
    groups: Vec<usize>,
    #[serde(skip)]
    free: bool,
    v: Vec<D>,
    f: Vec<Face>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    uv: Vec<[f32; 2]>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, tag = "op", rename_all = "snake_case")]
enum Step {
    Sculpt(sculpt::Stroke),
    Multires {
        level: usize,
    },
    ApplyMultires,
    Mask {
        action: detail::MaskAction,
    },
    VoxelRemesh {
        voxel_m: f64,
        #[serde(default = "level")]
        smoothing: u8,
    },
    Retopology {
        target_faces: usize,
    },
    QuadRemesh {
        edge_m: f64,
    },
    OptimizeMesh,
    Decimate {
        ratio: f64,
    },
    Seams {
        edges: Vec<[usize; 2]>,
        #[serde(default)]
        clear: bool,
    },
    Unfold {
        #[serde(default = "atlas::gutter")]
        padding: f64,
        #[serde(default)]
        replace_uv: bool,
    },
    UvPack {
        #[serde(default = "atlas::gutter")]
        padding: f64,
    },
    UvEdit {
        #[serde(default)]
        faces: Vec<usize>,
        #[serde(default)]
        corners: Vec<[usize; 2]>,
        #[serde(default)]
        offset: [f64; 2],
        #[serde(default = "uv::one")]
        scale_uv: [f64; 2],
        #[serde(default)]
        degrees: f64,
    },
    Unwrap {
        #[serde(default = "atlas::gutter")]
        padding: f64,
        #[serde(default)]
        replace_uv: bool,
    },
    LoopCut {
        edge: [usize; 2],
        #[serde(default = "middle")]
        factor: f64,
        #[serde(default = "single_cut")]
        cuts: usize,
    },
    Knife {
        face: usize,
        from: [usize; 2],
        to: [usize; 2],
        factors: [f64; 2],
    },
    Snap {
        vertices: Vec<usize>,
        step_m: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        axis: Option<String>,
        #[serde(default)]
        delta_m: D,
    },
    Move {
        vertices: Vec<usize>,
        delta_m: D,
    },
    Inset {
        face: usize,
        factor: f64,
    },
    Extrude {
        face: usize,
        distance_m: f64,
        #[serde(default = "one")]
        factor: f64,
    },
    Delete {
        face: usize,
    },
    Bevel {
        width_m: f64,
    },
    Subdivide {
        #[serde(default = "level")]
        levels: u8,
    },
    Boolean {
        mode: Mode,
        tool: Tool,
    },
    Optimize {
        #[serde(default = "epsilon")]
        tolerance_m: f64,
    },
    Triangulate,
    Quads,
    Transform {
        #[serde(default)]
        position_m: D,
        #[serde(default)]
        rotation_deg: D,
        #[serde(default = "unit")]
        scale: D,
    },
}
fn single_cut() -> usize {
    1
}
fn middle() -> f64 {
    0.5
}
fn one() -> f64 {
    1.
}
fn level() -> u8 {
    1
}
fn epsilon() -> f64 {
    EPS
}
fn unit() -> D {
    D::ONE
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Mode {
    Difference,
    Union,
    Intersection,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Tool {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    center_m: D,
    #[serde(default)]
    rotation_deg: D,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    size_m: Option<D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    radius_m: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    height_m: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    segments: Option<u32>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    #[serde(skip)]
    detail: detail::State,
    base: Cage,
    steps: Vec<Step>,
    #[serde(default)]
    reproject: bool,
    // Measured during evaluation. Never trust counters from project files.
    #[serde(skip)]
    pub(crate) replay_work: usize,
    #[serde(skip)]
    pub(crate) grid: usize,
    #[serde(skip)]
    dense_sculpt: bool,
}
fn average(p: &[D]) -> D {
    p.iter().copied().sum::<D>() / p.len() as f64
}
fn normal(p: &[D]) -> Result<D> {
    let n = (1..p.len() - 1)
        .map(|i| (p[i] - p[0]).cross(p[i + 1] - p[0]))
        .sum::<D>();
    ensure(n.length() > 1e-13, "degenerate polygon")?;
    Ok(n.normalize())
}
fn convex(p: &[D], n: D) -> bool {
    (0..p.len()).all(|i| {
        let b = p[(i + 1) % p.len()];
        (b - p[i]).cross(p[(i + 2) % p.len()] - b).dot(n) >= -1e-10
    })
}
fn key(a: usize, b: usize) -> (usize, usize) {
    (a.min(b), a.max(b))
}
#[derive(Default)]
struct Edge {
    a: usize,
    b: usize,
    left: usize,
    right: Option<usize>,
    mid: usize,
}
type Edges = Map<(usize, usize), Edge>;
impl Cage {
    fn new() -> Self {
        Self {
            detail: Default::default(),
            charts: vec![],
            seams: Set::new(),
            groups: vec![],
            free: false,
            v: vec![],
            f: vec![],
            uv: vec![],
        }
    }
    fn points(&self, f: &Face) -> Vec<D> {
        f.iter().map(|&i| self.v[i]).collect()
    }
    fn bytes(&self) -> usize {
        self.v.len() * 24
            + self.uv.len() * 8
            + self.f.iter().map(|f| 24 + 8 * f.len()).sum::<usize>()
    }
    fn check(&self) -> Result<()> {
        limit(
            self.v.len() <= MAX
                && self.f.len() <= MAX
                && self.f.iter().map(Vec::len).sum::<usize>() <= 400000,
        )?;
        ensure(
            !self.f.is_empty()
                && self
                    .v
                    .iter()
                    .all(|p| p.is_finite() && p.abs().max_element() <= 1e6),
            "empty or invalid coordinates",
        )?;
        ensure(
            self.uv.is_empty()
                || self.uv.len() == self.v.len()
                    && self.uv.iter().flatten().all(|x| x.abs() <= 1e5),
            "UV layout",
        )?;
        for f in &self.f {
            if let &[a, b, c] = f.as_slice() {
                ensure(
                    a.max(b).max(c) < self.v.len() && a != b && b != c && a != c,
                    "invalid polygon indices",
                )?;
                ensure(
                    (self.v[b] - self.v[a])
                        .cross(self.v[c] - self.v[a])
                        .length()
                        > 1e-13,
                    "degenerate polygon",
                )?;
                continue;
            }
            ensure(
                (3..=512).contains(&f.len())
                    && f.iter().all(|&x| x < self.v.len())
                    && f.iter().copied().collect::<Set<_>>().len() == f.len(),
                "invalid polygon indices",
            )?;
            let p = self.points(f);
            let n = normal(&p)?;
            ensure(convex(&p, n), "concave polygon, triangulate before editing")?;
        }
        Ok(())
    }
    fn edges(&self, closed: bool) -> Result<Edges> {
        let mut e = Edges::new();
        for (id, f) in self.f.iter().enumerate() {
            for (i, &a) in f.iter().enumerate() {
                let b = f[(i + 1) % f.len()];
                if let Some(old) = e.get_mut(&key(a, b)) {
                    ensure(
                        old.a == b && old.right.is_none(),
                        "nonmanifold or inconsistent winding",
                    )?;
                    old.right = Some(id)
                } else {
                    e.insert(
                        key(a, b),
                        Edge {
                            a,
                            b,
                            left: id,
                            ..Default::default()
                        },
                    );
                }
            }
        }
        ensure(
            !closed || e.values().all(|x| x.right.is_some()),
            "closed solid required",
        )?;
        Ok(e)
    }
    fn from(g: &Geometry) -> Result<Self> {
        let mut m = Self::new();
        let h = g.size * 0.5;
        match g.kind.as_str() {
            "box" | "plane" => {
                let z = if g.kind == "box" { h.z } else { 0. };
                for k in [-z, z] {
                    for (x, y) in [(-h.x, -h.y), (h.x, -h.y), (h.x, h.y), (-h.x, h.y)] {
                        m.v.push(D::new(x, y, k))
                    }
                }
                m.f = vec![
                    vec![0, 3, 2, 1],
                    vec![4, 5, 6, 7],
                    vec![0, 1, 5, 4],
                    vec![1, 2, 6, 5],
                    vec![2, 3, 7, 6],
                    vec![3, 0, 4, 7],
                ];
                if g.kind == "plane" {
                    m.v.truncate(4);
                    m.f = vec![vec![0, 1, 2, 3]]
                }
            }
            "cylinder" => {
                let n = g.segments as usize;
                for z in [-h.z, h.z] {
                    for i in 0..n {
                        let (s, c) = (std::f64::consts::TAU * i as f64 / n as f64).sin_cos();
                        m.v.push(D::new(h.x * c, h.y * s, z))
                    }
                }
                for i in 0..n {
                    let j = (i + 1) % n;
                    m.f.push(vec![i, j, n + j, n + i])
                }
                m.f.push((0..n).rev().collect());
                m.f.push((n..2 * n).collect());
            }
            "sphere" => {
                limit(g.triangles() <= MAX)?;
                let buf = g.build();
                m.v = buf.p.into_iter().map(|p| p * g.size).collect();
                m.f = buf
                    .i
                    .chunks_exact(3)
                    .map(|a| a.iter().map(|&i| i as usize).collect())
                    .collect();
                m.weld(EPS)?;
            }
            "mesh" => {
                ensure(
                    g.profile.is_none(),
                    "use set_profile for parametric profiles",
                )?;
                m.v = g.vertices.clone();
                m.uv = g.uvs.clone();
                m.f = g
                    .indices
                    .chunks_exact(3)
                    .map(|a| a.iter().map(|&i| i as usize).collect())
                    .collect()
            }
            _ => return Err("INVALID_MODIFIER unsupported source".into()),
        }
        Ok(m)
    }
    fn transform(&mut self, t: D, r: D, s: D) -> Result<()> {
        ensure(
            s.min_element() > 0. && r.abs().max_element() <= 1e6,
            "scale or rotation",
        )?;
        let r = r * (std::f64::consts::PI / 180.);
        let q = DQuat::from_euler(EulerRot::ZYX, r.z, r.y, r.x);
        for p in &mut self.v {
            *p = q * (*p * s) + t
        }
        Ok(())
    }
    fn extrude(&mut self, id: usize, d: f64, k: f64) -> Result<()> {
        ensure(
            id < self.f.len()
                && (0.001..=5.).contains(&k)
                && (d.abs() > EPS || d == 0. && k < 1. - EPS),
            "face, distance or factor",
        )?;
        let a = self.f[id].clone();
        let p = self.points(&a);
        let c = average(&p);
        let n = normal(&p)?;
        let start = self.v.len();
        self.v.extend(p.iter().map(|&x| c + (x - c) * k + n * d));
        self.f[id] = (start..self.v.len()).collect();
        for (i, &x) in a.iter().enumerate() {
            let j = (i + 1) % a.len();
            self.f.push(vec![x, a[j], start + j, start + i])
        }
        Ok(())
    }
    fn subdivide(&self) -> Result<Self> {
        let mut edges = self.edges(false)?;
        limit(
            edges.len() + self.v.len() + self.f.len() <= MAX
                && self.f.iter().map(Vec::len).sum::<usize>() <= MAX,
        )?;
        let centers: Vec<_> = self.f.iter().map(|f| average(&self.points(f))).collect();
        let mut sums = vec![(D::ZERO, 0usize, D::ZERO, 0usize); self.v.len()];
        for (i, f) in self.f.iter().enumerate() {
            for &a in f {
                sums[a].0 += centers[i]
            }
        }
        let mut out = Self::new();
        out.v.resize(self.v.len(), D::ZERO);
        for e in edges.values_mut() {
            let s = self.v[e.a] + self.v[e.b];
            for (i, j) in [(e.a, e.b), (e.b, e.a)] {
                let a = &mut sums[i];
                a.0 += s;
                a.1 += 1;
                if e.right.is_none() {
                    a.2 += self.v[j];
                    a.3 += 1
                }
            }
            e.mid = out.v.len();
            out.v.push(if let Some(r) = e.right {
                (s + centers[e.left] + centers[r]) * 0.25
            } else {
                s * 0.5
            });
        }
        for (i, (sum, n, b, c)) in sums.into_iter().enumerate() {
            ensure(c == 0 || c == 2, "nonmanifold boundary")?;
            let p = self.v[i];
            let n = n as f64;
            out.v[i] = if c == 2 {
                (p * 6. + b) / 8.
            } else if n == 0. {
                p
            } else {
                (sum / n + p * (n - 3.)) / n
            };
        }
        for (id, f) in self.f.iter().enumerate() {
            let c = out.v.len();
            out.v.push(centers[id]);
            for (i, &x) in f.iter().enumerate() {
                out.f.push(vec![
                    x,
                    edges[&key(x, f[(i + 1) % f.len()])].mid,
                    c,
                    edges[&key(x, f[(i + f.len() - 1) % f.len()])].mid,
                ])
            }
        }
        Ok(out)
    }
    fn bevel(&self, w: f64) -> Result<Self> {
        ensure(w > EPS, "positive bevel width required")?;
        let edges = self.edges(true)?;
        limit(edges.len() * 2 <= MAX)?;
        let mut out = Self::new();
        let mut corners = Map::new();
        let mut rings = vec![Map::new(); self.v.len()];
        for (id, f) in self.f.iter().enumerate() {
            let p = self.points(f);
            let n = normal(&p)?;
            let count = p.len();
            let mut face = vec![];
            for (i, &x) in p.iter().enumerate() {
                let l = (p[(i + count - 1) % count] - x).normalize();
                let r = (p[(i + 1) % count] - x).normalize();
                let sin = l.cross(r).length();
                ensure(
                    sin > EPS && (x - p[0]).dot(n).abs() < EPS,
                    "bevel needs planar polygons with distinct corners",
                )?;
                corners.insert((id, f[i]), out.v.len());
                face.push(out.v.len());
                out.v.push(x + (l + r) * (w / sin));
            }
            for i in 0..count {
                let j = (i + 1) % count;
                ensure(
                    (out.v[face[j]] - out.v[face[i]]).dot(p[j] - p[i]) > EPS * EPS,
                    "reduce bevel width",
                )?
            }
            out.f.push(face);
        }
        for e in edges.values() {
            let (a, b, i, j) = (e.a, e.b, e.left, e.right.unwrap());
            let (u, v, x, y) = (
                corners[&(i, a)],
                corners[&(i, b)],
                corners[&(j, a)],
                corners[&(j, b)],
            );
            ensure(
                out.v[u].distance(out.v[x]) > EPS,
                "merge coplanar seams before bevel",
            )?;
            out.f.push(vec![v, u, x, y]);
            rings[a].insert(x, u);
            rings[b].insert(v, y);
        }
        for ring in rings {
            if let Some(&start) = ring.keys().next() {
                let mut i = start;
                let mut q = vec![];
                loop {
                    ensure(q.len() < ring.len(), "bad corner ring")?;
                    q.push(i);
                    i = *ring.get(&i).ok_or("INVALID_MODIFIER open bevel ring")?;
                    if i == start {
                        break;
                    }
                }
                ensure(q.len() == ring.len(), "disconnected corner")?;
                out.f.push(q);
            }
        }
        Ok(out)
    }
    fn weld(&mut self, t: f64) -> Result<()> {
        ensure((1e-9..=1.).contains(&t), "weld tolerance 1e-9..1 metre")?;
        let mut grid: std::collections::HashMap<[i64; 3], Vec<usize>> = Default::default();
        let mut v = Vec::<D>::new();
        let mut remap = vec![];
        for &p in &self.v {
            let [a, b, c] = (p / t).floor().as_i64vec3().to_array();
            let mut found = None;
            'outer: for x in a - 1..=a + 1 {
                for y in b - 1..=b + 1 {
                    for z in c - 1..=c + 1 {
                        if let Some(list) = grid.get(&[x, y, z]) {
                            for &i in list {
                                if p.distance_squared(v[i]) <= t * t {
                                    found = Some(i);
                                    break 'outer;
                                }
                            }
                        }
                    }
                }
            }
            let j = found.unwrap_or_else(|| {
                let i = v.len();
                grid.entry([a, b, c]).or_default().push(i);
                v.push(p);
                i
            });
            remap.push(j)
        }
        let mut seen = Set::new();
        let mut faces = vec![];
        for face in &self.f {
            let mut ids = Set::new();
            let f: Face = face
                .iter()
                .map(|&i| remap[i])
                .filter(|i| ids.insert(*i))
                .collect();
            if f.len() >= 3
                && seen.insert(ids)
                && normal(&f.iter().map(|&i| v[i]).collect::<Vec<_>>()).is_ok()
            {
                faces.push(f)
            }
        }
        self.f = faces;
        self.v = v;
        self.compact();
        Ok(())
    }
    fn compact(&mut self) {
        let mut map = vec![usize::MAX; self.v.len()];
        let mut v = vec![];
        for f in &mut self.f {
            for i in f {
                if map[*i] == usize::MAX {
                    map[*i] = v.len();
                    v.push(self.v[*i])
                }
                *i = map[*i]
            }
        }
        self.v = v;
    }
    fn quads(&mut self) -> Result<()> {
        let mut pairs = vec![];
        for e in self.edges(false)?.values() {
            if let Some(j) = e.right {
                let (i, a, b) = (e.left, e.a, e.b);
                if self.f[i].len() != 3 || self.f[j].len() != 3 {
                    continue;
                }
                let other = |id: usize| *self.f[id].iter().find(|&&x| x != a && x != b).unwrap();
                let q = vec![a, other(j), b, other(i)];
                let p = self.points(&q);
                let n = normal(&self.points(&self.f[i]))?;
                if (p[1] - p[0]).dot(n).abs() <= EPS
                    && (0..4).all(|k| {
                        (p[(k + 1) % 4] - p[k]).cross(p[(k + 3) % 4] - p[k]).dot(n) > 1e-12
                    })
                {
                    pairs.push((p[0].distance_squared(p[2]), i, j, q))
                }
            }
        }
        pairs.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut used = vec![false; self.f.len()];
        let mut out = vec![];
        for (_, i, j, q) in pairs {
            if !used[i] && !used[j] {
                used[i] = true;
                used[j] = true;
                out.push(q)
            }
        }
        for (i, f) in self.f.drain(..).enumerate() {
            if !used[i] {
                out.push(f)
            }
        }
        self.f = out;
        Ok(())
    }
    // A center fan retains collinear segments along Boolean seams.
    fn triangles(&mut self) -> Result<Vec<Face>> {
        let mut tris = vec![];
        for f in &self.f {
            let p = self.points(f);
            let n = p.len();
            if n > 3
                && (0..n).any(|i| {
                    (p[(i + 1) % n] - p[i])
                        .cross(p[(i + 2) % n] - p[i])
                        .length()
                        < 1e-11
                })
            {
                let c = self.v.len();
                self.v.push(average(&p));
                if !self.uv.is_empty() {
                    let uv = f
                        .iter()
                        .map(|&i| glam::Vec2::from_array(self.uv[i]))
                        .sum::<glam::Vec2>()
                        / n as f32;
                    self.uv.push(uv.to_array());
                }
                for i in 0..n {
                    tris.push(vec![c, f[i], f[(i + 1) % n]])
                }
            } else {
                for i in 1..n - 1 {
                    tris.push(vec![f[0], f[i], f[i + 1]])
                }
            }
            limit(tris.len() <= 200000 && self.v.len() <= MAX)?;
        }
        Ok(tris)
    }
}
impl Step {
    fn indexed(&self) -> bool {
        matches!(
            self,
            Step::Sculpt(_)
                | Step::Multires { .. }
                | Step::ApplyMultires
                | Step::Mask { .. }
                | Step::VoxelRemesh { .. }
                | Step::Decimate { .. }
        )
    }
}
impl Recipe {
    pub(crate) fn bake_source(&self, spent: &mut usize, work: &mut usize) -> Result<Geometry> {
        let end = self
            .steps
            .iter()
            .rposition(|s| {
                matches!(
                    s,
                    Step::Retopology { .. }
                        | Step::QuadRemesh { .. }
                        | Step::Decimate { .. }
                        | Step::VoxelRemesh { .. }
                )
            })
            .ok_or("MISSING_SOURCE specify source or remesh first")?;
        let mut prefix = self.clone();
        prefix.steps.truncate(end);
        // Restore indexed input shading on an unmodified triangle mesh.
        if end == 0 && prefix.base.f.iter().all(|f| f.len() == 3) {
            let g = Geometry {
                rig: None,
                kind: "mesh".into(),
                size: D::ONE,
                segments: 0,
                rings: 0,
                vertices: prefix.base.v,
                indices: prefix
                    .base
                    .f
                    .into_iter()
                    .flatten()
                    .map(|k| k as u32)
                    .collect(),
                uvs: vec![],
                profile: None,
                recipe: None,
            };
            g.validate()?;
            *spent += g.bytes();
            limit(*spent <= 16 * 1024 * 1024)?;
            return Ok(g);
        }
        prefix.generate(spent, work)
    }
    pub(crate) fn has_uv(&self) -> bool {
        (!self.reproject && !self.base.uv.is_empty())
            || self
                .steps
                .iter()
                .any(|s| matches!(s, Step::Unwrap { .. } | Step::Unfold { .. }))
    }
    pub(crate) fn schema(&self) -> u32 {
        if self.steps.iter().any(|s| {
            matches!(
                s,
                Step::Retopology { .. } | Step::QuadRemesh { .. } | Step::OptimizeMesh
            )
        }) {
            return 10;
        }
        if self.dense_sculpt
            || self.steps.iter().any(|s| match s {
                Step::Sculpt(t) => t.brush == sculpt::Brush::Mask,
                _ => s.indexed(),
            })
        {
            return 9;
        }
        if self.steps.iter().any(|s| matches!(s, Step::Sculpt(_))) {
            return 8;
        }
        if self.steps.iter().any(|s| {
            matches!(
                s,
                Step::Seams { .. }
                    | Step::Unfold { .. }
                    | Step::UvEdit { .. }
                    | Step::UvPack { .. }
            )
        }) {
            return 7;
        }
        if self.steps.iter().any(|s| matches!(s, Step::Unwrap { .. })) {
            return 6;
        }
        if self.steps.iter().any(|s| {
            matches!(
                s,
                Step::LoopCut { .. } | Step::Knife { .. } | Step::Snap { .. }
            )
        }) {
            5
        } else {
            4
        }
    }
    pub fn bytes(&self) -> usize {
        192 + self.detail.mask.len()
            + self.base.bytes()
            + self
                .steps
                .iter()
                .map(|s| {
                    std::mem::size_of::<Step>()
                        + if let Step::Sculpt(stroke) = s {
                            24 * stroke.points_m.len()
                        } else if let Step::Move { vertices, .. } | Step::Snap { vertices, .. } = s
                        {
                            8 * vertices.len()
                        } else if let Step::Seams { edges, .. } = s {
                            edges.len() * 16
                        } else if let Step::UvEdit { faces, corners, .. } = s {
                            faces.len() * 8 + corners.len() * 16
                        } else {
                            0
                        }
                })
                .sum::<usize>()
    }
    pub fn summary(&self, full: bool) -> V {
        let mut v = json!({"steps":self.steps.len(),"base_vertices":self.base.v.len(),"base_faces":self.base.f.len(),"reproject":self.reproject});
        if self.schema() >= 9 {
            v["multires_level"] = json!(self.detail.level);
            v["highest_level"] = json!(self.detail.highest);
            v["masked_vertices"] = json!(self.detail.mask.iter().filter(|x| **x != 0).count());
        }
        if full {
            v["stack"] = json!(self.steps)
        }
        v
    }
    pub fn edit(g: &Geometry, v: &V, spent: &mut usize, work: &mut usize) -> Result<Geometry> {
        let mut r = if let Some(old) = &g.recipe {
            (**old).clone()
        } else {
            Self {
                detail: Default::default(),
                base: Cage::from(g)?,
                steps: vec![],
                reproject: false,
                replay_work: 0,
                grid: 0,
                dense_sculpt: false,
            }
        };
        if let Some(x) = v.get("reproject") {
            r.reproject = x.as_bool().ok_or("INVALID_MODIFIER reproject boolean")?
        }
        let steps: Vec<Step> = serde_json::from_value(v["steps"].clone())
            .map_err(|e| format!("INVALID_MODIFIER {e}"))?;
        let index = |k: &str, d: usize| -> Result<usize> {
            match v.get(k) {
                None => Ok(d),
                Some(x) => x
                    .as_u64()
                    .filter(|&n| n <= 64)
                    .map(|n| n as usize)
                    .ok_or("INVALID_MODIFIER index or remove".into()),
            }
        };
        let i = index("index", r.steps.len())?;
        let n = index("remove", 0)?;
        ensure(
            i + n <= r.steps.len() && (!steps.is_empty() || n > 0),
            "invalid or empty splice",
        )?;
        // A final sculpt step always publishes smooth, indexed triangles in cage order.
        // Only reuse that result for pure appends. Splices and reloads replay the base.
        let append = i == r.steps.len()
            && r.steps.last().is_some_and(Step::indexed)
            && steps
                .iter()
                .all(|s| matches!(s, Step::Sculpt(_) | Step::Mask { .. }))
            && v.get("reproject").is_none();
        r.steps.splice(i..i + n, steps);
        if append {
            let start = *work;
            *work = work
                .checked_sub(r.replay_work)
                .ok_or("MODIFIER_LIMIT work budget")?;
            let m = r.run(sculpt_result(g), i, work)?;
            r.replay_work = start - *work;
            return r.finish(m, spent);
        }
        r.generate(spent, work)
    }
    fn evaluate(&self, work: &mut usize) -> Result<Cage> {
        limit(self.steps.len() <= 64 && self.bytes() <= 8 * 1024 * 1024)?;
        let mut m = self.base.clone();
        m.check()?;
        if self.reproject {
            m.uv.clear()
        }
        self.run(m, 0, work)
    }
    fn run(&self, mut m: Cage, from: usize, work: &mut usize) -> Result<Cage> {
        limit(self.steps.len() <= 64 && self.bytes() <= 8 * 1024 * 1024)?;
        let mut hierarchy = detail::Pyramid::default();
        for (i, s) in self.steps.iter().enumerate().skip(from) {
            let result = (|| -> Result<()> {
                *work = work
                    .checked_sub(m.v.len() + m.f.len() + 64)
                    .ok_or("MODIFIER_LIMIT work budget")?;
                if (!m.charts.is_empty() || !m.seams.is_empty())
                    && !matches!(
                        s,
                        Step::Move { .. }
                            | Step::Transform { .. }
                            | Step::Snap { .. }
                            | Step::Unwrap { .. }
                            | Step::Unfold { .. }
                            | Step::UvEdit { .. }
                            | Step::UvPack { .. }
                            | Step::Seams { .. }
                    )
                {
                    return Err(
                        "UV_CONFLICT remove UV and seam steps before changing topology".into(),
                    );
                }
                if !m.uv.is_empty()
                    && !matches!(
                        s,
                        Step::Move { .. }
                            | Step::Snap { .. }
                            | Step::Transform { .. }
                            | Step::Seams { .. }
                            | Step::Unfold {
                                replace_uv: true,
                                ..
                            }
                            | Step::Unwrap {
                                replace_uv: true,
                                ..
                            }
                    )
                {
                    return Err("UV_CONFLICT topology edit requires explicit reproject=true".into());
                }
                if m.detail.highest > 0
                    && !matches!(
                        s,
                        Step::Multires { .. }
                            | Step::ApplyMultires
                            | Step::Sculpt(_)
                            | Step::Mask { .. }
                    )
                {
                    return Err("MULTIRES_CONFLICT apply active level first".into());
                }
                if !m.detail.mask.is_empty()
                    && !matches!(
                        s,
                        Step::Multires { .. }
                            | Step::ApplyMultires
                            | Step::Sculpt(_)
                            | Step::Mask { .. }
                    )
                {
                    return Err("MASK_CONFLICT clear the mask first".into());
                }
                match s {
                    Step::Multires { level } => m.level(&mut hierarchy, *level, work)?,
                    Step::ApplyMultires => {
                        ensure(m.detail.highest > 0, "no multires levels")?;
                        hierarchy = Default::default();
                        m.detail.level = 0;
                        m.detail.highest = 0;
                    }
                    Step::Mask { action } => m.mask_edit(*action, work)?,
                    Step::VoxelRemesh { voxel_m, smoothing } => {
                        m.voxel_remesh(*voxel_m, *smoothing, work)?
                    }
                    Step::Retopology { target_faces } => {
                        m.remesh_quads(Some(*target_faces), 0., work)?
                    }
                    Step::QuadRemesh { edge_m } => m.remesh_quads(None, *edge_m, work)?,
                    Step::OptimizeMesh => m.optimize_mesh(work)?,
                    Step::Decimate { ratio } => m.decimate(*ratio, work)?,
                    Step::Sculpt(stroke) => m.sculpt(stroke, work)?,
                    Step::Seams { edges, clear } => m.marks(edges, *clear, work)?,
                    Step::Unfold {
                        padding,
                        replace_uv,
                    } => {
                        if !m.charts.is_empty() && !replace_uv {
                            return Err("UV_CONFLICT set replace_uv to unfold again".into());
                        }
                        m.unfold(*padding, work)?
                    }
                    Step::UvPack { padding } => m.pack(m.points_uv(), *padding, work)?,
                    Step::UvEdit {
                        faces,
                        corners,
                        offset,
                        scale_uv,
                        degrees,
                    } => m.edit_uv(faces, corners, *offset, *scale_uv, *degrees, work)?,
                    Step::Unwrap {
                        padding,
                        replace_uv,
                    } => {
                        if !m.charts.is_empty() && !replace_uv {
                            return Err("UV_CONFLICT set replace_uv to repack".into());
                        }
                        m.unwrap_uv(*padding, work)?
                    }
                    Step::Move { vertices, delta_m } => {
                        ensure(
                            !vertices.is_empty() && vertices.len() <= MAX,
                            "select vertices",
                        )?;
                        let mut used = Set::new();
                        for &x in vertices {
                            ensure(
                                x < m.v.len() && used.insert(x),
                                "vertex missing or repeated",
                            )?;
                            m.v[x] += *delta_m
                        }
                    }
                    Step::LoopCut { edge, factor, cuts } => {
                        m.loop_cut(*edge, *factor, *cuts, work)?
                    }
                    Step::Knife {
                        face,
                        from,
                        to,
                        factors,
                    } => m.knife(*face, *from, *to, *factors, work)?,
                    Step::Snap {
                        vertices,
                        step_m,
                        axis,
                        delta_m,
                    } => m.snap(vertices, *step_m, axis.as_deref(), *delta_m)?,
                    Step::Inset { face, factor } => m.extrude(*face, 0., *factor)?,
                    Step::Extrude {
                        face,
                        factor,
                        distance_m,
                    } => {
                        ensure(distance_m.abs() > EPS, "nonzero distance")?;
                        m.extrude(*face, *distance_m, *factor)?
                    }
                    Step::Delete { face } => {
                        ensure(*face < m.f.len(), "face index")?;
                        m.f.remove(*face);
                        m.compact()
                    }
                    Step::Subdivide { levels } => {
                        limit((1..=4).contains(levels))?;
                        for _ in 0..*levels {
                            m = m.subdivide()?
                        }
                    }
                    Step::Bevel { width_m } => m = m.bevel(*width_m)?,
                    Step::Optimize { tolerance_m } => m.weld(*tolerance_m)?,
                    Step::Quads => m.quads()?,
                    Step::Triangulate => m.f = m.triangles()?,
                    Step::Transform {
                        position_m,
                        rotation_deg,
                        scale,
                    } => m.transform(*position_m, *rotation_deg, *scale)?,
                    Step::Boolean { mode, tool } => m = boolean::run(&m, tool, *mode, work)?,
                }
                if matches!(s, Step::Snap { .. } | Step::Move { .. }) {
                    ensure(
                        m.f.iter().all(|f| {
                            f.iter().enumerate().all(|(i, &a)| {
                                m.v[a].distance_squared(m.v[f[(i + 1) % f.len()]]) > 1e-24
                            })
                        }),
                        "move collapses an edge",
                    )?;
                }
                m.check()
            })();
            result.map_err(|e| format!("{e} at modifier {i}"))?;
        }
        Ok(m)
    }
    pub fn generate(mut self, spent: &mut usize, work: &mut usize) -> Result<Geometry> {
        let start = *work;
        let m = self.evaluate(work)?;
        self.replay_work = start - *work;
        self.finish(m, spent)
    }
    fn finish(mut self, mut m: Cage, spent: &mut usize) -> Result<Geometry> {
        self.dense_sculpt = self.steps.iter().any(|s| matches!(s, Step::Sculpt(_)))
            && (m.f.len() > 20000 || m.v.len() > 16384);
        self.detail = std::mem::take(&mut m.detail);
        self.grid = if m.free {
            0
        } else {
            (m.groups.iter().max().map_or(0, |n| n + 1) as f64)
                .sqrt()
                .ceil() as usize
        };
        m.split_seams();
        let tris = if m.f.iter().all(|f| f.len() == 3) {
            std::mem::take(&mut m.f)
        } else {
            m.triangles()?
        };
        if !m.groups.is_empty() {
            for t in &tris {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| glam::Vec2::from_array(m.uv[i]));
                ensure(
                    (b - a).perp_dot(c - a) > 1e-14,
                    "degenerate projected UV triangle",
                )?;
            }
        }
        let mut g = Geometry {
            rig: None,
            kind: "mesh".into(),
            size: D::ONE,
            segments: 0,
            rings: 0,
            vertices: vec![],
            indices: Vec::with_capacity(tris.len() * 3),
            uvs: vec![],
            profile: None,
            recipe: None,
        };
        let smooth = self
            .steps
            .iter()
            .rev()
            .find_map(|s| match s {
                s if s.indexed() => Some(true),
                Step::Retopology { .. } | Step::QuadRemesh { .. } | Step::Subdivide { .. } => {
                    Some(true)
                }
                Step::Boolean { .. } | Step::Bevel { .. } | Step::Extrude { .. } => Some(false),
                _ => None,
            })
            .unwrap_or_else(|| {
                self.steps
                    .first()
                    .is_some_and(|s| matches!(s, Step::OptimizeMesh))
                    && self.base.f.iter().all(|f| f.len() == 3)
            });
        if !m.uv.is_empty() || smooth {
            g.vertices = m.v;
            g.uvs = m.uv;
            if g.uvs.is_empty() {
                g.uvs = g
                    .vertices
                    .iter()
                    .map(|p| [p.x as f32, p.y as f32])
                    .collect()
            }
            g.indices
                .extend(tris.into_iter().flatten().map(|i| i as u32));
        } else {
            // Share coplanar corners. Split only across hard normals for flat shading.
            let mut ids = std::collections::HashMap::new();
            for tri in tris {
                let p = m.points(&tri);
                let n = normal(&p)?;
                let a = n.abs();
                let q = (n * 1e6).round().as_ivec3().to_array();
                for &i in &tri {
                    let id = ids.entry((i, q)).or_insert_with(|| {
                        let p = m.v[i];
                        let (u, v) = if a.z >= a.x.max(a.y) {
                            (p.x, p.y)
                        } else if a.x >= a.y {
                            (p.y, p.z)
                        } else {
                            (p.x, p.z)
                        };
                        g.uvs.push([u as f32, v as f32]);
                        g.vertices.push(p);
                        (g.vertices.len() - 1) as u32
                    });
                    g.indices.push(*id);
                }
                limit(g.vertices.len() <= MAX)?;
            }
        }
        g.recipe = Some(Box::new(self));
        *spent += g.bytes();
        limit(*spent <= 16 * 1024 * 1024)?;
        g.validate()?;
        Ok(g)
    }
}
fn sculpt_result(g: &Geometry) -> Cage {
    let mut m = Cage::new();
    if let Some(r) = g.recipe.as_ref() {
        m.detail = r.detail.clone()
    }
    m.v = g.vertices.clone();
    m.f = g
        .indices
        .chunks_exact(3)
        .map(|t| vec![t[0] as usize, t[1] as usize, t[2] as usize])
        .collect();
    m
}
fn evaluated(g: &Geometry) -> Result<Cage> {
    let m = match g.recipe.as_ref() {
        Some(r) if r.steps.last().is_some_and(Step::indexed) => sculpt_result(g),
        Some(r) => r.evaluate(&mut 12_000_000usize)?,
        None => Cage::from(g)?,
    };
    Ok(m)
}
pub fn edit_cage(g: &Geometry) -> Result<V> {
    // Reuse exact indexed render buffers already present on the worker.
    if let Some(r) = g
        .recipe
        .as_ref()
        .filter(|r| r.steps.last().is_some_and(Step::indexed))
    {
        if g.indices.len() > 60000 || g.vertices.len() > 16384 || r.schema() >= 9 {
            return Ok(
                json!({"indexed":true,"level":r.detail.level,"highest":r.detail.highest,"mask":r.detail.mask,"seams":[],"islands":[]}),
            );
        }
    }
    let m = evaluated(g)?;
    if m.v.len() > 16384 || m.f.len() > 20000 || m.f.iter().map(Vec::len).sum::<usize>() > 80000 {
        if m.v.len() <= detail::VERTS
            && m.f.len() <= detail::FACES
            && m.f.iter().all(|f| f.len() == 3)
            && m.uv.is_empty()
            && m.charts.is_empty()
            && m.seams.is_empty()
        {
            return Ok(json!({"v":m.v,"f":m.f,"seams":[],"islands":[],"dense":true}));
        }
        return Err(
            "EDIT_LIMIT use MCP for large polygon cages or triangulate a clean mesh first".into(),
        );
    }
    Ok(
        json!({"v":m.v,"f":m.f,"atlas":!m.charts.is_empty(),"seams":m.seams,"islands":m.groups,"free_uv":m.free,"custom_uv":!m.uv.is_empty()}),
    )
}
pub fn page(g: &Geometry, start: usize) -> Result<V> {
    let m = evaluated(g)?;
    let end = |n: usize| start.saturating_add(32).min(n);
    Ok(
        json!({"level":m.detail.level,"highest":m.detail.highest,"mask":&m.detail.mask[start.min(m.detail.mask.len())..end(m.detail.mask.len())],"start":start,"vertices":m.v.len(),"faces":m.f.len(),"vertices_m":&m.v[start.min(m.v.len())..end(m.v.len())],"polygons":&m.f[start.min(m.f.len())..end(m.f.len())],"seams":m.seams.iter().skip(start).take(32).collect::<Vec<_>>(),"seam_count":m.seams.len(),"islands":&m.groups[start.min(m.groups.len())..end(m.groups.len())],"free_uv":m.free,"uv_faces":&m.charts[start.min(m.charts.len())..end(m.charts.len())]}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cube() -> Cage {
        Cage::from(&Geometry::create(&json!({"size_m":[2,2,2]}), "box").unwrap()).unwrap()
    }
    fn vol(c: &Cage) -> f64 {
        c.edges(true).unwrap();
        let mut v = 0.;
        for f in &c.f {
            let p = c.points(f);
            for i in 1..p.len() - 1 {
                v += p[0].dot(p[i].cross(p[i + 1]))
            }
        }
        v / 6.
    }
    #[test]
    fn boolean_volume() {
        let tool: Tool = serde_json::from_value(
            json!({"type":"cylinder","height_m":4,"radius_m":0.5,"segments":32}),
        )
        .unwrap();
        let cut = boolean::run(&cube(), &tool, Mode::Difference, &mut 12_000_000).unwrap();
        assert!((vol(&cut) - (8. - 8. * (std::f64::consts::PI / 16.).sin())).abs() < 1e-8);
        let tool:Tool=serde_json::from_value(json!({"type":"box","size_m":[2,2,2],"center_m":[0.3,0.4,0.5],"rotation_deg":[12,25,35]})).unwrap();
        let mut v = vec![];
        for mode in [Mode::Union, Mode::Intersection, Mode::Difference] {
            v.push(vol(
                &boolean::run(&cube(), &tool, mode, &mut 12_000_000).unwrap()
            ));
        }
        assert!((v[0] + v[1] - 16.).abs() < 1e-8 && (v[1] + v[2] - 8.).abs() < 1e-8)
    }
    #[test]
    fn catmull_clark_and_bevel() {
        let sub = cube().subdivide().unwrap();
        assert_eq!((sub.v.len(), sub.f.len()), (26, 24));
        assert!((sub.v[0].x + 5. / 9.).abs() < 1e-10);
        let bevel = cube().bevel(0.2).unwrap();
        assert_eq!(bevel.f.len(), 26);
        assert!(vol(&bevel) < 8.);
        assert!(cube().bevel(1.01).is_err());
    }
    #[test]
    fn optimization() {
        let mut m = cube();
        let mut f = m.f[0].clone();
        m.v.push(m.v[f[0]] + D::X * 1e-9);
        f[0] = 8;
        m.f.push(f);
        m.v.push(D::ONE * 3.);
        m.weld(EPS).unwrap();
        assert_eq!((m.v.len(), m.f.len()), (8, 6));
        assert_eq!(vol(&m), 8.);
    }
}
