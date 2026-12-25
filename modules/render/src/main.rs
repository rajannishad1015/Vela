use glam::{Vec2, Vec3 as V, Vec4 as F};
use std::{env, time::Instant};
use vela_mcp::{
    project,
    scene::{world, Result, Scene},
};
mod cpu;
mod gpu;
type Tri = [F; 8];
type Branch = [F; 2];
struct Data {
    tri: Vec<Tri>,
    tree: Vec<Branch>,
    lights: Vec<Branch>,
    cam: [V; 4],
    width: usize,
    height: usize,
    spp: usize,
    depth: usize,
    radius: f32,
    tex: Vec<F>,
}
// Preorder BVH. Each miss jumps past the entire subtree, without a traversal stack.
fn build(t: &mut [Tri], offset: usize, nodes: &mut Vec<Branch>) {
    let mut lo = V::splat(f32::MAX);
    let mut hi = -lo;
    for tr in t.iter() {
        let a = tr[0].truncate();
        for p in [a, a + tr[1].truncate(), a + tr[2].truncate()] {
            lo = lo.min(p);
            hi = hi.max(p)
        }
    }
    let idx = nodes.len();
    nodes.push([F::ZERO; 2]);
    let leaf = t.len() <= 5;
    if !leaf {
        let k = (hi - lo).max_position();
        let mid = t.len() / 2;
        t.select_nth_unstable_by(mid, |a, b| {
            let key = |x: &Tri| x[0][k] * 3. + x[1][k] + x[2][k];
            key(a).total_cmp(&key(b))
        });
        let (l, r) = t.split_at_mut(mid);
        build(l, offset, nodes);
        build(r, offset + mid, nodes);
    }
    nodes[idx] = [
        (lo - 0.00002).extend(if leaf { offset as f32 } else { -1. }),
        (hi + 0.00002).extend(if leaf {
            (offset + t.len()) as f32
        } else {
            nodes.len() as f32
        }),
    ];
}
fn load(a: &[String]) -> Result<Data> {
    let num = |i: usize, def: usize, max: usize| -> Result<usize> {
        if let Some(v) = a.get(i) {
            v.parse()
                .ok()
                .filter(|x| *x > 0 && *x <= max)
                .ok_or(format!("argument {i} expects 1..{max}"))
        } else {
            Ok(def)
        }
    };
    let width = num(5, 640, 3840)?;
    let height = num(6, 360, 2160)?;
    let spp = num(7, 12, 1024)?;
    let depth = num(8, 5, 16)?;
    let radius = num(11, 50, 1000)? as f32 / 100.;
    let mut s = Scene::default();
    project::project(
        &mut s,
        &serde_json::json!({"action":"open","filename":a[2],"project":"p1","expected_revision":0}),
    )?;
    let mut lights = vec![];
    let mut cam = None;
    let mut tri = vec![];
    let mut tex = vec![F::ZERO];
    let mut maps = std::collections::BTreeMap::new();
    for (&id, n) in &s.nodes {
        let m = world(&s.nodes, id)?;
        let rgb = |c: [u8; 3]| (V::from_array(c.map(|i| i as f32)) / 255.).powf(2.2);
        let p = m.w_axis.truncate().as_vec3();
        if n.kind == "camera"
            && a.get(10).map_or(cam.is_none(), |k| {
                k == "first" && cam.is_none() || k == &format!("n{id}")
            })
        {
            let y = (n.fov.to_radians() * 0.5).tan() as f32;
            let f = -m.z_axis.truncate().normalize().as_vec3();
            let x = f.cross(m.y_axis.truncate().as_vec3()).normalize();
            cam = Some([p, f, x * y * (width as f32 / height as f32), x.cross(f) * y])
        }
        if n.kind == "light" {
            lights.push([
                p.extend(0.),
                (rgb(n.rgb) * (n.intensity as f32 * 0.045)).extend(0.),
            ]);
        }
        let Some(g) = &n.geo else { continue };
        if tri.len() + g.triangles() > 500000 {
            return Err("triangle limit 500000".into());
        }
        let mat = n.mat.map_or(n.as_ref(), |key| s.nodes[&key].as_ref());
        let mut spec = F::new(mat.roughness as f32, 0., 1.5, 0.);
        let mut scale = Vec2::ONE;
        let mut shift = Vec2::ZERO;
        if let Some(surf) = mat.surface.as_ref() {
            spec.y = surf.transmission;
            spec.z = surf.ior;
            if surf.normal_map.is_some() {
                eprintln!("{}: using geometry normals only", mat.name)
            }
            if let Some(img) = &surf.base_map {
                scale = surf.uv_scale.into();
                shift = surf.uv_offset.into();
                let key = std::sync::Arc::as_ptr(img) as usize;
                if !maps.contains_key(&key) {
                    if tex.len() + img.width as usize * img.height as usize > 4000000 {
                        return Err("texture budget exceeded".into());
                    }
                    let bytes = base64::Engine::decode(
                        &base64::engine::general_purpose::STANDARD,
                        &img.png,
                    )
                    .map_err(|e| e.to_string())?;
                    let (w, h, raw) = vela_mcp::surface::decode(&bytes)?;
                    maps.insert(key, tex.len());
                    tex.push(F::new(w as f32, h as f32, 0., 0.));
                    tex.extend(
                        raw.chunks_exact(4)
                            .map(|c| rgb([c[0], c[1], c[2]]).extend(0.)),
                    );
                }
                spec.w = maps[&key] as f32;
            }
        }
        let albedo = rgb(mat.rgb).extend(mat.metallic as f32);
        let mesh = g.build();
        let matrix = m * glam::DMat4::from_scale(g.size);
        let normals = matrix.inverse().transpose();
        for face in mesh.i.chunks_exact(3) {
            let [i, j, k] = [face[0] as usize, face[1] as usize, face[2] as usize];
            let pos = |i: usize| matrix.transform_point3(mesh.p[i]).as_vec3();
            let u = pos(i);
            let v = pos(j) - u;
            let w = pos(k) - u;
            let flat = v.cross(w).normalize_or_zero();
            if flat == V::ZERO {
                continue;
            }
            let norm = |i: usize| {
                normals
                    .transform_vector3(mesh.n[i])
                    .as_vec3()
                    .try_normalize()
                    .unwrap_or(flat)
            };
            let uv = |i: usize| {
                Vec2::from_array(mesh.uv.get(i).copied().unwrap_or_default()) * scale + shift
            };
            tri.push([
                u.extend(uv(i).x),
                v.extend(uv(j).x),
                w.extend(uv(k).x),
                norm(i).extend(uv(i).y),
                norm(j).extend(uv(j).y),
                norm(k).extend(uv(k).y),
                albedo,
                spec,
            ]);
        }
    }
    if tri.is_empty() || lights.len() > 64 {
        return Err("need geometry and at most 64 lights".into());
    }
    let mut tree = vec![];
    build(&mut tri, 0, &mut tree);
    Ok(Data {
        tri,
        tree,
        lights,
        cam: cam.ok_or("select an existing camera")?,
        width,
        height,
        spp,
        depth,
        radius,
        tex,
    })
}
fn run() -> Result<()> {
    let a: Vec<_> = env::args().collect();
    if a.len() == 2 && a[1] == "--version" {
        println!("vela-render {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if !(4..=12).contains(&a.len()) {
        return Err("vela-render ROOT Scene.vela Output.png [cpu|auto|gpu] [W H SPP BOUNCES clean|raw first|nID LIGHT_RADIUS_CM]".into());
    }
    env::set_current_dir(&a[1]).map_err(|e| e.to_string())?;
    project::valid(&a[3], ".png")?;
    if std::path::Path::new(&a[3]).exists() {
        return Err("output already exists".into());
    }
    let clock = Instant::now();
    let data = load(&a)?;
    let mode = a.get(4).map_or("cpu", String::as_str);
    let filter = match a.get(9).map_or("clean", String::as_str) {
        "clean" => true,
        "raw" => false,
        _ => return Err("choose clean or raw".into()),
    };
    let mut buf = vec![F::ZERO; data.width * data.height];
    eprintln!(
        "{} triangles, {} lights, {} samples",
        data.tri.len(),
        data.lights.len(),
        data.spp
    );
    let mut cpu = mode == "cpu";
    if !cpu {
        if !matches!(mode, "auto" | "gpu") {
            return Err("expected cpu, gpu or auto".into());
        }
        if let Err(err) = gpu::render(&data, &mut buf, mode == "auto") {
            if mode == "gpu" {
                return Err(err);
            }
            eprintln!("{err}, switching to CPU");
            cpu = true;
        }
    }
    if cpu {
        cpu::render(&data, &mut buf)
    }
    let trace = clock.elapsed();
    if filter {
        cpu::clean(&data, &mut buf)
    }
    let mut pixels = Vec::with_capacity(buf.len() * 3);
    for p in buf {
        if !p.is_finite() {
            return Err("invalid render".into());
        }
        for x in p.to_array()[..3].iter().copied() {
            let y = x * (2.51 * x + 0.03) / (x * (2.43 * x + 0.59) + 0.14);
            pixels.push((y.clamp(0., 1.).powf(1. / 2.2) * 255. + 0.5) as u8);
        }
    }
    let mut png = vec![];
    {
        let mut enc = png::Encoder::new(&mut png, data.width as u32, data.height as u32);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header()
            .and_then(|mut w| w.write_image_data(&pixels))
            .map_err(|e| e.to_string())?;
    }
    project::publish(&a[3], ".png", &png)?;
    println!(
        "{} {}x{} trace+setup {:.3}s total {:.3}s {}",
        if cpu { "CPU" } else { "GL compute" },
        data.width,
        data.height,
        trace.as_secs_f64(),
        clock.elapsed().as_secs_f64(),
        a[3]
    );
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
