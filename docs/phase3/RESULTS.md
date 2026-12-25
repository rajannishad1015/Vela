# Vela 0.3.0 · Phase 3 visual beta

An isolated OpenGL 3.3 worker now supplies a local viewport and encoded previews. The Windows x64 core executable is 1,053,696 bytes. The viewer is 3,234,816 bytes and its SDL2 DLL is 1,785,344 bytes. Together the three files use 5.79 MiB before compression. The core imports no graphics libraries. Binaries are unsigned. The Windows build was cross-compiled and its imports checked. Native installation, Codex registration, GPU drivers, path protections and timing on Windows still require a Windows test.

## Measurement record

The release build used Rust 1.90, the included Cargo.lock and thin LTO. Linux 6.18.64 x86_64 exposed nine logical CPUs. The client used Python 3.12.16. The graphics tests used Mesa llvmpipe with LLVM 19.1.7 and SDL offscreen. This is CPU software rasterization. Physical GPU performance, display latency, VRAM, power profile and reference-machine results are unknown. Source and binary hashes are included in the archive. No Git revision was available.

| Test | Measured outcome | Planning target |
|---|---|---|
| B01 Linux core | 1,115,176 bytes | ≤ 25 MiB |
| B02 Linux core after 30 s | 1.80 MiB private resident, 2.55 MiB RSS | ≤ 80 MiB Windows private working set |
| B03 startup through discovery | 5.67 ms p95, 30 launches | ≤ 750 ms |
| B04 one transform, 1,000 nodes | 0.106 ms p95 | ≤ 15 ms |
| B05 add 1,000 linked copies | 6.25 ms p95 | ≤ 200 ms |
| B06 export 100,000 triangles | 12.61 ms p95 | ≤ 1,500 ms |
| B07 edit through image receipt | 29.72 ms median, 62.60 ms p95, 147.13 ms max | ≤ 150 ms p95 |
| B08 fresh worker through image receipt | 118.33 ms median, 193.40 ms p95, 214.13 ms max | ≤ 3,000 ms p95 |
| B09 10,000 more edits | +5.91 MiB private resident | ≤ 10 MiB private bytes growth |

B02 and B09 use Linux memory counters. The Windows counters remain unmeasured. The linked fixture uses the existing unit box. B06 uses four parametric spheres with normals, material assignments and UVs. The included evidence contains raw benchmark, stress and view JSON files. Timed runs completed with zero failures. Background host activity was uncontrolled.

B07 used five warmups and 100 measured changes to mullion n65 with the camera fixed at n583. Each edit sent one changed node with zero geometry resources on the next request. Timing includes the committed transform, a 960 × 540 studio snapshot, JPEG encoding, stdio, JSON parsing and base64 decoding. The test checked that the received image changed. Peak resident counters were 3,488 KiB for the core and 88,052 KiB for the active software worker. The worker includes the driver and can be closed independently.

B08 started with a running core and the worker absent. The initial observation took 234.92 ms. Thirty subsequent fresh worker launches used the default driver cache after previous runs. Cache contents were unverified. No reboot or forced shader-cache flush was performed.

The orbit test measured 100 redraws after five warmups. The median was 19.14 ms, p95 was 26.05 ms and the maximum was 113.43 ms. This covers camera changes, the 960 × 540 scene, 1240 × 760 UI and GL completion in a hidden window. It excludes input delivery, display presentation and image encoding. The timings do not establish displayed FPS.

## What changed and what remains

- F01–F09 retain schema 1, guarded generation saves, history and GLB export. Native tests, MCP SDK discovery, atomic edits, file fault checks and byte-identical Orbit re-export passed. Four existing GLBs passed glTF validation without errors or warnings. Blender 4.3.2 imported the regression fixtures. Blender was only used for independent validation.
- F10 adds vela_preview, an event-driven window, named cameras, selection by ID or click, composition guides, a pinned half-frame comparison and crops. A transform changed the rendered frame. Undo recovered the original PNG bytes. Tests covered project switches, deletion, invalid arguments, path traversal, output collisions, missing worker, forced driver failure, process termination and restart. The SDK received both JPEG and PNG.
- The worker caches geometry buffers by topology and mesh identity, uploads changed instance batches, and reuses shadows during orbit. A scene change still recomputes world transforms, bounds and batch membership on the CPU. Worker updates are synchronous. A large or stalled render may delay a call up to the timeout. No continuous redraw is scheduled while idle.
- F12 and F13 are partial. Swatches.vela has twelve finishes. Preview supports metallic, roughness, one directional shadow map, up to four point lights and material tags glass and emissive. Transparency is approximate, with no sorting or refraction. Tags do not add equivalent GLB extensions. Shared resources work within a project. Texture slots, normal maps, asset streaming, proxy replacement and a general modifier stack remain open.
- F15 has an editable villa with 584 nodes, 562 drawable objects, 9,320 displayed triangles, four lights, three color batches, two opaque shadow batches and zero input texture bytes. The linked four-bay resize test changes the opening to 9.8 m while preserving frame section, glass thickness and material IDs. The procedure is an example in tests/view_check.py. F16 adds three saved views of one lamp in OrbitStudio.vela.
- The villa is a modeling study. The clay and dusk captures show the cantilever, stair, four upper bays, slit window and court. The roof shape, pool corner and crop differ from the supplied photograph. Furniture, glazing and lighting are simplified. Fine edges show aliasing. The 16:9 view has no calibrated reference overlay or measured landmark pass. Owner acceptance of the clay model remains open.

## Handoff

The server changes are in src/preview.rs, src/main.rs, src/schema.rs and src/lib.rs. Worker code and shaders live under modules/preview. Example builders, performance scripts and regression checks are under tests. The archive retains planning documents and earlier results separately. See [the tool guide](TOOLS.md) for operations. Next review should cover a physical GPU, native Windows and camera alignment. Phase 4 and the Blender bridge remain outside this build.
