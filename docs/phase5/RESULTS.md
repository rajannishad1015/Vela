# Vela 0.5.0 release candidate · measured results

Rust 1.90, locked dependencies, optimized workspace builds. Linux 6.18.64 x86_64 exposed nine CPUs. Python 3.12.16 measured local stdio. Mesa llvmpipe used LLVM 19.1.7. Scheduling, power and shader caches were uncontrolled. Native Windows and physical GPU checks remain open. See [acceptance](ACCEPTANCE.md).

The unsigned Windows x64 core is 1,188,864 bytes, up 25,088 bytes from 0.4. The optional viewer adds 3,235,328 bytes and SDL2 2.32.10 adds 1,785,344 bytes. The Windows artifacts were built with MinGW and inspected as PE x64. Blender is separate. No new Cargo dependency was introduced.

| Benchmark | Linux result | Target |
|---|---|---|
| B01 core | 1,256,536 bytes | ≤ 25 MiB |
| B02 idle after 30 seconds | 1.95 MiB private resident, 2.71 MiB RSS | ≤ 80 MiB Windows private working set |
| B03 launch through discovery | 15.01 ms p95, 30 samples | ≤ 750 ms |
| B04 one transform among 1,000 nodes | 0.138 ms p95 | ≤ 15 ms |
| B05 add 1,000 linked copies | 5.63 ms p95 | ≤ 200 ms |
| B06 export 100,000 triangles | 10.23 ms p95 | ≤ 1,500 ms |
| B07 warm edit through encoded preview | 34.20 ms median, 48.89 ms p95 | ≤ 150 ms |
| B08 fresh worker | 137.71 ms median, 345.48 ms p95 | ≤ 3,000 ms |
| B09 another 10,000 edits after history saturation | +5.91 MiB private resident | ≤ 10 MiB Windows private bytes growth |

Linux private resident counters approximate Windows metrics. B04–07 report 100 timed trials following warmups. B08 used 30 fresh worker starts with ordinary driver caching. The first observed request was 324 ms. B07 and B08 used 960 × 540, camera n583 and the 584-node Courtyard project. Observed process peaks in that test were 3,696 KiB for the core and 88,132 KiB for the separate viewer. Automatic checkpointing was off. The timings exclude independent GLB validation.

## Orbit and picking

Three alternating pairs used the same candidate, offscreen driver, 1240 × 760 UI, five warmups, 100 timed redraws per run and GL completion. Each pair ran full resolution first. Results include the UI. Adaptive motion uses 640 × 360 during drag and returns to 960 × 540 at rest. The quiet interval and final redraw are outside the drag timings.

| Pair | Full median / p95 in ms | Adaptive median / p95 in ms |
|---|---|---|
| 1 | 18.26 / 46.12 | 10.86 / 15.11 |
| 2 | 16.45 / 22.19 | 11.42 / 14.86 |
| 3 | 16.51 / 24.02 | 13.66 / 31.04 |

Median drag time fell in each pair. Tail latency varied and worsened in the last pair. Separate development runs overlapping builds reached 57 ms p95. No physical GPU frame rate is established. Set VELA_FULL_RES=1 to compare. Raw paired, development and prior 0.4 baseline logs are under evidence in the source distribution.

## B10 · Studio

One new run per job. Official Blender 4.3.2, fixed adapter 0.4.0, Cycles CPU, 8 samples, seed 41, denoise, exposure zero. Process appearance uses polling and is approximate. RSS refers to the Blender child. VRAM was unavailable.

| Terrace job | Stage | Process seen | Convert | Output | Client total | Peak RSS |
|---|---|---|---|---|---|---|
| 256 × 180 crop | 2.89 ms | 42 ms | 635 ms | 3.23 s | 4.41 s | 746 MiB |
| 1280 × 672 still | 3.06 ms | 41 ms | 667 ms | 13.82 s | 14.99 s | 1,156 MiB |

Editable Terrace and Aster exports took 1.24 s and 0.82 s respectively. Relocation preserved 663 and 57 scene objects, 154 and 46 unique mesh resources and 6 and 4 lights. Live edits during rendering, cancellation, timeout, missing Blender, client disconnect and name collisions passed integration tests. The optional Studio archive contains these two .blend files, the still, crop and reports. The new still is a lower-sample release check. Prior full-size 0.4 run numbers are stored under docs/phase4 in the source archive.
