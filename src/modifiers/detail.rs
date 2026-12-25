// The typed stack is the persistent representation. Build inactive levels only
// while replaying a level switch. The normal brush path needs the active mask only.
use super::*;
pub(super) const VERTS: usize = 65536;
pub(super) const FACES: usize = 100000;
#[derive(Clone, Default, Debug)]
pub(super) struct State {
    pub mask: Vec<u8>,
    pub level: usize,
    pub highest: usize,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum MaskAction {
    Invert,
    Clear,
    Fill,
    Blur,
}
#[derive(Default)]
pub(super) struct Pyramid {
    // Coarse input saved when entering each band. A fine layer is a separate edit
    // surface; going down restores the input without leaking high frequency edits.
    parents: Vec<(Vec<D>, Vec<Face>, Vec<u8>)>,
    finer: Vec<(Vec<D>, Vec<D>, Vec<u8>)>,
}
pub(super) fn charge(work: &mut usize, n: usize) -> Result<()> {
    *work = work.checked_sub(n).ok_or("MODIFIER_LIMIT detail budget")?;
    Ok(())
}
impl Cage {
    pub(super) fn ready(&mut self) -> Result<()> {
        limit(self.v.len() <= VERTS && self.f.len() <= FACES)?;
        if self.f.iter().any(|f| f.len() != 3) {
            self.f = self.triangles()?
        }
        limit(self.v.len() <= VERTS && self.f.len() <= FACES)
    }
    pub(super) fn mask_edit(&mut self, action: MaskAction, work: &mut usize) -> Result<()> {
        self.ready()?;
        charge(work, self.f.len() * 3)?;
        let w = &mut self.detail.mask;
        w.resize(self.v.len(), 0);
        match action {
            MaskAction::Clear => w.clear(),
            MaskAction::Fill => w.fill(255),
            MaskAction::Invert => {
                for x in w.iter_mut() {
                    *x = 255 - *x
                }
            }
            MaskAction::Blur => {
                let mut sums = vec![[0u32; 2]; w.len()];
                for f in &self.f {
                    for j in 0..3 {
                        let a = f[j];
                        let b = f[(j + 1) % 3];
                        for (i, k) in [(a, b), (b, a)] {
                            sums[i][0] += w[k] as u32;
                            sums[i][1] += 1
                        }
                    }
                }
                for (x, [sum, count]) in w.iter_mut().zip(sums) {
                    if count > 0 {
                        *x = ((sum + *x as u32 * count + count) / (2 * count)) as u8
                    }
                }
            }
        }
        if w.iter().all(|&x| x == 0) {
            w.clear()
        }
        Ok(())
    }
    pub(super) fn level(&mut self, p: &mut Pyramid, target: usize, work: &mut usize) -> Result<()> {
        ensure(target <= 4, "multires level 0..4")?;
        self.ready()?;
        while self.detail.level > target {
            let (base, faces, mask) = p
                .parents
                .pop()
                .ok_or("INVALID_MODIFIER missing base level")?;
            let prev = std::mem::replace(&mut self.v, base);
            charge(work, prev.len())?;
            p.finer.push((
                prev,
                self.v.clone(),
                std::mem::replace(&mut self.detail.mask, mask),
            ));
            self.f = faces;
            self.detail.level -= 1;
        }
        while self.detail.level < target {
            limit(self.f.len() <= FACES / 4)?;
            charge(work, 5 * self.f.len() + self.v.len())?;
            let saved = p.finer.pop();
            let mut next = self.v.clone();
            let mut mask = self.detail.mask.clone();
            let mut faces = Vec::with_capacity(self.f.len() * 4);
            let mut ids = std::collections::HashMap::with_capacity(self.f.len() * 2);
            // Edge IDs are assigned in face traversal order, independent of hash seed.
            let mut mid = |a: usize, b: usize| {
                *ids.entry(key(a, b)).or_insert_with(|| {
                    let i = next.len();
                    next.push((self.v[a] + self.v[b]) * 0.5);
                    if !mask.is_empty() {
                        mask.push(((mask[a] as u16 + mask[b] as u16 + 1) / 2) as u8)
                    }
                    i
                })
            };
            for f in &self.f {
                let (a, b, c) = (f[0], f[1], f[2]);
                let (x, y, z) = (mid(a, b), mid(b, c), mid(c, a));
                faces.extend([vec![a, x, z], vec![x, b, y], vec![z, y, c], vec![x, y, z]]);
            }
            limit(next.len() <= VERTS)?;
            if let Some((mut fine, old, weights)) = saved {
                ensure(
                    fine.len() == next.len() && old.len() == self.v.len(),
                    "multires topology changed",
                )?;
                // Transfer the coarse displacement, preserving the exact old positions on
                // an unedited round trip. Mask weights are independently stored per level.
                for (i, &v) in self.v.iter().enumerate() {
                    fine[i] += v - old[i];
                }
                for ((a, b), i) in ids {
                    fine[i] += ((self.v[a] - old[a]) + (self.v[b] - old[b])) * 0.5
                }
                next = fine;
                mask = weights;
            }
            p.parents.push((
                std::mem::replace(&mut self.v, next),
                std::mem::replace(&mut self.f, faces),
                std::mem::replace(&mut self.detail.mask, mask),
            ));
            self.detail.level += 1;
            self.detail.highest = self.detail.highest.max(self.detail.level);
        }
        Ok(())
    }
}
