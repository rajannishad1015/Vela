use super::*;
struct Rng(u32);
impl Rng {
    fn r(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / 16777216.
    }
    fn ball(&mut self) -> V {
        let z = self.r() * 2. - 1.;
        let (s, c) = (self.r() * std::f32::consts::TAU).sin_cos();
        let v = (1. - z * z).sqrt();
        V::new(v * c, v * s, z)
    }
}
struct Hit {
    t: f32,
    i: usize,
    u: f32,
    v: f32,
}
impl Data {
    fn hit(&self, p: V, d: V, mut limit: f32, shadow: bool) -> Option<Hit> {
        let mut best = None;
        let mut k = 0;
        let inv = V::ONE / (d + V::splat(1e-20));
        while k < self.tree.len() {
            let [lo, hi] = self.tree[k];
            k += 1;
            let a = (lo.truncate() - p) * inv;
            let b = (hi.truncate() - p) * inv;
            let near = a.min(b).max_element().max(0.);
            let far = a.max(b).min_element().min(limit);
            if near > far {
                if lo.w < 0. {
                    k = hi.w as usize
                }
                continue;
            }
            if lo.w < 0. {
                continue;
            }
            for i in lo.w as usize..hi.w as usize {
                let t = &self.tri[i];
                let e = t[1].truncate();
                let f = t[2].truncate();
                let h = d.cross(f);
                let det = e.dot(h);
                if det.abs() < 1e-10 {
                    continue;
                }
                let s = p - t[0].truncate();
                let u = s.dot(h) / det;
                if !(0.0..=1.).contains(&u) {
                    continue;
                }
                let q = s.cross(e);
                let v = d.dot(q) / det;
                if v < 0. || u + v > 1. {
                    continue;
                }
                let dist = f.dot(q) / det;
                if dist > 0.00005 && dist < limit {
                    limit = dist;
                    best = Some(Hit { t: dist, i, u, v });
                    if shadow {
                        return best;
                    }
                }
            }
        }
        best
    }
    fn sample(&self, mut p: V, mut d: V, r: &mut Rng) -> F {
        let mut glow = V::ZERO;
        let mut power = V::ONE;
        let mut guide = 0.;
        for bounce in 0..self.depth {
            let Some(h) = self.hit(p, d, 1e10, false) else {
                let mut sky = V::new(0.28, 0.34, 0.43) * (0.7 + 0.45 * d.z);
                if bounce > 0
                    && d.y < 0.
                    && d.z.abs() < 0.78
                    && ((d.x + 0.67).abs() < 0.117 || (d.x - 0.85).abs() < 0.056)
                {
                    sky += V::splat(3.5)
                }
                glow += power * sky;
                break;
            };
            let t = &self.tri[h.i];
            let a = 1. - h.u - h.v;
            let normal = (t[3] * a + t[4] * h.u + t[5] * h.v)
                .truncate()
                .normalize_or_zero();
            let enter = normal.dot(d) < 0.;
            let n = if enter { normal } else { -normal };
            if bounce == 0 {
                guide = h.t
            }
            p += d * h.t;
            let mut color = t[6].truncate();
            let metal = t[6].w;
            let [rough, glass, ior, map] = t[7].to_array();
            if map > 0. {
                let uv = Vec2::new(
                    t[0].w * a + t[1].w * h.u + t[2].w * h.v,
                    t[3].w * a + t[4].w * h.u + t[5].w * h.v,
                );
                let i = map as usize;
                let sz = self.tex[i].truncate().truncate();
                let xy = ((uv - uv.floor()) * sz).as_uvec2();
                color *= self.tex[i
                    + 1
                    + (xy.y.min(sz.y as u32 - 1) * sz.x as u32 + xy.x.min(sz.x as u32 - 1))
                        as usize]
                    .truncate()
            }
            let cos = (-d.dot(n)).clamp(0., 1.);
            let refl = d + 2. * cos * n;
            let fres = ((ior - 1.) / (ior + 1.)).powi(2);
            let fr = fres + (1. - fres) * (1. - cos).powi(5);
            if glass > 0. && r.r() < glass {
                let eta = if enter { 1. / ior } else { ior };
                let k = 1. - eta * eta * (1. - cos * cos);
                if k < 0. || r.r() < fr {
                    d = refl
                } else {
                    d = d * eta + n * (eta * cos - k.sqrt());
                    power *= color.powf(0.5)
                }
            } else {
                let diff = color * (1. - metal) * (1. - fr);
                let spec = V::splat(fr).lerp(color, metal);
                if !self.lights.is_empty() {
                    let count = self.lights.len();
                    let [lp, lc] = self.lights[(r.r() * count as f32) as usize];
                    let delta = lp.truncate() + self.radius * r.ball() - p;
                    let dist = delta.length().max(0.001);
                    let l = delta / dist;
                    let nl = n.dot(l).max(0.);
                    if nl > 0. && self.hit(p + n * 0.0002, l, dist, true).is_none() {
                        let axis = lp.truncate() - p;
                        let m = (2.
                            / (rough.powi(4)
                                + self.radius * self.radius / axis.length_squared().max(0.001))
                            - 2.)
                            .clamp(0., 1200.);
                        let glossy = ((m + 2.) * 0.5) * refl.dot(axis.normalize()).max(0.).powf(m);
                        glow += power
                            * lc.truncate()
                            * (diff + spec * glossy)
                            * (count as f32 * nl / (std::f32::consts::PI * dist * dist));
                    }
                }
                let chance = 0.15 + 0.85 * metal;
                if r.r() < chance {
                    d = (refl + rough * rough * r.ball()).normalize_or_zero();
                    if d.dot(n) <= 0. {
                        break;
                    }
                    power *= spec / chance;
                } else {
                    d = (n + r.ball()).normalize_or_zero();
                    power *= diff / (1. - chance);
                }
            }
            p += n * if d.dot(n) > 0. { 0.0002 } else { -0.0002 };
            if bounce >= 2 {
                let survive = power.max_element().clamp(0.1, 0.94);
                if r.r() > survive {
                    break;
                }
                power /= survive
            }
        }
        glow.min(V::splat(12.)).extend(guide)
    }
}
pub fn render(d: &Data, out: &mut [F]) {
    let threads = std::thread::available_parallelism()
        .map_or(2, usize::from)
        .min(16);
    let row = d.width;
    let height = d.height;
    let next = std::sync::atomic::AtomicUsize::new(0);
    let lock = std::sync::Mutex::new(out);
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                let [p, f, right, up] = d.cam;
                let mut line = vec![F::ZERO; row];
                loop {
                    let y = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if y >= height {
                        break;
                    }
                    for (x, px) in line.iter_mut().enumerate() {
                        let mut sum = F::ZERO;
                        for sample in 0..d.spp {
                            let mut rng = Rng(((y * row + x + 1) as u32).wrapping_mul(747796405)
                                ^ ((sample + 1) as u32).wrapping_mul(2891336453));
                            let dir = f
                                + right * (2. * (x as f32 + rng.r()) / row as f32 - 1.)
                                + up * (1. - 2. * (y as f32 + rng.r()) / height as f32);
                            sum += d.sample(p, dir.normalize(), &mut rng);
                        }
                        *px = sum / d.spp as f32;
                    }
                    lock.lock().unwrap()[y * row..(y + 1) * row].copy_from_slice(&line);
                }
            });
        }
    });
}
// Two edge-aware à trous passes guided by primary distance and linear color.
pub fn clean(d: &Data, pixels: &mut [F]) {
    let mut tmp = vec![F::ZERO; pixels.len()];
    let sigma = (1.2 / (d.spp as f32).sqrt()).clamp(0.075, 0.42);
    for step in [1isize, 2] {
        let (src, dst) = if step == 1 {
            (&*pixels, &mut tmp[..])
        } else {
            (&tmp[..], &mut *pixels)
        };
        for (i, &c) in src.iter().enumerate() {
            let mut sum = V::ZERO;
            let mut total = 0.;
            for dy in -2isize..=2 {
                for dx in -2isize..=2 {
                    let x = (i % d.width) as isize + dx * step;
                    let y = (i / d.width) as isize + dy * step;
                    if x < 0 || y < 0 || x >= d.width as isize || y >= d.height as isize {
                        continue;
                    }
                    let v = src[y as usize * d.width + x as usize];
                    let e = (v.truncate() - c.truncate()).length_squared()
                        / (sigma * (0.42 + c.truncate().length())).powi(2);
                    let z = (v.w - c.w) / (0.001 + c.w * 0.012 * step as f32);
                    let weight = 1. / ((1. + e * e + z * z) * (1. + (dx * dx + dy * dy) as f32));
                    sum += v.truncate() * weight;
                    total += weight;
                }
            }
            dst[i] = (sum / total).extend(c.w);
        }
    }
}
