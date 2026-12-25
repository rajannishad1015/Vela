use crate::{geometry::Geometry, scene::*};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as V};
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Write},
    sync::Arc,
};
const CAP: u64 = 32 * 1024 * 1024;
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    schema: u32,
    project: String,
    revision: u64,
    serial: u64,
    nodes: Nodes,
    geometry: BTreeMap<u64, Arc<Geometry>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    rigs: BTreeMap<u64, crate::rig::Rig>,
}
pub fn valid(name: &str, ext: &str) -> Result<()> {
    let stem = name
        .strip_suffix(ext)
        .ok_or("INVALID_PATH check the filename extension")?;
    let upper = stem.to_ascii_uppercase();
    if !(1..=82).contains(&stem.len())
        || !stem
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        || matches!(upper.as_str(), "CON" | "NUL" | "PRN" | "AUX")
        || (upper.len() == 4
            && (upper.starts_with("COM") || upper.starts_with("LPT"))
            && upper.as_bytes()[3].is_ascii_digit())
    {
        return Err("INVALID_PATH use a plain ASCII filename in the configured root".into());
    }
    Ok(())
}
pub fn publish(name: &str, ext: &str, data: &[u8]) -> Result<()> {
    valid(name, ext)?;
    let stem = name;
    // Work only in the directory selected at process launch. Publish complete
    // bytes with an exclusive hard link to avoid replacing an existing output.
    let tmp = format!(".vela-{}-{stem}.part", std::process::id());
    let mut f = fs::File::create_new(&tmp).map_err(|_| "IO_ERROR cannot create a staging file")?;
    let result = f.write_all(data).and_then(|_| f.sync_all());
    drop(f);
    let publish = result.and_then(|_| fs::hard_link(&tmp, name));
    let _ = fs::remove_file(tmp);
    publish.map_err(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            "OUTPUT_EXISTS choose a new name".into()
        } else {
            "IO_ERROR use a writable local folder with hard-link support".into()
        }
    })
}
pub(crate) fn read_local(filename: &str, ext: &str, cap: u64) -> Result<Vec<u8>> {
    valid(filename, ext)?;
    // Do not follow a leaf symlink. The launch directory is the trusted root.
    let mut opts = fs::OpenOptions::new();
    opts.read(true);
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(0x20000 | 0x800);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        opts.custom_flags(0x00200000);
    }
    let file = opts
        .open(filename)
        .map_err(|_| "OPEN_FAILED use a local regular file")?;
    let meta = file.metadata().map_err(|_| "OPEN_FAILED metadata")?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return Err("INVALID_PATH no reparse points".into());
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if meta.nlink() != 1 {
            return Err("INVALID_PATH no linked files".into());
        }
    }
    if !meta.is_file() || meta.len() > cap {
        return Err("PROJECT_LIMIT regular file exceeds size limit".into());
    }
    let mut bytes = vec![];
    file.take(cap + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "OPEN_FAILED read")?;
    if bytes.len() as u64 > cap {
        return Err("PROJECT_LIMIT file too large".into());
    }
    Ok(bytes)
}
fn load(filename: &str) -> Result<Scene> {
    let bytes = read_local(filename, ".vela", CAP)?;
    #[derive(Deserialize)]
    struct Version {
        schema: u32,
    }
    let header: Version =
        serde_json::from_slice(&bytes).map_err(|_| "INVALID_PROJECT malformed header")?;
    if !matches!(header.schema, 1..=15) {
        return Err(
            "UNSUPPORTED_SCHEMA preserve the original file and use a compatible reader".into(),
        );
    }
    let mut data: File =
        serde_json::from_slice(&bytes).map_err(|_| "INVALID_PROJECT malformed generation")?;
    if data.nodes.len() > LIMIT
        || data.geometry.len() > LIMIT
        || !good(&data.project)
        || data.serial >= 1 << 52
        || data.revision >= 1 << 52
    {
        return Err("INVALID_PROJECT limits".into());
    }
    if data.schema < 3
        && (data.nodes.values().any(|n| n.surface.is_some())
            || data.geometry.values().any(|g| !g.uvs.is_empty()))
    {
        return Err("INVALID_PROJECT surface features require schema 3".into());
    }
    let mut generated = 0;
    let mut work = 12_000_000;
    for (&id, g) in &mut data.geometry {
        if id == 0 || id > data.serial {
            return Err("INVALID_PROJECT geometry ID".into());
        }
        if let Some(r) = &g.recipe {
            if data.schema < r.schema()
                || g.profile.is_some()
                || !g.uvs.is_empty()
                || g.kind != "mesh"
                || !g.vertices.is_empty()
                || !g.indices.is_empty()
                || g.segments != 0
                || g.rings != 0
                || g.size != glam::DVec3::ONE
            {
                return Err("INVALID_PROJECT invalid modifier representation".into());
            }
            *g = Arc::new((**r).clone().generate(&mut generated, &mut work)?);
            if g.recipe.as_ref().is_some_and(|r| data.schema < r.schema()) {
                return Err("INVALID_PROJECT dense sculpt requires schema 9".into());
            }
        } else if let Some(recipe) = &g.profile {
            if data.schema < 2
                || !g.uvs.is_empty()
                || g.kind != "mesh"
                || !g.vertices.is_empty()
                || !g.indices.is_empty()
                || g.segments != 0
                || g.rings != 0
                || g.size != glam::DVec3::ONE
            {
                return Err("INVALID_PROJECT invalid profile representation".into());
            }
            *g = Arc::new((**recipe).clone().generate(&mut generated)?);
        } else {
            g.validate()?
        }
    }
    if !data.rigs.is_empty() && data.schema < 11 {
        return Err("INVALID_PROJECT rig requires schema 11".into());
    }
    let mut skin_work = 32_000_000;
    for (id, rig) in data.rigs {
        let g = data
            .geometry
            .get_mut(&id)
            .ok_or("INVALID_PROJECT orphan rig")?;
        let binding = crate::rig::Binding {
            rest: g.clone(),
            data: rig,
        };
        *g = Arc::new(binding.evaluate(&mut skin_work)?);
    }
    for (&id, n) in data.nodes.iter_mut() {
        if id == 0 || id > data.serial {
            return Err("INVALID_PROJECT node ID".into());
        }
        if let Some(key) = n.gid {
            Arc::make_mut(n).geo = Some(
                data.geometry
                    .get(&key)
                    .ok_or("MISSING_GEOMETRY restore a previous generation")?
                    .clone(),
            )
        }
    }
    if data.schema < 15 && data.nodes.values().any(|n| n.physics.is_some()) {
        return Err("INVALID_PROJECT physics requires schema 15".into());
    }
    if data.schema < 12 && data.nodes.values().any(|n| n.clip.is_some()) {
        return Err("INVALID_PROJECT animation requires schema 12".into());
    }
    if data.schema < 14
        && data
            .nodes
            .values()
            .any(|n| n.clip.as_ref().is_some_and(|c| c.sequenced()))
    {
        return Err("INVALID_PROJECT sequencing requires schema 14".into());
    }
    if data.schema < 13
        && data
            .nodes
            .values()
            .any(|n| n.clip.as_ref().is_some_and(|c| c.extended()))
    {
        return Err("INVALID_PROJECT layers or Bezier require schema 13".into());
    }
    verify(&data.nodes)?;
    for s in data.nodes.values().filter_map(|n| n.surface.as_ref()) {
        if let Some(l) = &s.layers {
            if data.schema < 7 || l.compose()? != s.base_map.as_ref().unwrap().pixels()? {
                return Err("INVALID_PROJECT layer schema or composite mismatch".into());
            }
        }
        for img in s.all_maps() {
            img.pixels()?;
        }
    }
    let mut s = Scene::default();
    s.nodes = data.nodes;
    s.serial = data.serial;
    s.project = data.project;
    s.revision = data.revision;
    s.saved = Some(s.revision);
    Ok(s)
}
fn serialize(s: &Scene) -> Result<Vec<u8>> {
    let mut geometry: BTreeMap<_, _> = s
        .nodes
        .values()
        .filter_map(|n| n.gid.zip(n.geo.clone()))
        .collect();
    let mut schema = if s
        .nodes
        .values()
        .any(|n| n.surface.as_ref().is_some_and(|m| m.layers.is_some()))
    {
        7
    } else {
        1
    };
    // Store one editable recipe per resource. Rebuild derived buffers on load.
    let mut rigs = BTreeMap::new();
    for (&id, g) in geometry.iter_mut() {
        if let Some(b) = &g.rig {
            schema = 11;
            rigs.insert(id, b.data.clone());
            *g = b.rest.clone();
        }
        if g.profile.is_some() || g.recipe.is_some() {
            schema = schema.max(g.recipe.as_ref().map_or(2, |r| r.schema()));
            *g = Arc::new(Geometry {
                rig: None,
                kind: "mesh".into(),
                size: glam::DVec3::ONE,
                segments: 0,
                rings: 0,
                vertices: vec![],
                uvs: vec![],
                indices: vec![],
                profile: g.profile.clone(),
                recipe: g.recipe.clone(),
            });
        }
    }
    if s.nodes.values().any(|n| n.surface.is_some()) || geometry.values().any(|g| !g.uvs.is_empty())
    {
        schema = schema.max(3);
    }
    if s.nodes.values().any(|n| n.clip.is_some()) {
        schema = if s
            .nodes
            .values()
            .any(|n| n.clip.as_ref().is_some_and(|c| c.sequenced()))
        {
            14
        } else if s
            .nodes
            .values()
            .any(|n| n.clip.as_ref().is_some_and(|c| c.extended()))
        {
            13
        } else {
            12
        };
    }
    if s.nodes.values().any(|n| n.physics.is_some()) {
        schema = 15;
    }
    let f = File {
        schema,
        serial: s.serial,
        revision: s.revision,
        project: s.project.clone(),
        nodes: s.nodes.clone(),
        geometry,
        rigs,
    };
    let bytes = serde_json::to_vec(&f).map_err(|_| "IO_ERROR serialization")?;
    if bytes.len() as u64 > CAP {
        return Err("PROJECT_LIMIT 32 MiB".into());
    }
    Ok(bytes)
}

