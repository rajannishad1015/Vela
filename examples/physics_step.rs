// cargo run --locked --release --example physics_step
// Time the fixed solver independently from geometry preparation and rendering.
use serde_json::json;
use std::{hint::black_box, time::Instant};
use vela_mcp::{physics::World, project, scene::Scene};
fn main() {
    let root = std::env::current_dir().unwrap();
    std::env::set_current_dir(root.join("examples")).unwrap();
    let mut scene = Scene::default();
    project::project(
        &mut scene,
        &json!({"action":"open","filename":"Cascade.vela","project":"p1","expected_revision":0}),
    )
    .unwrap();
    let mut world = World::new(&scene.nodes).unwrap();
    let mut steps = vec![];
    let mut meshes = vec![];
    for f in 2..=106 {
        let start = Instant::now();
        world.seek(&scene.nodes, f).unwrap();
        let a = start.elapsed().as_secs_f64() * 1000.;
        let start = Instant::now();
        let draw = world.snapshot(&scene.nodes).unwrap();
        black_box(&draw);
        let b = start.elapsed().as_secs_f64() * 1000.;
        if f > 6 {
            steps.push(a);
            meshes.push(b);
        }
    }
    let last = world.stats();
    let jet = world.inspect(37).unwrap();
    world.seek(&scene.nodes, 1).unwrap();
    world.seek(&scene.nodes, 106).unwrap();
    assert_eq!(world.stats(), last);
    assert_eq!(world.inspect(37).unwrap(), jet);
    println!(
        "{}",
        json!({"solver_ms":steps,"geometry_ms":meshes,"last":last})
    );
}
