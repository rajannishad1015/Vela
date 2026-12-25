mod editor;
mod preview;
mod studio;
use vela_mcp::{glb, project, scene, schema::tools};

use scene::{fields, Result, Scene};
use serde_json::{json, Value as V};
use std::io::{self, BufRead, Read, Write};

const MAX: usize = 4 * 1024 * 1024;
const VERSIONS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

fn run(scene: &mut Scene, name: &str, v: &V) -> Result<V> {
    match name {
        "vela_status" => {
            fields(v, &["topic"])?;
            Ok(scene.status())
        }
        "vela_project" => project::project(scene, v),
        "vela_edit" => scene.edit(v, false),
        "vela_history" => scene.edit(v, true),
        "vela_inspect" => scene.inspect(v),
        "vela_export" if v["format"] == "texture" || v["format"] == "normal" => {
            vela_mcp::paint::export(scene, v)
        }
        "vela_export" => glb::export(scene, v),
        _ => Err("UNKNOWN_TOOL call tools/list".into()),
    }
}
fn error(id: &V, code: i32, message: &str) -> V {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
}
#[derive(Default)]
struct Server {
    state: u8,
    view: preview::Preview,
    studio: studio::Studio,
    scene: Scene,
    structured: bool,
    every: u32,
    since_copy: u32,
}
impl Server {
    fn handle(&mut self, msg: &V) -> Option<V> {
        let id = &msg["id"];
        let method = msg["method"].as_str().unwrap_or("");
        if msg["jsonrpc"] != "2.0"
            || method.is_empty()
            || !(id.is_null() || id.is_string() || id.is_i64() || id.is_u64())
        {
            return Some(error(&V::Null, -32600, "Invalid request"));
        }
        if msg.get("id").is_none() {
            if method == "notifications/initialized" && self.state == 1 {
                self.state = 2
            }
            return None;
        }
        let p = &msg["params"];
        let result = match method {
            "initialize" if self.state == 0 => {
                let Some(requested) = p["protocolVersion"].as_str() else {
                    return Some(error(id, -32602, "Missing protocolVersion"));
                };
                if !p["clientInfo"].is_object() || !p["capabilities"].is_object() {
                    return Some(error(id, -32602, "Expected clientInfo and capabilities"));
                }
                let ver = if VERSIONS.contains(&requested) {
                    requested
                } else {
                    VERSIONS[0]
                };
                self.state = 1;
                self.structured = ver >= "2025-06-18";
                json!({"protocolVersion":ver,"capabilities":{"tools":{"listChanged":false}},"serverInfo":{"name":"vela-mcp","version":env!("CARGO_PKG_VERSION")},"instructions":"Start with vela_status. Save a new .vela generation before disconnecting."})
            }
            "ping" => json!({}),
            "initialize" => return Some(error(id, -32600, "Already initialized")),
            _ if self.state != 2 => {
                return Some(error(id, -32002, "Initialize the MCP session first"))
            }
            "tools/list" => json!({"tools":tools()}),
            "tools/call" => {
                let Some(name) = p["name"].as_str() else {
                    return Some(error(id, -32602, "Missing tool name"));
                };
                if !matches!(
                    name,
                    "vela_project"
                        | "vela_edit"
                        | "vela_export"
                        | "vela_status"
                        | "vela_inspect"
                        | "vela_history"
                        | "vela_preview"
                        | "vela_job"
                        | "vela_render"
                ) {
                    return Some(error(id, -32602, "Unknown tool"));
                }
                let empty = json!({});
                let args = p.get("arguments").unwrap_or(&empty);
                let rev = self.scene.revision;
                let result = if name == "vela_job" {
                    self.studio.job(args)
                } else if name == "vela_render"
                    || name == "vela_export" && args["format"] == "blend"
                {
                    self.studio.start(&self.scene, args, name == "vela_export")
                } else if name == "vela_preview" {
                    self.view.call(&self.scene, args)
                } else {
                    run(&mut self.scene, name, args)
                };
                let (mut data, failed) = match result {
                    Ok(val) => (val, false),
                    Err(e) => (
                        json!({"code":e.split_whitespace().next(),"message":e,"revision":self.scene.revision}),
                        true,
                    ),
                };
                if !failed {
                    let reset = name == "vela_project"
                        && matches!(args["action"].as_str(), Some("open" | "new"));
                    if reset
                        || name == "vela_project"
                            && matches!(args["action"].as_str(), Some("save_copy" | "checkpoint"))
                    {
                        self.since_copy = 0;
                    } else if self.every > 0 && rev != self.scene.revision {
                        self.since_copy += 1;
                        if self.since_copy >= self.every {
                            self.since_copy = 0;
                            match project::checkpoint(&self.scene) {
                                Ok(report) => data["recovery"] = report,
                                Err(err) => data["recovery_warning"] = json!(err),
                            }
                        }
                    }
                    if reset
                        || rev != self.scene.revision
                        || (name == "vela_project" && args["action"] == "save_copy")
                    {
                        if let Err(err) = self.view.update(&self.scene, reset) {
                            data["preview_warning"] = json!(err);
                        }
                    }
                    if matches!(name, "vela_status" | "vela_project") {
                        data["recover_every"] = json!(self.every);
                        let studio = self.studio.status();
                        data["blender_bridge"] = studio["installed"].clone();
                        data["studio"] = studio;
                        let st = self.view.status();
                        data["preview"] = st["installed"].clone();
                        data["preview_module"] = st;
                    }
                }
                let image = data.as_object_mut().and_then(|o| o.remove("image"));
                let mut res = json!({"isError":failed || data["state"]=="failed","content":[{"type":"text","text":data.to_string()}]});
                if let Some(bytes) = image {
                    res["content"]
                        .as_array_mut()
                        .unwrap()
                        .push(json!({"type":"image","mimeType":data["mime"],"data":bytes}));
                }
                if self.structured {
                    res["structuredContent"] = data
                }
                res
            }
            _ => return Some(error(id, -32601, "Method not found")),
        };
        Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
    }
}
fn serve(every: u32) -> io::Result<()> {
    let mut server = Server {
        every,
        ..Default::default()
    };
    // Keep the headless fast path synchronous. Only start an independent
    // input reader when an open window must work while MCP is idle.
    fn read_line() -> io::Result<Vec<u8>> {
        let mut input = io::stdin().lock();
        let mut line = Vec::new();
        (&mut input)
            .take(MAX as u64 + 1)
            .read_until(b'\n', &mut line)?;
        if line.len() > MAX && line.last() != Some(&b'\n') {
            input.skip_until(b'\n')?;
        }
        Ok(line)
    }
    let mut reader = None;
    let mut out = io::stdout().lock();
    loop {
        let active = server.view.interactive();
        if active && reader.is_none() {
            let (tx, rx) = std::sync::mpsc::sync_channel(1);
            reader = Some(rx);
            std::thread::spawn(move || loop {
                let line = read_line();
                let done = line.as_ref().map_or(true, Vec::is_empty);
                if tx.send(line).is_err() || done {
                    break;
                }
            });
        }
        let line = if let Some(rx) = &reader {
            if active {
                if let Err(e) = server.pump() {
                    eprintln!("{e}");
                }
                match rx.recv_timeout(std::time::Duration::from_millis(12)) {
                    Ok(v) => v?,
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
                    Err(_) => break,
                }
            } else {
                match rx.recv() {
                    Ok(v) => v?,
                    Err(_) => break,
                }
            }
        } else {
            read_line()?
        };
        if line.is_empty() {
            break;
        }
        let reply = if line.len() > MAX {
            Some(error(&V::Null, -32600, "Message too large"))
        } else {
            match serde_json::from_slice(&line) {
                Ok(msg) => server.handle(&msg),
                Err(_) => Some(error(&V::Null, -32700, "Parse error")),
            }
        };
        if let Some(r) = reply {
            serde_json::to_writer(&mut out, &r)?;
            out.write_all(b"\n")?;
            out.flush()?
        }
    }
    Ok(())
}
fn cli() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let mut every = 0;
    let mut doctor = false;
    let mut demo = false;
    let mut view = None;
    let mut studio = None;
    while let Some(k) = args.next() {
        match k.to_str() {
            Some("--root") => {
                std::env::set_current_dir(args.next().ok_or("--root needs a directory")?)
                    .map_err(|_| "Cannot enter existing output directory")?
            }
            Some("--studio") => {
                let file = args.next().ok_or("--studio needs a .vela project")?;
                let output = args
                    .next()
                    .ok_or("--studio needs a new .png or .blend filename")?;
                let preset = args.next().ok_or("--studio needs a lighting preset")?;
                studio = Some((file, output, preset));
            }
            Some("--view") => view = Some(args.next().ok_or("--view requires a .vela file")?),
            Some("--doctor") => doctor = true,
            Some("--recover-every") => {
                every = args
                    .next()
                    .and_then(|s| s.to_str()?.parse().ok())
                    .filter(|i| (1..=10000).contains(i))
                    .ok_or("--recover-every requires 1..10000 commits")?
            }
            Some("--demo") => demo = true,
            Some("--version") => {
                println!("vela-mcp {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            Some("--help") => {
                println!("vela-mcp [--root EXISTING_DIRECTORY] [--recover-every N] [--doctor | --demo | --view NAME.vela | --studio NAME.vela OUT.png PRESET]\nDefault: MCP over stdio. --demo writes Vela-Pavilion.glb and exits.");
                return Ok(());
            }
            _ => return Err("Unknown option. Try --help".into()),
        }
    }
    if [doctor, studio.is_some(), view.is_some(), demo]
        .into_iter()
        .filter(|v| *v)
        .count()
        > 1
    {
        return Err("Select only one command".into());
    }
    if doctor {
        let check = project::doctor();
        let mut server = Server::default();
        println!(
            "{}",
            json!({"version":env!("CARGO_PKG_VERSION"),"writable_hardlinks":check.is_ok(),"preview":server.view.status(),"studio":server.studio.status(),"recover_every":every})
        );
        return check;
    }
    if let Some((file, out, preset)) = studio {
        let mut scene = Scene::default();
        project::project(
            &mut scene,
            &json!({"project":"p1","expected_revision":0,"action":"open","filename":file.to_str()}),
        )?;
        let mut engine = studio::Studio::default();
        let camera = scene
            .nodes
            .iter()
            .find(|(_, n)| n.kind == "camera")
            .map(|(k, _)| format!("n{k}"))
            .ok_or("No camera in project")?;
        let output = out.to_str().ok_or("Invalid output name")?;
        let mut request = json!({"project":scene.project,"revision":scene.revision,"camera":camera,"preset":preset.to_str(),"filename":output,"denoise":true});
        if std::env::var_os("VELA_LIGHTING").is_some_and(|x| x == "1") {
            request["lighting"] = json!({});
        }
        let job = engine.start(&scene, &request, output.ends_with(".blend"))?;
        loop {
            std::thread::sleep(std::time::Duration::from_millis(80));
            let state = engine.job(&json!({"action":"status","job_id":job["job_id"]}))?;
            if state["state"] == "succeeded" {
                println!("{state}");
                return Ok(());
            }
            if state["state"] == "failed" {
                return Err(state.to_string());
            }
        }
    } else if let Some(file) = view {
        let mut scene = Scene::default();
        project::project(
            &mut scene,
            &json!({"project":"p1","expected_revision":0,"action":"open","filename":file.to_str()}),
        )?;
        let mut p = preview::Preview::default();
        let camera = scene
            .nodes
            .iter()
            .find(|(_, n)| n.kind == "camera")
            .map(|(k, _)| format!("n{k}"))
            .unwrap_or_else(|| "fit".into());
        let mut request = json!({"action":"open","project":scene.project,"revision":scene.revision,"camera":camera,"preset":"studio"});
        if std::env::var_os("VELA_LIGHTING").is_some_and(|x| x == "1") {
            request["lighting"] = json!({});
            request["preset"] = json!("dusk");
        }
        p.call(&scene, &request)?;
        let mut server = Server {
            scene,
            view: p,
            every,
            ..Default::default()
        };
        while server.view.interactive() {
            server.pump()?;
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        Ok(())
    } else if demo {
        let mut scene = Scene::default();
        let demo = serde_json::from_str(include_str!("../examples/pavilion.json"))
            .map_err(|e| e.to_string())?;
        scene.edit(&demo, false)?;
        let out = run(
            &mut scene,
            "vela_export",
            &json!({"project":"p1","revision":1,"filename":"Vela-Pavilion.glb"}),
        )?;
        println!("{out}");
        Ok(())
    } else {
        serve(every).map_err(|e| e.to_string())
    }
}
fn main() {
    if let Err(e) = cli() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
