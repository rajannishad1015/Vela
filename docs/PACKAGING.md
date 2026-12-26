# Package verification

## Phase 28 · Geometry Nodes

Follow the Phase 26 build order. Use python tools/phase28_proof.py /path/to/0.27/bin/vela-render-cpu for the current hashes and comparison. Collect the Phase 28 acceptance logs and validator reports under evidence/phase28. Save nodes.py, stack.py and nodes_preview.py output as nodes.txt, stack.txt and preview.txt respectively. Collect benchmark JSON in an isolated directory before copying it here. Preserve older evidence. Run tools/package.py with --out pointing at a new directory and --sdl pointing at SDL2.dll. Full editions include Helix.vela, Helix.glb, the guide and two images. Check G in the Windows viewport menu. CPU-only Windows ships the offline renderer.

## Phase 27 · Modifier stack

Build as in Phase 26. Run python tools/phase27_proof.py /path/to/0.26/bin/vela-render-cpu to record the current binaries and compare fixed Cala frames. Keep previous evidence unchanged. Use a temporary benchmark directory for the new B01–B09 records and copy the resulting JSON files into evidence/phase27. Run tests/stack.py and save stdout to stack.txt there. Include GL and integration evidence, the Finch validator report and independent import. Run tools/package.py with the same --out and --sdl parameters. The full Windows and Linux distributions include Finch and the modifier editor. The CPU Windows archive only renders.

## Phase 26 · Advanced mesh editing

Build the locked workspace for Linux and Windows GNU x64. First build vela-render with --no-default-features and copy that executable to vela-render-cpu with the matching extension. Then build --workspace. Record current hashes with python tools/phase26_proof.py /path/to/0.25.0/bin/vela-render-cpu. Keep old measurements tied to the original 0.25.0 hashes in evidence/phase26/baseline.json. Use the existing tools/package.py --out and --sdl options. Full editions include Facet. The CPU-only bundle remains a separate renderer. Run each release check on new binaries before replacing evidence.

## Phase 25 · Outdoor rendering

Build the 0.25 workers in both configurations as in Phase 23. Preserve 0.21 MCP and viewport hashes. Keep acceptance, adaptive, cpu-only, relief, relief-cpu, outdoor and outdoor-cpu logs as .txt under evidence/phase25. Save render_pair.py output as pair.json and outdoor_bench.py output as timing.json. Both packages require Cala.vela and Twilight.hdr. Regenerate Cala only in a disposable checkout with python tests/cala.py target/release/vela-mcp. Preserve the three camera IDs and water plane. Recheck P, G, H, W and F against the extracted launchers.

## Phase 24 · Surface detail and reflections

Follow the 0.23 build sequence below for 0.24.0. Save the new verification logs in evidence/phase24 as acceptance.txt, adaptive.txt, cpu-only.txt, relief.txt and relief-cpu.txt. Store the benchmark JSON as timing.json. Retain the unchanged core and viewer. The CPU package now includes SurfaceBoard. Both Windows launchers require M, the three prior choices and all sampling policies. Use a new output directory for each release.

## Phase 23 · Adaptive rendering

Use the 0.21 core and viewport binaries with matching evidence. Build vela-render alone in release mode with --locked --no-default-features, copy it as vela-render-cpu next to the release binary and rebuild with default features. Repeat for x86_64-pc-windows-gnu with the .exe suffix. The full Windows build requires the SDL2 import library. Preserve the previous worker separately for comparison. Follow [renderer checks](RENDER.md) and store their output in evidence/phase23. Regenerate view, surface and lighting benchmarks against the new lock file.

Run python tools/package.py --out NEW_DIRECTORY --sdl PATH_TO_SDL2_DLL from the source root. It builds three archives twice, verifies manifests, checks the Windows import tables and launchers and exercises the extracted Linux binaries. The CPU Windows edition includes the worker, two scenes, license texts and a launcher. The full editions include demos and the existing application. Historical instructions below describe their original releases.

## Phase 22 · Native rendering

Build vela-render 0.22 alongside the unchanged 0.21 core and viewer. Use the locked release workspace and the existing SDL2 path on both platforms. Follow [render checks](RENDER.md). Save acceptance output under evidence/phase22/acceptance.txt. Verify the optional renderer binary and Start-Render.cmd in the ZIP. Repeat the original package checks. The renderer, viewer and core are independently versioned.

## Phase 21 · Cascade

Build the locked workspace in release mode and build the physics_step release example. Run tests/cascade.py, VELA_TEST_PREVIEW=1 python tests/physics.py and python tests/physics_bench.py. Validate examples/Cascade.glb with tests/validate.cjs and run Blender in background with --factory-startup --python-exit-code 1 -P tests/physics_import.py. Keep the six release graphics tests and all previous suites. Verify option P, schema 15, Cascade and CascadeBaked, the screenshot and benchmark binary hashes. See [Physics](PHYSICS.md).

## Phase 20 · Duet

