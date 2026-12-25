# Vela 0.8.0 · Phase 8 lighting preview

## HDRI, ambient occlusion, filtered shadows, screen reflections and diffuse bounce

On this Linux software renderer, the default B07 workload measured 46.24 ms p95. With the more complex Solstice villa and all lighting enabled, four runs together measured **76.29 ms median and 153.38 ms p95**. This slightly exceeded the supplemental 150 ms goal. Three of the four individual runs were within it. No physical GPU frame rate or Windows timing has been established.

Camera n583 used dusk at 960 × 540 with 685 nodes, 657 visible objects, 82,220 triangles, 15 batches, four scene lights and 12 maps. Each series alternated the shared cedar UV offset with recovery disabled, five warmups and 100 timed samples. The preview path includes the edit, worker, JPEG image, stdio and client base64 decode. A separate edit-only series ran before launching the viewer. See [lighting settings](LIGHTING.md).

| Final run | Edit-only p95 | First image | Warm median | Warm p95 | Warm max | Worker peak RSS |
|---|---|---|---|---|---|---|
| 1 | 0.271 ms | 250 ms | 91.81 ms | 187.48 ms | 431.39 ms | 129.23 MiB |
| 2 | 0.336 ms | 290 ms | 73.00 ms | 115.56 ms | 215.58 ms | 129.04 MiB |
| 3 | 0.337 ms | 293 ms | 82.07 ms | 149.33 ms | 324.33 ms | 129.00 MiB |
| 4 | 0.270 ms | 294 ms | 68.19 ms | 92.22 ms | 150.04 ms | 129.01 MiB |

The first implementation measured 173.31 ms p95. The final viewer reuses the directional shadow map on UV changes and uses eight shared AO and GI samples. All 400 warm frames changed visibly, with one changed node, zero geometry or map transfers, zero texture uploads, zero HDR bytes sent and no new shadow pass. Of the 400 frames, 22 took over 150 ms. Large spikes are still present. The test does not isolate their cause. Changing a material between opaque and transmissive triggered a new shadow pass as expected.

The same Solstice workload without additional lighting measured 57.47 ms median and 110.63 ms p95 with a 124.08 MiB worker peak. The core peaked near 7 MiB with this villa. The sky and screen attachments live in the optional worker. Material images occupy 768 KiB of base RGBA storage. The supplied environment is 39,042 bytes on disk. A decoded 256 × 128 RGB16F base level is 192 KiB before mipmaps and driver padding. Extra full-resolution color, normal and depth targets require approximately 6 MiB at four bytes per pixel each. A custom 2048 × 1024 panorama costs substantially more. Close the preview worker to release its cache.

Raw samples are in evidence/lighting-run1-Linux.json, lighting-repeat-Linux.json, lighting-run3-Linux.json and lighting-run4-Linux.json. The standard lighting-Linux.json contains the last run. The earlier build data is under evidence/initial8. Each measured series completed without assertion failures. The original Studio comparison script omitted the lighting argument during development. Those exploratory renders were discarded. The corrected jobs report the applied look and independent relocation checks verify the packed environment and orientation.

## Core and viewport

Rust 1.90 release builds reused the dependency lock with package version updates. The unsigned Windows x64 core is 1,587,712 bytes, an increase of 64,000 bytes over 0.7. Viewer and SDL2 2.32.10 DLL add 3,532,288 and 1,785,344 bytes. No graphics driver, Blender, SDL or interpreter is required for core edits. Windows checks cover MinGW cross-compilation, PE architecture, imports and archive contents. See [acceptance](ACCEPTANCE.md).

The host ran Linux 6.18.64 x86_64 with nine visible CPUs, Python 3.12.16 and Mesa llvmpipe software OpenGL. Scheduling, power and shader cache state were uncontrolled. Linux private resident memory is a proxy for Windows counters.

| Benchmark | Linux result | Planning goal |
|---|---|---|
| B01 core | 1,667,760 bytes | ≤ 25 MiB |
| B02 after 30 seconds idle | 2.43 MiB private resident, 3.19 MiB RSS | ≤ 80 MiB private working set |
| B03 startup through discovery | 10.19 ms p95, 30 launches | ≤ 750 ms |
| B04 transform among 1,000 nodes | 0.104 ms p95 | ≤ 15 ms |
| B05 add 1,000 linked copies | 8.42 ms p95 | ≤ 200 ms |
| B06 export 100,000 triangles | 10.82 ms p95 | ≤ 1,500 ms |
| B07 edit through 960 × 540 preview | 46.24 ms p95 | ≤ 150 ms |
| B08 start worker through first image | 241.18 ms p95 | ≤ 3,000 ms |
| B09 another 10,000 edits | +5.93 MiB private resident | ≤ 10 MiB private bytes growth |

B04–07 used 100 timed trials after warmup. B06 wrote 2,855,316 bytes. A separate validator process took 273 ms. B07 and B08 used Courtyard, n583 and the original studio preset. B08 measured 30 fresh workers after the first 380 ms call. The previous release measured 49.47 ms B07 p95 and 2.36 MiB idle private resident. These runs cannot establish a general speedup. Veranda profile and finish changes measured 0.903 and 0.104 ms p95. The offscreen Courtyard orbit check measured 15.30 ms p95 in the default mode. Picking and return to the named camera also passed with lighting active. The developer screenshot uses the debug UI. Production snapshots use the release build.

## B10 · optional Blender worker

Official Blender 4.3.2, Cycles CPU, AgX Medium High Contrast, exposure zero, denoising and seed 41. SurfaceBoard uses three diffuse bounces and Solstice uses four. Each row is one job. The first child observation and Blender-only peak RSS use polling. VRAM is unmeasured. See evidence/studio for reports.

| Job | Stage | Child seen | Convert | Blender output | Total | Peak RSS |
|---|---|---|---|---|---|---|
| Board 1200 × 675, 16 samples | 8 ms | 42 ms | 563 ms | 13.31 s | 14.47 s | 1,058 MiB |
| Glass 496 × 336, 16 samples | 11 ms | 43 ms | 255 ms | 9.52 s | 10.44 s | 712 MiB |
| Same crop, 32 samples | 19 ms | 42 ms | 389 ms | 16.03 s | 17.03 s | 712 MiB |
| Solstice 2400 × 1260, 16 samples | 14 ms | 41 ms | 544 ms | 82.94 s | 84.02 s | 2,791 MiB |

The board and villa editable exports took 1.39 s and 1.07 s respectively. Moved copies reopened with their 14 and 12 packed surface maps plus a packed world environment in each. Both original GLBs were revalidated and imported in Blender. They retain authored surfaces and lights. Environment and screen effects belong to the look. The viewport shows a brighter pool highlight and simpler window reflections than Cycles. A human visual review and the Windows hardware checks remain open.
