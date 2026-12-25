use super::*;
use crate::geometry::Geometry;

fn mesh() -> Geometry {
    Geometry {
        rig: None,
        kind: "mesh".into(),
        size: D::ONE,
        segments: 0,
        rings: 0,
        vertices: vec![],
        indices: vec![],
        uvs: vec![],
        profile: None,
        recipe: None,
    }
}
pub(super) struct Fabric {
    pub id: u64,
    pub p: Vec<D>,
    v: Vec<D>,
    pin: Vec<bool>,
    links: Vec<(usize, usize, f64, bool)>,
    stiffness: f64,
    wind: D,
    grid: Geometry,
}
impl Fabric {
    pub fn new(
        id: u64,
        n: &Node,
        cols: usize,
        rows: usize,
        pins: &[usize],
        stiffness: f64,
        wind: D,
    ) -> Self {
        let mut p = vec![];
        let mut links = vec![];
        let mut grid = mesh();
        let width = cols + 1;
        let size = n.geo.as_ref().unwrap().size * n.scale;
        for y in 0..=rows {
            for x in 0..=cols {
                let u = x as f64 / cols as f64;
                let v = y as f64 / rows as f64;
                let i = p.len();
                p.push(n.pos + n.rot * (D::new(u - 0.5, 0.5 - v, 0.) * size));
                grid.uvs.push([u as f32, (1. - v) as f32]);
                let mut link = |j: usize, bend: bool| links.push((i, j, p[i].distance(p[j]), bend));
                if x > 0 {
                    link(i - 1, false)
                }
                if y > 0 {
                    link(i - width, false)
                }
                if x > 1 {
                    link(i - 2, true)
                }
                if y > 1 {
                    link(i - 2 * width, true)
                }
                if x > 0 && y > 0 {
                    link(i - width - 1, false);
                    links.push((i - 1, i - width, p[i - 1].distance(p[i - width]), false));
                    let a = i as u32;
                    let b = a - width as u32;
                    grid.indices.extend([b - 1, a - 1, a, b - 1, a, b]);
                }
            }
        }
        let mut pin = vec![false; p.len()];
        for &i in pins {
            pin[i] = true;
        }
        Self {
            id,
            v: vec![D::ZERO; p.len()],
            p,
            pin,
            links,
            stiffness,
            wind,
            grid,
        }
    }
    pub fn step(&mut self, bodies: &[Body], time: f64) {
        for i in 0..self.p.len() {
            if self.pin[i] {
                continue;
            }
            let gust = 0.73 + 0.27 * (time * 4.1 + self.p[i].x * 2.2 + self.p[i].z * 1.5).sin();
            self.v[i] = (self.v[i] + (G + self.wind * gust) * DT) * 0.992;
            self.p[i] += self.v[i] * DT;
        }
        // Project stretch, shear and weaker two-edge bend links. Apply every position
        // correction to velocity too, equivalent to reconstructing it from the old point.
        for _ in 0..5 {
            for &(i, j, rest, bend) in &self.links {
                let count = (!self.pin[i]) as u8 + (!self.pin[j]) as u8;
                if count == 0 {
                    continue;
                }
                let d = self.p[j] - self.p[i];
                let len = d.length();
                if len < 1e-10 {
                    continue;
                }
                let factor = if bend { 0.12 } else { 1. };
                let delta = d * ((len - rest) / len * self.stiffness * factor / count as f64);
                if !self.pin[i] {
                    self.p[i] += delta;
                    self.v[i] += delta / DT;
                }
                if !self.pin[j] {
                    self.p[j] -= delta;
                    self.v[j] -= delta / DT;
                }
            }
            for i in 0..self.p.len() {
                if !self.pin[i] {
                    contact::project(&mut self.p[i], &mut self.v[i], 0.012, bodies, 0.);
                }
            }
        }
    }
    pub fn geometry(&self) -> Geometry {
        let mut g = self.grid.clone();
        g.vertices = self.p.clone();
        g
    }
}
#[derive(Clone, Debug)]
pub(super) struct Particle {
    pub p: D,
    v: D,
    remaining: f64,
}
pub(super) struct Spray {
    pub id: u64,
    pub live: Vec<Particle>,
    p: D,
    q: Q,
    velocity: D,
    spread: f64,
    rate: f64,
    seed: u32,
    capacity: usize,
    radius: f64,
    life: f64,
    carry: f64,
}
impl Spray {
    pub fn new(id: u64, n: &Node, config: &Physics) -> Self {
        let Physics::Particles {
            velocity,
            spread,
            rate,
            seed,
            capacity,
            radius,
            life,
        } = *config
        else {
            unreachable!()
        };
        Self {
            id,
            live: Vec::with_capacity(capacity),
            p: n.pos,
            q: n.rot,
            velocity,
            spread,
            rate,
            seed,
            capacity,
            radius,
            life,
            carry: 0.,
        }
    }
    fn random(&mut self) -> f64 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        self.seed as f64 / 2147483648. - 1.
    }
    pub fn step(&mut self, bodies: &[Body]) {
        self.live.retain_mut(|a| {
            a.remaining -= DT;
            a.v = (a.v + G * DT) * 0.999;
            a.p += a.v * DT;
            contact::project(&mut a.p, &mut a.v, self.radius, bodies, 0.36);
            a.remaining > 1e-8
        });
        self.carry += self.rate * DT;
        while self.carry >= 1. - 1e-10 {
            self.carry -= 1.;
            if self.live.len() == self.capacity {
                continue;
            }
            let noise = D::new(self.random(), self.random(), self.random());
            let v = self.q * (self.velocity + noise * self.spread);
            self.live.push(Particle {
                p: self.p,
                v,
                remaining: self.life,
            });
        }
    }
    pub fn geometry(&self) -> Geometry {
        let mut g = mesh();
        // One indexed mesh per emitter. The first octahedron marks its nozzle.
        for p in std::iter::once(self.p).chain(self.live.iter().map(|a| a.p)) {
            let start = g.vertices.len() as u32;
            for a in [D::X, D::Y, -D::X, -D::Y, D::Z, -D::Z] {
                g.vertices.push(p + a * self.radius);
            }
            for j in 0..4 {
                let i = start + j;
                let k = start + (j + 1) % 4;
                g.indices.extend([i, k, start + 4, k, i, start + 5]);
            }
        }
        g
    }
}