After a locked release workspace build, run tests/duet.py, tests/sequencer.py and tests/duet_bench.py with Python 3.10+ from the project root. Run tests/validate.cjs on examples/Duet.glb, then Blender in background with --factory-startup --python-exit-code 1 -P tests/duet_import.py. Verify both 120-frame wrist traces. Run the rig_viewport release test with --ignored and the complete earlier suite. Confirm the N menu, schema 14, the editor screenshot and the release hashes. Refresh the Relay GLB with tests/ensemble.py when changing its generator version.

## Phase 19 · Relay

After the locked release build run python tests/ensemble.py, validate examples/Relay.glb with tests/validate.cjs and run Blender in background with --factory-startup --python-exit-code 1 -P tests/ensemble_import.py. Run tests/ensemble_bench.py and the earlier gates. The rig_viewport test also captures DopeSheet and Bezier. Verify J opens Relay and M opens Reach. Check schemas 13 and 12 respectively. Native Windows checks remain required before signing.

## Phase 18 · Reach

Generate the fixture with python tests/motion.py. Run VELA_TEST_PREVIEW=1 python tests/animation.py and python tests/animation_bench.py on the locked release workspace. The rig_viewport test now also exercises the Reach timeline. Verify menu option M, Space and save/reopen on Windows.


## Phase 17

Run locked release builds for Linux and Windows. In a working copy run python3 tests/atlas_arm.py to regenerate Atlas.vela, AtlasAuto.vela, GLBs, the still and native position references. Run tests/rig.py, tests/rig_dense.py, tests/rig_bench.py and tests/editor.py. Use cargo test -p vela-view --locked --release rig_viewport -- --ignored --nocapture with the offscreen SDL driver to capture evidence/Armature.png and Weights.png. Use tests/validate.cjs for each GLB and write evidence/Atlas-validator.json and AtlasAuto-validator.json. Use generate from tests/studio_output.py with each project name, camera n12, product, 960, 540, 12 and the corresponding .blend filename. Run Blender with -b --factory-startup --python-exit-code 1 -P tests/rig_import.py. Preserve the earlier gates and verify A and W on native Windows.

## Phase 16

Use the locked release builds below. Run python3 tests/solis.py to regenerate both example projects, the embedded GLB maps and the PNG. Run tests/retopo.py, tests/retopo_dense.py, tests/retopo_bench.py and tests/editor.py with Python. Run cargo test -p vela-view --release --locked retopo_viewport -- --ignored --nocapture to write evidence/Retopo.png. Validate SolisHigh.glb and Solis.glb separately with tests/validate.cjs. Capture the two JSON reports under evidence using the scene name followed by -validator.json. Use Blender 4.3.2 in background factory mode with --python-exit-code 1 -P tests/retopo_import.py. Keep all earlier gates and the unmodified SDL2 runtime. Check T and B in the native launcher separately.

## Phase 15

Use a disposable source copy. Build both locked workspace targets. Run python3 tests/luma.py and python3 tests/build_detail.py to generate the three examples. Then run tests/detail.py, tests/editor.py and tests/detail_bench.py with Python. Retain the release executables next to one another. Run cargo test -p vela-view --locked --release multires_viewport -- --ignored --nocapture using the offscreen SDL driver where needed. It writes evidence/Multires.png. Run tests/validate.cjs for each of examples/Luma.glb, examples/Voxel.glb and examples/Reduced.glb and capture the corresponding validator JSON. Run tests/detail_import.py with Blender. Keep the earlier release checks below.

Run from an extracted source tree on Linux x64. Keep a separate unmodified copy. Use Rust 1.90, the Windows GNU target, MinGW-w64 including objdump with PE x64 support, Python 3.12 with psutil, mcp and jsonschema, SDL2 development libraries and an official Blender 4.3.2 executable configured in VELA_BLENDER. Follow the root README for the independent importer, validator, workspace builds and full regression tests. Use an offscreen SDL driver for hidden Linux graphics checks if required.

## Phase 14

From a disposable working copy with the release binaries in target/release, run python3 tests/kiko.py, python3 tests/sculpt.py, python3 tests/sculpt_bench.py and python3 tests/editor.py. Run cargo test -p vela-view --locked --release sculpt_viewport -- --ignored --nocapture with a display or offscreen SDL. It records evidence/Sculpt.png. Use tests/validate.cjs and tests/kiko_import.py with the validator and Blender to check examples/Kiko.glb. Keep the older gates below. The launcher reserves S for Kiko. Validate the executable on Windows separately.

## 0.13.1 preview regression checks

Run python3 tests/redraw.py to compare incremental and full renders in separate processes. The test uses 43 lossless full-frame comparisons. Run python3 tests/redraw_bench.py with the absolute current executable as first argument and an optional earlier Vela executable as second argument, keeping each viewer alongside its own core. Without the second path the script compares against the same build with full redraw enabled. Run the test in a disposable source tree because it writes evidence/phase13_1/paired.json. Keep earlier samples separately. Use the original unmodified B07 and B08 scripts as independent release checks. SDL and the compiler requirements are unchanged.

## Phase 13 updates

