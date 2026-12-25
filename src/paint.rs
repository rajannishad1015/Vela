// Bounded base-color painting. A single mask makes opacity independent of input event rate.
use crate::{
    scene::*,
    surface::{Image, PNG_CAP},
};
use base64::{engine::general_purpose::STANDARD, Engine};
use glam::Vec2;
use serde_json::{json, Value as V};
use std::sync::Arc;

pub(crate) fn encode(w: u32, h: u32, pixels: &[u8]) -> Result<Arc<Image>> {
    let mut bytes = Vec::new();
    let mut enc = png::Encoder::new(&mut bytes, w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_compression(png::Compression::Fast);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()
        .map_err(|_| "PAINT_ERROR PNG header")?
        .write_image_data(pixels)
        .map_err(|_| "PAINT_ERROR PNG data")?;
    if bytes.len() > PNG_CAP as usize {
        return Err("TEXTURE_LIMIT painted PNG exceeds 2 MiB".into());
    }
    Ok(Arc::new(Image {
        name: "VelaPaint.png".into(),
        width: w,
        height: h,
        png: STANDARD.encode(bytes),
    }))
}
fn scalar(v: &V, k: &str, default: f64, lo: f64, hi: f64) -> Result<f32> {
    let n = v
        .get(k)
        .map_or(Some(default), V::as_f64)
        .filter(|x| (lo..=hi).contains(x))
        .ok_or_else(|| format!("INVALID_BRUSH {k}"))?;
    Ok(n as f32)
}
pub fn apply(
    v: &V,
    old: Option<&Image>,
    base: [u8; 3],
    color: [u8; 3],
    grid: usize,
    work: &mut usize,
    overlay: bool,
) -> Result<Arc<Image>> {
    let erase = v
        .get("erase")
        .map_or(Some(false), V::as_bool)
        .ok_or("INVALID_BRUSH erase")?;
    if erase && !overlay {
        return Err("INVALID_LAYER erase requires an overlay".into());
    }
    let radius = scalar(v, "radius_px", 0., 1., 96.)?;
    let opacity = scalar(v, "opacity", 1., 0., 1.)?;
    let hardness = scalar(v, "hardness", 0.8, 0., 1.)?;
    let clip = v
        .get("clip_islands")
        .map_or(Some(false), V::as_bool)
        .ok_or("INVALID_BRUSH clip_islands")?;
    if clip && grid == 0 {
        return Err("UV_CONFLICT clipping requires an unwrapped mesh".into());
    }
    let paths = v["paths"]
        .as_array()
        .filter(|a| !a.is_empty() && a.len() <= 256)
        .ok_or("INVALID_BRUSH supply 1 to 256 paths")?;
    if paths
        .iter()
        .any(|p| p.as_array().is_none_or(|p| p.is_empty()))
        || paths
            .iter()
            .map(|p| p.as_array().unwrap().len())
            .sum::<usize>()
            > 2048
    {
        return Err("INVALID_BRUSH use nonempty paths with up to 2048 points total".into());
    }
    let paths: Vec<Vec<Vec2>> = serde_json::from_value(v["paths"].clone())
        .map_err(|_| "INVALID_BRUSH UV pairs required")?;
    if paths
        .iter()
        .flatten()
        .any(|p| !p.is_finite() || p.min_element() < 0. || p.max_element() > 1.)
    {
        return Err("INVALID_BRUSH UVs must be inside [0,1]".into());
    }
    let (w, h, mut pixels) = if let Some(img) = old {
        if v.get("resolution").is_some() {
            return Err("INVALID_BRUSH omit resolution on existing maps".into());
        }
        (img.width, img.height, img.pixels()?)
    } else {
        let size = v
            .get("resolution")
            .map_or(Some(512), V::as_u64)
            .filter(|n| matches!(n, 128 | 256 | 512 | 1024))
            .ok_or("INVALID_BRUSH resolution")? as u32;
        (
            size,
            size,
            [base[0], base[1], base[2], 255].repeat((size * size) as usize),
        )
    };
    let mut mask = vec![0u8; (w * h) as usize];
    let size = Vec2::new(w as f32, h as f32);
    let texel = |uv: Vec2| Vec2::new(uv.x, 1. - uv.y) * size;
    let cell = |uv: Vec2| {
        (uv * grid as f32).floor().as_ivec2().clamp(
            glam::IVec2::ZERO,
            glam::IVec2::splat(grid.max(1) as i32 - 1),
        )
    };
    for path in paths {
        let chart = cell(path[0]);
        if clip && path.iter().any(|&x| cell(x) != chart) {
            return Err("UV_CONFLICT split paths at chart boundaries".into());
        }
        for i in 0..path.len() {
            let start = texel(path[i.saturating_sub(1)]);
            let end = texel(path[i]);
            let pieces = (start.distance(end) / (2. * radius)).ceil().max(1.) as usize;
            for j in 0..pieces {
                let a = start.lerp(end, j as f32 / pieces as f32);
                let b = start.lerp(end, (j + 1) as f32 / pieces as f32);
                let d = b - a;
                let low = (a.min(b) - Vec2::splat(radius + 0.5))
                    .max(Vec2::ZERO)
                    .as_uvec2();
                let high = (a.max(b) + Vec2::splat(radius + 1.)).min(size).as_uvec2();
                let charge = ((high.x - low.x) * (high.y - low.y)) as usize;
                *work = work
                    .checked_sub(charge)
                    .ok_or("PAINT_LIMIT shorten stroke or reduce radius")?;
                for y in low.y..high.y {
                    for x in low.x..high.x {
                        let q = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                        if clip && cell(Vec2::new(q.x / size.x, 1. - q.y / size.y)) != chart {
                            continue;
                        }
                        let dist = (q
                            - a
                            - d * ((q - a).dot(d) / d.length_squared().max(1e-10)).clamp(0., 1.))
                        .length();
                        let edge = (radius * (1. - hardness)).max(1.);
                        let t = ((radius + 0.5 - dist) / edge).clamp(0., 1.);
                        let alpha = (255. * opacity * t * t * (3. - 2. * t)).round() as u8;
                        let k = (y * w + x) as usize;
                        mask[k] = mask[k].max(alpha);
                    }
                }
            }
        }
    }
    let mut changed = false;
    for (px, m) in pixels.chunks_exact_mut(4).zip(mask) {
        if m == 0 {
            continue;
        }
        let a = m as u32;
        if overlay {
            let before = px[3] as u32;
            let retained = before * (255 - a);
            let total = retained + if erase { 0 } else { a * 255 };
            if !erase {
                for i in 0..3 {
                    let n = ((px[i] as u32 * retained + color[i] as u32 * a * 255 + total / 2)
                        / total) as u8;
                    changed |= n != px[i];
                    px[i] = n;
                }
            }
            px[3] = ((total + 127) / 255) as u8;
            changed |= before != px[3] as u32;
            continue;
        }
        for i in 0..3 {
            let n = ((px[i] as u32 * (255 - a) + color[i] as u32 * a + 127) / 255) as u8;
            changed |= n != px[i];
            px[i] = n;
        }
    }
    if !changed {
        return Err("NO_CHANGE choose a different color or opacity".into());
    }
    encode(w, h, &pixels)
}
pub fn export(s: &Scene, v: &V) -> Result<V> {
    fields(v, &["format", "project", "revision", "filename", "ids"])?;
    s.check_revision(v, "revision")?;
    let id = v["ids"]
        .as_array()
        .filter(|a| a.len() == 1)
        .and_then(|a| a[0].as_str())
        .ok_or("INVALID_SELECTION supply one object ID")?;
    let key = resolve(id, &Default::default(), &s.nodes)?;
    let mat = s.nodes[&key].mat.unwrap_or(key);
    let img = s.nodes[&mat]
        .surface
        .as_ref()
        .and_then(|s| {
            if v["format"] == "normal" {
                s.normal_map.as_ref()
            } else {
                s.base_map.as_ref()
            }
        })
        .ok_or("MISSING_TEXTURE selected map is absent")?;
    let filename = string(v, "filename")?;
    let bytes = img.bytes()?;
    crate::project::publish(filename, ".png", &bytes)?;
    Ok(
        json!({"format":v["format"],"filename":filename,"width":img.width,"height":img.height,"bytes":bytes.len(),"revision":s.revision}),
    )
}
