# Vela 0.21 · Cascade

## Run the installation

In Windows extract the full archive, run Check-Vela.cmd, then choose **P** in Start-Viewport.cmd. Linux users can run `./bin/vela-mcp --root "$PWD/exports" --view Cascade.vela`. Choose the scene camera if the view is set to Fit. Press **B** for Physics, then **Space**. Five balls hit the ramps, three boxes tumble, the turquoise sail drapes over a sphere and a fountain throws gold particles into the air.

Use **Home** to reset, **Left** and **Right** for single frames, or drag the ruler to scrub. Bars show rigid contacts. The live clock starts at frame 1 and defaults to a 150-frame loop. Increase End up to 300. **Esc** leaves the mode. Playback uses the simulation clock separately from the [animation timeline](ANIMATION.md).

1. Pause and select Sail. Change Wind Y to 0, click **Apply settings**, then replay. Try the Corners and Free pin presets.
2. Select Drop 0 and vary bounce. Select Fountain and lower the particle capacity. Apply each change before switching objects. Only objects with assigned roles participate in collisions.
3. Save a copy with **Ctrl+S** to keep the editable setup. Scrub to frame 120, enable **Key rigid motion**, then click **Bake through frame 120**. Bake acts on the whole scene. One undo restores the setup.
4. Export the committed GLB. Rigid motion is keyed when enabled. Cloth and particles become meshes at the selected frame and remain still in the GLB. For a separate live simulation keep Cascade.vela. CascadeBaked.vela shows the committed result.

## MCP example

Send these arguments to `vela_edit` in a new project. The sphere drops two metres above a static floor and rebounds.

```json
{
  "project":"p1","expected_revision":0,"request_id":"drop-test",
  "operations":[
    {"op":"plane","ref":"floor","size_m":[8,8,1]},
    {"op":"set_physics","id":"$floor","physics":{"kind":"rigid","mass":0,"velocity":[0,0,0],"spin":[0,0,0],"bounce":0.24,"friction":0.52}},
    {"op":"sphere","ref":"ball","radius_m":0.25,"position_m":[0,0,2]},
    {"op":"set_physics","id":"$ball","physics":{"kind":"rigid","mass":1,"velocity":[0,0,0],"spin":[0,0,0],"bounce":0.8,"friction":0.52}}
  ]
}
```

- Call `vela_inspect` with `{"project":"p1","id":"n2","fields":["physics","simulation"],"physics_frame":21}`. The Z velocity should be positive. Simulation includes counters and the requested object's state. Rigid data uses metres, XYZW quaternions and spin_rad in radians per second. Cloth includes its points. Particle positions are limited to the first 128.
- For a snapshot of Cascade, open Cascade.vela and use `vela_preview` with action snapshot, the project and current revision, camera n41, preset studio and physics_frame 44. Omit physics_frame for the committed scene. Inspect and playback leave revision and history unchanged.
- Use `{"op":"set_physics","id":"n2","physics":null}` to remove a role. To commit a simulation, send `{"op":"bake_physics","frame":120,"motion":true}` as the only operation in a fresh revision-guarded edit. Motion requires at least two frames. Two linear tracks per dynamic body sample position and Euler rotation every frame, up to 16,384 keys plus existing animation budgets. Set motion to false for a still. Fixed colliders stay assigned.

## Configure a role

Use an unparented primitive with zero pivot and no clip or rig. Each example below supplies the entire physics field.

| Role | Settings |
|---|---|
| Rigid | See the drop example. A box or uniformly scaled sphere accepts mass 0.01–10,000 kg. Set mass and both velocities to zero for fixed geometry. A plane must be fixed and has a finite slab 0.02 m below its top. World velocity up to 60 m/s, spin up to 1,440 degrees/s, friction and bounce 0–1. |
| Cloth on a plane | `{"kind":"cloth","cols":16,"rows":12,"pins":[0,16],"stiffness":0.92,"wind":[2,-6,3]}` |
| Emitter on a sphere | `{"kind":"particles","velocity":[0,0,6],"spread":1.1,"rate":100,"capacity":256,"seed":42,"life":2,"radius":0.025}` |

Cloth divisions range from 2 to 40 per axis. Row zero begins on the local +Y edge. Pin up to 128 vertices by zero-based index `row * (cols + 1) + column`. Stiffness is 0.01–1. Wind supplies gust acceleration up to 60 m/s². Five constraint passes address stretch, shear and bending.

Each emitter uses a repeatable unsigned 32-bit seed, local velocity up to 60 m/s, spread 0–30, rate 1–2,000 per second, life 0.05–10 s, radius 0.002–1 m and capacity 1–2,048. A single indexed mesh batches the visible particles and nozzle. Expired particles free capacity.

## Cost and limits

The CPU solver uses gravity −9.81 m/s² on Z and four 1/120 s steps per output frame at 30 fps. The viewer reuses forward state. It restarts on rewind or revision change and advances at most six frames per repaint during a seek. Inspection and bake reconstruct from the recipe. Schema 15 stores settings. Versions 1–14 remain readable.

Sorted X intervals and bounding boxes filter rigid pairs. Sphere contacts and oriented box tests, including 15 separating axes for box pairs, feed single-contact impulses with angular response, friction and penetration correction. Discrete contacts can miss fast objects passing through thin surfaces. Dense stacks can jitter. Arbitrary triangle colliders and continuous collision detection are outside this release. Cloth points and particles respond to rigid bodies without pushing them. There is no cloth self-contact, particle pair collision or particle-to-cloth response.

A scene accepts 128 physics objects, 96 bodies, 3,200 cloth vertices and 4,096 particle slots at most. The combined limit is `bodies * (5 * cloth_vertices + particle_slots) <= 160000`. Reduce grid resolution or capacity on PHYSICS_LIMIT. See [measurements](RESULTS.md).

For a full moving preview, run `python tests/physics_frames.py ./bin/vela-mcp examples/Cascade.vela newframes --camera n41 --frames 150` in the source package and encode the numbered PNG files at 30 fps.
