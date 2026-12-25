// Studio uses a disposable Blender process and an immutable, shared scene snapshot.
// No Blender, Python or rendering libraries are linked into the server.
use serde_json::{json, Value as V};
use std::{
    collections::{BTreeMap, VecDeque},
    fs,
    io::{BufWriter, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};
use vela_mcp::{project, scene::*};
const ADAPTER: &str = include_str!("../bridges/blender/studio.py");
type Status = Arc<Mutex<V>>;
fn binary() -> Option<PathBuf> {
    if let Some(env) = std::env::var_os("VELA_BLENDER") {
        let path = PathBuf::from(env);
        return (path.is_absolute()
            && path.is_file()
            && path
                .file_name()?
                .to_str()?
                .eq_ignore_ascii_case(if cfg!(windows) {
                    "blender.exe"
                } else {
                    "blender"
                }))
        .then_some(path);
    }
    #[cfg(windows)]
    {
        let base = PathBuf::from(std::env::var_os("ProgramFiles")?).join("Blender Foundation");
        for v in ["4.5", "4.4", "4.3", "5.1", "5.0"] {
            let path = base.join(format!("Blender {v}")).join("blender.exe");
            if path.is_file() {
                return Some(path);
            }
        }
    }
    #[cfg(not(windows))]
    for b in [
        "/usr/bin/blender",
        "/usr/local/bin/blender",
        "/Applications/Blender.app/Contents/MacOS/Blender",
    ] {
        if Path::new(b).is_file() {
            return Some(PathBuf::from(b));
        }
    }
    None
}
fn checkint(v: &V, key: &str, default: u64, lo: u64, hi: u64) -> Result<u64> {
    match v.get(key) {
        None => Ok(default),
        Some(x) => x
            .as_u64()
            .filter(|n| *n >= lo && *n <= hi)
            .ok_or_else(|| format!("OUT_OF_RANGE {key} must be {lo}..{hi}")),
    }
}
fn settings(s: &Scene, v: &V, blend: bool) -> Result<V> {
    fields(
        v,
        &[
            "project",
            "revision",
            "backend",
            "format",
            "filename",
            "camera",
            "preset",
            "width",
            "height",
            "samples",
            "crop",
            "timeout_s",
            "denoise",
            "lighting",
        ],
    )?;
    s.check_revision(v, "revision")?;
    let format = if blend { "blend" } else { "png" };
    if v.get("format").is_some() && v["format"] != format {
        return Err("UNSUPPORTED_FORMAT use PNG for stills or blend for editable exports".into());
    }
    if v.get("backend").is_some() && v["backend"] != "blender" {
        return Err("INVALID_BACKEND only blender is supported".into());
    }
    let file = string(v, "filename")?;
    project::valid(file, if blend { ".blend" } else { ".png" })?;
    if fs::symlink_metadata(file).is_ok() {
        return Err("OUTPUT_EXISTS choose a new name".into());
    }
    let cam = string(v, "camera")?;
    let id = resolve(cam, &BTreeMap::new(), &s.nodes)?;
    if s.nodes[&id].kind != "camera" {
        return Err("INVALID_CAMERA choose a camera node".into());
    }
    let preset = string(v, "preset")?;
    if !matches!(preset, "neutral" | "product" | "daylight" | "blue_hour") {
        return Err("INVALID_PRESET use neutral, product, daylight or blue_hour".into());
    }
    let width = checkint(v, "width", 1280, 64, 4096)?;
    let height = checkint(v, "height", 720, 64, 4096)?;
    let samples = checkint(v, "samples", 24, 1, 512)?;
    let timeout = checkint(v, "timeout_s", 900, 1, 3600)?;
    if let Some(c) = v.get("crop") {
        let b = |i: usize| c[i].as_u64().unwrap_or(u64::MAX);
        if blend
            || c.as_array().map(Vec::len) != Some(4)
            || b(2) == 0
            || b(3) == 0
            || b(0).saturating_add(b(2)) > width
            || b(1).saturating_add(b(3)) > height
        {
            return Err("INVALID_CROP use x,y,width,height within a PNG frame".into());
        }
    }
    let denoise = v
        .get("denoise")
        .unwrap_or(&V::Bool(false))
        .as_bool()
        .ok_or("INVALID_DENOISE choose true or false")?;
    let tris: usize = s
        .nodes
        .values()
        .filter_map(|n| n.geo.as_ref())
        .map(|g| g.triangles())
        .sum();
    if tris > 10_000_000 {
        return Err("STUDIO_LIMIT maximum 10M displayed triangles".into());
    }
    Ok(
        json!({"filename":file,"format":format,"width":width,"height":height,"samples":samples,"timeout_s":timeout,"camera":cam,"preset":preset,"denoise":denoise,"crop":v["crop"]}),
    )
}
struct Stage(PathBuf);
impl Drop for Stage {
    fn drop(&mut self) {
        for f in [
            "scene.json",
            "sky.hdr",
            "studio.py",
            "result.png",
            "result.blend",
            "report.json",
        ] {
            let _ = fs::remove_file(self.0.join(f));
        }
        let _ = fs::remove_dir(&self.0);
    }
}
fn validate(path: &Path, cfg: &V) -> Result<u64> {
    let fail = "BACKEND_FAILED incomplete or unexpected output";
    let meta = fs::symlink_metadata(path).map_err(|_| fail)?;
    if !meta.is_file() || meta.len() < 64 || meta.len() > 512 * 1024 * 1024 {
        return Err(fail.into());
    }
    let mut f = fs::File::open(path).map_err(|_| fail)?;
    let mut head = [0; 24];
    let mut tail = [0; 24];
    f.read_exact(&mut head)
        .and_then(|_| f.seek(SeekFrom::End(-24)))
        .and_then(|_| f.read_exact(&mut tail))
        .map_err(|_| fail)?;
    if cfg["format"] == "png" {
        let w = cfg["crop"][2].as_u64().or(cfg["width"].as_u64()).unwrap();
        let h = cfg["crop"][3].as_u64().or(cfg["height"].as_u64()).unwrap();
        if &head[..8] != b"\x89PNG\r\n\x1a\n"
            || &tail[16..] != b"IEND\xaeB\x60\x82"
            || head[16..20] != (w as u32).to_be_bytes()
            || head[20..] != (h as u32).to_be_bytes()
        {
            return Err(fail.into());
        }
    } else if !head.starts_with(b"BLENDER") || !tail.windows(4).any(|v| v == b"ENDB") {
        return Err(fail.into());
    }
    Ok(meta.len())
}
fn execute(
    exe: PathBuf,
    job: &Status,
    mut nodes: Nodes,
    sky: Option<Vec<u8>>,
    started: Instant,
) -> Result<V> {
    let state = job.lock().unwrap().clone();
    let cfg = &state["settings"];
    let timeout = Duration::from_secs(cfg["timeout_s"].as_u64().unwrap());
    let base = std::env::current_dir().map_err(|_| "IO_ERROR inaccessible output root")?;
    let dir = base.join(format!(
        ".vela-{}-{}-{}",
        std::process::id(),
        state["job_id"].as_str().unwrap(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    #[allow(unused_mut)]
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    let ioerr = "IO_ERROR cannot stage studio job";
    builder.create(&dir).map_err(|_| ioerr)?;
    let _stage = Stage(dir.clone());
    if let Some(data) = sky {
        let bytes = vela_mcp::lighting::canonical(&data)?;
        fs::File::create_new(dir.join("sky.hdr"))
            .and_then(|mut f| f.write_all(&bytes))
            .map_err(|_| ioerr)?;
    }
    for n in nodes.values_mut() {
        if n.surface.as_ref().is_some_and(|s| s.layers.is_some()) {
            Arc::make_mut(Arc::make_mut(n).surface.as_mut().unwrap()).layers = None
        }
    }
    let geo: BTreeMap<_, _> = nodes
        .values()
        .filter_map(|n| n.gid.zip(n.geo.as_ref()))
        .collect();
    #[derive(serde::Serialize)]
    struct Mapped {
        vertices: Vec<[f32; 3]>,
        indices: Vec<u32>,
        uvs: Vec<[f32; 2]>,
    }
    // Keep procedural primitive UV seams identical to the GL worker.
    let mut mapped = BTreeMap::new();
    for node in nodes.values() {
        if let (Some(id), Some(mat)) = (node.gid, node.mat) {
            if node.kind != "mesh" && nodes[&mat].surface.as_ref().is_some_and(|s| s.mapped()) {
                mapped.entry(id).or_insert_with(|| {
                    let shape = &geo[&id];
                    let mesh = shape.build();
                    Mapped {
                        vertices: mesh
                            .p
                            .iter()
                            .map(|p| (*p * shape.size).as_vec3().to_array())
                            .collect(),
                        indices: mesh.i,
                        uvs: mesh.uv,
                    }
                });
            }
        }
    }
    #[derive(serde::Serialize)]
    struct Snapshot<'a> {
        rigs: BTreeMap<u64, V>,
        project: &'a V,
        revision: &'a V,
        settings: &'a V,
        nodes: &'a Nodes,
        mapped: BTreeMap<u64, Mapped>,
        geometry: BTreeMap<u64, &'a Arc<vela_mcp::geometry::Geometry>>,
    }
    let mut rigs = BTreeMap::new();
    for (&key, g) in &geo {
        if let Some(b) = &g.rig {
            rigs.insert(key,json!({"bones":b.data.bones,"posed":b.data.joints()?,"weights":b.data.weights,"rest":b.positions()}));
        }
    }
    let mut w = BufWriter::new(fs::File::create_new(dir.join("scene.json")).map_err(|_| ioerr)?);
    serde_json::to_writer(
        &mut w,
        &Snapshot {
            project: &state["project"],
            revision: &state["revision"],
            settings: cfg,
            nodes: &nodes,
            geometry: geo,
            rigs,
            mapped,
        },
    )
    .map_err(|_| ioerr)?;
    w.flush().map_err(|_| ioerr)?;
    drop(w);
    drop(nodes);
    fs::File::create_new(dir.join("studio.py"))
        .and_then(|mut f| f.write_all(ADAPTER.as_bytes()))
        .map_err(|_| ioerr)?;
    if job.lock().unwrap()["state"] == "cancelling" {
        return Err("CANCELLED".into());
    }
    let staged = started.elapsed().as_secs_f64() * 1000.;
    let mut child = Command::new(exe)
        .current_dir(&dir)
        .args([
            "--background",
            "--factory-startup",
            "--disable-autoexec",
            "--threads",
            "8",
            "--python-exit-code",
            "23",
            "--python",
        ])
        .arg(dir.join("studio.py"))
        .env("PWD", &dir)
        .env_remove("PYTHONPATH")
        .env_remove("PYTHONHOME")
        .env_remove("BLENDER_USER_SCRIPTS")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "BACKEND_FAILED unable to launch Blender")?;
    loop {
        let cancelled = job.lock().unwrap()["state"] == "cancelling";
        let status = child.try_wait();
        if cancelled || started.elapsed() >= timeout || status.is_err() {
            let _ = child.kill();
            let _ = child.wait();
            return Err(if cancelled {
                "CANCELLED"
            } else if status.is_err() {
                "BACKEND_FAILED process status unavailable"
            } else {
                "TIMEOUT Blender exceeded timeout_s"
            }
            .into());
        }
        if let Ok(Some(exit)) = status {
            if !exit.success() {
                return Err("BACKEND_FAILED check Blender 4.3+, available memory and denoiser support. Try denoise=false.".into());
            }
            break;
        }
        thread::sleep(Duration::from_millis(25));
    }
    let output = dir.join(if cfg["format"] == "png" {
        "result.png"
    } else {
        "result.blend"
    });
    let bytes = validate(&output, cfg)?;
    let report: V = serde_json::from_slice(&fs::read(dir.join("report.json")).map_err(|_| ioerr)?)
        .map_err(|_| "BACKEND_FAILED conversion report missing")?;
    // Cancellation and exclusive publication are serialized. Only one may win.
    let mut s = job.lock().unwrap();
    if s["state"] == "cancelling" {
        return Err("CANCELLED".into());
    }
    let dest = base.join(cfg["filename"].as_str().unwrap());
    fs::hard_link(output, dest).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            "OUTPUT_EXISTS choose a new filename"
        } else {
            "IO_ERROR cannot publish studio artifact"
        }
    })?;
    s["state"] = json!("succeeded");
    s["bytes"] = json!(bytes);
    s["report"] = report;
    s["staging_ms"] = json!(staged);
    s["elapsed_ms"] = json!(started.elapsed().as_secs_f64() * 1000.);
    Ok(V::Null)
}
#[derive(Default)]
pub struct Studio {
    seq: u64,
    active: Option<(Status, thread::JoinHandle<()>)>,
    history: VecDeque<V>,
}
impl Studio {
    fn reap(&mut self) {
        if self.active.as_ref().is_some_and(|(s, _)| {
            !matches!(
                s.lock().unwrap()["state"].as_str(),
                Some("running" | "cancelling")
            )
        }) {
            let (s, h) = self.active.take().unwrap();
            let _ = h.join();
            self.history.push_back(s.lock().unwrap().clone());
            if self.history.len() > 16 {
                self.history.pop_front();
            }
        }
    }
    pub fn status(&mut self) -> V {
        self.reap();
        json!({"installed":binary().is_some(),"backend":"blender","active":self.active.as_ref().map(|(s,_)|s.lock().unwrap()["job_id"].clone()),"max_concurrent":1})
    }
    pub fn start(&mut self, s: &Scene, v: &V, blend: bool) -> Result<V> {
        let mut cfg = settings(s, v, blend)?;
        self.reap();
        if self.active.is_some() {
            return Err("JOB_BUSY finish or cancel the active job first".into());
        }
        let exe = binary().ok_or(
            "BACKEND_UNAVAILABLE install Blender 4.3+ or configure VELA_BLENDER at launch",
        )?;
        let mut sky = None;
        if let Some(l) = vela_mcp::lighting::options(v, true)? {
            sky = Some(vela_mcp::lighting::load(l["hdri"].as_str().unwrap())?);
            cfg["lighting"] = l;
        }
        self.seq += 1;
        let data = json!({"job_id":format!("j{}",self.seq),"state":"running","project":s.project,"revision":s.revision,"settings":cfg});
        let status = Arc::new(Mutex::new(data.clone()));
        let task = status.clone();
        let nodes = s.nodes.clone();
        let started = Instant::now();
        let h = thread::Builder::new()
            .name("vela-studio".into())
            .spawn(move || {
                if let Err(e) = execute(exe, &task, nodes, sky, started) {
                    let mut st = task.lock().unwrap();
                    if st["state"] == "cancelling" {
                        st["state"] = json!("cancelled")
                    } else {
                        st["state"] = json!("failed");
                        st["code"] = json!(e.split_whitespace().next());
                        st["message"] = json!(e);
                    }
                    st["elapsed_ms"] = json!(started.elapsed().as_secs_f64() * 1000.);
                }
            })
            .map_err(|_| "BACKEND_FAILED cannot start worker monitor")?;
        self.active = Some((status, h));
        Ok(data)
    }
    pub fn job(&mut self, v: &V) -> Result<V> {
        fields(v, &["job_id", "action"])?;
        let id = string(v, "job_id")?;
        let a = string(v, "action")?;
        if !matches!(a, "status" | "cancel") {
            return Err("INVALID_ACTION use status or cancel".into());
        }
        self.reap();
        if let Some((s, _)) = &self.active {
            let mut st = s.lock().unwrap();
            if st["job_id"] == id {
                if a == "cancel" && st["state"] == "running" {
                    st["state"] = json!("cancelling");
                }
                return Ok(st.clone());
            }
        }
        self.history
            .iter()
            .find(|j| j["job_id"] == id)
            .cloned()
            .ok_or_else(|| "UNKNOWN_JOB use a recent job ID in this session".into())
    }
}
impl Drop for Studio {
    fn drop(&mut self) {
        if let Some((s, h)) = self.active.take() {
            {
                let mut st = s.lock().unwrap();
                if st["state"] == "running" {
                    st["state"] = json!("cancelling");
                }
            }
            let _ = h.join();
        }
    }
}
