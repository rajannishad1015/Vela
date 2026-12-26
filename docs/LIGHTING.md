# Lighting · Vela 0.17

## Phase 25 · Outdoor rendering

For final PNGs in Vela 0.25, see [native lighting and lens settings](RENDER.md). Native HDR uses the same validated RGBE inputs as the viewport. The physical sky and directional sunlight are separate controls. The viewport controls below retain their existing meaning.

## Phase 24 · Surface detail and reflections

The [native renderer](RENDER.md) uses a GGX highlight for direct lights with a roughness adjustment for the light radius. Its studio environment is independent of the viewport lighting controls described below.

## Start with Solstice

In a clean MCP session call vela_project with the current project and expected_revision. Use the actual revision returned by open. The included villa opens at revision 4. Avoid discarding unsaved work.

```json
{"action":"open","filename":"Solstice.vela","project":"p1","expected_revision":0}
```

Call vela_preview to open a synchronized window. Change action to snapshot for an inline JPEG. Add an unused filename ending in .png for a lossless export.

```json
{
  "action":"open","project":"p1","revision":4,"camera":"n583","preset":"dusk",
  "lighting":{"hdri":"builtin","rotation_deg":-147,"strength":0.86,"softness":1.25,"ao":1,"ssr":1,"gi":1}
}
```

The Windows launcher opens the first camera with default HDR settings on option 1. On Linux run the following command in the extracted package.

```sh
VELA_LIGHTING=1 ./bin/vela-mcp --root "$PWD/exports" --view Solstice.vela
```

Use the right panel to change the lighting live. Pin a frame before adjusting Reflection to compare the pool surface. Switch to SurfaceBoard.vela with n38, studio, rotation 25 and softness 1.3 to see the effects on bronze, wood, glass and glazed tile. An independent viewer shows the saved project. Use the MCP open action to follow edits.

## What the controls do

Supply an empty lighting object for the defaults. Omitting it on an explicit preview or Studio request preserves the previous release's preset rendering. Live scene sync retains the current controls. The lighting object is a per-request look. It does not modify a scene, revision, undo step, .vela generation or GLB. Record it with your camera settings. The Studio report and editable Blender scene preserve it.

| Field | Default and range | Effect |
|---|---|---|
| hdri | builtin or a local .hdr name | Equirectangular environment for sky, diffuse fill and glossy reflections |
| rotation_deg | 0, −360 to 360 | Rotate the environment sampling direction about +Z. The independent key light stays fixed. |
| strength | 1, 0 to 8 | Linear environment multiplier. Zero leaves the direct light rig. |
| softness | 1, 0 to 3 | Directional shadow filter radius in preview. Studio adjusts the sizes of physical emitters. |
| ao | 1, 0 to 2 | Preview contact darkening based on nearby depths and normals |
| ssr | 1, 0 to 1 | Preview weight for reflections from visible objects |
| gi | 1, 0 to 2 | Preview weight for one estimated diffuse bounce from nearby visible surfaces |
| bounces | 3, integer 0 to 6 | Studio diffuse bounce limit for Cycles. Transmission and glossy rays have separate budgets. |

For custom environments place a file such as Twilight.hdr directly in the selected project root. Use the same name in hdri. Only local Radiance 32-bit RGBE files are accepted. Use a 2:1 panorama with −Y +X orientation, from 8 × 4 through 2048 × 1024, at most 10 MiB. Modern scanline RLE and unambiguous flat pixels work. Legacy repeat markers, extreme exponents above 155, trailing payloads, traversal and URLs are rejected. Convert other formats before import. The included original analytic twilight sky is 256 × 128. It is embedded for offline use and supplied separately for experimentation.

## Performance and limitations

- The optional OpenGL 3.3 worker initializes the lighting shaders and extra buffers on first use. It holds one HDR texture at a time. The bundled sky has no per-frame file read. Explicit external requests validate local bytes and send only changes. Automatic live updates reuse the current copy. Close the worker to release graphics resources.
- The worker integrates the environment along six axes for diffuse fill. Glossy reflection uses a roughness-dependent mip level. A 16-tap shadow filter softens the directional key. This is a fixed-radius estimate. Opaque geometry casts shadows. UV edits reuse the shadow map. Toggling transmission across zero invalidates it.
- A second pass reconstructs positions from depth, estimates AO and color bleeding from eight local samples and traces up to 20 steps for glossy reflections with four refinements. Hits fade at screen edges. Off-screen objects, hidden geometry and multiple layers of glass have limited representation. Some halos, noisy edges or missing reflections can occur. The environment fills misses.
- During adaptive navigation the viewport uses 640 × 360 with environment and direct shading. AO, the diffuse bounce and screen reflections return at 960 × 540 after motion stops. The clay, wire and picking passes remain independent. Use studio or dusk for lighting requests.
- The preview response reports the active lighting, hdr_width, hdr_uploaded, sent_hdr_bytes and cumulative shadow_updates. texture_bytes counts base-level material images. The separate HDR mip chain, color, normal and depth attachments and driver allocations are additional. See [measurements](RESULTS.md).

## Studio example

Call vela_render and poll vela_job with the returned job_id. For an editable file, call vela_export with format blend and an unused .blend filename. Preview-only ao, ssr and gi are rejected in Studio. Cycles samples occlusion, soft shadows, indirect lighting, reflections and transmission through the scene. It uses a separately installed Blender. See [Studio](STUDIO.md).

```json
{
  "project":"p1","revision":4,"camera":"n583","preset":"blue_hour","backend":"blender",
  "filename":"Twilight-villa.png","width":2400,"height":1260,"samples":16,"denoise":true,
  "lighting":{"hdri":"builtin","rotation_deg":-147,"strength":0.86,"softness":1.25,"bounces":4}
}
```

For repeatable checks, compare the camera and settings first. The examples archive includes the original preset capture and separate passes with each effect disabled. The renderer differences are visible at window edges and in the pool reflection. On hardware, verify the timings and inspect both full-resolution views before signing off.
