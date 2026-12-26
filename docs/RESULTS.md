# Vela 0.28.0 · Geometry Nodes

26 December 2026. Shared Linux x64 host, nine visible CPUs. The Windows x64 core is 3,158,016 bytes, up 103,424 bytes. The viewport is 5,018,624 bytes, up 113,152 bytes. No new runtime dependencies. The Linux MCP executable measured 3,286,624 bytes and private resident memory after 30 seconds idle was 2,260,992 bytes.

| Local workload | Median | p95 |
|---|---:|---:|
| Five nodes twisting 18 box instances, 100 MCP commits | 0.245 ms | 0.496 ms |
| Replace Array count after bevel, 100 MCP commits | 0.346 ms | 1.247 ms |
| B03 warm discovery, 30 launches | 9.09 ms | 24.24 ms |
| B04 transform among 1,000 nodes, 100 commits | 0.100 ms | 0.201 ms |
| B05 create 1,000 instances, 100 commits | 4.80 ms | 11.31 ms |
| B07 warm 960 × 540 preview including transfer, 100 samples | 32.11 ms | 119.50 ms |
| B08 first preview, 30 launches | 309.76 ms | 627.97 ms |

The first two tests include synchronous stdio and five warmups. They exclude drawing. B06 export p95 was 21.87 ms. Mesa llvmpipe used the default driver cache. B07 tail latency rose from the previous run's 52.38 ms. These shared-host runs vary with load. Windows was cross-compiled. Native Windows and physical GPU tests remain open.

22 Rust tests and eight offscreen tests passed. The preview sent 45 meshes initially, one after changing the angle and one after undo. Restored pixels matched exactly. All 33 project fixtures spanning schemas 1–18 reopened. Blender 4.3.2 verified the repeated parts of Helix. The GLB validator reported zero errors or warnings. The 240 × 144 CPU Cala frame matched 0.27 byte for byte. Two lighting projects survived relocation. With optional Blender Studio denoising off, the four-sample 128 × 128 crop took 4.56 s and the 480 × 320 frame took 4.01 s. See evidence/phase28 in the source distribution. Earlier results follow.

# Vela 0.27.0 · Modifier stack

26 December 2026. Linux x64 on a shared host. Locked Rust dependencies remain unchanged. The Windows x64 MCP executable grew by 39,936 bytes to 3,054,592 bytes and the viewport by 82,944 bytes to 4,905,472 bytes. Windows binaries are cross-built. Physical GPU and native Windows verification remain open.

| Local workload | Median | p95 |
|---|---:|---:|
| Replace Array count between 8 and 9 after a bevel, 100 commits | 0.266 ms | 0.476 ms |
| B03 warm discovery, 30 launches | 17.48 ms | 54.04 ms |
| B04 transform among 1,000 nodes, 100 commits | 0.058 ms | 0.215 ms |
| B05 create 1,000 instances, 100 commits | 4.88 ms | 8.53 ms |
| B07 warm 960 × 540 preview including transfer, 100 samples | 32.55 ms | 52.38 ms |
| B08 first preview, 30 launches | 288.25 ms | 630.09 ms |

The small edit test uses synchronous MCP stdio after five warmups. The Linux core measured 3,179,696 bytes on disk and 4,026,368 bytes private resident after 30 seconds idle. B06 export p95 was 30.02 ms. The viewport used Mesa software OpenGL with the default driver cache. Timings include shared host contention and do not predict physical GPU frame rates.

21 Rust tests and seven offscreen tests passed. The 35-mesh Finch scene sent one mesh after the grille edit and restored the same pixels on undo. Blender 4.3.2 verified repeated pieces and the GLB validator reported zero errors and warnings. A 240 × 144 fixed CPU frame of Cala matched 0.26 byte for byte. The optional Blender Studio denoised Finch render failed on this host. With denoising off, the 128 × 128 crop took 3.66 s and the 480 × 320 image took 4.34 s end to end at four samples. Peak process RSS was about 254 MB. Both lighting projects passed relocation after export with their specified lighting. See evidence/phase27 in the source distribution. Older figures follow.

# Vela 0.26.0 · Advanced mesh editing

Linux x64, 26 December 2026. The release MCP process applied 100 changes to a two-face extrusion on a cube with a knife cut and inset. After five warmups, the median round trip through Python and stdio was 0.139 ms and p95 was 0.310 ms in a separate run. With concurrent software compute rendering the median was 0.454 ms and p95 was 7.685 ms. These are small-model edit timings. They do not measure viewport FPS or Windows performance.

The Windows MCP binary grew from 2,935,296 to 3,014,656 bytes. The Windows viewport grew from 4,772,352 to 4,822,528 bytes. The dependency set is unchanged. No additional worker is required for editing.

