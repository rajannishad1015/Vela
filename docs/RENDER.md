# Vela 0.25 · Native path tracing

The optional vela-render process reads an existing .vela scene and writes one PNG. It uses the original Rust project reader, world transforms and evaluated geometry. It runs independently of the viewport, Blender and network services. The MCP and viewport executables retain their 0.21 versions. The renderer and distribution are 0.25. No new external Cargo packages are required.

## Phase 25 · Outdoor lighting, water and camera

Open **Start-Render.cmd** and use P for the Cala pool at midday, G for golden hour, H for HDR twilight, W for the water close-up or F for Aurelia through a wide lens. On the full build choose C for CPU or A for automatic device selection. Quality 2 gives a quick comparison. Quality 3 raises the cap to 96 paths. All older menu choices remain available.

The native worker accepts optional key=value settings after the positional arguments. Once a setting appears, all remaining arguments must be settings. Supply each key once. Invalid settings stop the job before publication. Omit the settings for the 0.24 studio look. These settings belong to the render job. They do not alter the scene, camera, undo history or viewport.

```sh
./bin/vela-render-cpu exports Cala.vela Noon.png cpu 960 576 72 6 clean first 68 fine sky=physical elevation=48 az=-130 sun=4.5 water=n1 waves=1.34 caustics=1.3 saturation=1.11 warmth=0.11 ev=-0.5
./bin/vela-render-cpu exports Cala.vela Late.png cpu 960 576 72 6 clean first 68 fine sky=physical elevation=12 az=-158 sun=6 water=n1 waves=1.34 caustics=1.3 saturation=1.11 warmth=0.32 ev=0.1
./bin/vela-render-cpu exports Cala.vela Blue.png cpu 960 576 72 6 clean n280 68 fine sky=Twilight.hdr rotation=-85 water=n1 waves=1.34 saturation=1.11 ev=0.15
./bin/vela-render-cpu exports Aurelia.vela Lens.png cpu 800 480 64 6 clean first 68 fine focus=9.55 aperture=0.16 ev=-0.12 contrast=1.04 warmth=0.09
```

Replace ./bin/vela-render-cpu with .\vela-render.exe on Windows. Use bin/vela-render for automatic or GPU selection on Linux.

| Setting | Range and default | Effect |
|---|---|---|
| sky | studio by default, physical, builtin or a local .hdr filename | Studio panels, atmospheric sky, built-in Twilight or a supplied panorama |
| az, elevation | −360 to 360 and 0 to 90 degrees, defaults −130 and 38 | Direction toward the sun, +X toward +Y, elevation above XY |
| sun | 0 to 20, default 5 for physical and 0 otherwise | Direct sun strength before atmospheric extinction. Zero removes the direct component |
| haze | 0 to 5, default 1 | Aerosol density in physical sky mode |
| strength | 0 to 8, default 1 | Physical or HDR environment intensity independent of the direct sun |
| rotation | −360 to 360 degrees, default 0 | HDR sampling rotation about +Z |
| water | One horizontal mesh ID such as n1, default off | Replaces the selected surface shader for this job |
| waves | 0 to 2, default 1 | Surface normal amplitude. Zero produces a flat interface |
| caustics | 0 to 2, default 1 | Concentration of sunlight underwater. Zero disables the caustic table |
| aperture | 0 to 0.3 metres, default 0 | Lens radius. Zero uses the original pinhole |
| focus | 0.01 to 100000 metres, default 5 | Plane distance along the optical axis |
| ev | −8 to 8 stops, default 0 | Linear exposure before the filmic curve |
| warmth | −1 to 1, default 0 | Red and blue gain balance |
| contrast | 0.5 to 2, default 1 | Power curve around 18% gray |
| saturation | 0 to 2, default 1 | Color relative to linear luminance. Zero produces monochrome |

### Light transport and limits

Physical mode integrates single scattering with Rayleigh and Mie terms, altitude-dependent density, an approximate solar air mass and a curved-earth height estimate. A 256 × 128 table is generated once. A directional emitter casts visibility rays with a finite angular radius. This is a clear-sky approximation without weather, clouds or multiple atmospheric scattering. Azimuth and elevation are manual. Intensity is in artistic units.

