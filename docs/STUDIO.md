# Studio · Vela 0.21

## Phase 25 · Outdoor rendering

The sun, custom sky, ocean optics, lens and grading arguments in the [native worker](RENDER.md) are separate from Blender jobs. The Studio adapter keeps its existing lighting object and camera behavior.

## Phase 24 · Surface detail and reflections

The new shading and denoising apply to the native PNG renderer. Blender jobs continue to use their existing material conversion, settings and renderer.

## Phase 23 · Adaptive rendering

The separate native worker supports adaptive sampling with a CPU-only build. Its settings apply to native PNG jobs only. Blender Studio jobs continue to use their own renderer and sample controls.

## Phase 22 · Native rendering

The standalone [native renderer](RENDER.md) can produce a PNG without Blender. Use the Studio bridge below for Blender-specific files and Cycles jobs.

## Phase 21 · Cascade

For [physics scenes](PHYSICS.md), bake the desired frame before submitting the committed scene to Studio. Keep a separate copy of the editable recipe. Use animated GLB for rigid tracks and numbered snapshots for moving cloth and particles.

## Phase 20 · Duet

Studio jobs receive a committed pose. Export animated GLB for the sampled sequence. Use the [Duet guide](SEQUENCING.md) and keep the .vela project for editable strips and constraints.

## Phase 19 · Relay

To bring moving objects and joints into Blender use animated GLB. The Studio bridge and .blend jobs still receive the committed scene. Apply all at playhead sets that pose. See [timing and baking](ANIMATION.md).

## Phase 18 · Reach

Studio receives the committed pose only. Apply the frame before creating a job. Keep [animation tracks](ANIMATION.md) in the .vela project.


See [rigging](RIGGING.md) for armature, auto_weights, weight_paint, pose_bone, ik, clear_ik, reset_pose, unbind and rig inspection. Rig after modeling. Save .vela to keep live IK constraints. GLB and Studio transfer the solved pose and editable skin.

See [manual seams, UV editing and paint layers](LAYERS.md). Schema 7 preserves these edits. Previews, GLB and Studio receive the visible base color composite.

## Solstice and SurfaceBoard

The optional archive contains two projects in .vela, .glb and .blend, the original ceramic maps and job reports. Each .blend packs the images and exposes UV mapping, color, normal strength and Principled shader inputs. The bridge records profile recipes on the mesh in vela_profile. Continue parametric edits in Vela.

- Solstice opens at revision 4. Use n583, blue_hour and 2400 × 1260. Solstice.png is the 16-sample output. Glass.png and Glass32.png show the same 496 × 336 crop at 16 and 32 samples.
- SurfaceBoard opens at revision 2. Use n38, daylight and 1200 × 675. Compare clear and tinted glass at the right of the top two rows. The alternating stripes make refraction visible.
- The two files ending in -Preview.png are 960 × 540 viewport captures. They use the same cameras with dusk and studio lighting. The fast shader approximates transmission using on-screen opaque geometry. Cycles traces refracted rays through the objects. Lighting, shadow detail, reflection, color and magnification will differ.

## Lighting in this archive

The built-in Twilight.hdr is an original 256 × 128 RGBE panorama. Both Blender copies pack it. The Solstice look uses −147 degrees, 0.86 intensity, 1.25 softness and four diffuse bounces. SurfaceBoard uses 25 degrees, intensity 1, softness 1.3 and three diffuse bounces. The presets still supply their independent lights. Use lighting with hdri set to a local .hdr filename for another panorama. Studio takes a validated copy before launching. The job report records the settings. The environment remains editable in the Blender world shader.

The comparison folder contains Legacy.png with the original dusk preset. Compare Solstice-Preview.png to NoAO.png, NoSSR.png, NoBounce.png and Hard.png to isolate contact shadows, pool reflections, color bleeding and direct shadow filtering. These are viewport comparisons. Studio uses ray-traced Cycles illumination. The GLB and Vela projects do not store this per-request look.

## Choose a workflow

Use the viewport for quick edits. Request Studio for a named editable copy or a Cycles render. The application has no embedded Blender runtime. The adapter starts a fresh background process only for the requested output. The copy is one-way. To change the source, edit the Vela project and save a new generation. There is no import of arbitrary .blend files.

The tested Blender is the official 4.3.2 Linux x64 release. Blender 4.3 or newer is required by the adapter. Newer versions and native Windows remain unverified. A system build without OpenImageDenoise can render through MCP with denoise set to false. The standalone launcher enables denoising.

### Discovery

The server checks for a local installation on a status request. Presence does not confirm a working renderer. On Windows it checks Blender Foundation under Program Files for versions 4.5, 4.4, 4.3, 5.1 and 5.0 in that order. Linux checks /usr/bin/blender then /usr/local/bin/blender. To choose another installation set VELA_BLENDER in the environment of the launching client. Only an absolute path to a regular executable called blender or blender.exe is accepted. An invalid override disables the backend. Never select an untrusted executable. No MCP argument can supply executable paths, scripts or arbitrary Blender commands.

In PowerShell, adjust the installed version and run from the extracted directory.

