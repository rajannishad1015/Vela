## Phase 22 · Native rendering

The owner authorized native CPU and GPU path tracing, realistic lighting, reflections and denoising. Follow docs/RENDER.md, docs/RESULTS.md and docs/PACKAGING.md. Keep the renderer optional and isolated. Preserve all nine MCP tools, original project and history semantics, legacy launchers and historical plans. Test unavailable graphics, shader agreement, raw and filtered output, no-overwrite and packaging. Native Windows and physical GPU measurements remain open. Later phases need owner direction.

## Phase 21 · Cascade

The owner authorized rigid dynamics, collision detection, cloth and particles. Read docs/PHYSICS.md, docs/RESULTS.md, docs/ANIMATION.md and docs/PACKAGING.md. Preserve historical plans, schemas 1–15, nine MCP tools, preview isolation, bounded work, atomic history and previous release gates. Test Cascade rewind, undo, contacts, pins, seed replay and baked motion in Blender. Further phases require owner direction.

## Phase 20 · Duet

The owner authorized NLA sequencing, motion paths, pose libraries, retargeting and constraints. Read docs/SEQUENCING.md, docs/RESULTS.md, docs/ANIMATION.md and docs/PACKAGING.md. Preserve historical plans, schemas 1–14, nine tools, preview isolation, atomic history and the previous release gates. Check Duet replay, scaled IK, both wrist paths in Blender, constraints and strip dragging. Later phases require owner direction.

## Phase 19 · Relay

The owner authorized synchronized playback, Bézier interpolation, the Dope Sheet, motion layers and animated GLB. Follow docs/ANIMATION.md, docs/RESULTS.md and docs/PACKAGING.md. Keep schemas 1–13 readable, nine MCP tools, isolated preview, revision guards and atomic history. Check Relay, Reach, independent GLB import, bounded work and all previous gates. Preserve historical plans. Later phases require owner direction.

## Phase 18 handoff

The owner authorized the timeline, keyframes, graph editing and playback. Read docs/ANIMATION.md, docs/RESULTS.md and docs/PACKAGING.md. Preserve schema 1–12 reads, the nine MCP tools, atomic history and transient preview isolation. Recheck Reach, playback, graph edits, frame export, rig constraints and older gates. Leave historical plans unchanged. Later phases need owner direction.

## Phase 17 handoff

The owner authorized armatures, automatic weights, painting and inverse kinematics. Read docs/RIGGING.md, docs/RESULTS.md and docs/PACKAGING.md. Preserve nine tools, schemas 1–11, bounded work and independent graphics. Verify automatic and manual weights, parent motion, constrained and released poses, reach limits, undo, recovery, linked isolation and GLB and Studio deformation. Run tests/rig.py, tests/rig_bench.py, tests/rig_import.py, tests/editor.py, the rig_viewport test and earlier gates. Preserve historical plans. Native Windows and physical GPU checks remain open. Later phases require owner direction.

## Phase 16 handoff

The owner authorized automatic retopology, quad remeshing, high-to-low normal baking and mesh optimization. Read docs/RETOPO.md, docs/RESULTS.md and docs/PACKAGING.md. Preserve the nine-tool protocol, bounded local work, atomic undo, schema 1–10 loading and optional graphics worker. Verify projected cages, normal direction, instance isolation, exact reopen and independent GLB import. Run tests/retopo.py, retopo_bench.py, retopo_import.py, editor.py, the release retopo_viewport test and earlier gates. Preserve the historical plans. Native Windows and physical graphics validation remain open. Further phases need owner direction.

## Phase 15 handoff

The owner authorized multires sculpting, masking, voxel remeshing and high-poly optimization. Read docs/DETAIL.md, docs/RESULTS.md and docs/PACKAGING.md. Preserve the nine tools, typed replay, schema 1–9 loading, work caps and independent worker. Check masked vertices and coarse edits, including replay in a new process. Run tests/detail.py, tests/detail_bench.py, tests/editor.py, multires_viewport, validator and independent tests/detail_import.py plus prior gates. Preserve the historical plans. Native Windows and physical GPU validation are open. Additional phases require owner direction.

## Phase 14 handoff

The owner authorized sculpt mode, advanced brushes and dynamic topology. Read docs/SCULPT.md and docs/RESULTS.md. Keep the same nine tools, the optional GPU worker, immutable resources, bounded history and schema 1–8 reading. Strokes must replay identically on reopen. Protect authored UVs. Run tests/sculpt.py, tests/sculpt_bench.py, tests/editor.py, the release sculpt_viewport test, independent GLB validation and tests/kiko_import.py alongside all earlier gates. Preserve historical docs. The next acceptance step is native Windows hardware testing. Further phases need owner direction.

