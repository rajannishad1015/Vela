# Vela 0.4.0 · Studio beta

Phase 4 adds isolated Blender jobs, named editable handoff, procedural materials, detailed examples, crop renders and final stills. The code is in src/studio.rs, bridges/blender/studio.py, src/main.rs and src/schema.rs. The fixed adapter is embedded in the executable. Existing .vela generation files remain readable. See [Studio](STUDIO.md) for setup, safety limits and conversion behavior.

## Application size and regression checks

The Windows x64 core is 1,163,776 bytes (1.11 MiB), up 110,080 bytes from 0.3. The optional viewport and SDL2 add 3,234,816 and 1,785,344 bytes respectively. Blender is a separate local installation. Core editing and the viewport work independently of it. The Linux x64 core is 1,229,512 bytes.

Release builds used Rust 1.90, the included Cargo.lock and thin LTO. The Windows build used MinGW-w64 and SDL2 2.32.10. Windows binaries are unsigned and cross-compiled. PE architecture was checked. No native Windows installation, GUI, registration, filesystem, Blender or graphics-driver result is claimed.

Linux 6.18.64 x86_64 exposed nine logical CPUs. The client used Python 3.12.16. Host scheduling and power were uncontrolled. Source and executable checksums are included. This workspace had no Git revision. CPU rendering and Mesa llvmpipe were used. Physical GPU performance and VRAM remain unmeasured.

| Test | Observed | Planning target |
|---|---|---|
| B01 Linux core | 1.17 MiB | ≤ 25 MiB |
| B02 after 30 s | 1.81 MiB private resident, 2.57 MiB RSS | ≤ 80 MiB Windows private working set |
| B03 startup and discovery | 8.49 ms p95, 30 runs | ≤ 750 ms |
| B04 single edit on 1,000 nodes | 0.098 ms p95 | ≤ 15 ms |
| B05 1,000 linked copies | 4.04 ms p95 | ≤ 200 ms |
| B06 100,000-triangle GLB | 10.64 ms p95 | ≤ 1,500 ms |
| B07 warm preview | 33.19 ms median, 48.21 ms p95, 103.98 ms max | ≤ 150 ms p95 |
| B08 fresh preview worker | 120.94 ms median, 249.92 ms p95, 287.13 ms max | ≤ 3,000 ms p95 |
| B09 10,000 more edits | +5.91 MiB private resident | ≤ 10 MiB private bytes growth |

Linux counters are proxies for B02 and B09. B04–07 used five warmups and 100 timed iterations. The linked test uses a unit box and the GLB test uses four spheres. B07 measures changing one mullion through receipt and decoding of a 960 × 540 JPEG from the original Courtyard generation, with camera n583, 562 drawable objects, 9,320 displayed triangles, four lights, zero image texture bytes and three color batches. One changed node and zero geometry resources were sent per timed update. The software worker reached 88,056 KiB RSS and the core reached 3,572 KiB in this test. B08 separates the first observation of 264.69 ms and 30 launches with the default driver cache. Cache contents were not verified. No timed failure occurred in the completed runs.

The independent hidden orbit test passed selection and redraw checks. Its 100 redraws including UI and GL completion took 21.16 ms median, 54.36 ms p95 and 125.27 ms maximum. Two repeat runs gave 42.58 and 35.87 ms p95. All three were slower than the prior 26.05 ms observation. The viewport code was unchanged. The test excludes presentation and is sensitive to host scheduling. Investigate on a reference GPU before claiming a sustained viewport rate.

## B10 · Studio baseline

The official Linux Blender 4.3.2 distribution was verified against the release SHA-256. Cycles used CPU, eight threads, 24 samples, seed 41, denoising, AgX Medium High Contrast and exposure zero. The system Blender build lacked OpenImageDenoise, so the official build was used for these jobs. All rows below are individual observations on a shared host. No percentile or speedup is inferred. RAM is sampled worker RSS at roughly 40 ms intervals and may miss peaks.

| Job | Snapshot staging | Process first seen | Scene conversion | Blender output | Client total | Peak worker RSS |
|---|---:|---:|---:|---:|---:|---:|
| Terrace editable copy | 5.26 ms | 43.15 ms | 348 ms | 237 ms | 1.37 s | 294 MiB |
| Aster editable copy | 1.87 ms | 41.76 ms | 294 ms | 6 ms | 1.03 s | 257 MiB |
| Glass crop, 496 × 336 | 3.37 ms | 41.26 ms | 624 ms | 13.08 s | 14.25 s | 748 MiB |
| Lacquer crop, 496 × 336 | 2.98 ms | 41.41 ms | 266 ms | 3.31 s | 4.06 s | 479 MiB |
| Terrace, 2400 × 1260 | 3.90 ms | 41.25 ms | 364 ms | 114.86 s | 115.77 s | 2,822 MiB |
| Aster, 2400 × 1620 | 3.25 ms | 41.80 ms | 250 ms | 70.48 s | 71.20 s | 3,346 MiB |

First seen is the polling upper bound for observing the child after submitting the job. It includes staging and does not indicate readiness. Client totals include process startup, input conversion, rendering or saving, exit, validation and publication. Crops are separate jobs, not progressive milestones. Render load overlapped some other checks. Studio memory is substantial and released at process exit. See evidence/studio for individual reports and evidence for raw core and preview samples.

## Validation and remaining decisions

- The official MCP Python client discovered nine tools and exercised both Studio output types and job polling. Frozen revision, crop dimensions, invalid arguments, concurrent naming collision, busy state, cancellation, deadline, client disconnect, continued GLB export and missing-backend handling passed. An early relative script path failed when the process inherited a different working directory. The adapter now uses an absolute staged path and tests include paths containing spaces.
- Existing checks passed for core geometry, protocol errors, atomic edits, history, save/reopen, forced short writes, GLB re-export, live viewport updates, undo image recovery, worker relaunch and missing-driver isolation. The six example GLBs passed validation with no errors or warnings. Independent Blender imports verified source IDs for the two new GLBs.
- Each .blend was moved and renamed into a new folder before reopening with automatic execution disabled. Terrace retained 663 source objects and 154 mesh resources. Aster retained 57 objects and 46 mesh resources. IDs, names, transforms, parentage, material bindings, camera settings, lights, relative output and absence of external image or library dependencies were checked.
- The evening villa shows upper glazing, a stair, pendant lighting, foliage, water reflection and the offset wing. The massing is an estimate. The foreground pool corner is further right than the reference, the lantern silhouette differs and some seams remain visible. The target landmark match and human approval remain open.
- The lamp review includes its main view, a side view, switch close-up and a metal-only comparison. The modeled cord, softbox highlights, light diffuser and brass rim are visible. The tabletop horizon appears in the side view. The two material boards show different ambient and shadow behavior across backends. No claim of pixel parity, noise convergence or human review score is made.
- Phase 4 establishes a one-way bridge and procedural examples. General modifier editing, external texture and normal map management, proxy replacement, reverse synchronization and native Windows acceptance remain open. Preserve the lightweight default and complete visual and platform reviews before release sign-off. Phase 5 has not started.