```powershell
$env:VELA_BLENDER = 'C:\Program Files\Blender Foundation\Blender 4.3\blender.exe'
.\Start-Studio.cmd
```

For an MCP client set the same variable in the server environment and restart the client. To register this build using the included launcher, select option 2 in Start-Vela.cmd. The entry is named vela17 and existing entries are left in place.

## Reproducible requests

First use vela_status and check for unsaved work. In a new session call vela_project with the following arguments.

```json
{"project":"p1","expected_revision":0,"action":"open","filename":"Solstice.vela"}
```

The supplied Solstice generation uses revision 4. Its Pool terrace and Garden oblique camera IDs are n583 and n584. Inspect the cameras after opening a different generation. Pass the project and revision returned by the server.

Call vela_export to save an editable project. Whole-scene Blender export uses the same lighting and frame settings as a render.

```json
{"project":"p1","revision":4,"format":"blend","camera":"n583","preset":"blue_hour","lighting":{"rotation_deg":-147,"strength":0.86,"softness":1.25,"bounces":4},"filename":"Solstice-review.blend","width":2400,"height":1260,"samples":16,"denoise":true}
```

Wait for the response from vela_job before submitting another Studio task. Replace the illustrative ID with the returned job_id.

```json
{"action":"status","job_id":"j1"}
```

Call vela_render for a full-resolution crop. Remove crop for the whole image and choose a fresh filename.

```json
{"project":"p1","revision":4,"backend":"blender","camera":"n583","preset":"blue_hour","lighting":{"rotation_deg":-147,"strength":0.86,"softness":1.25,"bounces":4},"width":2400,"height":1260,"samples":16,"denoise":true,"crop":[1310,262,496,336],"filename":"Glass-review.png"}
```

Cancel with vela_job while the worker is running.

```json
{"action":"cancel","job_id":"j2"}
```

### Job lifecycle and output policy

- Each server accepts one Studio task at a time. A second receives JOB_BUSY. Keep the connection open. Editing and inspection remain available. The snapshot retains the submitted project, revision and camera across subsequent edits.
- States are running, cancelling, cancelled, succeeded and failed. A successful terminal response includes file size, explicit settings, Blender version, conversion notes and timings. A failed status carries an error code and isError. The last 16 finished jobs remain available in this session.
- A cancel request and file publication share a lock. If publication won, a later cancel returns succeeded. Otherwise the active Blender process is stopped and the private staging files are cleaned up. The monitor kills only its child. Normal client disconnect also cancels. A hard crash or forced host shutdown can leave a private staging directory. Check for unfinished work before manually removing anything.
- Only new filenames in the trusted launch root are accepted. Studio uses the same stem restrictions as core export. Rendering uses a private staging directory, exit-code and report checks, file signature and trailer checks, and PNG dimension checks before exclusive hard-link publication. Use a user-controlled local filesystem with hard links. Studio outputs are limited to 512 MiB and displayed geometry to ten million triangles.
- Width and height each range from 64 to 4096, default 1280 × 720. PNG crop uses top-left x, y, width and height. Samples range from 1 to 512, default 24. MCP denoising defaults to false. Timeout is 1–3600 seconds, default 900. Cycles runs on CPU with eight render threads and a fixed seed of 41. This build does not promise a RAM ceiling for Blender.

### Conversion

The adapter starts Blender with factory defaults and automatic script execution disabled. The only script is the fixed embedded adapter. A validated scene snapshot supplies data. No third-party project, external texture or downloaded script is evaluated.

- One metre per unit, +Z up, vertical camera field of view, local transforms and parentage are preserved. Each source object carries vela_id, original name, tags and source pivot metadata. Pivot effects are baked into translation. Blender may truncate or disambiguate display names.
- Linked instances share a mesh with per-object material bindings. Source primitives are rebuilt with editable topology and generated UVs. Custom triangles receive smooth normals without automatic UV unwrapping. Source materials use linearized color, roughness and metallic. Without explicit surface fields, glass, water, emissive, opal, brushed, plaster, stone, wood and fabric tags activate procedural approximations. Explicit maps use sRGB color and non-color tangent normals. Explicit glass uses transmission, IOR and roughness. The cushion tag on a box rounds its corners. No external texture assets are required.
- Neutral adds ambient light. Daylight adds a sun. Blue_hour adds a cool sky and area lights for the villa. Product uses three named softboxes sized for the lamp fixture. The latter rigs use fixed world coordinates. Non-neutral presets add small live bevel modifiers on boxes and cylinders. Light energy is an artistic conversion. AgX with Medium High Contrast and fixed exposure is used for every still.
- Aster.vela is revision 3. It includes n42 for the main composition, n43 for the side and n44 for switch detail. Preview and Cycles use different light transport and surface models. GLBs carry the core representation, without Studio modifiers, lighting rigs or procedural shaders.

If BACKEND_UNAVAILABLE occurs, restore the installation or environment override. For BACKEND_FAILED check version, driver and memory, try a small crop with denoise false and use a fresh name. Core editing, GLB and viewport commands remain available independently.
