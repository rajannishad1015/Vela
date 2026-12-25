mod editor;
mod render;
mod ui;
use glow::HasContext;
use render::Renderer;
use sdl2::event::{Event, WindowEvent};
use std::{
    io::{BufRead, Write},
    sync::{mpsc, Arc},
    time::Instant,
};
use vela_mcp::Frame;
fn main() {
    if let Err(e) = run() {
        eprintln!("Vela preview unavailable. {e}");
        std::process::exit(1);
    }
}
fn run() -> Result<(), String> {
    let window = std::env::args().nth(1).as_deref() == Some("--window");
    #[cfg(target_os = "linux")]
    if std::env::var_os("DISPLAY").is_none()
        && std::env::var_os("WAYLAND_DISPLAY").is_none()
        && std::env::var_os("SDL_VIDEODRIVER").is_none()
    {
        if window {
            return Err("No desktop display available".into());
        }
        std::env::set_var("SDL_VIDEODRIVER", "offscreen");
    }
    let s = sdl2::init()?;
    let v = s.video()?;
    v.text_input().start();
    v.gl_attr()
        .set_context_profile(sdl2::video::GLProfile::Core);
    v.gl_attr().set_context_version(3, 3);
    let mut builder = v.window("Vela   /   Scene viewport", 1240, 760);
    builder.opengl().resizable().position_centered();
    if !window {
        builder.hidden();
    }
    let mut w = builder.build().map_err(|e| e.to_string())?;
    w.set_minimum_size(800, 500).map_err(|e| e.to_string())?;
    let _ctx = w.gl_create_context()?;
    let _ = v.gl_set_swap_interval(if window { 1 } else { 0 });
    let gl =
        Arc::new(unsafe { glow::Context::from_loader_function(|s| v.gl_get_proc_address(s) as _) });
    let mut scene = unsafe { Renderer::new(gl.clone()) };
    let mut panel = window.then(|| ui::Panel::new(&scene));
    let (tx, rx) = mpsc::sync_channel(1);
    let ev = s.event()?;
    ev.register_custom_event::<Wake>()?;
    let wake = ev.event_sender();
    std::thread::spawn(move || {
        for l in std::io::stdin().lock().lines() {
            let Ok(msg) = l else { break };
            let Ok(frame) = serde_json::from_str::<Frame>(&msg) else {
                break;
            };
            if tx.send(frame).is_err() {
                return;
            }
            if window {
                let _ = wake.push_custom_event(Wake);
            }
        }
        drop(tx);
        if window {
            let _ = wake.push_custom_event(Wake);
        }
    });
    let mut events = s.event_pump()?;
    let mut cache = FrameCache::default();
    let mut redraw = false;
    let mut physics: Option<vela_mcp::physics::World> = None;
    loop {
        let mut draw = std::mem::take(&mut redraw);
        let frame = if let Some(panel) = &mut panel {
            // One final full-resolution redraw after the last drag.
            draw |= std::mem::take(&mut scene.moving);
            let wait = panel.edit.timeline.as_ref().and_then(|t| t.wait_ms());
            let first = events.wait_event_timeout(wait.unwrap_or(if draw { 60 } else { 200 }));
            draw |= wait.is_some();
            for e in first.into_iter().chain(events.poll_iter()) {
                match e {
                    Event::Quit { .. }
                    | Event::Window {
                        win_event: WindowEvent::Close,
                        ..
                    } => {
                        if !panel.edit.pending {
                            if panel.edit.dirty {
                                panel.edit.cancel();
                                panel.edit.confirm = true;
                                draw = true;
                                redraw = true
                            } else {
                                return Ok(());
                            }
                        }
                    }
                    _ => draw |= panel.event(e, &mut scene),
                }
            }
            match rx.try_recv() {
                Ok(f) => Some(f),
                Err(mpsc::TryRecvError::Empty) => None,
                Err(_) => break,
            }
        } else {
            match rx.recv() {
                Ok(f) => Some(f),
                Err(_) => break,
            }
        };
        let start = Instant::now();
        let force = frame.as_ref().is_some_and(|f| {
            f.reset
                || !f.changed.is_empty()
                || !f.removed.is_empty()
                || f.options["action"] != "sync"
        });
        let opts = frame.map(|mut f| {
            scene.moving = false;
            let reset = f.reset;
            if reset || f.revision != scene.rev || !f.changed.is_empty() || !f.removed.is_empty() {
                physics = None;
            }
            let feedback = f.options.as_object_mut().and_then(|o| o.remove("feedback"));
            let mut opts = f.options.clone();
            if let Some(data) = feedback {
                opts["feedback"] = data;
            }
            if f.reset {
                if let Some(p) = &mut panel {
                    p.pin = None;
                }
            }
            if scene.ghost(None) {
                if let Some(p) = &mut panel {
                    p.edit.cancel();
                    p.invalid = true;
                }
            }
            scene.apply(f);
            if let Some(p) = &mut panel {
                p.edit.receive(&scene, &mut opts, reset)
            }
            opts
        });
        if !draw && opts.is_none() {
            continue;
        }
        let (width, height) = w.drawable_size();
        if let Some(p) = &mut panel {
            p.layout(&mut scene, width, height);
            if let Some(msg) = p.edit.queue.take() {
                let mut out = std::io::stdout().lock();
                writeln!(out, "{msg}")
                    .and_then(|_| out.flush())
                    .map_err(|e| e.to_string())?;
            }
        }
        let mut sim_report = None;
        if let Some(f) = opts.as_ref().and_then(|o| o["physics_frame"].as_u64()) {
            let sim = (|| -> Result<serde_json::Value, String> {
                if physics.is_none() {
                    physics = Some(vela_mcp::physics::World::new(&scene.nodes)?);
                }
                let w = physics.as_mut().unwrap();
                w.seek(&scene.nodes, f as u32)?;
                scene.animate(w.snapshot(&scene.nodes)?)?;
                Ok(w.stats())
            })();
            if sim.is_err() {
                physics = None;
            }
            sim_report = Some(sim);
        }
        unsafe {
            let invalid = panel
                .as_mut()
                .is_some_and(|p| std::mem::take(&mut p.invalid));
            cache.draw(&mut scene, force || invalid);
            let mut reply = opts.as_ref().map(|o| scene.report(o));
            if let (Some(data), Some(report)) = (&mut reply, sim_report) {
                match report {
                    Ok(v) => data["simulation"] = v,
                    Err(e) => data["physics_error"] = serde_json::json!(e),
                }
            }

            if let Some(p) = &mut panel {
                gl.viewport(0, 0, width as i32, height as i32);
                gl.clear_color(0.075, 0.086, 0.102, 1.);
                gl.clear(glow::COLOR_BUFFER_BIT);
                p.paint(width, height);
                #[cfg(debug_assertions)]
                if std::env::var_os("VELA_UI_TEST").is_some() {
                    if let Some(r) = reply.as_mut() {
                        r["test_ui"] =
                            render::capture(&gl, 0, 0, width as _, height as _, false).into();
                    }
                }
                w.gl_swap_window();
            }
            if let Some(ref mut data) = reply {
                data["scene_renders"] = cache.renders.into();
                data["worker_ms"] = (start.elapsed().as_secs_f64() * 1000.).into();
                let mut out = std::io::stdout().lock();
                writeln!(out, "{data}").unwrap();
                out.flush().unwrap();
            }
            if panel.as_ref().is_some_and(|p| p.edit.quit) {
                return Ok(());
            }
        }
    }
    Ok(())
}
struct Wake;
type ViewKey = (
    glam::Mat4,
    usize,
    Option<u64>,
    bool,
    bool,
    f32,
    f32,
    f32,
    [f32; 3],
);
#[derive(Default)]
struct FrameCache {
    last: Option<ViewKey>,
    renders: u64,
}
impl FrameCache {
    unsafe fn draw(&mut self, scene: &mut Renderer, force: bool) {
        let l = &scene.lighting;
        let key = (
            scene.view().0,
            scene.mode,
            scene.selected,
            scene.moving,
            l.enabled,
            l.rotation,
            l.strength,
            l.softness,
            l.effects,
        );
        if force || self.last != Some(key) {
            scene.render(None);
            self.last = Some(key);
            self.renders += 1;
        }
    }
}