HDR mode uses the same bounded Radiance RGBE reader as the [lighting tools](LIGHTING.md). Place a 2:1, −Y +X panorama of 8 × 4 to 2048 × 1024 pixels, up to 10 MiB, in the scene root. Environment misses light the background, reflections, transmission and indirect diffuse bounces. Use at least two bounces for diffuse fill. Very small bright sources may need more samples. The worker does not automatically infer a sun from the panorama. Adding sun to a panorama that contains one can double its contribution.

### Preparing a pool

Use one flat, horizontal rectangular plane aligned with world X and Y, a separate receiver below it and solid sides. Pass the plane’s node ID. In Cala this is n1. The three cameras are n278, n279 and n280. The water volume uses the plane’s XY bounds. Horizontal geometry is checked. Holes, rotated outlines, multiple volumes and overhangs inside those bounds can give incorrect attenuation. Keep the camera above water.

A periodic 3.2 m wave field changes shading normals. Snell refraction, Fresnel reflection, internal reflection and distance-dependent RGB absorption affect traced paths. The plane itself stays flat. Parallel sunlight is refracted through the normal field and deposited onto four horizontal receivers at 0.5, 1, 1.5 and 2 m. The renderer interpolates those results with depth, uses the last layer beyond 2 m and checks shadows above and below the surface. Require direct sunlight, nonzero waves and at least two bounces. The approximation targets shallow pools. General glass caustics, wave displacement, foam and fluid dynamics are outside this model.

### Camera and cost

The lens samples a circular aperture and aims each ray at its focal plane. Increase the sample cap if out-of-focus highlights show grain. Exposure, warmth, saturation and contrast are applied after filtering and before tone mapping on either backend. The physical sky adds about 512 KiB of texels. Waves and caustics add about 256 KiB each. Large HDR panoramas can use up to 32 MiB of decoded texels. These allocations share the existing four-million-entry texture limit. GPU mode also uploads them to the device. Standard studio jobs skip these tables.


## First render on Windows

Extract the full ZIP to a writable NTFS directory. Keep SDL2.dll next to the executable. Run Check-Vela.cmd, then **Start-Render.cmd**. Select **A** for Aurelia, **C** for CPU, then **1** for Draft. Select **3** for a higher sample count. The launcher saves a new PNG in exports and opens it after success. Choose **C** at the scene prompt for CascadeBaked. Choose **M** for SurfaceBoard to see normal maps. Choose **S** for the latest VelaEdit save with a camera. Save a camera before rendering. A missing camera stops the job.

For a low-power system begin with CPU Draft. CPU mode never initializes SDL video or OpenGL. The full package executable still needs the SDL2 runtime library. Auto mode tries a hidden OpenGL 4.3 context and falls back to CPU on initialization, shader, allocation or readback errors and recognized software drivers. Explicit gpu mode reports errors instead. An abrupt driver or process crash can interrupt the job. Rerun with cpu in that case.

The CPU-only Windows package skips the device prompt. Use A then 2 for a Standard render. On Linux, bin/vela-render-cpu provides the same standalone mode without SDL2. In that build, auto falls back to CPU and gpu reports an error.

## Command line

From the extracted Linux root with SDL2 installed, run the following command. On Windows substitute .\vela-render.exe for ./bin/vela-render.

