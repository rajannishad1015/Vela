// Only trusted-root PNG names enter via MCP. Projects carry bounded, self-contained copies.
use crate::{project, scene::Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as V};
use std::sync::Arc;
pub const FIELDS: &[&str] = &[
    "base_map",
    "normal_map",
    "uv_scale",
    "uv_offset",
    "normal_strength",
    "pattern",
    "transmission",
    "ior",
];
pub const PNG_CAP: u64 = 2 * 1024 * 1024;
const BAD: &str = "INVALID_TEXTURE expected a static 8-bit RGB or RGBA PNG up to 1024 square";
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Image {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub png: String,
}
pub fn decode(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>)> {
    if bytes.len() > PNG_CAP as usize {
        return Err("TEXTURE_LIMIT 2 MiB per PNG".into());
    }
    let mut d = png::Decoder::new_with_limits(bytes, png::Limits { bytes: 12 << 20 });
    d.set_ignore_text_chunk(true);
    d.set_ignore_iccp_chunk(true);
    let mut r = d.read_info().map_err(|_| BAD)?;
    let meta = r.info();
    if meta.width > 1024
        || meta.height > 1024
        || meta.animation_control.is_some()
        || meta.bit_depth != png::BitDepth::Eight
        || !matches!(meta.color_type, png::ColorType::Rgb | png::ColorType::Rgba)
    {
        return Err(BAD.into());
    }
    let mut raw = vec![0; r.output_buffer_size()];
    let info = r.next_frame(&mut raw).map_err(|_| BAD)?;
    r.finish().map_err(|_| BAD)?;
    if info.color_type == png::ColorType::Rgb {
        raw = raw
            .chunks_exact(3)
            .flat_map(|v| [v[0], v[1], v[2], 255])
            .collect()
    }
    Ok((info.width, info.height, raw))
}
impl Image {
    fn read(name: &str) -> Result<Arc<Self>> {
        let data = project::read_local(name, ".png", PNG_CAP)?;
        let (width, height, _) = decode(&data)?;
        Ok(Arc::new(Self {
            name: name.into(),
            width,
            height,
            png: STANDARD.encode(data),
        }))
    }
    pub fn bytes(&self) -> Result<Vec<u8>> {
        STANDARD.decode(&self.png).map_err(|_| BAD.into())
    }
    pub fn pixels(&self) -> Result<Vec<u8>> {
        project::valid(&self.name, ".png")?;
        if self.png.len() > 2800000 {
            return Err(BAD.into());
        }
        let (w, h, p) = decode(&self.bytes()?)?;
        if (w, h) != (self.width, self.height) {
            return Err(BAD.into());
        }
        Ok(p)
    }
    fn generated(name: String, pixels: &[u8]) -> Result<Arc<Self>> {
        let mut buf = vec![];
        let mut e = png::Encoder::new(&mut buf, TILE as _, TILE as _);
        e.set_color(png::ColorType::Rgb);
        e.set_depth(png::BitDepth::Eight);
        e.set_compression(png::Compression::Fast);
        e.write_header()
            .map_err(|_| BAD)?
            .write_image_data(pixels)
            .map_err(|_| BAD)?;
        Ok(Arc::new(Self {
            name,
            width: TILE as _,
            height: TILE as _,
            png: STANDARD.encode(buf),
        }))
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Surface {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layers: Option<crate::layers::Stack>,
    pub base_map: Option<Arc<Image>>,
    pub normal_map: Option<Arc<Image>>,
    pub uv_scale: [f32; 2],
    pub uv_offset: [f32; 2],
    pub normal_strength: f32,
    pub pattern: String,
    pub transmission: f32,
    pub ior: f32,
}
impl Default for Surface {
    fn default() -> Self {
        Self {
            base_map: None,
            layers: None,
            normal_map: None,
            uv_scale: [1.; 2],
            uv_offset: [0.; 2],
            normal_strength: 1.,
            pattern: "none".into(),
            transmission: 0.,
            ior: 1.5,
        }
    }
}
impl Surface {
    pub fn maps(&self) -> impl Iterator<Item = &Arc<Image>> {
        self.base_map.iter().chain(&self.normal_map)
    }
    pub fn all_maps(&self) -> impl Iterator<Item = &Arc<Image>> {
        self.maps()
            .chain(self.layers.iter().flat_map(|l| l.images()))
    }
    pub fn mapped(&self) -> bool {
        self.base_map.is_some() || self.normal_map.is_some()
    }
    pub fn cost(&self) -> usize {
        self.all_maps().map(|a| a.png.len() + 320).sum::<usize>() + 160
    }
    pub fn check(&self) -> Result<()> {
        if let Some(l) = &self.layers {
            l.check(
                self.base_map
                    .as_deref()
                    .ok_or("INVALID_LAYER missing composite")?,
            )?;
            if self.pattern != "none" {
                return Err("INVALID_LAYER baked maps required".into());
            }
        }
        if !self.uv_scale.iter().all(|s| (0.001..=1024.).contains(s))
            || !self.uv_offset.iter().all(|s| s.abs() <= 1024.)
            || !(0.0..=4.).contains(&self.normal_strength)
            || !(0.0..=1.).contains(&self.transmission)
            || !(1.0..=2.5).contains(&self.ior)
        {
            return Err("INVALID_SURFACE check UV, strength, transmission and IOR ranges".into());
        }
        if self.pattern != "none"
            && (!matches!(
                self.pattern.as_str(),
                "wood" | "marble" | "linen" | "checker" | "stone"
            ) || self.maps().count() != 2)
        {
            return Err("INVALID_PATTERN use wood, marble, linen, checker, stone or none".into());
        }
        Ok(())
    }
    pub fn summary(&self) -> V {
        let slot = |i: &Arc<Image>| json!({"name":i.name,"width":i.width,"height":i.height});
        json!({"layers":self.layers.as_ref().map(|l|l.summary()),"base_map":self.base_map.as_ref().map(slot),"normal_map":self.normal_map.as_ref().map(slot),"pattern":self.pattern,"uv_scale":self.uv_scale,"uv_offset":self.uv_offset,"normal_strength":self.normal_strength,"transmission":self.transmission,"ior":self.ior})
    }
    pub fn patch(current: &mut Option<Arc<Self>>, v: &V, remaining: &mut usize) -> Result<()> {
        if !FIELDS.iter().any(|k| v.get(*k).is_some()) {
            return Ok(());
        }
        let s = Arc::make_mut(current.get_or_insert_with(Default::default));
        if s.layers.is_some() && (v.get("pattern").is_some() || v.get("base_map").is_some()) {
            return Err("LAYER_CONFLICT flatten the stack before replacing the base".into());
        }
        macro_rules! field {
            ($key:ident) => {
                if let Some(a) = v.get(stringify!($key)) {
                    s.$key = serde_json::from_value(a.clone())
                        .map_err(|_| concat!("INVALID_SURFACE ", stringify!($key)))?;
                }
            };
        }
        field!(uv_scale);
        field!(uv_offset);
        field!(normal_strength);
        field!(transmission);
        field!(ior);
        let consume = |left: &mut usize, count: usize| -> Result<()> {
            *left = left
                .checked_sub(count)
                .ok_or("TEXTURE_LIMIT max 16 map imports per batch")?;
            Ok(())
        };
        if let Some(p) = v.get("pattern") {
            s.pattern = p.as_str().ok_or("INVALID_PATTERN expected preset")?.into();
            if s.pattern == "none" {
                s.base_map = None;
                s.normal_map = None
            } else {
                consume(remaining, 2)?;
                let (color, normal) = generate(&s.pattern)?;
                s.base_map = Some(color);
                s.normal_map = Some(normal)
            }
        }
        for (key, dest) in [
            ("base_map", &mut s.base_map),
            ("normal_map", &mut s.normal_map),
        ] {
            if let Some(name) = v.get(key) {
                if s.pattern != "none" {
                    return Err("INVALID_SURFACE set pattern to none before assigning PNGs".into());
                }
                *dest = if name.is_null() {
                    None
                } else {
                    consume(remaining, 1)?;
                    Some(Image::read(name.as_str().ok_or(BAD)?)?)
                };
            }
        }
        s.check()
    }
}
// Repeatable, tileable height fields. Bake once per requested change for all backends.
const TILE: usize = 128;
// Periodic value noise with integer lattice periods. The wrap is shared by the normal stencil.
fn noise(x: usize, y: usize, period: u32) -> f32 {
    let sample = |i: u32, j: u32| {
        let mut a = (i % period).wrapping_mul(1597334677) ^ (j % period).wrapping_mul(3812015801);
        a = (a ^ (a >> 16)).wrapping_mul(2246822519);
        a as f32 / 2147483648. - 1.
    };
    let axis = |i: usize| {
        let f = i as f32 * period as f32 / TILE as f32;
        let a = f.fract();
        (f as u32, a * a * (3. - 2. * a))
    };
    let (i, u) = axis(x);
    let (j, v) = axis(y);
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    mix(
        mix(sample(i, j), sample(i + 1, j), u),
        mix(sample(i, j + 1), sample(i + 1, j + 1), u),
        v,
    )
}
fn generate(pattern: &str) -> Result<(Arc<Image>, Arc<Image>)> {
    use std::f32::consts::TAU;
    let mut color = Vec::with_capacity(TILE * TILE * 3);
    let mut height = Vec::with_capacity(TILE * TILE);
    for y in 0..TILE {
        for x in 0..TILE {
            let (u, v) = (TAU * x as f32 / TILE as f32, TAU * y as f32 / TILE as f32);
            let grain = noise(x, y, 59);
            let noise = 0.52 * noise(x, y, 4)
                + 0.28 * noise(x, y, 8)
                + 0.15 * noise(x, y, 16)
                + 0.08 * noise(x, y, 32);
            let (tone, h) = match pattern {
                "wood" => {
                    let a = (9. * u + 1.4 * noise + 0.5 * v.sin()).sin();
                    let b = (29. * u + 4. * noise).cos();
                    (
                        0.79 + 0.105 * a + 0.045 * b + 0.055 * noise,
                        0.16 * a + 0.05 * b,
                    )
                }
                "marble" => {
                    let a = (2. * u + v + 3.5 * noise + 0.05 * grain).sin().abs();
                    let line = (-a * 13.).exp();
                    (0.925 - 0.54 * line + 0.06 * noise, -0.1 * line)
                }
                "linen" => {
                    let a = (u * 16.).sin() * (v * 16.).cos();
                    (0.85 + 0.12 * a + 0.025 * grain, 0.7 * a)
                }
                "checker" => {
                    let a = (((x / 16) + (y / 16)) % 2) as f32;
                    (0.32 + 0.68 * a, 0.25 * a)
                }
                "stone" => (
                    0.91 + 0.058 * noise + 0.045 * grain,
                    0.45 * noise + 0.4 * grain,
                ),
                _ => return Err("INVALID_PATTERN unknown preset".into()),
            };
            color.extend([(tone * 255.).clamp(0., 255.) as u8; 3]);
            height.push(h)
        }
    }
    let mut normal = Vec::with_capacity(TILE * TILE * 3);
    let at = |x: usize, y: usize| height[(y % TILE) * TILE + x % TILE];
    for y in 0..TILE {
        for x in 0..TILE {
            let n = glam::Vec3::new(
                at(x + TILE - 1, y) - at(x + 1, y),
                at(x, y + 1) - at(x, y + TILE - 1),
                1.,
            )
            .normalize();
            normal.extend(n.to_array().map(|s| (127.5 + 127.5 * s).round() as u8));
        }
    }
    Ok((
        Image::generated(format!("{pattern}-base.png"), &color)?,
        Image::generated(format!("{pattern}-normal.png"), &normal)?,
    ))
}