#[cfg(test)]
#[test]
#[ignore = "OpenGL 3.3 integration test"]
fn orbit_and_pick() {
    use serde_json::json;
    use vela_mcp::{project, scene::Scene};
    let s = sdl2::init().unwrap();
    let v = s.video().unwrap();
    v.gl_attr()
        .set_context_profile(sdl2::video::GLProfile::Core);
    v.gl_attr().set_context_version(3, 3);
    let w = v
        .window("orbit", 1240, 760)
        .opengl()
        .hidden()
        .build()
        .unwrap();
    let _ctx = w.gl_create_context().unwrap();
    let gl =
        Arc::new(unsafe { glow::Context::from_loader_function(|s| v.gl_get_proc_address(s) as _) });
    let mut scene = Scene::default();
    std::env::set_current_dir("../../examples").unwrap();
    project::project(
        &mut scene,
        &json!({"action":"open","filename":"Courtyard.vela","project":"p1","expected_revision":0}),
    )
    .unwrap();
    let mut r = unsafe { Renderer::new(gl.clone()) };
    let mut panel = ui::Panel::new(&r);
    let geometry = scene
        .nodes
        .values()
        .filter_map(|n| n.gid.zip(n.geo.clone()))
        .collect();
    r.apply(Frame {
        revision: 1,
        reset: false,
        options: json!({"camera":"n583","preset":"studio"}),
        changed: scene.nodes,
        removed: vec![],
        reuse_maps: Default::default(),
        geometry,
    });
    unsafe {
        r.render(Some((480, 270)));
    }
    assert!(r.selected.is_some());
    unsafe {
        r.render(Some((0, 0)));
    }
    assert!(r.selected.is_none());
    unsafe {
        r.render(None);
    }
    let pin = unsafe { r.pin() };
    let mut times = vec![];
    for i in 0..105 {
        let start = Instant::now();
        r.drag(1., 0., false, 0.);
        panel.layout(&mut r, 1240, 760);
        unsafe {
            r.render(None);
            gl.viewport(0, 0, 1240, 760);
            gl.clear(glow::COLOR_BUFFER_BIT);
            panel.paint(1240, 760);
            gl.finish();
        }
        if i >= 5 {
            times.push(start.elapsed().as_secs_f64() * 1000.);
        }
    }
    println!("Motion resolution {:?}", r.resolution());
    r.moving = false;
    assert_eq!(r.resolution(), (960, 540));
    unsafe {
        r.render(None);
    }
    assert!(unsafe { r.pin().pixels } != pin.pixels);
    r.lighting.enabled = true;
    r.set_view("n583");
    unsafe {
        r.render(None);
        let lit = r.pin();
        r.render(Some((480, 270)));
        assert!(r.selected.is_some());
        r.selected = None;
        r.drag(1., 0., false, 0.);
        r.render(None);
        r.set_view("n583");
        r.render(None);
        assert!(lit.pixels == r.pin().pixels);
    }
    assert_eq!(unsafe { gl.get_error() }, glow::NO_ERROR);
    println!("Raw ms {:?}", times);
    times.sort_by(f64::total_cmp);
    println!(
        "Orbit median {:.3} ms, p95 {:.3} ms, max {:.3} ms",
        (times[49] + times[50]) / 2.,
        times[94],
        times[99]
    );
}
