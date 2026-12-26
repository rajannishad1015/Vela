# Release acceptance · Vela 0.28.0

## Phase 28 · F01, F03, F05, F06, F07, F08, F09, F10 and F11

Run tests/nodes.py, tests/nodes_replay.py, tests/nodes_preview.py and tests/editor.py with the release core. Verify all socket types, stable IDs, seed replay, field fan-out, rejected cycles, point and graph limits, atomic rollback, bake, undo and redo. Reopen all fixtures and check the documented example. Run cargo test --workspace and the ignored vela-view tests with a working GL context, one thread at a time. Check socket clicks, Update and one changed mesh on Helix. Undo must restore identical pixels. Validate Helix.glb and run tests/helix_import.py in Blender. Check the CPU Cala frame, old modifier tests and timing records before packaging.

## Phase 27 · F01, F03, F05, F06, F07, F08, F09, F10 and F11

Run tests/stack.py, tests/editor.py and tests/stack_preview.py with the release core and matching viewport. Confirm one changed resource on Finch, identical undo pixels, state after reload, correct winding and size limits. Run the seven ignored viewport tests with one thread and inspect the captured stack. Validate examples/Finch.glb with tests/validate.cjs and run tests/finch_import.py in Blender. Run previous release gates and update measurements separately for each platform.

## Phase 26 · Polygon edits

Run tests/regions.py and tests/editor.py against the release MCP binary. Exercise all seven operations, rejected inputs, UV protection, dry run, linked copies, history and stable export. Run the full workspace tests and the six ignored viewport tests with one test thread. Validate Facet.glb with tests/validate.cjs and run tests/region_import.py in Blender. Require nine closed keycaps with consistent winding and the expected signed volumes. Compare a fixed CPU frame with 0.25.0 and run both renderer configurations. Native Windows and physical graphics acceptance remain open.

## Phase 25 · Outdoor rendering

Run tests/outdoor.py for the CPU-only and full workers and use --compute on the latter. Check new camera settings, flat and refracted water, sun occlusion, caustic response, rotated HDR files, fallback, invalid settings, unsupported paths and no-overwrite. Retest all older worker behavior and compare the identical studio fixture with 0.24. Inspect the output at the pool edge and on the submerged steps. Test native Windows and physical GPU drivers separately.

## Phase 24 · Surface detail and reflections

Repeat the protected-output, sampling, fallback and compute suites. Run tests/detail_render.py with each worker and with --compute on the full build. Verify normal-only materials, zero strength, transformed UVs and absent maps. Unit tests exercise mirrored tangents, degenerate UVs, wrapped sampling, highlight shape and guide continuity. Compare 0.23 and 0.24 with tests/detail_bench_render.py. Inspect fine ridges and residual grain. Verify A, C, S and M on native Windows and record hardware separately.

## Phase 23 · Adaptive rendering

Run the historical renderer checks and tests/adaptive.py on both workers. Check default and explicit fixed output, caps below twelve, early stops on a nonmultiple of four, CPU fallback, invalid input, strict GPU failure on CPU-only builds and repeatable PNG bytes. Exercise partial bands and compare used paths and RGB error on both backends. Check nearest and shadow hits against exhaustive triangle scans. Report timings with image error. Keep physical GPU and native Windows validation separate.

## Phase 22 · Native rendering

Compare CPU rendering with video unavailable to auto fallback. Verify deterministic output, mapped and baked scenes, protected paths, camera and size controls, and denoising against a higher-sample reference. Compare the OpenGL backend on both software and physical hardware. Test Start-Render.cmd with the included scenes and a new camera save on native Windows. See [render checks](RENDER.md).

## Phase 21 · Cascade

Choose P and press B. Play and scrub Cascade. Confirm repeatability, five pinned vertices, free cloth motion, rigid contact bars and particle lifetime. Edit and remove settings, check rollback and dry runs, save and reopen. Compare keyed GLB transforms and frozen meshes with the simulated frame. Test native Windows, DPI, cold launch and physical GPU pacing before platform acceptance.

