# Vela MCP 0.22.0 · Phase 22 rendering

## Phase 22 · Native rendering

From the extracted directory run `./bin/vela-render exports Aurelia.vela Draft.png cpu 480 288 6 4 clean first 68`. See the [Aurelia render](evidence/Aurelia.png), [native rendering guide](docs/RENDER.md) and [measurements](docs/RESULTS.md). Distribution and renderer version 0.22 include the unchanged 0.21 MCP and viewport binaries.

## Phase 21 · Cascade

Run `./bin/vela-mcp --root "$PWD/exports" --view Cascade.vela` from the unpacked directory. Press **B** to enter [Physics](evidence/Cascade.png), then **Space** to play. Change the wind on Sail or the bounce on Drop 0. Save the recipe before baking. See the [physics guide](docs/PHYSICS.md) and [measured results](docs/RESULTS.md).

## Phase 20 · Duet

Run `./bin/vela-mcp --root "$PWD/exports" --view Duet.vela` from the unpacked directory. Choose the Atlas camera if the view is set to Fit. Press **A** to animate, **N** to open the [NLA editor](evidence/Duet.png), **P** for the motion path and **Space** to play. See [sequencing, poses, retargeting and constraints](docs/SEQUENCING.md) and [performance and verification](docs/RESULTS.md).

## Phase 19 · Relay

From the package run `./bin/vela-mcp --root "$PWD/exports" --view Relay.vela`. Press **A** for Animate, **D** for the [Dope Sheet](evidence/DopeSheet.png) and **Space** to play. Select Jade’s Position row, then press D to see its [Bézier curve](evidence/Bezier.png). Try muting Drift or adjusting its weight. Export animated GLB writes a new file in exports. Keep the .vela project to edit the curves. See the [guide](docs/ANIMATION.md) and [measurements](docs/RESULTS.md).

## Phase 18 · Reach

From the extracted package run `./bin/vela-mcp --root "$PWD/exports" --view Reach.vela`. In the viewport press **A** to open Animate and **Space** to play. Drag a diamond to retime a key. Use **I** to key XYZ, **Delete** to remove a key and **Ctrl+S** to save a new generation. The [timeline guide](docs/ANIMATION.md) covers playback, graph editing, interchange and limits. See the [viewport](evidence/Timeline.png) and [measurements](docs/RESULTS.md). Reach uses schema 12. Keep the .vela file for curves.


## Phase 17 · Atlas

Run `./bin/vela-mcp --root "$PWD/exports" --view Atlas.vela` from the extracted Linux package. Use AtlasAuto.vela for automatic weights. Click the amber arm and press **Tab**. Drag the gold IK ring at the wrist. Choose **Weight Paint** and select a bone. For a new rig on an unbound mesh press **Tab** then **R**. See the [rigging guide](docs/RIGGING.md), [pose view](evidence/Armature.png), [weight view](evidence/Weights.png) and [results](docs/RESULTS.md). Vela 0.17 reads schemas 1–11 and saves rigs in schema 11. Preserve original projects.

## Phase 16 · Solis

Open `./bin/vela-mcp --root "$PWD/exports" --view Solis.vela` from the extracted Linux package. Use SolisHigh.vela for the original. Click the turquoise flacon and press **Tab**, then **T**. Compare Surface, Split and Cage. On the original use Auto retopology, Optimize mesh order and Unwrap & bake. On the baked version use Export PNG. The [guide](docs/RETOPO.md) includes a complete MCP example. See the [viewport capture](evidence/Retopo.png) and [measurements](docs/RESULTS.md). Projects with new modifier steps require schema 10.

## Phase 15 · Luma

Open `./bin/vela-mcp --root "$PWD/exports" --view Luma.vela` from the extracted Linux package. On Windows choose L in Start-Viewport.cmd. Click the turquoise body and press **Tab**. Choose **Detail** for Lower, Higher, Apply, mask controls, voxel remeshing and decimation. Use **M** for the mask brush. Purple protects vertices. Open the [guide](docs/DETAIL.md), [viewport capture](evidence/Multires.png) or [test report](docs/RESULTS.md). Compare Voxel.vela and Reduced.vela from the same source. Windows shortcuts are V and D. Active masks and multires levels lock topology changes. Keep an original save before applying a level or rebuilding a mesh.

## Sculpt Kiko

