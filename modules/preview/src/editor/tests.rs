use super::*;
use crate::{ui::Panel, FrameCache};
use base64::{engine::general_purpose::STANDARD, Engine};
use glow::HasContext;
use sdl2::{event::Event, keyboard::Mod, mouse::MouseButton};
use std::{sync::Arc, time::Instant};
use vela_mcp::{modifiers::edit_cage, project, scene::Scene, Frame};

#[test]
fn overlapping_faces_and_near_plane() {
    let mut mesh=Mesh::load(json!({"v":[[-1,-1,-2],[1,-1,-2],[0,1,-2],[-1,-1,-3],[1,-1,-3],[0,1,-3],[0,0,1]],"f":[[3,4,5],[0,1,2],[2,1,6]]})).unwrap();
    let b = Rect::from_min_size(P::ZERO, V2::splat(600.));
    let m = Mat4::perspective_rh_gl(1., 1., 0.1, 100.);
    mesh.update(m, b, false);
    assert_eq!(mesh.pick(b.center(), 2, false), Some(1));
    assert!(!mesh.show_v[6]);
    assert_eq!(mesh.pick(mesh.screen[5].p, 0, false), None);
    mesh.update(m, b, true);
    assert_eq!(mesh.pick(mesh.screen[5].p, 0, true), Some(5));
    assert_eq!(mesh.pick(P::ZERO, 1, true), None);
}
fn key(p: &mut Panel, r: &mut Renderer, k: K) {
    p.event(
        Event::KeyDown {
            timestamp: 0,
            window_id: 1,
            keycode: Some(k),
            scancode: None,
            keymod: Mod::NOMOD,
            repeat: false,
        },
        r,
    );
}
fn button(panel: &mut Panel, r: &mut Renderer, p: P, press: bool) {
    let (x, y) = (p.x.round() as i32, p.y.round() as i32);
    let mouse_btn = MouseButton::Left;
    panel.event(
        if press {
            Event::MouseButtonDown {
                timestamp: 0,
                window_id: 1,
                which: 0,
                mouse_btn,
                clicks: 1,
                x,
                y,
            }
        } else {
            Event::MouseButtonUp {
                timestamp: 0,
                window_id: 1,
                which: 0,
                mouse_btn,
                clicks: 1,
                x,
                y,
            }
        },
        r,
    );
}
#[test]
#[ignore = "Real SDL OpenGL viewport and editor gestures"]
fn edit_viewport() {
    let s = sdl2::init().unwrap();
    let v = s.video().unwrap();
    v.gl_attr()
        .set_context_profile(sdl2::video::GLProfile::Core);
    v.gl_attr().set_context_version(3, 3);
    let w = v
        .window("test", 1240, 760)
        .opengl()
        .hidden()
        .build()
        .unwrap();
    let _context = w.gl_create_context().unwrap();
    let gl = Arc::new(unsafe {
        glow::Context::from_loader_function(|name| v.gl_get_proc_address(name) as _)
    });
    let mut scene = Scene::default();
    let cwd = std::env::current_dir().unwrap();
    std::env::set_current_dir("../../examples").unwrap();
    project::project(
        &mut scene,
        &json!({"action":"open","filename":"Workshop.vela","project":"p1","expected_revision":0}),
    )
    .unwrap();
    std::env::set_current_dir(cwd).unwrap();
    let mut r = unsafe { Renderer::new(gl.clone()) };
    let mut panel = Panel::new(&r);
    let geometry = scene
        .nodes
        .values()
        .filter_map(|n| n.gid.zip(n.geo.clone()))
        .collect();
    let cage = edit_cage(scene.nodes[&4].geo.as_ref().unwrap()).unwrap();
    r.apply(Frame {
        revision: 1,
        reset: false,
        options: json!({"camera":"n13","preset":"studio"}),
        changed: scene.nodes,
        removed: vec![],
        reuse_maps: Default::default(),
        geometry,
    });
    let mut cache = FrameCache::default();
    let paint = |p: &mut Panel, r: &mut Renderer, cache: &mut FrameCache| unsafe {
        p.layout(r, 1240, 760);
        cache.draw(r, std::mem::take(&mut p.invalid));
        gl.viewport(0, 0, 1240, 760);
        gl.clear(glow::COLOR_BUFFER_BIT);
        p.paint(1240, 760);
        gl.finish();
    };
    paint(&mut panel, &mut r, &mut cache);
    let mid = P::new(500., 330.);
    button(&mut panel, &mut r, mid, true);
    button(&mut panel, &mut r, mid, false);
    paint(&mut panel, &mut r, &mut cache);
    assert_eq!(r.selected, Some(4));
    key(&mut panel, &mut r, K::Tab);
    assert_eq!(panel.edit.queue.take().unwrap()["ui"], "select");
    let feedback =
        || json!({"feedback":{"action":"select","id":4,"cage":cage},"epoch":0,"dirty":false});
    panel.edit.receive(&r, &mut feedback(), false);
    paint(&mut panel, &mut r, &mut cache);
    let draws = cache.renders;
    let at = |idx: usize| panel.edit.mesh.screen[idx].p;
    let a = at(22);
    let b = at(23);
    let e = a.lerp(b, 0.5);
    let f = a.lerp(at(20), 0.5);
    let left = at(4);
    let right = at(5);
    let top = at(9);
    let seed = left.lerp(right, 0.5);
    let other = right.lerp(top, 0.46);
    let motion = |p: &mut Panel, r: &mut Renderer, pos: P| {
        p.event(
            Event::MouseMotion {
                timestamp: 0,
                window_id: 1,
                which: 0,
                mousestate: sdl2::mouse::MouseState::from_sdl_state(0),
                x: pos.x.round() as i32,
                y: pos.y.round() as i32,
                xrel: 0,
                yrel: 0,
            },
            r,
        );
    };
    let frame = |name: &str| {
        let data = unsafe { crate::render::capture(&gl, 0, 0, 1240, 760, false) };
        std::fs::write(
            format!("../../evidence/{name}.png"),
            STANDARD.decode(data).unwrap(),
        )
        .unwrap();
    };
    panel.event(
        Event::KeyDown {
            timestamp: 0,
            window_id: 1,
            keycode: Some(K::R),
            scancode: None,
            keymod: Mod::LCTRLMOD,
            repeat: false,
        },
        &mut r,
    );
    assert!(panel.edit.model.tool == Tool::Loop);
    panel.edit.wheel_cuts(1);
    panel.edit.wheel_cuts(1);
    motion(&mut panel, &mut r, seed);
    paint(&mut panel, &mut r, &mut cache);
    paint(&mut panel, &mut r, &mut cache);
    frame("LoopCut");
    button(&mut panel, &mut r, seed, true);
    button(&mut panel, &mut r, seed, false);
    let q = panel.edit.queue.take().unwrap();
    println!("Loop {q}");
    assert_eq!(q["ui"], "loop_cut");
    assert_eq!(q["cuts"], 3);
    assert_eq!(q["edge"], json!([4, 5]));
    let factor = q["factor"].as_f64().unwrap() as f32;
    let projected = project(
        panel.edit.matrix(&r),
        panel.edit.mesh.cache.unwrap().1,
        panel.edit.mesh.v[4].lerp(panel.edit.mesh.v[5], factor),
    );
    assert!(projected.p.distance(seed) < 1.0);
    panel.edit.receive(&r, &mut feedback(), false);
    key(&mut panel, &mut r, K::K);
    button(&mut panel, &mut r, left, true);
    button(&mut panel, &mut r, left, false);
    assert!(panel.edit.queue.is_none());
    motion(&mut panel, &mut r, other);
    paint(&mut panel, &mut r, &mut cache);
    frame("Knife");
    button(&mut panel, &mut r, other, true);
    button(&mut panel, &mut r, other, false);
    let q = panel.edit.queue.take().unwrap();
    println!("Knife {q}");
    assert_eq!(q["ui"], "knife");
    assert_eq!(q["face"], 6);
    assert_eq!(q["factors"][0], 0.0);
    panel.edit.receive(&r, &mut feedback(), false);
    key(&mut panel, &mut r, K::K);
    button(&mut panel, &mut r, left, true);
    key(&mut panel, &mut r, K::Escape);
    button(&mut panel, &mut r, left, false);
    assert!(panel.edit.model.tool == Tool::Select && panel.edit.queue.is_none());
    panel.event(
        Event::KeyDown {
            timestamp: 0,
            window_id: 1,
            keycode: Some(K::Tab),
            scancode: None,
            keymod: Mod::LSHIFTMOD,
            repeat: false,
        },
        &mut r,
    );
    assert!(panel.edit.model.snap == Snap::Grid);
    key(&mut panel, &mut r, K::Num3);
    button(&mut panel, &mut r, f, true);
    key(&mut panel, &mut r, K::Z);
    button(&mut panel, &mut r, f - V2::new(0., 22.), false);
    let q = panel.edit.queue.take().unwrap();
    println!("Snap {q}");
    assert_eq!(q["ui"], "snap");
    assert_eq!(q["axis"], "z");
    assert_eq!(q["step_m"], 0.1);
    panel.edit.receive(&r, &mut feedback(), false);
    panel.edit.axis = None;
    paint(&mut panel, &mut r, &mut cache);
    let vp = panel.edit.matrix(&r);
    let rect = panel.edit.mesh.cache.unwrap().1;
    let v = &panel.edit.mesh.v;
    let goals = [
        (Snap::Vertex, v[4]),
        (Snap::Midpoint, (v[4] + v[5]) * 0.5),
        (Snap::Center, (v[4] + v[5] + v[9] + v[8]) * 0.25),
    ];
    for (snap, goal) in goals {
        panel.edit.model.snap = snap;
        key(&mut panel, &mut r, K::Num1);
        button(&mut panel, &mut r, a, true);
        let anchor = panel.edit.center();
        panel.edit.motion(project(vp, rect, goal).p);
        assert!((panel.edit.drag.as_ref().unwrap().delta + anchor).distance(goal) < 1e-5);
        key(&mut panel, &mut r, K::Escape);
        button(&mut panel, &mut r, a, false);
    }
    panel.edit.model.snap = Snap::Off;
    panel.edit.clear();
    assert_eq!(cache.renders, draws);
    for (mode, pos, n) in [(K::Num1, a, 1), (K::Num2, e, 2), (K::Num3, f, 4)] {
        key(&mut panel, &mut r, mode);
        button(&mut panel, &mut r, pos, true);
        assert_eq!(panel.edit.vertices.len(), n);
        key(&mut panel, &mut r, K::Z);
        button(&mut panel, &mut r, pos - V2::new(0., 12.), false);
        let q = panel.edit.queue.take().unwrap();
        assert_eq!(q["vertices"].as_array().unwrap().len(), n);
        assert!(q["delta"][2].as_f64().unwrap() > 0. && q["delta"][0] == 0.0);
        println!("Drag {q}");
        panel.edit.receive(&r, &mut feedback(), false);
        panel.edit.axis = None;
    }
    button(&mut panel, &mut r, f, true);
    button(&mut panel, &mut r, f, false);
    assert_eq!(panel.edit.picked.first(), Some(&1));
    paint(&mut panel, &mut r, &mut cache);
    paint(&mut panel, &mut r, &mut cache);
    let data = unsafe { crate::render::capture(&gl, 0, 0, 1240, 760, false) };
    std::fs::write("../../evidence/Editor.png", STANDARD.decode(data).unwrap()).unwrap();
    key(&mut panel, &mut r, K::G);
    let mut ms = vec![];
    let mut baseline = vec![];
    println!("Adapter {}", unsafe {
        gl.get_parameter_string(glow::RENDERER)
    });
    for i in 0..105 {
        for j in 0..2 {
            let force = (i + j) % 2 == 0;
            let before = cache.renders;
            let start = Instant::now();
            panel.edit.motion(f + V2::new(i as f32 % 20., -10.));
            panel.invalid = force;
            paint(&mut panel, &mut r, &mut cache);
            let elapsed = start.elapsed().as_secs_f64() * 1000.;
            assert_eq!(cache.renders, before + u64::from(force));
            if i >= 5 {
                if force {
                    baseline.push(elapsed)
                } else {
                    ms.push(elapsed)
                }
            }
        }
    }
    assert_eq!(cache.renders, draws + 105);
    println!("Forced redraw raw ms {:?}", baseline);
    baseline.sort_by(f64::total_cmp);
    println!(
        "Forced redraw median {:.3}, p95 {:.3} ms",
        (baseline[49] + baseline[50]) * 0.5,
        baseline[94]
    );
    key(&mut panel, &mut r, K::Escape);
    assert!(!panel.edit.dragging() && panel.edit.queue.is_none());
    // A drag on a projected axis handle constrains the selected face.
    let bounds = panel.edit.mesh.cache.unwrap().1;
    let m = panel.edit.matrix(&r);
    let c = panel.edit.center();
    let handle = project(m, bounds, c).p + direction(m, bounds, c, D::Z).unwrap() * 1.25;
    button(&mut panel, &mut r, handle, true);
    assert_eq!(panel.edit.axis, Some(2));
    key(&mut panel, &mut r, K::Escape);
    button(&mut panel, &mut r, handle, false);
    key(&mut panel, &mut r, K::E);
    assert_eq!(panel.edit.queue.take().unwrap()["face"], 1);
    r.rev = 2;
    panel
        .edit
        .receive(&r, &mut json!({"epoch":0,"dirty":true}), false);
    assert!(!panel.edit.active());
    panel.edit = Editor::new();
    let mut scene = Scene::default();
    let cwd = std::env::current_dir().unwrap();
    std::env::set_current_dir("../../examples").unwrap();
    project::project(
        &mut scene,
        &json!({"action":"open","filename":"DuskKey.vela","project":"p1","expected_revision":0}),
    )
    .unwrap();
    std::env::set_current_dir(cwd).unwrap();
    let geometry = scene
        .nodes
        .values()
        .filter_map(|n| n.gid.zip(n.geo.clone()))
        .collect();
    let cage = edit_cage(scene.nodes[&4].geo.as_ref().unwrap()).unwrap();
    r.apply(Frame {
        revision: 6,
        reset: true,
        options: json!({"camera":"n13","preset":"studio"}),
        changed: scene.nodes,
        removed: vec![],
        reuse_maps: Default::default(),
        geometry,
    });
    r.set_view("n13");
    r.selected = Some(4);
    panel.invalid = true;
    panel.edit.receive(
        &r,
        &mut json!({"feedback":{"id":4,"action":"select","cage":cage},"dirty":false,"epoch":0}),
        false,
    );
    key(&mut panel, &mut r, K::P);
    paint(&mut panel, &mut r, &mut cache);
    let pos = P::new(270., 355.);
    motion(&mut panel, &mut r, pos);
    paint(&mut panel, &mut r, &mut cache);
    frame("Paint");
    for (pt, clip) in [(pos, true), (panel.edit.paint.uv_rect.center(), false)] {
        button(&mut panel, &mut r, pt, true);
        let end = pt + V2::new(9., 4.);
        motion(&mut panel, &mut r, end);
        button(&mut panel, &mut r, end, false);
        let q = panel.edit.queue.take().unwrap();
        println!("Stroke {q}");
        assert_eq!(q["ui"], "paint");
        assert_eq!(q["clip_islands"], clip);
        let u = q["paths"][0][0][0].as_f64().unwrap();
        if clip {
            assert!((0.2..0.4).contains(&u))
        } else {
            assert!((u - 0.5).abs() < 0.002)
        }
        panel.edit.receive(
            &r,
            &mut json!({"feedback":{"id":4,"action":"paint"}}),
            false,
        );
    }
    button(&mut panel, &mut r, pos, true);
    key(&mut panel, &mut r, K::Escape);
    button(&mut panel, &mut r, pos, false);
    assert!(panel.edit.queue.is_none() && !panel.edit.inking());
    panel.edit = Editor::new();
    let mut scene = Scene::default();
    let cwd = std::env::current_dir().unwrap();
    std::env::set_current_dir("../../examples").unwrap();
    project::project(
        &mut scene,
        &json!({"action":"open","filename":"Reef.vela","project":"p1","expected_revision":0}),
    )
    .unwrap();
    std::env::set_current_dir(cwd).unwrap();
    let geometry = scene
        .nodes
        .values()
        .filter_map(|n| n.gid.zip(n.geo.clone()))
        .collect();
    let cage = edit_cage(scene.nodes[&4].geo.as_ref().unwrap()).unwrap();
    let info = scene.nodes[&1]
        .surface
        .as_ref()
        .unwrap()
        .layers
        .as_ref()
        .unwrap()
        .summary();
    r.apply(Frame {
        revision: 62,
        reset: true,
        options: json!({"camera":"n13","preset":"studio"}),
        changed: scene.nodes,
        removed: vec![],
        reuse_maps: Default::default(),
        geometry,
    });
    r.set_view("n13");
    r.selected = Some(4);
    panel.invalid = true;
    panel.edit.receive(
        &r,
        &mut json!({"feedback":{"id":4,"action":"select","cage":cage,"layers":info},"dirty":false,"epoch":0}),
        false,
    );
    key(&mut panel, &mut r, K::P);
    paint(&mut panel, &mut r, &mut cache);
    let pos = P::new(270., 355.);
    motion(&mut panel, &mut r, pos);
    paint(&mut panel, &mut r, &mut cache);
    frame("Layers");
    // Click the second row from the top and verify the private layer intent.
    let check = P::new(1019., 350.);
    motion(&mut panel, &mut r, check);
    paint(&mut panel, &mut r, &mut cache);
    button(&mut panel, &mut r, check, true);
    paint(&mut panel, &mut r, &mut cache);
    button(&mut panel, &mut r, check, false);
    paint(&mut panel, &mut r, &mut cache);
    let q = panel.edit.queue.take().unwrap();
    assert_eq!(q["ui"], "layer");
    assert_eq!(q["layer"], 3);
    assert_eq!(q["visible"], false);
    panel.edit.pending = false;

    assert_eq!(panel.edit.paint.ws.count(), 6);
    assert_eq!(panel.edit.paint.ws.seams.len(), 28);
    key(&mut panel, &mut r, K::U);
    paint(&mut panel, &mut r, &mut cache);
    let rect = panel.edit.paint.uv_rect;
    let pt = rect.min + rect.size() * V2::new(0.49, 0.625);
    button(&mut panel, &mut r, pt, true);
    motion(&mut panel, &mut r, pt + V2::new(4., -5.));
    paint(&mut panel, &mut r, &mut cache);
    frame("Islands");
    button(&mut panel, &mut r, pt + V2::new(4., -5.), false);
    let q = panel.edit.queue.take().unwrap();
    assert_eq!(q["ui"], "uv_edit");
    assert_eq!(q["faces"], json!([1]));
    assert!(q["offset"][1].as_f64().unwrap() > 0.);
    panel.edit.pending = false;
    let base = rect.min + rect.size() * V2::new(0.101, 0.66);
    panel.edit.shift = true;
    button(&mut panel, &mut r, base, true);
    panel.edit.shift = false;
    button(&mut panel, &mut r, base + V2::new(0., 3.), false);
    assert_eq!(panel.edit.queue.take().unwrap()["faces"], json!([0, 1]));
    panel.edit.pending = false;
    panel.edit.paint.ws.mode = 2;
    let empty = rect.min + V2::new(5., 5.);
    button(&mut panel, &mut r, empty, true);
    button(&mut panel, &mut r, empty, false);
    let u = r.nodes[&4].geo.as_ref().unwrap().uvs[4];
    let vertex = rect.min + rect.size() * V2::new(u[0], 1. - u[1]);
    button(&mut panel, &mut r, vertex, true);
    key(&mut panel, &mut r, K::Escape);
    button(&mut panel, &mut r, vertex, false);
    assert!(panel.edit.queue.is_none());
    panel.edit.paint.ws.snap = true;
    button(&mut panel, &mut r, vertex, true);
    button(&mut panel, &mut r, vertex + V2::new(6., 0.), false);
    let q = panel.edit.queue.take().unwrap();
    assert_eq!(q["corners"], json!([[1, 0]]));
    assert_eq!(q["offset"][0], 1. / 64.);
    panel.edit.pending = false;
    key(&mut panel, &mut r, K::P);
    key(&mut panel, &mut r, K::Num2);
    panel.edit.picked.insert(0);
    key(&mut panel, &mut r, K::M);
    let q = panel.edit.queue.take().unwrap();
    assert_eq!(q["ui"], "seams");
    assert_eq!(q["edges"], json!([[0, 3]]));
    assert_eq!(unsafe { gl.get_error() }, glow::NO_ERROR);
    println!("Raw ms {:?}", ms);
    ms.sort_by(f64::total_cmp);
    println!(
        "100 drag overlays, no scene redraws, median {:.3}, p95 {:.3} ms",
        (ms[49] + ms[50]) * 0.5,
        ms[94]
    );
}