## Phase 20 · Duet

Play Duet and compare both wrist paths to the GLB import. Drag Gather ten frames and undo. Save and recall a pose. Modify a copy factor and reorder the constraint stack. Confirm missing destination joints fail before a replacement is committed. Verify keyboard input in the pose name field and check high DPI, native Windows and hardware pacing before final platform acceptance.

## Phase 19 · Relay

Open Relay, enter Animate and play. Both objects and the rig must move together. Scrub and retime diamonds across rows. Check one history step per drag, handles on all axes, mute, weight, override and additive modes. Verify transform and joint motion on GLB import and static output with animated=false. Check selection export, older projects and rollback on bad layers. Native Windows and hardware tests remain separate.

## Phase 18 · Reach

Choose M and press A. Play and pause, scrub the ruler, move an IK diamond, undo, redo and save a copy. Reopen the saved project with option 8 and verify timing. Record GPU, display, driver and frame pacing. Check the screenshot against the running window.


## Rigging · F01, F03, F05, F06, F08, F09, F10, F12 and F14

Run [Atlas](RIGGING.md) in both modes. Compare the projected joint overlay, drag a target, cancel, change the pole, release IK, pose the wrist and paint a selected group. Verify rollback on an overlapping chain and invalid weights. Reopen on a new process and compare GLB and .blend skinning in Blender. On Windows check A, W and the existing launcher options, physical GPU responsiveness and project recovery. Run tests/rig.py and tests/rig_bench.py. See [measurements](RESULTS.md).

## Retopology and texture transfer · F01, F03, F05, F06, F08, F09, F10, F11 and F12

Use [Solis](RETOPO.md) to test target count and edge spacing, closed quad connectivity, mesh ordering, baked PNG export and the split overlay. Verify mask, level, UV and overlap errors roll back. Compare the .vela reopen and GLB in a second viewer. Check the GUI on Windows with a physical GPU, including T and B in Start-Viewport.cmd, the source ID field, new copy, undo and redo. Run tests/retopo.py and tests/retopo_bench.py alongside the earlier checks. See [measured results](RESULTS.md).

## Multires and dense sculpting · F01, F03, F05, F06, F08, F09, F10, F11

Use [Luma](DETAIL.md) to test level changes, mask painting, cancel, erase, undo, recovery and local brush latency. Verify disabled actions explain how to apply a level and clear the mask. Inspect the voxel and reduced GLBs in an independent importer. Test an open mesh, small cells and invalid ratios. Verify L, V, D, existing shortcuts, save and reopen on native Windows. Check integrated GPU input latency and visual quality. See [measured results](RESULTS.md).

## Sculpt and paint · F01, F03, F05, F06, F08, F10 and F11

Exercise [Kiko](SCULPT.md) on Windows. Select the main mesh and enter sculpt mode. Check all nine brushes, mirror symmetry, radius, strength, surface picking, local splits, short-edge collapse, wire display and cancel. Confirm linked copies stay unchanged after a GUI stroke. Save and reopen, then compare an exported GLB in an independent viewer. Confirm UV conflicts roll back. Record native frame latency and memory on integrated graphics. The [current results](RESULTS.md) separate Linux coverage and remaining release gates.

The implementation is a candidate for user testing. General availability requires native Windows checks, the remaining P1 work and owner approval. These results describe Linux. The historical plans remain under docs/plan in the source package.