Launch `./bin/vela-mcp --root "$PWD/exports" --view Kiko.vela` from the extracted Linux package. Windows users can choose S in Start-Viewport.cmd. Click the turquoise forehead above the eyes, press Tab then S, and drag. Hold Shift for Smooth. Release commits one stroke. Esc cancels a drag. Ctrl+S saves a new copy. Read the [sculpt guide](docs/SCULPT.md), [test results](docs/RESULTS.md) and [viewport capture](evidence/Sculpt.png).

The new optional registration uses vela17. Existing vela16 entries stay in place. Copy earlier .vela projects to exports under unused names. Preserve originals. Ordinary strokes use schema 8. Phase 15 features require schema 9. For diagnostics, set VELA_FULL_REDRAW=1 to disable regional redraw or VELA_FULL_RES=1 to disable adaptive motion resolution before launching.

## Reef · Phase 13

Launch `./bin/vela-mcp --root "$PWD/exports" --view Reef.vela` from the extracted Linux package. Windows users can press R in Start-Viewport.cmd. Click Reef, press Tab then P, and toggle the Jade koi visibility checkbox. Select a layer to paint. Switch to Island to move the artwork’s UV coordinates. Save a separate project with Ctrl+S. See [seams and layers](docs/LAYERS.md), the [paint capture](evidence/Layers.png) and the [UV capture](evidence/Islands.png).

Run tests/layers.py, tests/layer_bench.py and tests/editor.py with Python after the locked workspace build. Use tests/reef_import.py with Blender and tests/validate.cjs with examples/Reef.glb. See [packaging](docs/PACKAGING.md) for reproduction and [results](docs/RESULTS.md) for scope and limits.

## Paint a keycap

Open the [split view](evidence/Paint.png) with the [Dusk Key project](examples/DuskKey.vela). In the extracted Linux package run `./bin/vela-mcp --root "$PWD/exports" --view DuskKey.vela`. Click the decorated keycap, press Tab then P. Paint on the keycap or the UV canvas and release to commit. Use Ctrl+Z to undo. Ctrl+S saves a new project. For a fresh unwrap start with Workshop.vela, select the keycap and use Tab then U.

Read the [painting guide](docs/PAINTING.md) before replacing existing UVs. The demo includes the [exported PNG](examples/DuskKey-Base.png) and [GLB](examples/DuskKey.glb). Run VELA_TEST_PREVIEW=1 python3 tests/painting.py and python3 tests/paint_bench.py after building. Run tests/paint_import.py in Blender and validate DuskKey.glb as for Twin Bore. See [packaging](docs/PACKAGING.md) to recreate the demo.

## Phase 11

Read [the modeling guide](docs/MODELING.md). Try Ctrl+R for a sliding [loop cut](evidence/LoopCut.png), K for a [knife stroke](evidence/Knife.png) and Shift+Tab for grid snapping on Workshop. The combined example is CutBlock.vela. The Windows launcher uses option 7 for Workshop and 9 for Cut Block.

Run the build and editor tests below, then python3 tests/cuts.py and python3 tests/modifier_bench.py. Validate examples/CutBlock.glb with tests/validate.cjs and run Blender with tests/cut_import.py using the same command pattern as Twin Bore. The release viewport test also regenerates both new screenshots.

## Phase 10

Open [interactive mesh editing](docs/EDITING.md) or see the [editor capture](evidence/Editor.png). Start with ./bin/vela-mcp --root "$PWD/exports" --view Workshop.vela on Linux or Start-Viewport.cmd option 7 on Windows. Select Keycap, press Tab, then 1, 2 or 3. Drag geometry or use the local gizmo. Ctrl+S writes a new generation. The nine-tool interface remains intact. Files with new Phase 11 steps need the schema 5 reader.

Run the checks from the source root with SDL2 and OpenGL 3.3. The two display tests need separate processes.

```sh
cargo fmt --all --check
cargo test --workspace --locked
cargo build --release --workspace --locked
python3 tests/editor.py
SDL_VIDEODRIVER=offscreen cargo test -p vela-view --release --locked edit_viewport -- --ignored --nocapture
SDL_VIDEODRIVER=offscreen cargo test -p vela-view --release --locked orbit_and_pick -- --ignored --nocapture
```

## Phase 9

