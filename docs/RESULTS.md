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