## Phase 13 performance patch

Read docs/RESULTS.md and docs/TOOLS.md. For viewport changes compare full and incremental draws with tests/redraw.py and tests/redraw_bench.py and retain the earlier gates. Keep the headless core independent. Treat mismatched frames as correctness failures. Preserve the VELA_FULL_REDRAW diagnostic switch. Native Windows and physical GPU acceptance remain open.

## Phase 13 handoff

The owner requested seam controls, UV editing and multilayer painting. Read docs/LAYERS.md and docs/RESULTS.md. Preserve schemas 1–7, bounded history and work, the headless core and the nine-tool protocol. Keep layer sources in the core and pass composited maps to rendering. Run tests/layers.py, tests/layer_bench.py, tests/editor.py, GLB validation, independent tests/reef_import.py, both release viewport tests and earlier gates. Keep the original plans as historical documents.

## Phase 12 handoff

The owner requested UV unwrap and texture painting. Read docs/PAINTING.md, docs/RESULTS.md and the earlier handoffs. Keep the nine-tool surface, headless Rust core, optional viewer and schema 1–6 compatibility. Run tests/painting.py with VELA_TEST_PREVIEW=1, tests/paint_bench.py, tests/editor.py, viewport tests, GLB validation, tests/paint_import.py, the Studio checks and prior gates. Preserve the historical plans.

## Phase 11 handoff

The owner authorized Loop Cut, Knife and snapping within existing mesh editing. Read docs/MODELING.md and docs/RESULTS.md alongside the Phase 10 handoff. Preserve schema 1–4 readers and use schema 5 for the new typed steps. Run tests/cuts.py, tests/editor.py, tests/modifier_bench.py, independent CutBlock GLB checks, both release viewport tests and prior gates. Keep the split between core and viewer. Further phases require owner direction.

## Phase 10 handoff

Interactive component editing and viewport performance work are authorized. Read docs/EDITING.md, docs/RESULTS.md and the current README first. Keep SDL, egui and GL out of the core. Maintain one authoritative scene, guarded non-overwriting saves and the nine-tool MCP interface. Run tests/editor.py, the release edit_viewport and orbit_and_pick checks, and the prior gates. Treat the earlier owner approvals below as history. Further phases require owner direction.

## Phase 9 handoff

The owner authorized native mesh operations and a Windows x64 build. Follow the original constraints below. Start with docs/MODIFIERS.md, docs/RESULTS.md and docs/ACCEPTANCE.md. For changes run tests/modifiers.py with VELA_TEST_PREVIEW=1, tests/modifier_bench.py and the independent geometry checks in README.md. Preserve schema 4 stacks and backward reading of schemas 1 through 3. Any further extension requires owner direction.

# Vela project handoff

The owner authorized Phase 8 HDRI lighting, ambient occlusion, soft shadows, screen-space reflections and global illumination. Read docs/LIGHTING.md. Run lighting.py, lighting_bench.py, viewport motion and picking checks, both Studio jobs and relocation tests for lighting changes. Keep deferred graphics work out of the core. Read docs/SURFACES.md and run surfaces.py, surface_bench.py, both independent imports and Blender relocation checks when changing materials. Preserve schema 1, 2 and 3 support. Studio runs Blender as a disposable optional process. Future phases require a new direction from the owner. Read README.md, docs/TOOLS.md and docs/RESULTS.md first. Preserve the historical planning files under docs/plan. Use the current release documentation where the planning-only status is outdated.

Preserve GLB compatibility, schema 1 generation loading, guarded outputs, bounded delta history, atomic edits, optimistic revisions and protocol-only stdout. Keep the core independent of Blender, graphics runtimes and cloud services. Build with locked dependencies and run the regression checks listed in README.md. Record real timings and host conditions. Do not treat Linux results as Windows tests. When modifying geometry, check the actual exported file in an independent importer and run the validator. Inspect visual artifacts directly.

The immediate remaining platform check is native Windows installation, registration, save/reopen, path protections and B01–B06/B09. Keep graphics in modules/preview. Run the viewport checks and B07–B08 alongside the core tests. Confirm physical GPU performance and camera alignment before visual sign-off. Read docs/STUDIO.md before changing the adapter. Run Studio checks, relocation and B10 alongside core and preview tests. See docs/ACCEPTANCE.md for pending checks. Human visual review and native Windows acceptance are outstanding. Read docs/PROFILES.md and run profiles.py, profile_bench.py, the Veranda GLB importer and relocation checks when modifying profiles. Additional extensions need separate direction.