21 Rust tests and six offscreen viewport tests passed. The GLB validator reported zero errors and warnings. Blender 4.3.2 imported 50 meshes and checked volume and manifold edges on nine keycaps. A 240 × 144 Cala CPU frame at 16 fixed samples with physical sky and water matched the 0.25.0 PNG byte for byte. OpenGL tests used Mesa llvmpipe. Windows executables are cross-built. Native Windows and physical GPU tests remain open.

See evidence/phase26 in the source package for hashes, tests, timings and the render. The results below are historical.

# Vela 0.25.0 · Outdoor rendering

25 December 2026. Native Linux x64 tests on a shared host with 9 available CPUs. The unchanged 0.21.0 MCP and viewport stay separate from the 0.25.0 rendering worker. No new crate, external rendering service or graphics runtime was added. The full Windows x64 renderer is 1,872,384 bytes and the standalone CPU worker is 1,770,496 bytes. Both Windows artifacts are unsigned cross-builds.

## Performance

Each timing starts before launching a worker and includes project loading and PNG output. See [outdoor settings](RENDER.md). Measurements use 480 × 288, six bounces, adaptive sampling capped at 32 and clean filtering.

| CPU scene | Worker | Runs | Median seconds |
|---|---|---:|---:|
| Aurelia studio | 0.24 full | 4 | 3.685 |
| Aurelia studio | 0.25 full | 4 | 4.284 |
| Cala daylight | 0.25 CPU-only | 3 | 2.675 |

The old and new Aurelia outputs have identical hashes and path counts. Studio jobs use a specialized CPU loop with the outdoor branches compiled out. A preliminary build used one shared loop and measured 4.64 s against 3.96 s for 0.24. Shared-host load varied between runs. Treat these small samples as regression checks, not hardware predictions. Individual final timings and hashes are in evidence/phase25/pair.json and timing.json in the source package.

Cala has 8,770 triangles, sky lighting, direct sun, water, projected caustics and grading. Three identical PNGs took 2.7101, 2.6749, 2.6137 s. The worker traced 1,666,180 of 4,423,680 possible paths and the peak child resident set was 15,744 KiB. The preview in this package is a separate 960 × 576 Fine image.

## Correctness

All 20 ordinary Rust tests, six release graphics checks and nine CPU-only renderer tests passed. Tests check water flux, sky extinction, optional allocations, invalid selection and paths, unavailable graphics, grade controls, focus changes and protected output. Built-in and file-based Twilight produced identical PNGs. At 137 × 81 with a 14-path cap, the CPU and Mesa llvmpipe mean absolute RGB differences, on a scale of 0–255, were as follows.

| Test | Mean absolute difference |
|---|---:|
| pool | 0.00964 |
| caustics | 0.01964 |
| HDR | 0.00273 |
| lens | 0.00808 |

The OpenGL checks used software rasterization and compute. Separate Blender 4.3.2 checks covered lighting jobs and relocation of SurfaceBoard and Solstice. The packaged Cala examples were rendered by Vela. Native Windows launch and physical GPU performance remain unverified. Water is a planar approximation for a shallow pool. The atmospheric model uses single scattering.

# Vela 0.24.0 · Surface detail and reflections

25 December 2026. The renderer remains an optional worker. CPU and OpenGL share the atlas, tangent basis rules, direct GGX lighting model and packed filter guides. No dependency was added. The full Windows renderer is 1,756,672 bytes, up 14,336 bytes. The separate CPU-only executable is 1,657,856 bytes and imports only Windows system DLLs. The MCP core and viewport retain their original 0.21.0 binaries.

## Same-scene CPU comparison

Aurelia, 58,254 triangles and three lights, Linux x64 with nine visible CPUs. Elapsed time includes project loading and PNG output. Both builds rendered with six bounces, a 68 cm light radius, adaptive sampling capped at 32 and clean filtering. The host was shared. Each configuration produced identical PNG hashes on repeat runs.

| Resolution | 0.23 median | 0.24 median | Runs per version |
|---|---:|---:|---:|
| 480 × 288 | 3.130 s | 3.286 s | 4 |
| 256 × 152 | 0.979 s | 1.127 s | 3 |

At 480 × 288, 0.24 took about 5% longer with 0.26% more paths. At 256 × 152, it took 15% longer. The small runs are more sensitive to scheduling. The 0.24 fixed 32 setting took 2.340 s at 256 × 152. The 1120 × 672 Fine still used 23.04 paths per pixel on average and completed in 30.20 s. The 960 × 576 CPU-only SurfaceBoard Fine render completed in 7.88 s.

## Detail check

At 256 × 152, tests/detail_bench_render.py averages 45 luminance values per column in the teal vessel, x 83–130 and y 55–99 inclusive. Mean absolute change between adjacent column averages measures the visibility of the vertical ridges. Each worker is compared to its own unfiltered 128-path reference to account for shading differences.