const RECOVERY_CAP: u64 = 128 * 1024 * 1024;
const MAX_COPIES: usize = 32;
fn nonce() -> String {
    let ns = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!("{ns}-{}", std::process::id())
}

pub fn doctor() -> Result<()> {
    let name = format!("VelaProbe-{}.tmp", nonce());
    publish(&name, ".tmp", b"Vela")?;
    fs::remove_file(name).map_err(|_| "IO_ERROR could not remove probe file".into())
}

// Only enumerate plain generation names. Opening still goes through load().
fn inventory() -> Result<(Vec<String>, u64)> {
    let mut names = std::collections::BTreeSet::new();
    let mut bytes = 0u64;
    let fail = "IO_ERROR cannot scan recovery files";
    for item in fs::read_dir(".").map_err(|_| fail)? {
        let entry = item.map_err(|_| fail)?;
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if !name.starts_with("VelaRecovery-") || valid(&name, ".vela").is_err() {
            continue;
        }
        let meta = fs::symlink_metadata(&name).map_err(|_| fail)?;
        if !meta.is_file() {
            continue;
        }
        bytes = bytes.saturating_add(meta.len());
        names.insert(name);
        if names.len() > MAX_COPIES {
            names.pop_first();
        }
    }
    Ok((names.into_iter().rev().collect(), bytes))
}

