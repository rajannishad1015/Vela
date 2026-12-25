# Vela 0.7.0 · Phase 7 materials preview

## Textured villa

Solstice starts at revision 4 with 685 nodes, 657 visible objects, 82,220 triangles, 15 draw batches and four lights. Camera n583 uses dusk at 960 × 540. The first snapshot transferred 158 geometry resources and 12 maps. These maps occupy 768 KiB of decoded base-level RGBA data, excluding mipmaps, framebuffers and driver allocations.

The benchmark alternated the cedar UV offset. Each series used five warmups and 100 timed changes. Every warm frame changed visibly, updated a single material, sent zero geometry and zero maps and performed zero texture uploads. The edit-only series ran with the viewer closed. The snapshot series includes the edit, rendering, JPEG response, local stdio transport and base64 decoding. Automatic recovery was disabled.

| Run | Edit median / p95 | First image | Warm median / p95 | Warm maximum |
|---|---|---|---|---|
| Initial | 0.159 / 0.307 ms | 201 ms | 71.83 / 107.56 ms | 157.64 ms |
| Repeat with memory reporting | 0.245 / 0.317 ms | 572 ms | 71.05 / 102.48 ms | 144.42 ms |

Both runs met the 150 ms p95 preview goal on this host. Individual frames can take longer. Peak resident memory on the repeat was 6.84 MiB for the server and 119.94 MiB for the separate software graphics worker. See evidence/surface-Linux.json and evidence/first in the source package. These are snapshot timings. Hardware frame rate and VRAM are unmeasured.

## Core and viewport

Locked release builds used Rust 1.90 and SDL2 2.32.10 for MinGW. The core now links the PNG codec already pinned for the viewer. The unsigned Windows x64 core grew from 1,235,968 to 1,523,712 bytes. The optional viewer and DLL add 3,361,792 and 1,785,344 bytes respectively. Windows checks covered cross-compilation, PE architecture and packaging. See [platform acceptance](ACCEPTANCE.md).

The test host ran Linux 6.18.64 x86_64 with nine visible CPUs, Python 3.12.16 and Mesa llvmpipe software OpenGL. CPU scheduling, power and the default driver shader cache were uncontrolled. The Linux memory metrics are proxies for the Windows counters. The files in evidence record release hashes and raw samples.

| Benchmark | Linux result | Planning target |
|---|---|---|
| B01 core | 1,603,832 bytes | ≤ 25 MiB |
| B02 after 30 seconds idle | 2.36 MiB private resident, 3.12 MiB RSS | ≤ 80 MiB private working set |
| B03 startup through discovery | 8.11 ms p95, 30 launches | ≤ 750 ms |
| B04 transform among 1,000 nodes | 0.081 ms p95 | ≤ 15 ms |
| B05 add 1,000 linked copies | 8.40 ms p95 | ≤ 200 ms |
| B06 export 100,000 triangles | 16.46 and 9.89 ms p95 | ≤ 1,500 ms |
| B07 edit through 960 × 540 preview | 49.47 ms p95 | ≤ 150 ms |
| B08 fresh worker through first image | 395.73 ms p95 | ≤ 3,000 ms |
| B09 another 10,000 edits | +5.92 MiB private resident | ≤ 10 MiB private bytes growth |

B04–07 used 100 timed trials after warmup. B06 wrote 2,855,316 bytes. A separate validator process took 248 ms including startup. B07 and B08 used the original Courtyard project, n583 and the studio preset. B08 measured 30 fresh workers after a 277 ms first call. In 0.6, Linux private idle memory was 1.96 MiB and B07 measured 95.78 and 41.29 ms p95. These data do not establish a general speedup. Veranda profile and finish changes measured 0.444 ms and 0.139 ms p95. Two offscreen orbit checks measured 40.58 and 47.98 ms p95 with peaks of 229 and 119 ms. The first overlapped other work. Both passed selection and movement checks. Native hardware tests remain important.

## B10 · optional Studio worker

Official Blender 4.3.2, Cycles CPU, AgX, exposure zero, denoising and seed 41. Each row is one job. The first observation of the child and Blender-only peak RSS use process polling. Full reports include the render settings and source hashes.

| Job | Stage | Child seen | Convert | Blender output | Total | Peak RSS |
|---|---|---|---|---|---|---|
| Board 1200 × 675, 16 samples | 5 ms | 41 ms | 622 ms | 10.53 s | 11.69 s | 995 MiB |
| Glass 496 × 336, 16 samples | 4 ms | 42 ms | 315 ms | 13.60 s | 14.50 s | 710 MiB |
| Same crop, 32 samples | 20 ms | 46 ms | 670 ms | 23.65 s | 25.44 s | 709 MiB |
| Solstice 2400 × 1260, 16 samples | 6 ms | 41 ms | 344 ms | 101.18 s | 102.08 s | 2,791 MiB |

The two crops preserve the upper glass framing and cedar pattern with small changes in denoised shading. The material board shows stronger stripe magnification in Cycles than the fast preview. Reflections and internal refraction differ. The two editable exports took about 1.15 s each. Both reopened after relocation with all 14 and 12 maps packed respectively. The villa retained 667 scene objects, 158 mesh resources, six lights and four profile recipes. Both GLBs had zero validator errors or warnings. Independent Blender import verified the maps, transmission and IOR. See [materials](SURFACES.md) and [Studio](STUDIO.md) for limits.