In a disposable source copy run python3 tests/reef.py after building the locked release workspace. Run tests/layers.py, tests/layer_bench.py, tests/paint_preview.py and tests/editor.py, then the tests below. Validate examples/Reef.glb into evidence/Reef-validator.json with the same validator. Run tests/reef_import.py in Blender. The edit_viewport check also writes evidence/Layers.png and evidence/Islands.png. Confirm R selects index 11 in the Windows launcher and that Reef.vela opens under exports.

## Phase 12 updates

Generate DuskKey with `python3 tests/paint_demo.py` in a disposable source copy with offscreen GL or a display. Run tests/painting.py with VELA_TEST_PREVIEW=1 and run tests/paint_bench.py and tests/paint_preview.py with the release binaries. Validate examples/DuskKey.glb to evidence/DuskKey-validator.json with tests/validate.cjs. Import it using tests/paint_import.py in Blender. The release edit_viewport test captures evidence/Paint.png. Include the new scene in exports and confirm option 0 maps to choice index 10 in the Windows launcher.

## Phase 11 updates

Use VELA_WRITE_CUT_SAMPLE=1 python3 tests/cuts.py in a disposable source copy to regenerate CutBlock.vela and CutBlock.glb. Check the GLB with the Khronos validator and Blender tests/cut_import.py. Run tests/modifier_bench.py and the release edit_viewport test. It captures LoopCut.png and Knife.png under evidence. Package verification expects both, a schema 5 sample and Windows menu option 9.

## Phase 10 updates

Keep the same dependency lock apart from the Vela package versions. Use the workspace commands below for both targets. The Workshop scene generator is tests/workshop.py. Run tests/editor.py on Linux with the release binary. Use the two separate release viewport tests in the README. The edit_viewport test regenerates evidence/Editor.png. Archive measured binaries unchanged. Both ZIPs include the starter project. Windows option 7 opens Workshop and option 8 opens the latest editor save.

## Phase 9 updates

Keep the historical reports and examples intact. Run tests/modifiers.py with VELA_TEST_PREVIEW=1 and tests/modifier_bench.py before packaging. tests/mesh_demo.py refreshes TwinBore.vela, its GLB and the viewport image in a disposable copy. Run tests/mesh_import.py in Blender and tests/validate.cjs with examples/TwinBore.glb. Generate the optional daylight preview using tests/mesh_studio.py. The two release ZIPs need no separate Studio pack. Use the same package script without the optional --studio flag. Windows option 6 opens Twin Bore.

## Build and measure

Use the local Linux SDL library for the first build. Substitute actual developer paths below. Use a new empty output directory. The sample job script writes into studio-output and is intended for a disposable working copy.

```sh
cargo build --workspace --release --locked
VELA_SDL_LIB="$SDL_WIN/lib" cargo build --workspace --release --locked --target x86_64-pc-windows-gnu
python3 tests/bench.py
python3 tests/stress.py
python3 tests/view_bench.py
python3 tests/profile_bench.py
python3 tests/surfaces.py
python3 tests/surface_bench.py
VELA_TEST_STUDIO=1 VELA_CAPTURE_LIGHTING=1 python3 tests/lighting.py
python3 tests/lighting_bench.py
python3 tests/profiles.py
python3 tests/release_studio.py
python3 tests/relocate_check.py
cp studio-output/*.json evidence/studio/
python3 tools/package.py --out dist --sdl "$SDL_WIN/bin/SDL2.dll" --studio studio-output
```

Build the server and viewer from the same locked sources. This release used --workspace --locked --release on Linux and for the Windows cross-build. Do not change a measured executable before assembling the release. For a fresh debug viewport screenshot run cargo build --workspace --locked and then python3 tests/viewport_lighting.py target/debug/vela-mcp. Regenerate the packaged panorama with tests/sky.py only in a copy with the old examples/Twilight.hdr moved aside before compiling. The environment is embedded in both binaries.

The source package includes ready-to-use fixtures. To regenerate the materials in a disposable copy, move the Solstice and SurfaceBoard .vela and .glb files, both Ceramic PNGs and the two corresponding preview PNGs in evidence to an archive outside the tree. Keep Swatches.vela and Veranda.vela in examples. Run python3 tests/finishes.py before measuring or rendering. Repeat the GLB validator and independent imports. Run the Studio generator once in a fresh output directory. The six job reports must match the current binary and input projects.

SDL_WIN points to the x86_64-w64-mingw32 directory in the SDL2 2.32.10 MinGW distribution. Omit the final --studio argument to package just Windows and source. Refresh release notes, captures, raw logs and reports for new measurements before distributing another build. A new run changes data such as timings. Never package personal scenes or private logs.

The script checks benchmark fingerprints, creates each ZIP twice using sorted filenames and fixed timestamps and compares the complete archive bytes. It checks CRCs, hashes, Markdown links, JSON examples and Windows architecture. An extracted Linux copy runs the protocol, restart, linked replacement, preview, Studio and demo checks. It refuses existing archive paths. This verifies deterministic assembly for identical input bytes and the same compression environment. Independent clean compiler builds and render outputs can differ.

For a user install on Windows, see the Windows README and [acceptance](ACCEPTANCE.md). On Linux use sha256sum -c SHA256SUMS.txt before modifying the extracted files. The manifest detects accidental changes. No code signing or publisher authentication is included.
