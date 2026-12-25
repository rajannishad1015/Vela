// Rigid contacts use a normal from A to B. The point is a single representative
// point on the common support patch, avoiding a per-pair manifold allocation.
use super::*;
#[derive(Clone, Debug)]
pub(super) struct Body {
    pub id: u64,
    pub p: D,
    pub q: Q,
    pub v: D,
    pub w: D,
    pub inv: f64,
    inertia: D,
    half: D,
    ball: bool,
    bounce: f64,
    friction: f64,
    axes: [D; 3],
    lo: D,
    hi: D,
}
#[derive(Debug)]
struct Hit {
    n: D,
    depth: f64,
    point: D,
}
impl Body {
    pub fn new(
        id: u64,
        n: &Node,
        mass: f64,
        velocity: D,
        spin: D,
        bounce: f64,
        friction: f64,
    ) -> Self {
        let g = n.geo.as_ref().unwrap();
        let mut half = g.size * n.scale * 0.5;
        if n.kind == "plane" {
            half.z = 0.01;
        }
        let inv = if mass > 0. { 1. / mass } else { 0. };
        let ball = n.kind == "sphere";
        let d = half * half;
        let inertia = if ball {
            D::splat(2.5 * inv / d.x)
        } else {
            D::splat(3. * inv) / D::new(d.y + d.z, d.x + d.z, d.x + d.y)
        };
        let mut b = Self {
            id,
            p: n.origin(),
            q: n.rot,
            v: velocity,
            w: spin * std::f64::consts::PI / 180.,
            inv,
            inertia,
            half,
            ball,
            bounce,
            friction,
            axes: [D::ZERO; 3],
            lo: D::ZERO,
            hi: D::ZERO,
        };
        if n.kind == "plane" {
            b.p -= b.q * D::Z * half.z;
        }
        b.bounds();
        b
    }
    fn bounds(&mut self) {
        self.axes = [self.q * D::X, self.q * D::Y, self.q * D::Z];
        let span = if self.ball {
            self.half
        } else {
            self.axes[0].abs() * self.half.x
                + self.axes[1].abs() * self.half.y
                + self.axes[2].abs() * self.half.z
        };
        self.lo = self.p - span;
        self.hi = self.p + span;
    }
    fn inertia(&self, r: D) -> D {
        self.q * (self.inertia * (self.q.conjugate() * r))
    }
    fn point_velocity(&self, arm: D) -> D {
        self.v + self.w.cross(arm)
    }
    fn impulse(&mut self, arm: D, j: D) {
        self.v += j * self.inv;
        self.w += self.inertia(arm.cross(j));
    }
    fn effective(&self, arm: D, n: D) -> f64 {
        self.inv + self.inertia(arm.cross(n)).cross(arm).dot(n)
    }
    // Signed sphere distance to sphere or OBB, including centres inside the box.
    fn sphere(&self, p: D, r: f64) -> Option<Hit> {
        let d = p - self.p;
        if self.ball {
            let size = r + self.half.x;
            let l = d.length_squared();
            if l >= size * size {
                return None;
            }
            let normal = d.try_normalize().unwrap_or(D::Z);
            return Some(Hit {
                n: normal,
                depth: size - l.sqrt(),
                point: self.p + normal * self.half.x,
            });
        }
        let local = self.q.conjugate() * d;
        let nearest = local.clamp(-self.half, self.half);
        let delta = local - nearest;
        let l = delta.length_squared();
        if l >= r * r {
            return None;
        }
        if l > 1e-20 {
            return Some(Hit {
                n: self.q * (delta / l.sqrt()),
                depth: r - l.sqrt(),
                point: self.p + self.q * nearest,
            });
        }
        let dist = self.half - local.abs();
        let i = dist.min_position();
        let mut axis = D::ZERO;
        axis[i] = if local[i] < 0. { -1. } else { 1. };
        let n = self.q * axis;
        Some(Hit {
            n,
            depth: r + dist[i],
            point: p + n * dist[i],
        })
    }
    fn extent(&self, v: D) -> f64 {
        self.axes[0].dot(v).abs() * self.half.x
            + self.axes[1].dot(v).abs() * self.half.y
            + self.axes[2].dot(v).abs() * self.half.z
    }
    fn support(&self, n: D, other: D) -> D {
        let mut p = self.p;
        for i in 0..3 {
            let x = self.axes[i].dot(n);
            let h = self.half[i];
            let offset = if x.abs() < 1e-6 {
                (other - self.p).dot(self.axes[i]).clamp(-h, h)
            } else {
                h * x.signum()
            };
            p += self.axes[i] * offset;
        }
        p
    }
    fn collision(&self, b: &Self) -> Option<Hit> {
        if self.inv + b.inv == 0. || self.hi.cmplt(b.lo).any() || b.hi.cmplt(self.lo).any() {
            return None;
        }
        if b.ball {
            return self.sphere(b.p, b.half.x);
        }
        if self.ball {
            let mut h = b.sphere(self.p, self.half.x)?;
            h.n = -h.n;
            return Some(h);
        }
        let d = b.p - self.p;
        let mut n = D::ZERO;
        let mut depth = f64::INFINITY;
        let mut test = |v: D| {
            if v.length_squared() < 1e-12 {
                return true;
            }
            let v = v.normalize();
            let x = d.dot(v);
            let overlap = self.extent(v) + b.extent(v) - x.abs();
            if overlap <= 0. {
                return false;
            }
            if overlap < depth {
                depth = overlap;
                n = if x < 0. { -v } else { v };
            }
            true
        };
        for v in self.axes.into_iter().chain(b.axes) {
            if !test(v) {
                return None;
            }
        }
        for u in self.axes {
            for v in b.axes {
                if !test(u.cross(v)) {
                    return None;
                }
            }
        }
        let a_point = self.support(n, b.p);
        let b_point = b.support(-n, self.p);
        let point = if self.inv == 0. {
            b_point
        } else if b.inv == 0. {
            a_point
        } else {
            (a_point + b_point) * 0.5
        };
        Some(Hit { n, depth, point })
    }
    fn resolve(&mut self, b: &mut Self, h: Hit) {
        let n = h.n;
        let r = h.point - self.p;
        let s = h.point - b.p;
        let correction = n * ((h.depth - 0.00005).max(0.) * 0.85 / (self.inv + b.inv));
        self.p -= correction * self.inv;
        b.p += correction * b.inv;
        let closing = (b.point_velocity(s) - self.point_velocity(r)).dot(n);
        if closing >= 0. {
            return;
        }
        let bounce = if closing < -0.45 {
            self.bounce.max(b.bounce)
        } else {
            0.
        };
        let mag = -(1. + bounce) * closing / (self.effective(r, n) + b.effective(s, n));
        self.impulse(r, -n * mag);
        b.impulse(s, n * mag);
        let rel = b.point_velocity(s) - self.point_velocity(r);
        let tangent = rel - n * rel.dot(n);
        if let Some(t) = tangent.try_normalize() {
            let f = (tangent.length() / (self.effective(r, t) + b.effective(s, t)))
                .min(mag * (self.friction * b.friction).sqrt());
            self.impulse(r, t * f);
            b.impulse(s, -t * f);
        }
    }
}
pub(super) fn step(bodies: &mut [Body], order: &mut [usize]) -> usize {
    let mut hit = 0;
    for a in bodies.iter_mut().filter(|a| a.inv > 0.) {
        a.v = (a.v + G * DT) * 0.9998;
        a.w *= 0.998;
        a.p += a.v * DT;
        a.q = (Q::from_scaled_axis(a.w * DT) * a.q).normalize();
    }
    for pass in 0..4 {
        for b in bodies.iter_mut() {
            b.bounds()
        }
        order.sort_unstable_by(|&i, &j| bodies[i].lo.x.total_cmp(&bodies[j].lo.x).then(i.cmp(&j)));
        for (k, &i) in order.iter().enumerate() {
            for &j in &order[k + 1..] {
                if bodies[j].lo.x > bodies[i].hi.x {
                    break;
                }
                let (l, h) = bodies.split_at_mut(i.max(j));
                let (a, b) = (&mut l[i.min(j)], &mut h[0]);
                if let Some(contact) = a.collision(b) {
                    if pass == 0 {
                        hit += 1
                    }
                    a.resolve(b, contact);
                }
            }
        }
    }
    hit
}
// One-way collisions for cloth and particles. Relative velocity includes spin.
pub(super) fn project(p: &mut D, v: &mut D, r: f64, bodies: &[Body], bounce: f64) {
    for b in bodies {
        if (*p + D::splat(r)).cmplt(b.lo).any() || (*p - D::splat(r)).cmpgt(b.hi).any() {
            continue;
        }
        if let Some(h) = b.sphere(*p, r) {
            *p += h.n * h.depth;
            let rel = *v - b.point_velocity(h.point - b.p);
            let speed = rel.dot(h.n);
            if speed < 0. {
                *v -= h.n * (1. + bounce) * speed + (rel - h.n * speed) * (b.friction * 0.25);
            }
        }
    }
}