| Adaptive output | Ridge contrast | Reference contrast | Profile correlation | Whole-frame RGB MAE |
|---|---:|---:|---:|---:|
| 0.23 | 2.03 | 13.35 | 0.59 | 9.20 |
| 0.24 | 7.38 | 13.41 | 0.80 | 7.84 |

The contrast and error units are channel levels on a 0–255 scale. The profiles cover one crop. Noise can inflate contrast and the references share samples with the outputs. Fine grain remains visible on glass. The results are specific to the scene and host. Timings and hashes are in evidence/phase24/timing.json and pair.json in the source package. Reproduce the additional resolution with python tests/render_pair.py OLD_RENDERER NEW_RENDERER. To build a local comparison run python tools/compare_render.py evidence/Aurelia23.png evidence/Aurelia24.png compare.html.

## Verification

At six paths per pixel and 128 × 76, filtering reduced RGB error from 19.90 to 10.02 against the worker’s own 96-path raw reference. Software OpenGL on Mesa llvmpipe matched CPU path totals at 97 × 55 for both adaptive and fine. The mean absolute channel differences were below 0.002. Normal-only inputs with transformed UVs changed the image. Setting strength to zero matched removing the maps.

All 17 ordinary Rust tests and six separate release graphics tests passed. All six worker tests also passed with compute disabled. The unsigned x64 Windows executables are cross-builds. Native Windows startup and physical GPU measurements remain open. See [settings and limitations](RENDER.md).

# Vela 0.23.0 · Phase 23 results

25 December 2026. Aurelia, 58,254 triangles and three lights, CPU on a shared Linux x64 host. Each process loaded the project and wrote a clean 256 × 152 PNG with six bounces, a 68 cm light radius and a 32-path cap. The table reports the median wall time of three interleaved runs for each configuration. Each mode produced byte-identical files across its runs.

| Worker and mode | Median seconds | Paths | Mean absolute RGB error out of 255 |
|---|---:|---:|---:|
| 0.22 fixed | 4.613 | 1,245,184 | 7.57 |
| 0.23 fixed | 3.052 | 1,245,184 | 7.84 |
| 0.23 adaptive | 1.436 | 530,508 | 9.43 |
| 0.23 fine | 1.777 | 775,532 | 8.93 |

The adaptive run used 57.4% fewer paths. At this size the fluted surface can lose detail. Fixed sampling improves consistency on narrow features. The reference is a raw 192-path image from 0.22 and shares its first 32 samples with the baseline. It contains noise and favors the baseline. This small test does not predict performance on other scenes or hardware. The Windows Fine launcher uses a larger 96-path cap. The Linux source archive includes the timings and hashes in evidence/phase23/timing.json. See [render settings](RENDER.md).

## Validation

At 128 × 76, filtering six samples reduced error from 20.21 to 11.61 against a raw 96-sample 0.23 reference. At 97 × 55 with a 31-path cap, CPU and Mesa llvmpipe compute both traced 72,545 adaptive paths and 105,594 fine paths. RGB mean absolute difference stayed below 0.002 for each policy. This tests the shader using a software driver. The physical GPU and native Windows launcher remain untested.

All 14 ordinary workspace tests and six separate release graphics checks passed. The CPU-only worker passed all three renderer unit tests with compute disabled. Checks include nearest and shadow intersections, adaptive stopping, deterministic replay, partial bands, unavailable graphics and protected output. MCP and viewport binaries retain version 0.21.0. The full Windows renderer is 1,742,336 bytes. The CPU-only renderer is 1,645,568 bytes and imports only Windows system DLLs. Both Windows builds are unsigned cross-compilations.

# Vela 0.22.0 · Native renderer results

25 December 2026. The [renderer](RENDER.md) is a separate Rust executable. Windows x64 adds 1,732,096 bytes for vela-render.exe. The existing Windows core is 2,935,296 bytes. SDL2 is shared with the viewer. Only a local workspace member was added to Cargo.lock. The preserved 0.21 binaries retain their original version strings.

## CPU measurements

Linux x64 with nine visible CPUs. The 58,254-triangle Aurelia scene has two fluted vessels, metallic caps, glass spheres and three lights. On the packaged Linux renderer with the video driver explicitly unavailable, three 480 × 288 drafts at six samples and four bounces took 2.57, 2.09 and 2.80 seconds end to end. The peak child resident set was 18,444 KiB. All three files had identical hashes. Three concurrent-load trials took 4.98–5.45 seconds.

The 1120 × 672 CPU image at 96 samples and six bounces took 229.01 seconds during overlapping builds and tests. This image used the CPU implementation before the GL backend was linked. Fine gold and glass highlights retain visible grain. Draft timings cannot be extrapolated to a particular Windows PC.

## Correctness and performance