See [native mesh operations](docs/MODIFIERS.md). The new operation is part of vela_edit. Use the included TwinBore.vela with camera n24. The optional viewport receives evaluated buffers and can request active polygon topology on demand. Programs and dependencies for the standalone Mesh Lab are unnecessary. This package does not open standalone JSON or arbitrary GLB inputs. Use Vela primitives or indexed data as the base geometry.

Run the following from the source directory after building. Python needs jsonschema for the protocol tests. The Blender and GLB validator steps are independent release checks.

```sh
VELA_TEST_PREVIEW=1 python3 tests/modifiers.py
python3 tests/modifier_bench.py
node tests/validate.cjs examples/TwinBore.glb
blender -b --factory-startup --python-exit-code 1 -P tests/mesh_import.py
```

## Phase 8

Start with [lighting](docs/LIGHTING.md) and [the viewport capture](evidence/Viewport.png). Open Solstice.vela at n583. For MCP use preset dusk with the lighting object. The OpenGL viewer adds HDR environments, contact shading, filtered shadows, screen reflections and a diffuse bounce estimate. Optional Studio uses Cycles with a packed environment and configurable diffuse bounces. The project schema and nine-tool interface stay compatible.

## Materials

Start with [materials and glass](docs/SURFACES.md). Open exports/Solstice.vela for the textured villa or exports/SurfaceBoard.vela for the material board. Schema 3 embeds PNGs and preserves custom UVs. Both prior schemas are readable. The viewport approximates transmission. Optional Cycles rendering traces the light paths. See [the board preview](evidence/SurfaceBoard.png) and [the villa preview](evidence/Solstice.png).

## Project guides

Read [recovery](docs/RECOVERY.md), [acceptance matrix](docs/ACCEPTANCE.md) and [packaging](docs/PACKAGING.md). The [profile guide](docs/PROFILES.md) covers extrusion, hollow frames, bevels, mirrored arrays, shared material edits and schema 2. Start with exports/Veranda.vela. Existing schema 1 generations remain supported.

## Studio

Blender is optional. The core and the OpenGL viewport remain independent. Start with the [Studio guide](docs/STUDIO.md) for Blender discovery, tool arguments, supported mappings and recovery. The Windows ZIP contains the application.

From the extracted Linux package, the following commands use the first saved camera and a new filename. Use an official Blender 4.3 installation with OpenImageDenoise for these CLI commands.

```sh
chmod +x bin/vela-mcp bin/vela-view
export VELA_BLENDER=/absolute/path/to/blender
VELA_LIGHTING=1 ./bin/vela-mcp --root "$PWD/exports" --studio Solstice.vela Solstice.blend blue_hour
./bin/vela-mcp --root "$PWD/exports" --studio Aster.vela Aster.png product
```

## View a project

The standalone viewer uses the first saved camera. Open a live session with vela_preview for synchronized edits. The optional worker needs SDL2 and OpenGL 3.3 core. Linux needs the SDL2 runtime on its library path and a local desktop for an interactive window. A hidden SDL offscreen context can serve snapshots on compatible Linux drivers.

## Linux quick start

From the extracted folder, use an existing local directory that only you control. A sample is included in exports/Orbit.vela. The following commands produce the smaller legacy pavilion demo.

```sh
chmod +x bin/vela-mcp bin/vela-view
./bin/vela-mcp --root "$PWD/exports" --doctor
./bin/vela-mcp --root "$PWD/exports" --demo
VELA_LIGHTING=1 ./bin/vela-mcp --root "$PWD/exports" --view Solstice.vela
```

The default mode waits for a local stdio client. To opt into Codex registration, check the name vela17 is unused and run the following. Restart the client and keep the folder in place.

```sh
codex mcp add vela17 -- "$PWD/bin/vela-mcp" --root "$PWD/exports"
codex mcp get vela17
```

The Windows executable is in the Windows ZIP. See [Windows usage](windows/README.md) for the Orbit editing prompt. A fresh server starts empty. Use vela_project open for the example. Save a new .vela generation before closing. GLB is an interchange artifact and cannot be reopened by Vela.

## Build the optional worker

The default workspace member builds only the MCP core. Use the following for both binaries with the SDL2 development library installed. Set VELA_SDL_LIB to the directory containing libSDL2.so or the target import library when outside the toolchain search path. For Windows use the x86_64 MinGW development library and copy its SDL2.dll next to vela-view.exe. This build used SDL2 2.32.10 for Windows. Python checks additionally use psutil on Linux. Official client tests use mcp and jsonschema.