| ID | Scope | Status and evidence |
|---|---|---|
| F01 | Persistence | Pass. phase2.py and recovery.py reopen stable IDs and transforms in new processes. |
| F02 | Hierarchy | Pass. phase2.py checks parent motion, cycle rejection and tags. check.py exercises selections. |
| F03 | Geometry | Partial coverage. Primitive, indexed triangle, normals, extents and external import checks are distributed across Rust tests, phase2.py and import_check.py. Exhaustive winding checks per topology remain open. |
| F04 | Precision | Pass. release_demo.py changes eleven upper-window components by 0.30 m and compares restored pixels and GLB data. phase2.py covers pivots, snap and align. |
| F05 | Instances | Pass. phase2.py detaches a copy before resizing linked nodes. chair.py tests replacement and independent floor data. |
| F06 | Transactions | Pass. check.py and phase2.py cover final-operation failure, history and dry runs. |
| F07 | Materials, lights, cameras | Pass for supported parameters. phase2.py and import_check.py cover persistence and export. Studio reports conversions. |
| F08 | GLB | Pass for tested fixtures. Khronos validator and Blender import checks include the new linked chairs. |
| F09 | Limits and discovery | Pass on Linux. recovery.py, check.py, write_fault.py, studio_check.py and view_check.py exercise unavailable modules, quotas and failures. |
| F10 | Preview | Functional pass. view_check.py and release_demo.py use named cameras, overlays and fixed presets. Physical GPU, camera alignment and owner visual acceptance remain open. |
| F11 | Modeling | Pass for the bounded profile workflow. profiles.py covers native profile edits, dry runs, release and reload, linked geometry, isolated copies and unchanged unrelated meshes. Rust checks cover winding and closed solids. See the bounded Phase 9 stack below. |
| F12 | Surface detail | Functional pass on Linux. surfaces.py checks UV, normal, glass, undo and cache behavior. Both GLBs were independently imported. Both moved .blend files reopened with packed maps. Owner review of the paired images remains open. |
| F13 | Assets | Partial. Linked proxy-to-chair replacement preserves pivots, transforms and local bindings. External asset catalogs, automatic detail selection, missing-file proxies and relinking remain open. |
| F14 | Studio | Pass on Blender 4.3.2 Linux. relocate_check.py reopens both moved projects with cameras, lights and resource links intact. |
| F15 | Architecture | Pass for the four-bay assembly. view_check.py checks frame dimensions, pane thickness and material references. |
| F16 | Product | Prior 0.4 evidence for three locked camera variations with one rig. The profile adapter has been updated. Phase 6 repeated editable Aster export and relocation. Three final views still need fresh visual acceptance. |

## 0.13.1 viewport checks

Validate on native Windows hardware in addition to the Linux checks. Compare full and incremental PNGs for a moved mullion, its former position, its shadow and the revealed background. Try parent moves, camera and preset switches, refraction, picking and offscreen clipping. Compare the color changes when toggling Reef layers. Run tests/redraw.py and tests/redraw_bench.py with the local release core. Confirm that option 8 ignores VelaEdit names containing letters and spaces. Record B07 and B08 with the driver's default settings.

## Phase 13 · F03, F05, F06, F07, F08, F10 and F12

Repeat [Reef](LAYERS.md) on Windows. Check seam visibility, folded versus connected strips, corner selection, island transforms and Esc. Check layer order, alpha erasing, undo, hot reload and a saved copy with an editable stack. Compare the exported GLB and PNG. Test the launcher's R option, short windows, scrolling and hardware latency. Human visual review remains open. Include tests/layer_bench.py in performance acceptance.

## Phase 12 texture acceptance

Repeat the [paint walkthrough](PAINTING.md) on Windows. Check the layout on a fresh Workshop, repack with another gutter, undo, paint across the active surface and in the image, save, reopen, export PNG and inspect the result on a second device. Compare the model colors with selection on and off in Studio. Check a shared material and confirm the other object stays unchanged. Confirm recovery, camera alignment and painting latency on a physical GPU. Linux coverage is recorded in [results](RESULTS.md).

## Phase 11 modeling acceptance

