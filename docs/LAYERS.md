# Manual seams, UV tools and texture layers

## Try the Reef example

1. Open Start-Viewport.cmd and press **R**. Linux users can run `./bin/vela-mcp --root "$PWD/exports" --view Reef.vela` from the extracted package.
2. Click Reef. Press **Tab**, then **P**. In **Paint**, uncheck Jade koi. The teal fish disappears while the gold fish stays. Restore visibility and select a layer by name. Click **+ New** to add a transparent layer before experimenting. The 1024 image in this example leaves room for two more layers.
3. Choose a swatch and drag across the model or canvas. Release commits one stroke. **Erase** removes coverage in the current overlay. Adjust **Layer** for whole-layer opacity and **Opacity** for just the next brush stroke. Use the wheel over the sidebar to reach additional controls. **Export PNG** writes the composite to a fresh file.
4. In **Island**, drag the square around the fish a short distance. The UV coordinates move over the fixed texture. Use **Ctrl+Z** to restore the layout. Try **UV point** to move one corner. **Esc** cancels a live drag. **Ctrl+Shift+Z** redoes a transaction.
5. Press **P** to return to the mesh. Press **2** for Edge mode. Red lines show seams. The keycap has 22 polygon faces, 28 seam edges and six UV islands. Each side unfolds into a strip of five connected faces.
6. **Ctrl+S** writes a new .vela project with the source layers. Use launcher option **8** to reopen the most recent editor save. PNG, GLB, previews and Blender receive the visible composite. Keep the .vela for further editing.

## Make a layout

Finish topology edits before marking seams. Select a mesh, press Tab then 2. Click edges, using Shift for multiple edges. Press **M** to mark and **Shift+M** to clear the selected seams, or use the sidebar. Clear all seams removes every mark. Marks stay in the modifier stack. Changing marks does not replace a painted layout until you unfold again.

On an untextured mesh, **U** uses the marked seams when present. With no marks it creates the original per-face grid. When the mesh already has UVs or maps, press **P** then **Island** for an existing generated atlas, or use the visible layout buttons directly for a custom mesh. **Auto replace** projects each polygon independently. **Unfold seams** cuts the marked edges and hinges adjacent faces into the same plane. Both replace the prior UV placement. Save a separate copy first. A failed operation leaves the previous project intact.

For a closed box, one useful seam pattern is a ring around the top, a ring around the bottom and one vertical edge. This yields two lids and a strip of four sides. Each island is centered in its own grid cell. Gutter sets the margin as a fraction of the cell. Equal cells give islands of different physical size different texel densities.

Unfolding uses rigid planar faces. A closed cycle that cannot flatten without stretching returns UV_CONFLICT. Cut another edge in that cycle. UV_OVERLAP means two polygons intersect in the tile. Split the problematic patch or reduce the transform. Very thin polygons, nonplanar faces, inconsistent winding or invalid edges can also fail. This version has no stretch solver or automatic seam optimizer.

## Edit an atlas

- **Island** selects a connected component by a face inside it. **UV point** selects a corner within 11 screen pixels. Coincident UVs for the same mesh vertex in a connected component move together. Use Shift-click to toggle additional elements. Click empty space to deselect.
- Drag translates the selection. **Snap moves to 1/64** quantizes the displacement in UV units. The angle and U/V scale controls transform around the center of the selection bounds. Use **Apply transform**, a ±90° shortcut or Shrink. A single point moves with dragging. Rotating it alone about itself has no visible effect.
- **Pack islands** refits each current island to a grid cell and restores gutter protection. It preserves shape and orientation, resetting manual scale and placement. Overlaps, flipped faces and moves outside the unit tile are rejected. The controls operate on generated UVs with default material scale and offset. To edit imported custom pairs, save a copy and replace the layout first.
- 3D painting starts a separate path when a stroke changes islands. On a packed atlas with identity mapping, coverage is clipped to the island's grid cell. Freely placed islands, transformed maps and raw 2D painting allow brush spill. Use a smaller radius near boundaries. Textures stay fixed during UV edits. There is no image reprojection.
- The GUI creates a unique geometry copy when modifying a linked mesh. For MCP apply make_unique first when needed. Painting isolates a shared material automatically. See [mesh limits](MODIFIERS.md) and [brush controls](PAINTING.md).

## Layer stack