```sh
./bin/vela-render exports Aurelia.vela Draft.png cpu 480 288 6 4 clean first 68
./bin/vela-render exports Aurelia.vela Fine.png auto 1120 672 96 6 clean first 68 fine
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
| Sampling | fixed | fixed, adaptive or fine |

**Draft** always uses six samples. **Standard** caps at 32 with adaptive sampling. **Fine** caps at 96 with a tighter threshold. With fixed, every pixel uses the full requested count. Legacy commands default to fixed. Changes to jitter, light selection and filtering can change the PNG compared to 0.23.

Adaptive and fine accumulate linear color and separately estimate noise using RGB divided by one plus RGB. Welford running variance estimates the root mean squared standard error across channels. Starting at 12 samples, every fourth sample tests against 0.052 for adaptive or 0.031 for fine. All modes respect the cap, including partial final batches. The terminal prints actual and possible paths plus the minimum, maximum and mean per pixel. Filtering scales with each pixel’s actual count.

The threshold is a heuristic. It can miss rare highlights, soften patterns or leave noise. For a detailed still compare raw and clean at a high fixed count. See [measurements](RESULTS.md).

Use the viewport or vela_edit to prepare the scene. For MCP workflows use vela_project save_copy for a fresh .vela in the configured root and run the worker against that copy. The existing nine MCP tools remain unchanged. Rendering reflects the committed pose. Bake simulation before exporting its selected state. The [Studio bridge](STUDIO.md) remains available separately for Blender jobs.

## How the image is formed

Both backends trace camera paths through a triangle BVH with subtree skip indices. A split heuristic compares surface area and triangle counts across eight bins, with a median fallback for small or degenerate groups and deep trees. Per-pixel shifted R2 offsets sample within each pixel. The primary hit cycles through the lights from a randomized starting index. The CPU claims scanlines on up to 16 threads. A fixed per-pixel and per-sample seed makes results independent of thread scheduling. The compute shader dispatches 32-row bands in batches of up to four samples. It requires six storage buffers. A 32-row scratch buffer holds running means and squared deviations, at most 1.875 MiB on the device plus the same host staging space. Finished pixels skip later tracing batches. The CPU finishes both outputs with optional two-pass filtering guided by depth, normals, base brightness and path color, a filmic curve and gamma encoding.

The integrator samples soft light visibility, indirect diffuse bounces, glossy reflections and dielectric transmission with Fresnel weighting and total internal reflection. It uses a studio sky with two reflected light panels. Authored light intensity has a studio scale factor of 0.045. Direct highlights use the GGX distribution, height-correlated Smith masking and Schlick Fresnel. The angular radius widens the lobe to approximate a finite emitter. Visibility uses a random point on the light sphere. Indirect glossy directions still use an approximate roughness lobe. Glass uses smooth interfaces with tint. Bright path contributions are capped to limit fireflies. Results are artistic approximations. The renderer targets stills and does not reproduce Cycles materials or measured photometry.

### Texture detail

Both backends bilinearly sample four wrapped texels at transformed UVs. Base maps are decoded to linear color before interpolation. Normal maps use signed linear OpenGL +Y data. The local frame comes from triangle edges, UV derivatives and the interpolated geometry normal. Handedness follows mirrored UVs. Zero strength or a degenerate frame uses the unperturbed normal. Light rays start on the original surface to avoid self-intersections. There is no displacement or mip chain. Small repeating textures can still alias.

### Filtering

Clean mode selects the ray closest to the pixel center in the first batch of up to four paths. It packs depth, the shading normal and perceived base brightness into the existing fourth float. No extra guide image or rays are allocated. Two parallel 5 × 5 passes at spacing one and two weight neighbors by these guides and the observed color difference. A hard boundary keeps unrelated surfaces separate. Fine details and reflections can still show noise at low path counts.

Motion blur, participating media inside the scene, general caustic solvers and animation sequences are outside the current renderer. Preview lighting settings do not carry over. Denoising can soften small detail. Increase samples and compare raw for final work.

Scenes are capped at 500,000 expanded triangles, 64 lights and four million texture entries including headers and descriptors. Linked geometry expands per instance. Output and filter buffers each cost 16 bytes per pixel. The sample counts add two bytes per pixel. At 3840 × 2160 these three arrays use about 269 MiB. GPU mode also allocates device storage. Lower pixel count first to reduce memory, then reduce samples and bounces for speed.

## Build and verify

With the existing Rust toolchain and SDL2 development library, run these from the package root. The fixture generator uses the local release MCP binary. The acceptance script needs Pillow. The benchmark uses Linux resource counters. See [results](RESULTS.md).

```sh
cargo build --locked --release -p vela-render --no-default-features
cp target/release/vela-render target/release/vela-render-cpu
python tests/adaptive.py target/release/vela-render-cpu --cpu-only
cargo build --locked --release -p vela-render
python tests/adaptive.py target/release/vela-render --compute
python tests/render.py target/release/vela-render --compute --quality
python tests/detail_render.py target/release/vela-render-cpu
python tests/detail_render.py target/release/vela-render --compute
python tests/outdoor.py target/release/vela-render-cpu
python tests/outdoor.py target/release/vela-render --compute
python tests/render_pair.py /path/to/0.24/vela-render target/release/vela-render
python tests/outdoor_bench.py target/release/vela-render-cpu
```

Omit --compute to run the CPU suite without OpenGL. To recreate the fixture in a disposable tree run python tests/aurelia.py. Source files are in modules/render. The launcher is windows/Start-Render.cmd.
