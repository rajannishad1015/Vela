// Authoring PNGs stay in the core. Workers see only the material's flattened base map.
use crate::{
    paint,
    scene::*,
    surface::{Image, Surface},
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as V};
use std::sync::Arc;
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Layer {
    name: String,
    visible: bool,
    opacity: f32,
    blend: String,
    image: Arc<Image>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stack {
    base: Arc<Image>,
    active: usize,
    items: Vec<Layer>,
}
const BAD: &str = "INVALID_LAYER check layer index, name, size, opacity and blend";
fn index(v: &V, k: &str) -> Result<usize> {
    Ok(v[k].as_u64().filter(|&i| i <= 6).ok_or(BAD)? as usize)
}
impl Stack {
    pub fn images(&self) -> impl Iterator<Item = &Arc<Image>> {
        std::iter::once(&self.base).chain(self.items.iter().map(|l| &l.image))
    }
    pub fn summary(&self) -> V {
        json!({"active":self.active,"items":self.items.iter().enumerate().map(|(i,l)|json!({"layer":i+1,"name":l.name,"visible":l.visible,"opacity":l.opacity,"blend":l.blend})).collect::<Vec<_>>()})
    }
    pub fn check(&self, flat: &Image) -> Result<()> {
        if self.items.is_empty()
            || self.items.len() > 6
            || self.active > self.items.len()
            || self
                .images()
                .any(|m| m.width != flat.width || m.height != flat.height)
            || self.items.iter().any(|l| {
                !good(&l.name)
                    || !(0.0..=1.).contains(&l.opacity)
                    || !matches!(l.blend.as_str(), "normal" | "multiply" | "screen")
            })
        {
            return Err(BAD.into());
        }
        Ok(())
    }
    // Straight-alpha overlays in sRGB. The base alpha channel is preserved.
    pub fn compose(&self) -> Result<Vec<u8>> {
        let mut dst = self.base.pixels()?;
        for l in self.items.iter().filter(|l| l.visible && l.opacity > 0.) {
            let src = l.image.pixels()?;
            for (p, q) in dst.chunks_exact_mut(4).zip(src.chunks_exact(4)) {
                if q[3] == 0 {
                    continue;
                }
                let a = (q[3] as f32 * l.opacity).round() as u32;
                for i in 0..3 {
                    let (d, s) = (p[i] as u32, q[i] as u32);
                    let c = match l.blend.as_str() {
                        "multiply" => (d * s + 127) / 255,
                        "screen" => 255 - ((255 - d) * (255 - s) + 127) / 255,
                        _ => s,
                    };
                    p[i] = ((d * (255 - a) + c * a + 127) / 255) as u8
                }
            }
        }
        Ok(dst)
    }
}
fn settings(layer: &mut Layer, v: &V) -> Result<()> {
    if let Some(x) = v.get("name") {
        layer.name = x.as_str().ok_or(BAD)?.into()
    }
    if let Some(x) = v.get("visible") {
        layer.visible = x.as_bool().ok_or(BAD)?
    }
    if let Some(x) = v.get("opacity") {
        layer.opacity = x.as_f64().ok_or(BAD)? as f32
    }
    if let Some(x) = v.get("blend") {
        layer.blend = x.as_str().ok_or(BAD)?.into()
    }
    Ok(())
}
pub fn change(s: &mut Surface, v: &V, base: [u8; 3], grid: usize, work: &mut usize) -> Result<()> {
    let painting = v["op"] == "paint_texture";
    let action = if painting {
        "stroke"
    } else {
        string(v, "action")?
    };
    if !painting {
        fields(
            v,
            match action {
                "add" => &[
                    "op",
                    "id",
                    "action",
                    "name",
                    "visible",
                    "opacity",
                    "blend",
                    "resolution",
                ],
                "set" => &[
                    "op", "id", "action", "layer", "name", "visible", "opacity", "blend",
                ],
                "move" => &["op", "id", "action", "layer", "to_index"],
                "select" | "delete" => &["op", "id", "action", "layer"],
                "flatten" => &["op", "id", "action"],
                _ => return Err(BAD.into()),
            },
        )?;
    }
    if action == "add" {
        if s.base_map.is_none() {
            let size = v
                .get("resolution")
                .map_or(Some(512), V::as_u64)
                .filter(|n| matches!(n, 128 | 256 | 512 | 1024))
                .ok_or(BAD)? as u32;
            s.base_map = Some(paint::encode(
                size,
                size,
                &[base[0], base[1], base[2], 255].repeat((size * size) as usize),
            )?);
        } else if v.get("resolution").is_some() {
            return Err("INVALID_LAYER omit resolution on existing maps".into());
        }
        let img = s.base_map.as_ref().unwrap();
        let stack = s.layers.get_or_insert_with(|| Stack {
            base: img.clone(),
            active: 0,
            items: vec![],
        });
        if stack.items.len() >= 6 {
            return Err("LAYER_LIMIT six overlays per material".into());
        }
        let mut l = Layer {
            name: format!("Layer {}", stack.items.len() + 1),
            visible: true,
            opacity: 1.,
            blend: "normal".into(),
            image: paint::encode(
                img.width,
                img.height,
                &vec![0; (img.width * img.height * 4) as usize],
            )?,
        };
        settings(&mut l, v)?;
        stack.items.push(l);
        stack.active = stack.items.len();
        return stack.check(img);
    }
    let i = if v.get("layer").is_some() {
        index(v, "layer")?
    } else if painting {
        s.layers.as_ref().map_or(0, |l| l.active)
    } else if action == "flatten" {
        0
    } else {
        return Err(BAD.into());
    };
    if i > s.layers.as_ref().map_or(0, |l| l.items.len()) {
        return Err(BAD.into());
    }
    if painting {
        let old = match &s.layers {
            None => s.base_map.as_deref(),
            Some(l) if i == 0 => Some(&*l.base),
            Some(l) => {
                let layer = &l.items[i - 1];
                if !layer.visible {
                    return Err("HIDDEN_LAYER show this layer before painting".into());
                }
                Some(&*layer.image)
            }
        };
        let image = paint::apply(v, old, base, rgb(v)?, grid, work, i > 0)?;
        if let Some(stack) = &mut s.layers {
            if i == 0 {
                stack.base = image
            } else {
                stack.items[i - 1].image = image
            }
        } else {
            s.base_map = Some(image);
            return Ok(());
        }
    } else {
        let l = s.layers.as_mut().ok_or(BAD)?;
        match action {
            "flatten" => {
                s.layers = None;
                return Ok(());
            }
            "select" => {
                l.active = i;
                return Ok(());
            }
            _ if i == 0 => return Err("INVALID_LAYER base is fixed".into()),
            "set" => settings(&mut l.items[i - 1], v)?,
            "delete" => {
                l.items.remove(i - 1);
                if l.items.is_empty() {
                    s.base_map = Some(l.base.clone());
                    s.layers = None;
                    return Ok(());
                }
                if l.active >= i {
                    l.active -= 1
                }
            }
            "move" => {
                let to = index(v, "to_index")?;
                if to == 0 || to > l.items.len() {
                    return Err(BAD.into());
                }
                let item = l.items.remove(i - 1);
                l.items.insert(to - 1, item);
                l.active = if l.active == i {
                    to
                } else if i < l.active && l.active <= to {
                    l.active - 1
                } else if to <= l.active && l.active < i {
                    l.active + 1
                } else {
                    l.active
                }
            }
            _ => return Err(BAD.into()),
        }
    }
    let l = s.layers.as_ref().ok_or(BAD)?;
    l.check(s.base_map.as_deref().ok_or(BAD)?)?;
    let cost = l.base.width as usize * l.base.height as usize * (1 + l.items.len());
    *work = work
        .checked_sub(cost)
        .ok_or("PAINT_LIMIT split the batch")?;
    s.base_map = Some(paint::encode(l.base.width, l.base.height, &l.compose()?)?);
    Ok(())
}