The base is fixed at index 0. Up to six transparent RGBA overlays are stored bottom to top. The top row in the editor is the last composited overlay. Visibility, opacity and blend mode are independent. Normal uses the source color. Multiply darkens with channel products. Screen lightens using inverted products. The composite blends sRGB channel values and keeps the base alpha. The model applies material tint and lighting afterward. Brush erasing reduces overlay alpha. Hidden layers reject strokes. Selecting Base paints its RGB directly.

Use Up, Down and Delete on the selected overlay. Layer selection is a revisioned change. Undo and redo cover stack changes as well as strokes within bounded session history. MCP additionally supports naming, renaming and flattening. Flatten discards hidden content and collapses the visible result to a single base map. Save before flattening. A material with editable layers rejects replacing its base or procedural preset until flattened. The tools operate on base color. Normal and roughness painting are outside this release.

## Reproducible MCP sequence

Call vela_edit with these arguments in an empty p1. This example builds the three-island box, scales and rotates the top and adds two overlays.

```json
{
  "project":"p1","expected_revision":0,"request_id":"wrap-01",
  "operations":[
    {"op":"box","size_m":[1,1,1],"color":"#102845"},
    {"op":"modify_mesh","id":"n1","steps":[
      {"op":"seams","edges":[[0,1],[1,2],[2,3],[3,0],[4,5],[5,6],[6,7],[7,4],[0,4]]},
      {"op":"unfold","padding":0.06},
      {"op":"uv_edit","faces":[1],"degrees":90,"scale_uv":[0.8,0.8],"offset":[0.01,0]}
    ]},
    {"op":"paint_layer","id":"n1","action":"add","name":"Ink","resolution":512},
    {"op":"paint_texture","id":"n1","radius_px":14,"color":"#15E2CD","paths":[[[0.66,0.18],[0.8,0.31]]]},
    {"op":"paint_layer","id":"n1","action":"add","name":"Light","blend":"screen","opacity":0.8},
    {"op":"paint_texture","id":"n1","radius_px":8,"color":"#FFC645","paths":[[[0.74,0.26]]]}
  ]
}
```

Inspect the geometry and stack with vela_inspect. Read surface.layers on the object or its material for current indices.

```json
{"id":"n1","fields":["cage","stack","surface"],"cage_start":0}
```

Use the returned revision with fresh request IDs. Lists in cage.seams, cage.islands and cage.uv_faces are paged in chunks of 32 with cage_start. Island labels follow face order. Use a face index to select the whole island. A corner is [face index, local position in that polygon's ring].

| Operation | Arguments |
|---|---|
| seams step | edges as cage vertex pairs. clear defaults to false. Use clear true with an empty array to remove all marks. |
| unfold step | Optional padding, default 0.06. To replace existing UVs supply replace_uv true. |
| uv_edit step | faces and/or corners. Optional offset [du,dv], positive scale_uv [su,sv] and degrees. Scale precedes rotation and translation. |
| uv_pack step | Optional padding. Refits generated islands. |
| paint_layer add | Optional name, visible, opacity and blend. Supply resolution only for new maps. Selects the new overlay. |
| paint_layer select, set, move, delete | Supply layer. For set, pass name, visible, opacity or blend. For move, supply to_index within the overlay range. |
| paint_layer flatten | No extra fields. Retains the current composite. |
| paint_texture | Default target is the active layer. Optional layer overrides it. erase true requires an overlay. Supply the usual color even when erasing. Use clip_islands true only after packing and with identity mapping. |

## Resource limits

Unfolding supports up to 20,000 faces and 80,000 corners. A seam or UV selection step accepts up to 16,384 entries. Existing replay work and stack limits apply. Topology changes require removing seam and UV steps or inserting operations before those steps with valid indices. UV and seam steps are recorded in the 64-step stack. Brush strokes use history and images separately.

All layers, the original base, the composite and normal maps share scene limits of 32 maps, 8 MiB encoded data and 8,388,608 pixels. Each PNG is limited to 2 MiB. Six 1024 overlays plus base and composite fill the pixel budget for the whole scene. Choose 512 for responsive work or multiple textured objects. The 24 million work allowance per edit batch covers brush rectangles and layered image composition. Split long batches. Native projects with Phase 13 data require schema 7. See [migration](RECOVERY.md).
