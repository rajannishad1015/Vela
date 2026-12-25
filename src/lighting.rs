// Only explicit look requests load an environment. The core never starts OpenGL.
use crate::{
    project,
    scene::{fields, Result},
};
use serde_json::{json, Value};
pub const SKY: &[u8] = include_bytes!("../examples/Twilight.hdr");
const BAD: &str = "INVALID_HDR use a 2:1 Radiance RGBE panorama, -Y +X, up to 2048x1024";

pub fn options(v: &Value, studio: bool) -> Result<Option<Value>> {
    let Some(cfg) = v.get("lighting") else {
        return Ok(None);
    };
    if !cfg.is_object() {
        return Err("INVALID_LIGHTING expected object".into());
    }
    if studio {
        fields(
            cfg,
            &["hdri", "rotation_deg", "strength", "softness", "bounces"],
        )?
    } else {
        fields(
            cfg,
            &[
                "hdri",
                "rotation_deg",
                "strength",
                "softness",
                "ao",
                "ssr",
                "gi",
            ],
        )?
    }
    let mut out = json!({"hdri":"builtin"});
    if let Some(h) = cfg.get("hdri") {
        let name = h.as_str().ok_or("INVALID_LIGHTING expected HDR name")?;
        if name != "builtin" {
            project::valid(name, ".hdr")?
        }
        out["hdri"] = h.clone();
    }
    for (key, def, min, max) in [
        ("rotation_deg", 0., -360., 360.),
        ("strength", 1., 0., 8.),
        ("softness", 1., 0., 3.),
        ("ao", 1., 0., 2.),
        ("ssr", 1., 0., 1.),
        ("gi", 1., 0., 2.),
    ] {
        if studio && matches!(key, "ao" | "ssr" | "gi") {
            continue;
        }
        let n = match cfg.get(key) {
            None => def,
            Some(j) => j
                .as_f64()
                .filter(|x| *x >= min && *x <= max)
                .ok_or_else(|| format!("INVALID_LIGHTING check {key}"))?,
        };
        out[key] = json!(n);
    }
    if studio {
        let n = match cfg.get("bounces") {
            None => 3,
            Some(j) => j
                .as_u64()
                .filter(|x| *x <= 6)
                .ok_or("INVALID_LIGHTING bounces 0..6")?,
        };
        out["bounces"] = json!(n);
    }
    Ok(Some(out))
}
pub fn load(name: &str) -> Result<Vec<u8>> {
    if name == "builtin" {
        return Ok(SKY.to_vec());
    }
    let data = project::read_local(name, ".hdr", 10 << 20)?;
    decode(&data)?;
    Ok(data)
}

// Bounded, non-recursive decoder. Reject ambiguous legacy repeat markers.
pub fn decode(data: &[u8]) -> Result<(usize, Vec<[u8; 4]>)> {
    let mut src = data;
    let mut line = || -> Result<&str> {
        let len = src.iter().take(1024).position(|&n| n == 10).ok_or(BAD)?;
        let text = std::str::from_utf8(&src[..len])
            .map_err(|_| BAD)?
            .trim_end_matches('\r');
        src = &src[len + 1..];
        Ok(text)
    };
    if !matches!(line()?, "#?RADIANCE" | "#?RGBE") {
        return Err(BAD.into());
    }
    let mut format = false;
    for i in 0..64 {
        let l = line()?;
        if l.is_empty() {
            break;
        }
        if l == "FORMAT=32-bit_rle_rgbe" {
            format = true
        } else if i == 63 || l.starts_with("FORMAT=") || l.contains('\0') {
            return Err(BAD.into());
        }
    }
    let dims: Vec<_> = line()?.split_ascii_whitespace().collect();
    let ["-Y", h, "+X", w] = dims[..] else {
        return Err(BAD.into());
    };
    let w = w.parse::<usize>().map_err(|_| BAD)?;
    let h = h.parse::<usize>().map_err(|_| BAD)?;
    if !format || !(8..=2048).contains(&w) || h != w / 2 || w % 2 != 0 {
        return Err(BAD.into());
    }
    let mut pixels = vec![[0; 4]; w * h];
    for row in pixels.chunks_mut(w) {
        if src.starts_with(&[2, 2, (w >> 8) as u8, w as u8]) {
            src = &src[4..];
            for channel in 0..4 {
                let mut pos = 0;
                while pos < w {
                    let (&count, next) = src.split_first().ok_or(BAD)?;
                    let n = if count > 128 {
                        count as usize - 128
                    } else {
                        count as usize
                    };
                    if n == 0 || pos + n > w {
                        return Err(BAD.into());
                    }
                    let take = if count > 128 { 1 } else { n };
                    if next.len() < take {
                        return Err(BAD.into());
                    }
                    for (i, p) in row[pos..pos + n].iter_mut().enumerate() {
                        p[channel] = next[if count > 128 { 0 } else { i }]
                    }
                    src = &next[take..];
                    pos += n
                }
            }
        } else {
            if src.len() < w * 4 || src.starts_with(&[2, 2]) {
                return Err(BAD.into());
            }
            for p in row {
                p.copy_from_slice(&src[..4]);
                if p[..3] == [1, 1, 1] {
                    return Err(BAD.into());
                }
                src = &src[4..]
            }
        }
    }
    if !src.is_empty() || pixels.iter().any(|p| p[3] > 155) {
        return Err(BAD.into());
    }
    Ok((w, pixels))
}

// Stage canonical scanlines so the external decoder never interprets input headers.
pub fn canonical(data: &[u8]) -> Result<Vec<u8>> {
    let (w, pixels) = decode(data)?;
    let mut out = format!(
        "#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y {} +X {w}\n",
        w / 2
    )
    .into_bytes();
    for row in pixels.chunks(w) {
        out.extend([2, 2, (w >> 8) as u8, w as u8]);
        for k in 0..4 {
            for block in row.chunks(127) {
                out.push(block.len() as u8);
                out.extend(block.iter().map(|p| p[k]))
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        let (w, p) = decode(SKY).unwrap();
        assert_eq!(w, 256);
        assert!(p.iter().any(|p| p[3] > 130));
        assert_eq!(decode(&canonical(SKY).unwrap()).unwrap().1, p);
        for i in [0, 3, 46, 81, SKY.len() - 1] {
            assert!(decode(&SKY[..i]).is_err())
        }
        let mut a = canonical(SKY).unwrap();
        let start = a.windows(4).position(|v| v == [2, 2, 1, 0]).unwrap();
        a[start + 4] = 0;
        assert!(decode(&a).is_err());
    }
}