```sh
cargo fmt --all --check
cargo build --locked --release --workspace
cargo test --locked --workspace
python3 tests/recovery.py
python3 tests/chair.py
python3 tests/profiles.py
python3 tests/profile_bench.py
python3 tests/surfaces.py
python3 tests/surface_bench.py
VELA_TEST_STUDIO=1 python3 tests/lighting.py
python3 tests/lighting_bench.py
python3 tests/release_demo.py
python3 tests/view_check.py
python3 tests/view_bench.py
SDL_VIDEODRIVER=offscreen cargo test --release --locked -p vela-view orbit_and_pick -- --ignored --nocapture
VELA_TEST_PREVIEW=1 python3 tests/official_client.py target/release/vela-mcp
```

Run these Linux commands in a copy. The benchmark scripts update evidence. tests/visuals.py regenerates three example projects and tests/captures.py writes preview PNGs. To capture the full UI from a debug build use python3 tests/viewport_lighting.py target/debug/vela-mcp.

## Core build and test

Rust 1.90.0, Cargo and a system linker were used. The lockfile pins dependencies. Initial builds need registry access or a populated local cache. Linux x64 is the tested platform. The Windows build requires the x86_64-pc-windows-gnu Rust target and a matching MinGW-w64 linker on the build host.

```sh
cargo fmt --check
cargo test --locked
cargo build --locked --release
cargo build --locked --release --target x86_64-pc-windows-gnu
python3 tests/check.py
python3 tests/phase2.py
python3 tests/orbit_reload.py
python3 tests/write_fault.py
python3 tests/bench.py
python3 tests/stress.py
```

The Python driver uses Python 3.10+ and defaults to target/release/vela-mcp. Pass the release executable as the first script argument to test a different location. The forced file-size failure test is Linux-only. Benchmarks write their results to evidence and include a 30-second idle period. Run them in a copy to keep the original measurement records. For B06 set STRESS_GLB to a new filename to capture the last stress export for validation.

Optional checks use the Python MCP SDK 1.29.0 and jsonschema, Node with gltf-validator 2.0.0-dev.3.10, and Blender 4.3.2. They are development tools, separate from the binary.

```sh
python3 tests/official_client.py target/release/vela-mcp
python3 tests/orbit.py
node tests/validate.cjs examples/Solstice.glb examples/SurfaceBoard.glb examples/Components.glb examples/Orbit.glb examples/axes.glb examples/Vela-Pavilion.glb
blender -b --python-exit-code 1 -P tests/import_check.py
python3 tests/warm_worker.py
```

Regenerating Orbit writes to examples. Set PHASE2_FIXTURE to a fresh destination while running tests/phase2.py for the Components GLB. Use VELA_FIXTURE with tests/check.py for the axis fixture. The external visual check in tests/orbit_preview.py accepts WIDTH and SAMPLES environment values. The packaged image used 1280 and 80. Historical planning documents are under docs/plan and earlier results under docs/phase1.


## Studio tests

Build the locked workspace first. Use a scratch copy of the project. Set VELA_BLENDER to the absolute path of a trusted Blender executable. tests/studio_output.py renders large CPU images. It writes only to a temporary root before copying its own named results into studio-output. Use a new destination tree to preserve prior evidence.

```sh
python3 tests/studio_scenes.py
python3 tests/studio_check.py
VELA_TEST_PREVIEW=1 VELA_TEST_STUDIO=1 python3 tests/official_client.py target/release/vela-mcp
python3 tests/handoff.py
python3 tests/studio_output.py
python3 tests/release_studio.py
python3 tests/relocate_check.py
node tests/validate.cjs studio-output/Terrace.glb studio-output/Aster.glb
blender -b --factory-startup --disable-autoexec --python-exit-code 23 -P tests/studio_glb.py
```

For a fresh Phase 8 build with the supplied fixtures, run studio_check.py, release_studio.py and relocate_check.py. The other scene generators above are historical regression tools. Run them separately in disposable working copies.

The fixed script in bridges/blender is embedded at build time. The Studio examples ZIP contains the rendered artifacts and GLB copies. The source ZIP contains their generation scripts, input projects, machine-readable job reports and regression evidence.
