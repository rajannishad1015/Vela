# Phase 8 acceptance · 0.8.0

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
| F11 | Modeling | Pass for the bounded profile workflow. profiles.py covers native profile edits, dry runs, release and reload, linked geometry, isolated copies and unchanged unrelated meshes. Rust checks cover winding and closed solids. A general modifier stack remains outside this scope. |
| F12 | Surface detail | Functional pass on Linux. surfaces.py checks UV, normal, glass, undo and cache behavior. Both GLBs were independently imported. Both moved .blend files reopened with packed maps. Owner review of the paired images remains open. |
| F13 | Assets | Partial. Linked proxy-to-chair replacement preserves pivots, transforms and local bindings. External asset catalogs, automatic detail selection, missing-file proxies and relinking remain open. |
| F14 | Studio | Pass on Blender 4.3.2 Linux. relocate_check.py reopens both moved projects with cameras, lights and resource links intact. |
| F15 | Architecture | Pass for the four-bay assembly. view_check.py checks frame dimensions, pane thickness and material references. |
| F16 | Product | Prior 0.4 evidence for three locked camera variations with one rig. The profile adapter has been updated. Phase 6 repeated editable Aster export and relocation. Three final views still need fresh visual acceptance. |

## Lighting acceptance

F07, F10, F12 and F14 now include the [lighting workflow](LIGHTING.md). The settings are per request. Compare n583 against the individually disabled passes using the provided frames. Confirm that the illuminated sky moves on rotation and the pool reflection and contact shading respond independently. Check that legacy rendering returns exactly when the lighting object is omitted. Verify motion, picking and release of the extra buffers when the worker closes. The Linux path passed input, rendering, cache, GL error and relocation checks. The supplemental illuminated benchmark exceeded 150 ms p95 in one of four final runs. Native Windows, physical GPU checks and visual approval remain open.

## Surface acceptance

Use [the material guide](SURFACES.md). Compare n38 in both renderers. Check tile seams and relief, grain direction, light emission and clear versus tinted transmission. Compare n583 at full resolution with the two glass crops. Check the cedar edit, undo and reopen. The planned visual score of at least 85/100 and absence of blocking defects require a human reviewer. No score has been assigned.

## Profile acceptance

Load Veranda.vela, edit the two mirrored banks as one resource and compare camera n583 before and after. Switching the shared finish updates both the gallery fins and the smaller lantern louvers. Undo must restore the same pixels. Reopen the saved file and confirm the profile is still editable. See [workflow](PROFILES.md).

## Windows acceptance run

1. Extract to a fresh local NTFS directory with spaces. Keep Blender absent for the first run. Run Check-Vela.cmd and confirm the writable directory and detected modules. Start-Vela.cmd option 1 should publish a GLB once. Retrying should preserve the existing file.
2. If authorized, use option 2 and restart the client. Check vela_status, version and nine tools. Confirm an existing vela7 registration is left untouched and duplicate vela8 registration is refused. Run through [recovery](RECOVERY.md) with a disposable project. Check paths, reparse points, occupied output names and read-only directories on NTFS.
3. Open Courtyard.vela. Inspect Cantilever. Take a studio snapshot using n583. Move n59 through n69 together by +0.30 m on local Y using dry_run first. Commit once, compare, undo, save to a new file, reopen and export. Check scale and hierarchy independently. Test selection, pin, focus, orbit and camera alignment on a physical GPU.
4. Run tests/bench.py, stress.py, surface_bench.py, lighting_bench.py and view_bench.py from the extracted source package with the absolute Windows executable path as the first argument. Record CPU, driver, GPU, VRAM, power profile, registry of optional modules and available disk. Compare with [results](RESULTS.md).
5. With Blender available, repeat Studio jobs and verify a crop stays on the requested revision during an unrelated edit. Move the resulting files and open them independently. Review clay, material board, product and final villa views at full size. Record the owner's decision before promotion.
