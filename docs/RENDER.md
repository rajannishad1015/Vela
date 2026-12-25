# Vela 0.22 · Native path tracing

The optional vela-render process reads an existing .vela scene and writes one PNG. It uses the original Rust project reader, world transforms and evaluated geometry. It runs independently of the viewport, Blender and network services. The MCP and viewport executables retain their 0.21 versions. The renderer and distribution are 0.22. No new external Cargo packages are required.

## First render on Windows

Extract the full ZIP to a writable NTFS directory. Keep SDL2.dll next to the executable. Run Check-Vela.cmd, then **Start-Render.cmd**. Select **A** for Aurelia, **C** for CPU, then **1** for Draft. Select **3** for a higher sample count. The launcher saves a new PNG in exports and opens it after success. Choose **C** at the scene prompt for CascadeBaked. Choose **S** for the latest VelaEdit save with a camera. Save a camera before rendering. A missing camera stops the job.

For a low-power system begin with CPU Draft. CPU mode never initializes SDL video or OpenGL. The distributed executable still needs the SDL2 runtime library. Auto mode tries a hidden OpenGL 4.3 context and falls back to CPU on initialization, shader, allocation or readback errors and recognized software drivers. Explicit gpu mode reports errors instead. An abrupt driver or process crash can interrupt the job. Rerun with cpu in that case.

## Command line

From the extracted Linux root with SDL2 installed, run the following command. On Windows substitute .\vela-render.exe for ./bin/vela-render.

```sh
./bin/vela-render exports Aurelia.vela Draft.png cpu 480 288 6 4 clean first 68
./bin/vela-render exports Aurelia.vela Fine.png auto 1120 672 96 6 clean first 68
./bin/vela-render exports CascadeBaked.vela Stage.png cpu 640 360 16 6 clean n41 50
```

The first three arguments are the working directory, input name and new output name. Optional positional arguments follow in the order below. Use plain ASCII file stems including letters, digits, hyphens or underscores. Existing outputs are protected. A filesystem with hard links is required. Stop a long render with Ctrl+C. The process holds no open output during tracing.

| Argument | Default | Choices |
|---|---|---|
| Device | cpu | cpu, auto, gpu |
| Width and height | 640 360 | 1–3840 and 1–2160 |
| Paths per pixel | 12 | 1–1024 |
| Maximum bounces | 5 | 1–16 |
| Filter | clean | raw or clean |
| Camera | first | first camera in ID order or an ID such as n41 |
| Soft light radius in cm | 50 | 1–1000, shared by scene lights |

Use the viewport or vela_edit to prepare the scene. For MCP workflows use vela_project save_copy for a fresh .vela in the configured root and run the worker against that copy. The existing nine MCP tools remain unchanged. Rendering reflects the committed pose. Bake simulation before exporting its selected state. The [Studio bridge](STUDIO.md) remains available separately for Blender jobs.

## How the image is formed

Both backends trace camera paths through a triangle BVH with subtree skip indices. The CPU claims scanlines on up to 16 threads. A fixed per-pixel and per-sample seed makes results independent of thread scheduling. The compute shader dispatches 32-row bands in batches of up to four samples. It requires five storage buffers. The CPU finishes both outputs with optional two-pass depth and color filtering, a filmic curve and gamma encoding.

The integrator samples soft light visibility, indirect diffuse bounces, glossy reflections and dielectric transmission with Fresnel weighting and total internal reflection. It uses a studio sky with two reflected light panels. Authored light intensity has a studio scale factor of 0.045. Roughness controls an approximate reflection lobe. Glass uses smooth interfaces with tint. Bright path contributions are capped to limit fireflies. Results are artistic approximations. The renderer targets stills and does not reproduce Cycles materials or measured photometry.

Base color maps use repeated nearest sampling with UV transforms. Geometry normals drive shading. Normal maps, custom HDR environments, motion blur, volumes, caustic solvers and animation sequences are outside the current renderer. Preview lighting settings do not carry over. Denoising can soften small detail. Increase samples and compare raw for final work.

Scenes are capped at 500,000 expanded triangles, 64 lights and four million decoded texture entries including headers. Linked geometry expands per instance. Output and filter buffers each cost 16 bytes per pixel. A 4K clean pass uses about 253 MiB for these two buffers alone. GPU mode also allocates device storage. Lower pixel count first to reduce memory, then reduce samples and bounces for speed.

## Build and verify

With the existing Rust toolchain and SDL2 development library, run these from the package root. The fixture generator uses the local release MCP binary. The acceptance script needs Pillow. The benchmark uses Linux resource counters. See [results](RESULTS.md).

```sh
cargo build --locked --workspace --release
python tests/render.py target/release/vela-render --compute --quality
python tests/render_bench.py target/release/vela-render
```

Omit --compute to run the CPU suite without OpenGL. To recreate the fixture in a disposable tree run python tests/aurelia.py. Source files are in modules/render. The launcher is windows/Start-Render.cmd.
