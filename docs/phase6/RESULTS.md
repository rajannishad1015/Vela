# Vela 0.6.0 · Phase 6 modeling preview

## New workflow

The 685-node Veranda project tests the cost of changing a mirrored screen and its finish. Tests used release binaries over local MCP stdio with rendering and automatic checkpoints off. Each workload used five warmups then 100 measured edits. The targets below apply to this example. Raw values and fingerprints are in evidence/profile-Linux.json.

| Workload | Median | p95 | Target p95 |
|---|---:|---:|---:|
| Change extrusion height on 48 fins | 0.465 ms | 0.951 ms | 5 ms |
| Change roughness of a shared finish | 0.062 ms | 0.216 ms | 1 ms |

A separate rendered test changed the fin count on n682, then updated the shared material. The viewer received one changed geometry followed by zero. Undo restored both earlier images pixel for pixel. Reloading a checkpoint restored the recipe, linked edits and local differences. Tests also cover invalid outlines, offset collapse, winding after reflection, face normals, shell volume and atomic failure.

## Core and viewport

Optimized locked builds used Rust 1.90, MinGW and SDL2 2.32.10. The unsigned Windows x64 core is 1,235,968 bytes, up 47,104 from 0.5. The optional viewer and DLL add 3,244,544 and 1,785,344 bytes. No new Cargo dependency was added. Only architecture, archive integrity and launcher contents were checked for Windows. The remaining platform checks are in [acceptance](ACCEPTANCE.md).

Linux 6.18.64 x86_64 exposed nine CPUs. Python 3.12.16 measured the requests including serialization, pipes and decoding. The OpenGL renderer was Mesa llvmpipe. This is software rendering. Power, scheduling and driver caches were uncontrolled.

| Benchmark | Linux result | Planning target |
|---|---|---|
| B01 core | 1,306,376 bytes | ≤ 25 MiB |
| B02 after 30 s idle | 1.96 MiB private resident, 2.71 MiB RSS | ≤ 80 MiB private working set |
| B03 startup through discovery | 6.69 ms p95, 30 launches | ≤ 750 ms |
| B04 one transform among 1,000 nodes | 0.283 ms p95 | ≤ 15 ms |
| B05 add 1,000 linked copies | 12.75 ms p95 | ≤ 200 ms |
| B06 export 100,000 triangles | 19.47 ms p95 | ≤ 1,500 ms |
| B07 warm edit through 960 × 540 preview | 95.78 and 41.29 ms p95 | ≤ 150 ms |
| B08 start worker through first image | 487.88 and 260.44 ms p95 | ≤ 3,000 ms |
| B09 10,000 more edits | +5.93 MiB private resident | ≤ 10 MiB private bytes growth |

Linux memory metrics are proxies for the Windows counters. B04–07 used 100 timed trials after warmup and B08 used 30 fresh workers per run. B06 excludes external validation. B07 and B08 used the 584-node Courtyard project at n583. The first run was slower than 0.5's 48.89 ms warm preview p95. A repeat after workspace restart used the same binary, worker, lockfile and fixture hashes. Medians were 57.11 and 32.81 ms. First unprimed requests measured 390 and 731 ms. The two runs do not establish a speedup. Both logs are included in evidence. The 0.5 drag measurements are historical. Hardware GPU latency and VRAM remain unmeasured.

## B10 · optional Studio worker

Blender 4.3.2, Cycles CPU, denoising, seed 41, exposure zero. Terrace used eight samples and Veranda used twelve. These are single-run checks. Appearance of the child is sampled by polling. Peak RSS is the Blender process only.

| Job | Stage | Process seen | Convert | Blender output | Client total | Peak RSS |
|---|---|---|---|---|---|---|
| Terrace crop 256 × 180 | 4 ms | 42 ms | 465 ms | 3.31 s | 4.34 s | 755 MiB |
| Terrace 1280 × 672 | 7 ms | 42 ms | 375 ms | 16.02 s | 16.98 s | 1,155 MiB |
| Veranda 1600 × 840 | 4 ms | 46 ms | 512 ms | 41.76 s | 42.93 s | 1,537 MiB |

The Veranda .blend took 1.46 s. A moved copy reopened with 667 scene objects, 158 mesh resources, six lights and the original camera. All four profiles retained their face normals, UV layers and recipe metadata. The independent Blender GLB import checked the cedar screen and gallery frame. The Khronos validator found zero errors and zero warnings. Aster and Terrace also passed relocation. See [editable profiles](PROFILES.md) for conversion limitations.
