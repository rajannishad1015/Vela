// Only the persistent, full-size, single-pass framebuffer is eligible.
// Re-draw every intersecting batch in original order, including revealed surfaces.
use super::*;
#[derive(PartialEq)]
struct View {
    vp: M,
    eye: D,
    shadow: M,
    mode: usize,
    selected: Option<u64>,
    painting: bool,
}
pub(super) struct Damage {
    last: Option<View>,
    pending: Option<Bounds>,
    disabled: bool,
    pub pixels: i32,
}
impl Damage {
    pub fn new() -> Self {
        Self {
            last: None,
            pending: None,
            disabled: std::env::var_os("VELA_FULL_REDRAW").is_some(),
            pixels: W * H,
        }
    }
}
#[derive(Clone, Copy)]
pub(super) struct Region(pub i32, pub i32, pub i32, pub i32);
impl Region {
    pub unsafe fn set(self, g: &Gl) {
        g.enable(gl::SCISSOR_TEST);
        g.scissor(self.0, self.1, self.2, self.3);
    }
}
impl Bounds {
    fn corners(self) -> impl Iterator<Item = D> {
        (0..8).map(move |mask| {
            D::new(
                if mask & 1 == 0 { self.0.x } else { self.1.x },
                if mask & 2 == 0 { self.0.y } else { self.1.y },
                if mask & 4 == 0 { self.0.z } else { self.1.z },
            )
        })
    }
    fn project(self, m: M, width: i32, height: i32, floor: Option<(D, f32)>) -> Option<Region> {
        let mut clip = Bounds::empty();
        for v in self.corners() {
            let mut add = |p: D| -> Option<()> {
                let q = m * p.extend(1.);
                if !q.is_finite() || q.w <= 1e-5 {
                    return None;
                }
                clip.add(q.truncate() / q.w);
                Some(())
            };
            add(v)?;
            if let Some((sun, z)) = floor {
                // A projected box swept along the sun ray to the lowest possible receiver.
                add(v - sun * ((v.z - z) / sun.z).max(0.))?;
            }
        }
        let span = |a: f32, b: f32, size: i32| {
            let pixel = |v: f32| ((v.clamp(-1., 1.) + 1.) * 0.5 * size as f32) as i32;
            let lo = (pixel(a) - 4).max(0) & !1;
            let hi = (pixel(b) + 6).min(size) & !1;
            (lo, hi - lo)
        };
        let (x, w) = span(clip.0.x, clip.1.x, width);
        let (y, h) = span(clip.0.y, clip.1.y, height);
        Some(Region(x, y, w, h))
    }
}
impl Renderer {
    // Return only edits that leave every other object's draw order and transforms intact.
    // A changed parent, shared mesh rebuild, insertion or removal takes the full path.
    pub(super) fn affected(&self, f: &Frame) -> Option<Vec<u64>> {
        if self.damage.last.is_none()
            || self.damage.pending.is_some()
            || f.reset
            || !f.removed.is_empty()
            || !f.geometry.is_empty()
            || f.changed.len() > 32
            || self
                .nodes
                .values()
                .any(|n| n.parent.is_some_and(|p| f.changed.contains_key(&p)))
        {
            return None;
        }
        let mut ids = vec![];
        for (&id, n) in &f.changed {
            let old = self.nodes.get(&id)?;
            if n.kind != old.kind {
                return None;
            }
            if n.kind == "material" {
                // A paint commit can keep the same opaque material slot.
                if n.surface.is_some() != old.surface.is_some() || transmits(n) || transmits(old) {
                    return None;
                }
                ids.extend(
                    self.nodes
                        .iter()
                        .filter_map(|(&i, x)| (x.mat == Some(id)).then_some(i)),
                );
            } else if n.gid.is_some()
                && n.gid == old.gid
                && n.mat == old.mat
                && transmits(n) == transmits(old)
            {
                ids.push(id)
            } else {
                return None;
            }
            if ids.len() > 32 {
                return None;
            }
        }
        (!ids.is_empty()).then_some(ids)
    }
    pub(super) fn extent(&self, ids: &[u64]) -> Option<Bounds> {
        let mut b = Bounds::empty();
        for id in ids {
            let a = self.individual.get(id)?;
            b.add(a.0);
            b.add(a.1);
        }
        Some(b)
    }
    pub(super) fn accumulate(&mut self, old: Option<(Vec<u64>, Bounds)>) {
        self.damage.pending = old.and_then(|(ids, mut b)| {
            let next = self.extent(&ids)?;
            b.add(next.0);
            b.add(next.1);
            Some(b)
        });
        if self.damage.pending.is_none() {
            self.damage.last = None
        }
    }
    pub(super) fn regions(&mut self, picking: bool, sun: D) -> Option<(Region, Option<Region>)> {
        let d = self.damage.pending.take();
        let last = self.damage.last.take();
        self.damage.pixels = W * H;
        if self.damage.disabled
            || picking
            || self.moving
            || self.lighting.enabled
            || self.background.is_some()
            || self.mode == 2
        {
            return None;
        }
        let (vp, eye) = self.view();
        self.damage.last = Some(View {
            vp,
            eye,
            shadow: self.shadow_vp,
            mode: self.mode,
            selected: self.selected,
            painting: self.painting,
        });
        if last != self.damage.last {
            return None;
        }
        let mut area = d?;
        let mut depth = None;
        let mut sweep = None;
        if self.dirty {
            depth = Some(area.project(self.shadow_vp, RES, RES, None)?);
            // Six shadow texels cover the 3x3 kernel, linear filtering and raster edges.
            let guard = D::splat(6. * 2.2 * self.bounds.radius() / RES as f32);
            area.0 -= guard;
            area.1 += guard;
            sweep = Some((sun, self.receiver_z - guard.z));
        }
        let rect = area.project(vp, W, H, sweep)?;
        if rect.2 * rect.3 > W * H * 3 / 4 {
            return None;
        }
        self.damage.pixels = rect.2 * rect.3;
        Some((rect, depth))
    }
}