- At 128 × 76, six samples and five bounces, raw mean absolute RGB error against a 96-sample raw reference was 21.40 out of 255. Filtering reduced this to 12.82. This is one scene and the sample sets overlap.
- Software OpenGL 4.3 compute and CPU results differed by less than 0.001 mean absolute channel value on both Aurelia and SurfaceBoard. This exercises the shader. Physical GPU performance, Windows startup and driver behavior remain unverified. Windows is an unsigned cross-build.
- CPU replay and unavailable-driver fallback matched exactly. The tests check output protection, path and work bounds, single versus multiple bounces, baked physics geometry and mapped materials. Eleven ordinary Rust tests and six separate release GL checks passed.
- Under concurrent work, Courtyard B07 reached 243.60 ms p95, above the 150 ms target. The repeat reached 73.81 ms. B08 reached 539.03 ms on repeat. Concurrent Solstice material and lighting updates reached 551.40 and 611.44 ms p95. These software-rendered preview measurements are separate from final rendering.
- Source archives include the trial logs under evidence/phase22. The following section records the original measurements for the unchanged core and viewer.

# Vela 0.21.0 · Phase 21 results

25 December 2026. [Cascade](PHYSICS.md) exercises five dynamic spheres, three spinning boxes, nine fixed bodies, 399 fabric vertices and a seeded fountain. The recipe occupies 16,629 bytes. The solver runs in Rust on the CPU. Cargo.lock changes only the two workspace versions. There are nine MCP tools and graphics remain optional.

## Simulation timings

| Work per output frame | Median ms | p95 ms | Maximum ms |
|---|---:|---:|---:|
| Four fixed simulation steps | 1.382 | 2.024 | 4.354 |
| Prepare snapshot geometry | 0.052 | 0.160 | 0.363 |
| MCP snapshot through received image | 65.667 | 113.349 | 283.675 |

After initialization and five warmups, each row covers 100 sequential advances from frame 7 through 106. The release example measures simulation and geometry separately in memory. The last row is an independent 960 × 540 run through local stdio, simulation, the OpenGL worker, image encoding and receipt by the Python client. These times overlap in scope. The preview uses llvmpipe software rendering and exceeds the 33.33 ms budget for 30 fps. The demo uses 150 offline frames. Native GPU frame rate remains unmeasured.

The source archive stores samples and executable and fixture hashes in evidence/physics-Linux.json. Run cargo build --release --locked --example physics_step after the workspace build, then python tests/physics_bench.py. See [packaging](PACKAGING.md) for additional checks.

## Regression measurements

| Check | Observed |
|---|---:|
| B01 Windows x64 core | 2,935,296 bytes |
| Optional Windows viewer | 4,772,352 bytes plus SDL2 |
| B02 Linux idle core private resident at 30 s | 2,093,056 bytes |
| B03 warm discovery p95 | 50.63 ms |
| B04 move one of 1,000 p95 | 0.251 ms |
| B05 1,000 linked copies p95 | 19.43 ms |
| B06 GLB export of 100,000 triangles p95 | 32.99 ms |
| B07 Courtyard edit through image p95 | 90.19 ms |
| B08 first preview p95 | 1,176.05 ms |
| B09 growth over 10,000 more edits | 6,041,600 bytes |
| B10 Atlas Cycles CPU, 960 × 540, 12 samples | 11.39 s |

The Windows core grew by 139,264 bytes over 0.20. Timings and memory come from Linux x64 with nine visible CPUs. Some builds and regression checks ran concurrently. B03 and B08 cover 30 launches each with normal OS and driver cache behavior. B04–B07 use 100 samples. The heavier Solstice lighting scene took 322.79 ms at p95 and 350.97 ms on repeat, exceeding the Courtyard target. A separate full, incremental, incremental, full comparison on Courtyard gave equal frame hashes across all four runs. Median receipt times were 62.52 ms full and 31.84 ms incremental.

## Verification and limits

- Eleven Rust tests and six separate release OpenGL tests passed. The viewport test enters Physics with Cascade, checks feedback and captures the live scene.
- Numerical checks cover free fall, rebounds, opposing spheres, oriented boxes, cloth pins, draping, particle capacity and expiry. Replay after rewind reproduced the particle sample and a separate frame 23 PNG matched after visiting frame 51. The guide's drop example, dry run, invalid edits, undo, redo and project reopen were exercised.
- Khronos validation found zero errors and zero warnings for the 233,488-byte Cascade GLB. Blender 4.3.2 imported the 120-frame rigid bake. Across two bodies at six sample times the largest position difference was under 0.000001 m. Cloth and fountain geometry contained 720 and 2,672 triangles respectively. Only the rigid transforms carry animation.
- Windows executables are unsigned x64 cross-builds. PE and launcher checks do not cover native launch, high-DPI input, hardware pacing or human visual acceptance.
