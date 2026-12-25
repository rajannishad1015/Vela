// Scan-convert an oriented solid to a bounded X-run grid, then contour its
// occupancy with surface nets. Shared dual vertices keep the output indexed.
use super::detail::{charge, FACES, VERTS};
use super::*;
const CELLS: usize = 1_500_000;
impl Cage {
    pub(super) fn voxel_remesh(&mut self, h: f64, smooth: u8, work: &mut usize) -> Result<()> {
        ensure(
            (1e-5..=1e5).contains(&h) && smooth <= 4,
            "voxel_m or smoothing",
        )?;
        charge(work, 4 * self.f.len())?;
        self.edges(true)?;
        self.ready()?;
        let mut lo = self.v[0];
        let mut hi = lo;
        for &v in &self.v {
            lo = lo.min(v);
            hi = hi.max(v)
        }
        let span = (hi - lo) / h;
        ensure(span.min_element() >= 1., "voxel too large for solid")?;
        limit(span.max_element() <= 252.)?;
        let [nx, ny, nz] = span.to_array().map(|x| x.ceil() as usize + 4);
        let cells = nx * ny * nz;
        limit(cells <= CELLS)?;
        charge(work, cells * 2)?;
        // Offset the lattice off axis-aligned faces and the diagonals of common cages.
        let start = (hi + lo) * 0.5
            - (D::new(nx as _, ny as _, nz as _) * 0.5
                - D::new(0.50000137, 0.50000417, 0.50000291))
                * h;
        let pos: Vec<_> = self.v.iter().map(|p| (*p - start) / h).collect();
        let stride = [1, nx, nx * ny];
        let mut field = vec![0i32; cells];
        for f in &self.f {
            let [a, b, c] = [f[0], f[1], f[2]].map(|i| pos[i]);
            let n = (b - a).cross(c - a);
            if n.x.abs() < 1e-13 {
                continue;
            }
            let min = a.min(b).min(c).ceil();
            let max = a.max(b).max(c).floor();
            if min.y > max.y || min.z > max.z {
                continue;
            }
            charge(
                work,
                (max.y - min.y + 1.) as usize * (max.z - min.z + 1.) as usize,
            )?;
            let side = |u: D, v: D, y: f64, z: f64| {
                let (u, v) = if n.x > 0. { (u, v) } else { (v, u) };
                let edge = (v.y - u.y) * (z - u.z) - (v.z - u.z) * (y - u.y);
                edge > 0. || (edge == 0. && (v.z > u.z || (v.z == u.z && v.y < u.y)))
            };
            for z in min.z as usize..=max.z as usize {
                for y in min.y as usize..=max.y as usize {
                    let (j, k) = (y as f64, z as f64);
                    if !side(a, b, j, k) || !side(b, c, j, k) || !side(c, a, j, k) {
                        continue;
                    }
                    let x = (a.x - (n.y * (j - a.y) + n.z * (k - a.z)) / n.x).ceil() as usize;
                    ensure(x < nx && y < ny && z < nz, "voxel intersection")?;
                    field[(z * ny + y) * nx + x] += if n.x < 0. { 1 } else { -1 };
                }
            }
        }
        for row in field.chunks_exact_mut(nx) {
            let mut winding = 0;
            for v in row {
                winding += *v;
                *v = (winding != 0) as i32
            }
            ensure(winding == 0, "unbalanced voxel ray, try another cell size")?;
        }
        // A checkerboard on a lattice face makes four dual faces share one
        // edge. Resolve those contacts before contouring, with bounded passes.
        // Use the empty corner with more occupied neighbors as a short bridge.
        for _ in 0..5 {
            charge(work, cells)?;
            let mut changed = false;
            for z in 1..nz - 2 {
                for y in 1..ny - 2 {
                    for x in 1..nx - 2 {
                        let i = (z * ny + y) * nx + x;
                        for axis in 0..3 {
                            let a = stride[axis];
                            let b = stride[(axis + 1) % 3];
                            if field[i] != field[i + a + b]
                                || field[i + a] != field[i + b]
                                || field[i] == field[i + a]
                            {
                                continue;
                            }
                            let (u, v) = if field[i] == 0 {
                                (i, i + a + b)
                            } else {
                                (i + a, i + b)
                            };
                            let score = |j: usize| {
                                stride
                                    .iter()
                                    .map(|&s| field[j + s] + field[j - s])
                                    .sum::<i32>()
                            };
                            let k = if score(u) >= score(v) { u } else { v };
                            field[k] = 1;
                            changed = true;
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }
        let mut ids = vec![u32::MAX; cells];
        let mut out = Cage::new();
        let corners = [
            0,
            1,
            nx,
            1 + nx,
            nx * ny,
            nx * ny + 1,
            nx * ny + nx,
            nx * ny + nx + 1,
        ];
        let local = [
            D::ZERO,
            D::X,
            D::Y,
            D::X + D::Y,
            D::Z,
            D::X + D::Z,
            D::Y + D::Z,
            D::ONE,
        ];
        for z in 0..nz - 1 {
            for y in 0..ny - 1 {
                for x in 0..nx - 1 {
                    let i = (z * ny + y) * nx + x;
                    if corners.iter().all(|&d| field[i + d] == field[i]) {
                        continue;
                    }
                    let mut acc = D::ZERO;
                    let mut n = 0.;
                    for axis in 0..3 {
                        for j in 0..8 {
                            let k = j | (1 << axis);
                            if k != j && field[i + corners[j]] != field[i + corners[k]] {
                                acc += local[j] + local[k];
                                n += 2.;
                            }
                        }
                    }
                    ids[i] = out.v.len() as u32;
                    out.v
                        .push(start + (D::new(x as _, y as _, z as _) + acc / n) * h);
                    limit(out.v.len() <= VERTS)?;
                    for axis in 0..3 {
                        if field[i] == field[i + stride[axis]] {
                            continue;
                        }
                        let a = stride[(axis + 1) % 3];
                        let b = stride[(axis + 2) % 3];
                        ensure(x > 0 && y > 0 && z > 0, "voxel boundary")?;
                        let mut q = [i, i - a, i - a - b, i - b].map(|k| ids[k] as usize);
                        ensure(
                            q.iter().all(|&k| k < out.v.len()),
                            "incomplete voxel surface",
                        )?;
                        if field[i] == 0 {
                            q.swap(1, 3)
                        }
                        if out.v[q[0]].distance_squared(out.v[q[2]])
                            > out.v[q[1]].distance_squared(out.v[q[3]])
                        {
                            q.rotate_left(1)
                        }
                        let [a, b, c, d] = q;
                        out.f.extend([vec![a, b, c], vec![a, c, d]]);
                        limit(out.f.len() <= FACES)?;
                    }
                }
            }
        }
        ensure(!out.f.is_empty(), "empty voxel surface, decrease voxel_m")?;
        charge(work, out.f.len() * (4 + smooth as usize * 3))?;
        out.edges(true)
            .map_err(|_| "INVALID_MODIFIER ambiguous voxel contact, change voxel_m")?;
        out.separate_fans(work)?;
        for _ in 0..smooth {
            let mut sum = vec![D::ZERO; out.v.len()];
            let mut degree = vec![0usize; out.v.len()];
            for f in &out.f {
                for i in 0..3 {
                    sum[f[i]] += out.v[f[(i + 1) % 3]];
                    degree[f[i]] += 1;
                }
            }
            for (i, v) in out.v.iter_mut().enumerate() {
                *v = v.lerp(sum[i] / degree[i].max(1) as f64, 0.47)
            }
        }
        *self = out;
        Ok(())
    }
}

// If two solids touch at just one grid corner, the dual surface may have
// disconnected incident fans at a vertex even though all edges have two faces.
impl Cage {
    fn separate_fans(&mut self, work: &mut usize) -> Result<()> {
        let mut fans = vec![Vec::<usize>::new(); self.v.len()];
        for (i, f) in self.f.iter().enumerate() {
            for &k in f {
                fans[k].push(i)
            }
        }
        for (id, mut remaining) in fans.into_iter().enumerate() {
            let mut first = true;
            while let Some(next) = remaining.pop() {
                let mut part = vec![next];
                let mut i = 0;
                while i < part.len() {
                    charge(work, remaining.len())?;
                    let f = &self.f[part[i]];
                    remaining.retain(|&other| {
                        if self.f[other].iter().any(|&v| v != id && f.contains(&v)) {
                            part.push(other);
                            false
                        } else {
                            true
                        }
                    });
                    i += 1;
                }
                if !first {
                    limit(self.v.len() < VERTS)?;
                    let k = self.v.len();
                    self.v.push(self.v[id]);
                    for j in part {
                        for v in &mut self.f[j] {
                            if *v == id {
                                *v = k
                            }
                        }
                    }
                }
                first = false;
            }
        }
        Ok(())
    }
}