F03, F04, F05, F06, F08, F10 and F11 cover the [modeling workflow](MODELING.md). Test centered and offset multi-cuts, a partial strip, a corner-to-edge knife cut, grid and feature snapping, Esc before commit, Ctrl+Z after commit, linked copies, save, restart and a live session conflict. Verify Cut Block in an independent importer. Check 2 × 2 × 2.25 m bounds, 9 cubic metres of volume and continuous orientation after joining render seams. Repeat on physical Windows hardware before acceptance.

## Interactive editing acceptance

F03, F05, F06, F09, F10 and F11 now include [interactive editing](EDITING.md). Repeat the Workshop steps on Windows. Check all three component types, Shift selection, an off-axis drag, axis locks, cancellation, orbit, undo/redo, save and reload. Test close with unsaved edits. During live MCP use, make an external edit and confirm stale component indices are dropped. Capture driver, GPU, display scaling and timings. Refresh project status after a human edit.

## Native mesh acceptance

F03, F05, F06, F08 and F11 have additional Linux checks. Use the [Twin Bore edit](MODIFIERS.md). Verify that the linked edit replaces one resource and make_unique isolates the third node. Confirm pixel-identical undo, atomic failure, correct volumes and repeatable GLB after reopening. On Windows repeat this procedure, confirm the unsigned binaries run on a clean x64 machine and test the actual GPU. Report any failure before adopting for production.

## Lighting acceptance

F07, F10, F12 and F14 now include the [lighting workflow](LIGHTING.md). The settings are per request. Compare n583 against the individually disabled passes using the provided frames. Confirm that the illuminated sky moves on rotation and the pool reflection and contact shading respond independently. Check that legacy rendering returns exactly when the lighting object is omitted. Verify motion, picking and release of the extra buffers when the worker closes. The Linux path passed input, rendering, cache, GL error and relocation checks. The supplemental illuminated benchmark exceeded 150 ms p95 in one of four final runs. Native Windows, physical GPU checks and visual approval remain open.

## Surface acceptance

Use [the material guide](SURFACES.md). Compare n38 in both renderers. Check tile seams and relief, grain direction, light emission and clear versus tinted transmission. Compare n583 at full resolution with the two glass crops. Check the cedar edit, undo and reopen. The planned visual score of at least 85/100 and absence of blocking defects require a human reviewer. No score has been assigned.

## Profile acceptance

Load Veranda.vela, edit the two mirrored banks as one resource and compare camera n583 before and after. Switching the shared finish updates both the gallery fins and the smaller lantern louvers. Undo must restore the same pixels. Reopen the saved file and confirm the profile is still editable. See [workflow](PROFILES.md).

## Windows acceptance run

1. Extract to a fresh local NTFS directory with spaces. Keep Blender absent for the first run. Run Check-Vela.cmd and confirm the writable directory and detected modules. Start-Vela.cmd option 1 should publish a GLB once. Retrying should preserve the existing file.
2. If authorized, use option 2 and restart the client. Check vela_status, version and nine tools. Confirm an existing vela16 registration is left untouched and duplicate vela17 registration is refused. Run through [recovery](RECOVERY.md) with a disposable project. Check paths, reparse points, occupied output names and read-only directories on NTFS.
3. Open Courtyard.vela. Inspect Cantilever. Take a studio snapshot using n583. Move n59 through n69 together by +0.30 m on local Y using dry_run first. Commit once, compare, undo, save to a new file, reopen and export. Check scale and hierarchy independently. Test selection, pin, focus, orbit and camera alignment on a physical GPU.
4. Run tests/paint_bench.py, paint_preview.py, bench.py, stress.py, surface_bench.py, lighting_bench.py and view_bench.py from the extracted source package with the absolute Windows executable path as the first argument. Record CPU, driver, GPU, VRAM, power profile, registry of optional modules and available disk. Compare with [results](RESULTS.md).
5. With Blender available, repeat Studio jobs and verify a crop stays on the requested revision during an unrelated edit. Move the resulting files and open them independently. Review clay, material board, product and final villa views at full size. Record the owner's decision before promotion.
