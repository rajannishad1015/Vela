// GPU access stays inside a disposable, fixed sibling process.
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value as V};
use std::{
    io::{BufRead, BufReader, Read, Write},
    process::{Child, Command, Stdio},
    sync::{mpsc::*, Arc},
    time::{Duration, Instant},
};
use vela_mcp::{project, scene::*, Frame};
fn path() -> std::path::PathBuf {
    std::env::current_exe()
        .expect("executable")
        .with_file_name(format!("vela-view{}", std::env::consts::EXE_SUFFIX))
}
fn unavailable() -> String {
    "PREVIEW_UNAVAILABLE Check vela-view, SDL2 and OpenGL 3.3 driver. Editing and GLB export remain available.".into()
}
struct Worker {
    child: Child,
    tx: Sender<Vec<u8>>,
    rx: Receiver<V>,
    events: Receiver<V>,
    epoch: u64,
    window: bool,
    nodes: Nodes,
    info: V,
    hdr: Vec<u8>,
}
impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl Worker {
    fn new(window: bool) -> Result<Self> {
        let exe = path();
        let mut child = Command::new(&exe)
            .current_dir(exe.parent().unwrap())
            .arg(if window { "--window" } else { "--headless" })
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|_| unavailable())?;
        let mut input = child.stdin.take().unwrap();
        let mut out = BufReader::new(child.stdout.take().unwrap());
        let (tx, requests) = channel::<Vec<u8>>();
        let (reply, rx) = sync_channel(1);
        let (ui, events) = sync_channel(2);
        // A timeout must cover the pipe write too, in case the driver stalls during startup.
        std::thread::spawn(move || {
            for bytes in requests {
                if input.write_all(&bytes).is_err() {
                    break;
                }
            }
        });
        std::thread::spawn(move || loop {
            let mut line = vec![];
            if (&mut out)
                .take(4 << 20)
                .read_until(b'\n', &mut line)
                .is_err()
            {
                break;
            }
            let Ok(v) = serde_json::from_slice::<V>(&line) else {
                break;
            };
            let route = if window && v.get("ui").is_some() {
                &ui
            } else {
                &reply
            };
            if route.try_send(v).is_err() {
                break;
            }
        });
        Ok(Self {
            child,
            tx,
            rx,
            events,
            epoch: 0,
            window,
            nodes: Nodes::new(),
            info: V::Null,
            hdr: Vec::new(),
        })
    }
    fn sync(&mut self, s: &Scene, mut options: V, reset: bool) -> Result<V> {
        if reset {
            self.epoch += 1;
            self.nodes.clear()
        }
        if self.window {
            options["epoch"] = json!(self.epoch);
            options["dirty"] = json!(s.saved != Some(s.revision));
        }
        let mut f = Frame {
            options,
            revision: s.revision,
            reset,
            changed: Nodes::new(),
            reuse_maps: Default::default(),
            removed: self
                .nodes
                .keys()
                .filter(|k| !s.nodes.contains_key(k))
                .copied()
                .collect(),
            geometry: Default::default(),
        };
        let mut triangles = 0;
        for (&id, n) in &s.nodes {
            triangles += n.geo.as_ref().map_or(0, |g| g.triangles());
            if triangles > 10_000_000 {
                return Err("PREVIEW_LIMIT maximum 10M displayed triangles".into());
            }
            let prev = self.nodes.get(&id);
            if prev.is_some_and(|old| Arc::ptr_eq(old, n)) {
                continue;
            }
            if let (Some(key), Some(g)) = (n.gid, &n.geo) {
                if !prev
                    .and_then(|p| p.geo.as_ref())
                    .is_some_and(|old| Arc::ptr_eq(old, g))
                {
                    f.geometry.entry(key).or_insert_with(|| g.clone());
                }
            }
            // Reuse immutable PNGs in the worker for scalar, UV and color edits.
            let mut delta = n.clone();
            if let (Some(old), Some(new)) = (prev.and_then(|p| p.surface.as_ref()), &n.surface) {
                let same = |a: &Option<Arc<vela_mcp::surface::Image>>,
                            b: &Option<Arc<vela_mcp::surface::Image>>| {
                    a.as_ref()
                        .zip(b.as_ref())
                        .is_some_and(|(x, y)| Arc::ptr_eq(x, y))
                };
                let mask = u8::from(same(&old.base_map, &new.base_map))
                    + 2 * u8::from(same(&old.normal_map, &new.normal_map));
                if mask != 0 {
                    f.reuse_maps.insert(id, mask);
                    let s = Arc::make_mut(Arc::make_mut(&mut delta).surface.as_mut().unwrap());
                    if mask & 1 != 0 {
                        s.base_map = None;
                    }
                    if mask & 2 != 0 {
                        s.normal_map = None;
                    }
                }
            }
            if delta.surface.as_ref().is_some_and(|s| s.layers.is_some()) {
                Arc::make_mut(Arc::make_mut(&mut delta).surface.as_mut().unwrap()).layers = None
            }
            f.changed.insert(id, delta);
        }
        let mut bytes = serde_json::to_vec(&f).map_err(|e| e.to_string())?;
        bytes.push(b'\n');
        self.tx.send(bytes).map_err(|_| unavailable())?;
        let mut r = self
            .rx
            .recv_timeout(Duration::from_secs(12))
            .map_err(|_| unavailable())?;
        if r["revision"] != s.revision {
            return Err(unavailable());
        }
        for k in &f.removed {
            self.nodes.remove(k);
        }
        r["changed_nodes"] = json!(f.changed.len());
        r["sent_geometry"] = json!(f.geometry.len());
        r["sent_maps"] = json!(f
            .changed
            .values()
            .filter_map(|n| n.surface.as_ref())
            .map(|s| s.maps().count())
            .sum::<usize>());
        for id in f.changed.keys() {
            self.nodes.insert(*id, s.nodes[id].clone());
        }
        self.info = json!({"renderer":r["renderer"],"window":self.window,"revision":s.revision});
        Ok(r)
    }
}
#[derive(Default)]
pub struct Preview(Option<Worker>);
impl Preview {
    fn reap(&mut self) {
        if self
            .0
            .as_mut()
            .is_some_and(|w| !matches!(w.child.try_wait(), Ok(None)))
        {
            self.0 = None;
        }
    }
    pub fn status(&mut self) -> V {
        self.reap();
        json!({"installed":path().is_file() && (!cfg!(windows) || path().with_file_name("SDL2.dll").is_file()),"running":self.0.is_some(),"active":self.0.as_ref().map(|w|&w.info),"requires":"SDL2 and OpenGL 3.3 core"})
    }
    pub fn interactive(&mut self) -> bool {
        self.reap();
        self.0.as_ref().is_some_and(|w| w.window)
    }
    pub fn poll(&self) -> Option<(u64, V)> {
        let w = self.0.as_ref()?;
        Some((w.epoch, w.events.try_recv().ok()?))
    }
    pub fn feedback(&mut self, s: &Scene, msg: V) -> Result<()> {
        self.send(s, json!({"action":"sync","feedback":msg}), false)
            .map(|_| ())
    }
    pub fn update(&mut self, s: &Scene, reset: bool) -> Result<()> {
        self.reap();
        if self.0.as_ref().is_some_and(|w| w.window) {
            self.send(s, json!({"action":"sync"}), reset)?;
        } else if reset {
            self.0 = None;
        }
        Ok(())
    }
    fn send(&mut self, s: &Scene, v: V, reset: bool) -> Result<V> {
        let r = self.0.as_mut().unwrap().sync(s, v, reset);
        if r.is_err() {
            self.0 = None
        }
        r
    }
    pub fn call(&mut self, s: &Scene, v: &V) -> Result<V> {
        let start = Instant::now();
        let a = string(v, "action")?;
        if matches!(a, "status" | "close") {
            fields(v, &["action"])?;
            if a == "close" {
                self.0 = None
            }
            return Ok(self.status());
        }
        fields(
            v,
            &[
                "action",
                "project",
                "revision",
                "camera",
                "preset",
                "lighting",
                "selected",
                "crop",
                "filename",
                "physics_frame",
            ],
        )?;
        s.check_revision(v, "revision")?;
        if !matches!(a, "snapshot" | "open") {
            return Err("INVALID_ACTION use open, snapshot, status or close".into());
        }
        if let Some(f) = v.get("physics_frame") {
            vela_mcp::physics::frame(f)?;
            if a != "snapshot" || !s.nodes.values().any(|n| n.physics.is_some()) {
                return Err("INVALID_PHYSICS snapshot needs physics objects".into());
            }
        }
        let cam = string(v, "camera")?;
        if !matches!(cam, "fit" | "iso" | "front" | "side" | "top" | "current") {
            let id = resolve(cam, &Default::default(), &s.nodes)?;
            if s.nodes[&id].kind != "camera" {
                return Err("INVALID_CAMERA choose a camera node".into());
            }
        }
        if !v["selected"].is_null() {
            let id = resolve(string(v, "selected")?, &Default::default(), &s.nodes)?;
            if s.nodes[&id].geo.is_none() {
                return Err("INVALID_SELECTION choose a drawable ID".into());
            }
        }
        if !matches!(string(v, "preset")?, "studio" | "clay" | "wire" | "dusk") {
            return Err("INVALID_PRESET use studio, clay, wire or dusk".into());
        }
        if let Some(c) = v.get("crop") {
            let b = |i: usize| c[i].as_u64().unwrap_or(u64::MAX);
            if a != "snapshot"
                || c.as_array().map(Vec::len) != Some(4)
                || b(2) == 0
                || b(3) == 0
                || b(0).saturating_add(b(2)) > 960
                || b(1).saturating_add(b(3)) > 540
            {
                return Err("INVALID_CROP expected x,y,width,height within 960x540".into());
            }
        }
        let file = if v.get("filename").is_some() {
            if a != "snapshot" {
                return Err("INVALID_ACTION use snapshot for files".into());
            }
            Some(string(v, "filename")?)
        } else {
            None
        };
        let mut opts = v.clone();
        let cfg = vela_mcp::lighting::options(v, false)?;
        let mut env = Vec::new();
        if let Some(l) = cfg {
            if matches!(v["preset"].as_str(), Some("wire" | "clay")) {
                return Err("INVALID_LIGHTING use studio or dusk".into());
            }
            if l["hdri"] != "builtin" {
                env = vela_mcp::lighting::load(l["hdri"].as_str().unwrap())?
            }
            opts["lighting"] = l;
        }
        self.reap();
        if self.0.is_none() || a == "open" && !self.0.as_ref().unwrap().window {
            self.0 = Some(Worker::new(a == "open")?);
        }
        let worker = self.0.as_mut().unwrap();
        let sent = if env != worker.hdr && !env.is_empty() {
            opts["hdr_data"] = json!(STANDARD.encode(&env));
            env.len()
        } else {
            0
        };
        worker.hdr = env;
        let mut r = self.send(s, opts, false)?;
        if let Some(e) = r["physics_error"].as_str() {
            return Err(e.to_string());
        }
        r["sent_hdr_bytes"] = json!(sent);
        if a == "snapshot" {
            let data = r["image"].as_str().ok_or_else(unavailable)?;
            if let Some(name) = file {
                let png = STANDARD.decode(data).map_err(|_| unavailable())?;
                project::publish(name, ".png", &png)?;
                r.as_object_mut().unwrap().remove("image");
                r["filename"] = json!(name);
            } else if data.len() > 256 * 1024 {
                return Err("IMAGE_TOO_LARGE request a PNG filename or smaller crop".into());
            }
        }
        r["project"] = json!(s.project);
        r["elapsed_ms"] = json!(start.elapsed().as_secs_f64() * 1000.);
        Ok(r)
    }
}