pub fn checkpoint(s: &Scene) -> Result<V> {
    let (names, used) = inventory()?;
    let full = "RECOVERY_FULL archive recovery files outside the root first";
    if names.len() >= MAX_COPIES || used >= RECOVERY_CAP {
        return Err(full.into());
    }
    let bytes = serialize(s)?;
    if bytes.len() as u64 > RECOVERY_CAP - used {
        return Err(full.into());
    }
    let name = format!("VelaRecovery-{}-r{}.vela", nonce(), s.revision);
    publish(&name, ".vela", &bytes)?;
    drop(bytes);
    let restored = load(&name)?;
    if restored.project != s.project
        || restored.revision != s.revision
        || !restored.nodes.keys().eq(s.nodes.keys())
    {
        return Err("RECOVERY_INVALID checkpoint verification failed".into());
    }
    Ok(json!({"filename":name,"revision":s.revision,"verified":true}))
}

pub fn project(s: &mut Scene, v: &V) -> Result<V> {
    fields(
        v,
        &[
            "action",
            "project",
            "expected_revision",
            "filename",
            "discard",
        ],
    )?;
    s.check_revision(v, "expected_revision")?;
    let action = string(v, "action")?;
    if matches!(action, "checkpoint" | "list_recovery") {
        fields(v, &["action", "project", "expected_revision"])?;
        let mut data = s.status();
        data["action"] = json!(action);
        data["recovery"] = if action == "checkpoint" {
            checkpoint(s)?
        } else {
            let (names, used) = inventory()?;
            json!({"generations":names,"bytes":used,"limit":MAX_COPIES,"max_bytes":RECOVERY_CAP})
        };
        return Ok(data);
    }
    if action == "save_copy" {
        let name = string(v, "filename")?;
        valid(name, ".vela")?;
        publish(name, ".vela", &serialize(s)?)?;
        s.saved = Some(s.revision);
    } else {
        if s.saved != Some(s.revision) && v["discard"] != true {
            return Err("UNSAVED_CHANGES save_copy first or explicitly discard".into());
        }
        *s = match action {
            "open" => load(string(v, "filename")?)?,
            "new" => {
                let mut fresh = Scene::default();
                fresh.project = format!(
                    "p{}-{}",
                    std::process::id(),
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_nanos()
                );
                fresh
            }
            _ => {
                return Err(
                    "UNKNOWN_ACTION use open, new, save_copy, checkpoint or list_recovery".into(),
                )
            }
        };
    }
    let mut result = s.status();
    result["action"] = json!(action);
    result["filename"] = v["filename"].clone();
    Ok(result)
}
