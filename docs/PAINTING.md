# UV unwrapping and texture painting

See [rigging](RIGGING.md) for armature, auto_weights, weight_paint, pose_bone, ik, clear_ik, reset_pose, unbind and rig inspection. Rig after modeling. Save .vela to keep live IK constraints. GLB and Studio transfer the solved pose and editable skin.

See [Phase 16 retopology and baking](RETOPO.md) for retopology, quad_remesh, optimize_mesh, bake_normals and PNG normal export. Press T in Edit or Sculpt to open the panel.

For connected islands and nondestructive overlays, see [seams and layers](LAYERS.md).

## First stroke

1. Launch Start-Viewport.cmd and choose **0** for Dusk Key. On Linux use `./bin/vela-mcp --root "$PWD/exports" --view DuskKey.vela`. Click the decorated cap, press **Tab**, then **P**. Use Studio or Dusk to see material colors.
2. Pick a swatch or open the color picker. Choose a radius in image pixels. Set opacity and hardness. Drag on the cap or the image. The guide follows your pointer. Release to commit one undoable stroke. **Esc** cancels an unfinished stroke. Wait for the new revision before starting the next stroke.
3. Drag with the right button to orbit, middle button to pan. Zoom with the wheel. The 3D pane crops the sides of the camera view. The image pane shows raw RGB. Enable **UV edges** to locate the surface in the texture. Lighting, tint, transparency and normal maps affect the model separately.
4. **Ctrl+Z** undoes the last transaction. **Ctrl+Shift+Z** redoes it. **P** returns to mesh tools. **Tab** exits edit mode. **Ctrl+S** saves to a new VelaEdit generation. Option **8** opens the latest save. **Export PNG** writes the current base map to a new VelaPaint file in the project root. PNG export leaves the project unsaved.
5. To start with an unpainted object choose **7** for Workshop. Select the keycap, press **Tab** and **U**. Choose 128, 256, 512 or 1024 before the first stroke. For a custom gutter, press **P** before **U** and adjust Gutter. If a layout or texture already exists, U opens the panel for review. Choose **Island** then **Pack islands** to repack. **Auto replace** rebuilds the per-face layout. Existing images stay in place. Undo a repack if the design shifts.

## What the atlas contains

The Auto command gives each cage polygon an independent planar projection in a square grid. Rows start at the lower left and contain ceil(sqrt(face count)) cells. The longest projected edge sets the horizontal direction. A common scale within each face preserves its projected proportions. Gutter is a fraction of each cell on each side. Cell size is uniform, so texel density varies with surface area. Small islands can lose detail. Thin or degenerate faces can fail validation. Nonplanar faces can distort. Seams can make smooth surfaces look faceted.

Render and export buffers split vertices along seams. The source cage and its indices are preserved. Finish cuts, bevels and topology work first. Subsequent moves, snaps and transforms keep the captured UVs. To change topology again, undo unwrap or remove it with a stack splice, then unwrap again. Changing earlier steps may regenerate the layout. Save a separate generation before those edits. The GUI isolates a linked instance on its first geometry edit. For MCP use make_unique before modifying a linked mesh to confine the change to one instance.

The 3D brush projects onto the nearest intersected triangle **of the active mesh**. Other objects cannot block that hit. Use an unobstructed view. The brush radius is in texels, so its apparent size changes with viewing distance and projection. 3D painting splits strokes at atlas boundaries with default UV transforms and clips coverage to each grid cell. It can fill gutter pixels. The 2D canvas lets you paint freely across cells. Repeated or overlapping custom UVs can show the same mark in multiple places. UV outlines show one transformed layout clipped to the canvas. Paint materializes a base map on first use and edits the RGB of the current map thereafter. Existing image alpha, normal maps and material transforms remain. A shared material is copied for the painted mesh. Use the GLB or native project to keep the material settings.

The tools edit base color. Image reprojection and painting normal or roughness channels remain outside this version.

## MCP example

Send the following arguments to vela_edit in a fresh scene. The new box is n1. The entire transaction uses one history entry.

```json
{
  "project": "p1",
  "expected_revision": 0,
  "request_id": "paint-demo-1",
  "operations": [
    {"op":"box","size_m":[1,1,1],"color":"#172945"},
    {"op":"modify_mesh","id":"n1","steps":[{"op":"unwrap","padding":0.06}]},
    {"op":"paint_texture","id":"n1","color":"#FFB437","resolution":512,
     "radius_px":8,"opacity":1,"hardness":0.8,"clip_islands":true,
     "paths":[[[0.06,0.10],[0.16,0.24],[0.27,0.10]]]}
  ]
}
```

Use vela_inspect with these arguments for up to 32 rings in cage.uv_faces. Increment cage_start by 32 to page through the atlas. The ring order follows cage.polygons. Custom UVs without an unwrap step have no generated rings.

```json
{"id":"n1","fields":["cage","stack"],"cage_start":0}
```

Send to vela_export with a fresh filename. A material ID can also be used.

```json
{"project":"p1","revision":1,"ids":["n1"],"format":"texture","filename":"Key.png"}
```

## Limits and persistence

- Unwrap padding runs from 0.005 to 0.24, default 0.06. The slider starts at 0.01. To replace a custom layout or existing atlas, set replace_uv to true on the unwrap step. A per-face unwrap without newer steps or layers needs schema 6. See [recovery](RECOVERY.md) and [mesh controls](EDITING.md).
- Each point is [u,v] in the closed unit square with origin at the lower left. Supply 1–256 nonempty paths with at most 2,048 points total. A single point paints a dab. Coverage takes the maximum within a stroke. Separate strokes can build opacity. Radius is 1–96 px. Hardness and opacity are 0–1. Resolution defaults to 512 on creation. Omit it when editing an existing map.
- For MCP, clip_islands defaults to false. Use true with a packed, untransformed generated atlas and split paths at cell boundaries. Each batch allows 24 million candidate pixel visits and 16 map imports or paints, subject to scene limits. Large strokes can return PAINT_LIMIT. Use shorter strokes. A stroke with no pixel change returns NO_CHANGE. See [surface budgets](SURFACES.md).
- The editor limits the active cage to 16,384 vertices, 20,000 polygons and 80,000 corners. The native stack limits expanded vertices to 100,000. Brush processing is CPU based. The viewer caches the canvas image per revision and projected vertices per view. The scene changes when a stroke commits. Bounded undo history can release older entries. Saved projects contain the finished PNG and stack, without the history.
