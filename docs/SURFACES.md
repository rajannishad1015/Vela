# Materials · Vela 0.17

## Phase 25 · Outdoor rendering

For an optical water interface, select a horizontal plane by node ID in the [native renderer](RENDER.md). The command overrides the surface only during rendering. Existing transmission materials retain the 0.24 behavior. The caustic approximation is specific to one water surface.

## Phase 24 · Surface detail and reflections

The [native renderer](RENDER.md) now reads both base and OpenGL tangent-space normal maps. A normal map can be used alone. Set normal_strength to zero to disable relief. UV repeats use bilinear filtering. The effect changes shading and leaves the silhouette and collision mesh unchanged. Test the same material under the chosen final renderer because lighting differs across backends.

See [Phase 16 retopology and baking](RETOPO.md) for retopology, quad_remesh, optimize_mesh, bake_normals and PNG normal export. Press T in Edit or Sculpt to open the panel.

See [manual seams, UV editing and paint layers](LAYERS.md). Schema 7 preserves these edits. Previews, GLB and Studio receive the visible base color composite.

Use the [lighting guide](LIGHTING.md) for the exact look in the Phase 8 captures.

## Try the two projects

Open SurfaceBoard.vela in a clean session. Use camera n38 and preview preset studio. The board opens at revision 2. Compare the right-hand spheres against the stripes in the daylight Cycles still. The top row shows marble, glazed tile, bronze and clear glass. The middle row shows linen, wood, checker and tinted glass. The last row shows emission, stone, warm marble and a plain reference. Studio and the viewport use different lighting.

Open Solstice.vela for a building-scale test. Use camera n583 and dusk. The project opens at revision 4. Inspect n680 for the cedar screen and n4 for the window glass. Always take the current project and revision from the server. Save existing work before switching.

In a fresh p1 session with Solstice open, pass this to vela_edit.

```json
{
  "project":"p1",
  "expected_revision":4,
  "request_id":"cedar-trial",
  "dry_run":true,
  "operations":[
    {"op":"set_material","id":"n680","uv_scale":[2,1],"normal_strength":0.3},
    {"op":"set_material","id":"n4","metallic":0,"transmission":0.98,"ior":1.48,"roughness":0.12,"color":"#EFF8FF"}
  ]
}
```

For a live comparison, open the preview and pin the current frame. Commit the operations with dry_run false and a fresh request_id. Inspect the result, undo if necessary and save_copy to a new name. A material edit affects all bindings. Create a new material and bind it to a single object for an isolated change.

## Image maps

The examples below are individual operations for the operations array. Place the input files directly in the server root. The portable packages include both ceramic images in exports.

```json
{"op":"material","ref":"tile","name":"Glazed tile","color":"#FFFFFF","base_map":"Ceramic.png","normal_map":"CeramicNormal.png","normal_strength":0.82,"uv_scale":[2,1],"uv_offset":[0,0],"roughness":0.17}
```

```json
{"op":"mesh","name":"Panel","material":"$tile","vertices_m":[[0,0,0],[2,0,0],[2,0,1],[0,0,1]],"indices":[0,1,2,0,2,3],"uvs":[[0,0],[1,0],[1,1],[0,1]]}
```

One UV pair per vertex. Duplicate vertices at seams. Use non-degenerate UV triangles for reliable tangent directions. Primitives and profiles supply coordinates. Indexed meshes require uvs when a bound material uses maps. Use [auto unwrap and paint](PAINTING.md) to generate seam vertices for editable cages. Unwrap before binding maps to a mesh without UVs. UVs start at the lower left and repeat. Scale first, then add offset.

| Argument | Meaning |
|---|---|
| base_map | sRGB PNG. White material color preserves the original tint. Alpha is ignored. |
| normal_map | Linear tangent-space PNG, OpenGL +Y. Invert the green channel of a DirectX map before importing. |
| normal_strength | 0–4, default 1. Zero disables detail. The geometry stays unchanged. |
| uv_scale | Two values from 0.001 to 1024, default [1,1]. Higher values repeat more often. |
| uv_offset | Two values from −1024 to 1024, default [0,0]. |
| pattern | none, wood, stone, marble, linen or checker. |
| transmission | 0–1, default 0. Use a dielectric with metallic 0. |
| ior | 1–2.5, default 1.5. Affects transmitted rays and Fresnel reflection. |

Use these arguments on material or set_material. The inspector returns names and dimensions. For imported images, null clears one slot. Assigning a filename again reads a new copy. Replacing or deleting the source outside Vela leaves previously committed pixels unchanged.

## Procedural finishes and glass

```json
{"op":"material","name":"Cedar","color":"#DA935D","pattern":"wood","uv_scale":[1.3,0.48],"normal_strength":0.38,"roughness":0.46}
```

Each pattern generates a repeatable 128 × 128 color and tangent normal pair once on assignment. Adjust color, UVs and strength independently. Pattern assignment replaces both slots. Set pattern to none to remove the pair or switch to named images in the same edit. There is no runtime procedural graph. Explicit surface fields override legacy material tags for shading. Set transmission when upgrading a glass tag. The emissive tag remains available.

For a clear window, model a closed pane with thickness. Choose a near-white tint, IOR around 1.48, low roughness and transmission near 1. Use contrasting objects behind the pane. Raise roughness for frosted glass. The OpenGL shader uses Fresnel reflection and a screen-space sample of opaque objects. Off-screen content, nested panes and multiple internal reflections are limited. Use Studio for ray-traced transmission. Render quality depends on the scene, illumination and sampling.

## Storage, export and cost

- Use plain local filenames such as Tile_02.png. Static 8-bit RGB or RGBA only. Maximum 1024 per side and 2 MiB per PNG. No URLs or directory traversal. Use a trusted private root.
- Each batch can import 16 slots, counting two per pattern. A scene allows 32 slots, 8,388,608 pixels and 8 MiB of base64 map data in total. Reuse shared materials. Existing project and history limits still apply.
- Schema 3 packs PNGs and stores custom UVs. Earlier schemas load unchanged. A GLB contains image bytes and static baked patterns. Use an importer that supports KHR_texture_transform, KHR_materials_transmission and KHR_materials_ior. Check embedded_maps and baked_patterns in the export response. The editable .blend contains packed images, UV mapping, normal and Principled shader nodes. Preserve .vela for recipe edits.
- The first preview uploads the maps and builds mipmaps. sent_maps and texture_uploads report per-update work. texture_count counts resident maps and texture_bytes counts decoded base-level RGBA bytes. Mipmaps, framebuffers, driver storage and CPU copies are additional. Read the [measurements](RESULTS.md) before estimating hardware requirements.
