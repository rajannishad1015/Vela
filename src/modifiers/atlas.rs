// Parameterize the original face rings, splitting seams only for draw buffers.
// A following point move retains the UVs captured at the unwrap step.
use super::*;
use glam::DVec2;
pub(super) fn gutter() -> f64 {
    0.06
}
impl Cage {
    pub(super) fn unwrap_uv(&mut self, padding: f64, work: &mut usize) -> Result<()> {
        ensure(
            (0.005..=0.24).contains(&padding),
            "UV padding must be 0.005 to 0.24",
        )?;
        let corners = self.f.iter().map(Vec::len).sum::<usize>();
        limit(corners <= MAX)?;
        *work = work
            .checked_sub(corners * 3)
            .ok_or("MODIFIER_LIMIT unwrap work")?;
        let grid = (self.f.len() as f64).sqrt().ceil();
        let mut charts = Vec::with_capacity(self.f.len());
        for (index, face) in self.f.iter().enumerate() {
            let p = self.points(face);
            let n = normal(&p)?;
            let mut longest = D::ZERO;
            for (j, &a) in p.iter().enumerate() {
                let d = p[(j + 1) % p.len()] - a;
                let v = d - n * d.dot(n);
                if v.length_squared() > longest.length_squared() {
                    longest = v
                }
            }
            let u = longest.normalize();
            let v = n.cross(u);
            let local: Vec<_> = p
                .iter()
                .map(|&x| {
                    let d = x - p[0];
                    DVec2::new(d.dot(u), d.dot(v))
                })
                .collect();
            let lo = local.iter().copied().reduce(DVec2::min).unwrap();
            let hi = local.iter().copied().reduce(DVec2::max).unwrap();
            let extent = (hi - lo).max_element();
            ensure(
                extent > 1e-10 && (hi - lo).min_element() > 1e-8 * extent,
                "UV projection too thin",
            )?;
            let cell = DVec2::new(
                (index % grid as usize) as f64,
                (index / grid as usize) as f64,
            ) + DVec2::splat(0.5);
            let center = (hi + lo) * 0.5;
            charts.push(
                local
                    .into_iter()
                    .map(|x| {
                        ((cell + (x - center) * ((1. - 2. * padding) / extent)) / grid)
                            .as_vec2()
                            .to_array()
                    })
                    .collect(),
            );
        }
        self.charts = charts;
        self.groups = (0..self.f.len()).collect();
        self.free = false;
        self.uv.clear();
        Ok(())
    }
    pub(super) fn split_seams(&mut self) {
        if self.charts.is_empty() {
            return;
        }
        let source = std::mem::take(&mut self.v);
        for (f, uv) in self.f.iter_mut().zip(self.charts.drain(..)) {
            for k in f {
                let p = source[*k];
                *k = self.v.len();
                self.v.push(p)
            }
            self.uv.extend(uv);
        }
    }
}