#[test]
#[ignore = "Real SDL OpenGL viewport and editor gestures"]
fn sculpt_viewport() {
    drive_sculpt(false, false, false)
}
#[test]
#[ignore = "Real GL high-poly and live mask test"]
fn multires_viewport() {
    drive_sculpt(true, false, false)
}
#[test]
#[ignore = "Real GL quad split view and baked texture"]
fn retopo_viewport() {
    drive_sculpt(false, true, false)
}
#[test]
#[ignore = "Live IK, pose rollback and GPU weight overlay"]
fn rig_viewport() {
    drive_sculpt(false, false, true)
}
fn drive_sculpt(dense: bool, retopo: bool, arm: bool) {
    let s = sdl2::init().unwrap();
    let v = s.video().unwrap();
    v.gl_attr()
        .set_context_profile(sdl2::video::GLProfile::Core);
    v.gl_attr().set_context_version(3, 3);
    let w = v
        .window("test", 1240, 760)
        .opengl()
        .hidden()
        .build()
        .unwrap();
    let _context = w.gl_create_context().unwrap();
    let gl = Arc::new(unsafe {
        glow::Context::from_loader_function(|name| v.gl_get_proc_address(name) as _)
    });
    let mut scene = Scene::default();
    let cwd = std::env::current_dir().unwrap();
    std::env::set_current_dir("../../examples").unwrap();
    project::project(
        &mut scene,
        &json!({"action":"open","filename":if arm{"Atlas.vela"}else if retopo{"Solis.vela"}else if dense{"Luma.vela"}else{"Kiko.vela"},"project":"p1","expected_revision":0}),
    )
    .unwrap();
    std::env::set_current_dir(cwd).unwrap();
    let mut r = unsafe { Renderer::new(gl.clone()) };
    let mut panel = Panel::new(&r);
    let geometry = scene
        .nodes
        .values()
        .filter_map(|n| n.gid.zip(n.geo.clone()))
        .collect();
    let cage = edit_cage(scene.nodes[&1].geo.as_ref().unwrap()).unwrap();
    let binding = scene.nodes[&1].geo.as_ref().unwrap().rig.clone();
    r.apply(Frame {
        revision: scene.revision,
        reset: false,
        options: json!({"camera":if arm{"n12"}else if retopo{"n14"}else if dense{"n13"}else{"n48"},"preset":"studio"}),
        changed: scene.nodes,
        removed: vec![],
        reuse_maps: Default::default(),
        geometry,
    });
    let mut cache = FrameCache::default();
    let paint = |p: &mut Panel, r: &mut Renderer, cache: &mut FrameCache| unsafe {
        p.layout(r, 1240, 760);
        cache.draw(r, std::mem::take(&mut p.invalid));
        gl.viewport(0, 0, 1240, 760);
        gl.clear(glow::COLOR_BUFFER_BIT);
        p.paint(1240, 760);
        gl.finish();
    };
    paint(&mut panel, &mut r, &mut cache);
    let mid = P::new(
        494.,
        if arm {
            275.
        } else if retopo {
            400.
        } else {
            260.
        },
    );
    button(&mut panel, &mut r, mid, true);
    button(&mut panel, &mut r, mid, false);
    paint(&mut panel, &mut r, &mut cache);
    assert_eq!(r.selected, Some(1));
    key(&mut panel, &mut r, K::Tab);
    assert_eq!(panel.edit.queue.take().unwrap()["ui"], "select");
    let feedback = || {
        if let Some(b) = &binding {
            json!({"feedback":{"action":"select","id":1,"rig":b.data,"rest":b.positions()},"epoch":0,"dirty":false})
        } else {
            json!({"feedback":{"action":"select","id":1,"cage":cage},"epoch":0,"dirty":false})
        }
    };
    panel.edit.receive(&r, &mut feedback(), false);
    paint(&mut panel, &mut r, &mut cache);
    let motion = |p: &mut Panel, r: &mut Renderer, pos: P| {
        p.event(
            Event::MouseMotion {
                timestamp: 0,
                window_id: 1,
                which: 0,
                mousestate: sdl2::mouse::MouseState::from_sdl_state(0),
                x: pos.x.round() as i32,
                y: pos.y.round() as i32,
                xrel: 0,
                yrel: 0,
            },
            r,
        );
    };
    let frame = |name: &str| {
        let data = unsafe { crate::render::capture(&gl, 0, 0, 1240, 760, false) };
        std::fs::write(
            format!("../../evidence/{name}.png"),
            STANDARD.decode(data).unwrap(),
        )
        .unwrap();
    };

    if let Some(b) = &binding {
        assert!(panel.edit.rigging());
        let joints = b.data.joints().unwrap();
        let m = panel.edit.matrix(&r);
        let tip = project(m, panel.canvas, joints[1].tail.as_vec3()).p;
        paint(&mut panel, &mut r, &mut cache);
        frame("Armature");
        let no_change = r.nodes[&1].geo.clone().unwrap();
        let goal = tip + V2::new(-60., -55.);
        button(&mut panel, &mut r, tip, true);
        motion(&mut panel, &mut r, goal);
        paint(&mut panel, &mut r, &mut cache);
        assert!(r.has_draft(), "{}", panel.edit.message);
        assert!(Arc::ptr_eq(&no_change, r.nodes[&1].geo.as_ref().unwrap()));
        key(&mut panel, &mut r, K::Escape);
        button(&mut panel, &mut r, goal, false);
        paint(&mut panel, &mut r, &mut cache);
        assert!(!r.has_draft() && panel.edit.queue.is_none());
        panel.edit.rig.paint = true;
        paint(&mut panel, &mut r, &mut cache);
        paint(&mut panel, &mut r, &mut cache);
        assert!(panel.edit.rig.heat.contains(&255) && panel.edit.rig.heat.contains(&0));
        frame("Weights");
        button(&mut panel, &mut r, tip, true);
        button(&mut panel, &mut r, goal, false);
        let q = panel.edit.queue.take().unwrap();
        assert_eq!(q["ui"], "weight_paint");
        assert!(!q["vertices"].as_array().unwrap().is_empty());
        panel.edit.pending = false;
        panel.edit.rig.paint = false;
        button(&mut panel, &mut r, tip, true);
        button(&mut panel, &mut r, goal, false);
        let q = panel.edit.queue.take().unwrap();
        assert_eq!(q["ui"], "ik");
        assert_eq!(q["bone"], 1);
        panel.edit.pending = false;
        key(&mut panel, &mut r, K::Tab);
        let doc: V =
            serde_json::from_slice(include_bytes!("../../../../examples/Reach.vela")).unwrap();
        Arc::make_mut(r.nodes.get_mut(&1).unwrap()).clip = Some(Arc::new(
            serde_json::from_value(doc["nodes"]["1"]["clip"].clone()).unwrap(),
        ));
        key(&mut panel, &mut r, K::A);
        assert_eq!(panel.edit.queue.take().unwrap()["ui"], "timeline");
        let mut fb = feedback();
        fb["feedback"]["action"] = json!("timeline");
        panel.edit.receive(&r, &mut fb, false);
        for _ in 0..3 {
            paint(&mut panel, &mut r, &mut cache)
        }
        assert!(r.has_draft(), "{}", panel.edit.message);
        let before = cache.renders;
        key(&mut panel, &mut r, K::Space);
        assert!(panel.edit.timeline.as_ref().unwrap().wait_ms().is_some());
        std::thread::sleep(std::time::Duration::from_millis(95));
        paint(&mut panel, &mut r, &mut cache);
        key(&mut panel, &mut r, K::Space);
        assert!(panel.edit.timeline.as_ref().unwrap().frame >= 3);
        assert!(cache.renders > before && panel.edit.queue.is_none());
        for _ in 0..30 {
            key(&mut panel, &mut r, K::Right)
        }
        paint(&mut panel, &mut r, &mut cache);
        frame("Timeline");
        assert!(Arc::ptr_eq(&no_change, r.nodes[&1].geo.as_ref().unwrap()));
        key(&mut panel, &mut r, K::I);
        let request = panel.edit.queue.take().unwrap();
        assert_eq!(request["ui"], "set_clip");
        assert_eq!(
            request["clip"]["tracks"][0]["keys"]
                .as_array()
                .unwrap()
                .len(),
            7
        );
        panel.edit.pending = false;
        key(&mut panel, &mut r, K::Delete);
        assert_eq!(
            panel.edit.queue.take().unwrap()["clip"]["tracks"][0]["keys"]
                .as_array()
                .unwrap()
                .len(),
            6
        );
        panel.edit.pending = false;
        // Drag the second Z diamond in the 1240 x 760 test layout.
        let a = P::new(311., 688.);
        let b = P::new(340., 661.);
        motion(&mut panel, &mut r, a);
        paint(&mut panel, &mut r, &mut cache);
        button(&mut panel, &mut r, a, true);
        paint(&mut panel, &mut r, &mut cache);
        motion(&mut panel, &mut r, b);
        paint(&mut panel, &mut r, &mut cache);
        assert!(panel.edit.queue.is_none());
        button(&mut panel, &mut r, b, false);
        paint(&mut panel, &mut r, &mut cache);
        let msg = panel.edit.queue.take().expect("one graph edit");
        let moved = &msg["clip"]["tracks"][0]["keys"][1];
        assert_eq!(moved["frame"], 28);
        assert!(moved["value"][2].as_f64().unwrap() > 1.6);
        panel.edit.pending = false;
        key(&mut panel, &mut r, K::Escape);
        paint(&mut panel, &mut r, &mut cache);
        assert!(!panel.edit.active() && !r.has_draft());
        let mut scene = Scene::default();
        let cwd = std::env::current_dir().unwrap();
        std::env::set_current_dir("../../examples").unwrap();
        project::project(
            &mut scene,
            &json!({"action":"open","filename":"Relay.vela","project":"p1","expected_revision":0}),
        )
        .unwrap();
        std::env::set_current_dir(cwd).unwrap();
        let geometry = scene
            .nodes
            .values()
            .filter_map(|n| n.gid.zip(n.geo.clone()))
            .collect();
        r.apply(Frame {
            revision: scene.revision,
            reset: true,
            options: json!({"camera":"n12","preset":"studio"}),
            changed: scene.nodes,
            removed: vec![],
            reuse_maps: Default::default(),
            geometry,
        });
        r.set_view("n12");
        r.selected = Some(24);
        key(&mut panel, &mut r, K::A);
        assert_eq!(panel.edit.queue.take().unwrap()["ui"], "timeline");
        let b = binding.as_ref().unwrap();
        let mut fb = json!({"feedback":{"action":"timeline","id":24,"ensemble":[{"id":1,"rig":b.data,"rest":b.positions()}]}});
        panel.edit.receive(&r, &mut fb, false);
        key(&mut panel, &mut r, K::D);
        for _ in 0..24 {
            key(&mut panel, &mut r, K::Right);
        }
        for _ in 0..4 {
            paint(&mut panel, &mut r, &mut cache);
        }
        assert!(r.has_draft(), "{}", panel.edit.message);
        frame("DopeSheet");
        assert_eq!(r.nodes[&24].pos.z, 0.2);
        key(&mut panel, &mut r, K::D);
        paint(&mut panel, &mut r, &mut cache);
        frame("Bezier");
        key(&mut panel, &mut r, K::D);
        paint(&mut panel, &mut r, &mut cache);
        // Relay: move the second IK diamond in another object's row.
        let start = P::new(444., 568.);
        let end = P::new(476., 568.);
        motion(&mut panel, &mut r, start);
        paint(&mut panel, &mut r, &mut cache);
        button(&mut panel, &mut r, start, true);
        paint(&mut panel, &mut r, &mut cache);
        motion(&mut panel, &mut r, end);
        paint(&mut panel, &mut r, &mut cache);
        assert!(panel.edit.queue.is_none());
        button(&mut panel, &mut r, end, false);
        paint(&mut panel, &mut r, &mut cache);
        let req = panel.edit.queue.take().expect("sheet retime request");
        assert_eq!(req["id"], 1);
        assert_eq!(req["ui"], "set_clip");
        assert_eq!(req["clip"]["tracks"][0]["keys"][1]["frame"], 29);
        panel.edit.pending = false;
        let at = P::new(62., 568.);
        motion(&mut panel, &mut r, at);
        paint(&mut panel, &mut r, &mut cache);
        button(&mut panel, &mut r, at, true);
        paint(&mut panel, &mut r, &mut cache);
        button(&mut panel, &mut r, at, false);
        paint(&mut panel, &mut r, &mut cache);
        let req = panel.edit.queue.take().expect("switch object");
        assert_eq!(req["id"], 1);
        assert_eq!(req["ui"], "timeline");
        panel.edit.pending = false;
        key(&mut panel, &mut r, K::Escape);
        paint(&mut panel, &mut r, &mut cache);
        assert!(!r.has_draft());
        let mut scene = Scene::default();
        let cwd = std::env::current_dir().unwrap();
        std::env::set_current_dir("../../examples").unwrap();
        project::project(
            &mut scene,
            &json!({"action":"open","filename":"Duet.vela","project":"p1","expected_revision":0}),
        )
        .unwrap();
        std::env::set_current_dir(cwd).unwrap();
        let geometry = scene
            .nodes
            .values()
            .filter_map(|n| n.gid.zip(n.geo.clone()))
            .collect();
        let a = scene.nodes[&1].geo.as_ref().unwrap().rig.as_ref().unwrap();
        let echo = scene.nodes[&24].geo.as_ref().unwrap().rig.as_ref().unwrap();
        let mut fb = json!({"feedback":{"action":"timeline","id":1,"rig":a.data,"rest":a.positions(),"ensemble":[{"id":24,"rig":echo.data,"rest":echo.positions()}]}});
        r.apply(Frame {
            revision: scene.revision,
            reset: true,
            options: json!({"camera":"n12","preset":"studio"}),
            changed: scene.nodes,
            removed: vec![],
            reuse_maps: Default::default(),
            geometry,
        });
        r.set_view("n12");
        r.selected = Some(1);
        key(&mut panel, &mut r, K::A);
        assert_eq!(panel.edit.queue.take().unwrap()["ui"], "timeline");
        panel.edit.receive(&r, &mut fb, false);
        key(&mut panel, &mut r, K::N);
        key(&mut panel, &mut r, K::P);
        for _ in 0..30 {
            key(&mut panel, &mut r, K::Right);
        }
        for _ in 0..4 {
            paint(&mut panel, &mut r, &mut cache);
        }
        assert!(r.has_draft(), "{}", panel.edit.message);
        frame("Duet");
        let start = P::new(400., 636.);
        let end = P::new(488., 636.);
        motion(&mut panel, &mut r, start);
        paint(&mut panel, &mut r, &mut cache);
        button(&mut panel, &mut r, start, true);
        paint(&mut panel, &mut r, &mut cache);
        motion(&mut panel, &mut r, end);
        paint(&mut panel, &mut r, &mut cache);
        assert!(panel.edit.queue.is_none());
        button(&mut panel, &mut r, end, false);
        paint(&mut panel, &mut r, &mut cache);
        let q = panel.edit.queue.take().expect("one strip edit on release");
        assert_eq!(q["ui"], "set_clip");
        assert_eq!(q["clip"]["strips"][0]["start"], 11);
        assert_eq!(q["clip"]["strips"][0]["end"], 53);
        assert_eq!(r.nodes[&1].clip.as_ref().unwrap().strips[0].start, 1);
        panel.edit.pending = false;
        key(&mut panel, &mut r, K::Escape);
        paint(&mut panel, &mut r, &mut cache);
        assert!(!r.has_draft());
        let mut scene = Scene::default();
        let cwd = std::env::current_dir().unwrap();
        std::env::set_current_dir("../../examples").unwrap();
        project::project(&mut scene,&json!({"action":"open","filename":"Cascade.vela","project":"p1","expected_revision":0})).unwrap();
        std::env::set_current_dir(cwd).unwrap();
        let geometry = scene
            .nodes
            .values()
            .filter_map(|n| n.gid.zip(n.geo.clone()))
            .collect();
        r.apply(Frame {
            revision: scene.revision,
            reset: true,
            options: json!({"camera":"n41","preset":"studio"}),
            changed: scene.nodes,
            removed: vec![],
            reuse_maps: Default::default(),
            geometry,
        });
        r.set_view("n41");
        r.selected = Some(1);
        key(&mut panel, &mut r, K::B);
        assert_eq!(panel.edit.queue.take().unwrap()["simulate"], true);
        let mut fb = json!({"feedback":{"action":"timeline","simulate":true,"id":1}});
        panel.edit.receive(&r, &mut fb, false);
        assert!(panel.edit.simulating());
        for _ in 0..3 {
            paint(&mut panel, &mut r, &mut cache);
        }
        key(&mut panel, &mut r, K::Space);
        assert!(panel.edit.timeline.as_ref().unwrap().wait_ms().is_some());
        key(&mut panel, &mut r, K::Space);
        for _ in 0..43 {
            key(&mut panel, &mut r, K::Right);
            paint(&mut panel, &mut r, &mut cache);
        }
        assert_eq!(panel.edit.timeline.as_ref().unwrap().frame, 44);
        assert!(
            panel.edit.queue.is_none() && r.has_draft(),
            "{}",
            panel.edit.message
        );
        assert_eq!(r.nodes[&1].kind, "plane");
        paint(&mut panel, &mut r, &mut cache);
        frame("Cascade");
        key(&mut panel, &mut r, K::Home);
        paint(&mut panel, &mut r, &mut cache);
        assert_eq!(panel.edit.timeline.as_ref().unwrap().frame, 1);
        key(&mut panel, &mut r, K::Escape);
        paint(&mut panel, &mut r, &mut cache);
        assert!(!r.has_draft());
        return;
    }
    if retopo {
        key(&mut panel, &mut r, K::T);
        paint(&mut panel, &mut r, &mut cache);
        paint(&mut panel, &mut r, &mut cache);
        assert!(panel.edit.retopo.open && panel.edit.retopo.texture.is_some());
        assert!(panel.edit.mesh.f.len() == 742 && panel.edit.mesh.f.iter().all(|f| f.len() == 4));
        frame("Retopo");
        key(&mut panel, &mut r, K::T);
        assert!(!panel.edit.retopo.open);
        return;
    }
    if dense {
        assert!(
            panel.edit.mesh.dense
                && panel.edit.sculpting()
                && cage["indexed"] == true
                && cage.get("v").is_none()
        );
        assert_eq!(panel.edit.mesh.f.len(), 69632);
        key(&mut panel, &mut r, K::M);
        let cursor = P::new(522., 336.);
        motion(&mut panel, &mut r, cursor);
        paint(&mut panel, &mut r, &mut cache);
        paint(&mut panel, &mut r, &mut cache);
        frame("Multires");
        let capture = || unsafe { crate::render::capture(&gl, 0, 0, 1240, 760, false) };
        let before = capture();
        button(&mut panel, &mut r, cursor, true);
        motion(&mut panel, &mut r, cursor + V2::new(25., -20.));
        paint(&mut panel, &mut r, &mut cache);
        assert!(r.has_draft(), "{}", panel.edit.message);
        key(&mut panel, &mut r, K::Escape);
        button(&mut panel, &mut r, cursor, false);
        motion(&mut panel, &mut r, cursor);
        paint(&mut panel, &mut r, &mut cache);
        assert!(capture() == before && !r.has_draft());
        key(&mut panel, &mut r, K::M);
        let start = Instant::now();
        for _ in 0..1000 {
            assert!(panel.edit.mesh.nearest_face(cursor).is_some())
        }
        println!(
            "1000 binned picks in ms {}",
            start.elapsed().as_secs_f64() * 1e3
        );
        button(&mut panel, &mut r, cursor, true);
        motion(&mut panel, &mut r, cursor + V2::new(19., -10.));
        paint(&mut panel, &mut r, &mut cache);
        assert!(r.has_draft(), "{}", panel.edit.message);
        button(&mut panel, &mut r, cursor + V2::new(19., -10.), false);
        let stroke = panel.edit.queue.take().unwrap();
        assert_eq!(stroke["stroke"]["brush"], "draw");
        assert!(stroke["stroke"]["detail_m"].is_null());
        return;
    }
    key(&mut panel, &mut r, K::S);
    assert!(panel.edit.sculpting());
    key(&mut panel, &mut r, K::X);
    let center = P::new(554., 262.);
    motion(&mut panel, &mut r, center);
    paint(&mut panel, &mut r, &mut cache);
    let capture = || unsafe { crate::render::capture(&gl, 0, 0, 1240, 760, false) };
    let initial = capture();
    let original = r.nodes[&1].geo.clone().unwrap();
    button(&mut panel, &mut r, center, true);
    let mut samples = vec![];
    for i in 1..=6 {
        motion(
            &mut panel,
            &mut r,
            center + V2::new(i as f32 * 12., -(i as f32 * 6.)),
        );
        let start = Instant::now();
        paint(&mut panel, &mut r, &mut cache);
        samples.push(start.elapsed().as_secs_f64() * 1e3);
        assert!(
            panel.edit.stroking() && panel.edit.message.is_empty(),
            "{}",
            panel.edit.message
        );
        assert!(Arc::ptr_eq(&original, r.nodes[&1].geo.as_ref().unwrap()));
    }
    assert_ne!(capture(), initial);
    println!("Six live frames including GL finish in ms {:?}", samples);
    assert!(r.has_draft());
    key(&mut panel, &mut r, K::Escape);
    button(&mut panel, &mut r, center, false);
    motion(&mut panel, &mut r, center);
    paint(&mut panel, &mut r, &mut cache);
    assert!(!r.has_draft() && panel.edit.queue.is_none());
    assert_eq!(capture() == initial, true);
    frame("Sculpt");
    button(&mut panel, &mut r, center, true);
    button(&mut panel, &mut r, center + V2::new(40., 0.), false);
    let msg = panel.edit.queue.take().unwrap();
    assert_eq!(msg["ui"], "sculpt");
    let stroke = &msg["stroke"];
    assert_eq!(stroke["brush"], "draw");
    assert_eq!(stroke["mirror_x"], true);
    assert!(stroke["points_m"].as_array().unwrap().len() > 1);
    assert!(stroke["detail_m"].as_f64().unwrap() > 0.);
}
