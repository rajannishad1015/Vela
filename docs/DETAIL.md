# Phase 15 · Sculpt detail

See [Phase 16 retopology and baking](RETOPO.md) for retopology, quad_remesh, optimize_mesh, bake_normals and PNG normal export. Press T in Edit or Sculpt to open the panel.

## Try Luma

1. On Windows run Check-Vela.cmd, then choose **L** in Start-Viewport.cmd. On Linux launch `./bin/vela-mcp --root "$PWD/exports" --view Luma.vela` from the extracted package.
2. Select the teal vessel away from the brass and press **Tab**. The dense mesh opens directly in Sculpt. For an ordinary mesh press **S** after Tab. Click **Detail** beside Brushes.
3. Luma has a 4,352-triangle base. **Lower** or **Page Down** switches from 69,632 to 17,408 triangles and then to the base. Try moving the shoulder with Grab on a lower level. **Higher** or **Page Up** restores the finer relief over the changed shape. **Subdivide** creates a new level when the geometry fits.
4. At level 2 the purple band protects the relief. **M** selects the mask brush. Drag to add protection and hold **Ctrl** at the start of a drag to erase. Adjust radius, weight and symmetry in Detail. Hardness and inversion are in Brushes. Press M again to return to Draw. Use Esc to cancel a drag, Ctrl+Z to undo, Ctrl+Y to redo and Ctrl+S to save a new generation.
5. To compare topology changes, keep a copy. Use **Apply** on the desired level and **Clear** on its mask. Set voxel size to 0.05 m and Smooth to 2. Click **Remesh solid**. Choose Wire to inspect the result. Ctrl+Z restores the input. Set Keep to 0.60 and click **Reduce**. The precomputed alternatives Voxel.vela and Reduced.vela are available with Windows shortcuts **V** and **D**.
6. **Tab** leaves sculpting. Switch back to the polygon editor with **S** once levels are applied, the mask is clear and the cage fits the polygon limits. The earlier [sculpt guide](SCULPT.md) covers the nine deformation and simplification brushes.

## How details travel

Levels 0–4 are nested indexed triangles. Each refinement inserts a shared edge midpoint and four children per triangle. This linear subdivision retains the starting silhouette. Use Smooth if a softer surface is needed. A coarser level restores its own control positions. Returning to a finer one adds the coarse displacement to existing detail and interpolates it at edge midpoints. The original coarse and fine surfaces stay independently editable. Large deformations can still self-intersect.

A new finer level interpolates its parent's vertex weights when created. Existing levels keep their own masks. Weights range from 0 to 255. Full protection fixes a vertex during a brush stroke. Partial weights scale displacement. Coarse edits propagate through fine masks when switching levels. Protect the level you are editing. The preview uses an interpolated purple overlay. Mask colors are editor feedback and do not become a material or GLB texture.

Apply keeps the current mesh and its mask, releasing the other levels for later operations. Undo can restore them within the history budget. Prior typed operations remain in the recipe. The current level is the output for GLB and Studio. Save the .vela generation for further editing. The viewer automatically disables local edge splitting while a mask or hierarchy is active. Finish sculpting before UVs or manual seams.

## MCP contract

Use the nine existing tools. The following vela_edit example starts with a fresh p1 at revision 0. The mask protects part of a sphere before a broader draw stroke. Use current project, revision and node IDs in an existing scene. Inspect with vela_inspect, one id, fields containing cage and stack, and cage_start set to 0. Subsequent pages advance by 32. The cage reports level, highest and mask bytes in vertex order. An empty weight array denotes zero protection.

```json
{
  "project": "p1",
  "expected_revision": 0,
  "request_id": "detail-example-1",
  "operations": [
    {"op":"sphere","ref":"body","name":"Clay","radius_m":1,"segments":24,"rings":12},
    {"op":"modify_mesh","id":"$body","steps":[
      {"op":"multires","level":1},
      {"op":"sculpt","brush":"mask","points_m":[[0.38,-0.92,0]],"radius_m":0.39,"strength":1,"hardness":0.9,"mirror_x":true},
      {"op":"sculpt","brush":"draw","points_m":[[0.38,-0.92,0]],"radius_m":0.57,"strength":0.15,"mirror_x":true}
    ]}
  ]
}
```

| Step | Fields and behavior |
|---|---|
| multires | level is an integer from 0 through 4. Intermediate levels are generated as needed. |
| apply_multires | No arguments. Keep the active level and release the others. |
| sculpt | brush mask uses the same local points_m, radius_m, strength, hardness, mirror_x and invert as Draw. Omit detail_m. |
| mask | action is clear, fill, invert or blur. Blur blends with the one-ring neighborhood. |
| voxel_remesh | voxel_m from 0.00001 through 100000 in local metres. smoothing from 0 to 4, default 1. Use a closed consistently wound mesh. |
| decimate | ratio from 0.1 through 0.99 sets the target fraction of triangles to keep. The achieved fraction depends on topology. |

The viewer isolates linked instances before an edit. Through MCP, use make_unique first for a single copy. Revision and transaction rules apply to every operation. The rejection codes MASK_CONFLICT, MULTIRES_CONFLICT and UV_CONFLICT protect existing authoring data. Check modifier details in the returned error. Reduce resolution or split work if a budget is reached.

## Limits and costs

- Sculpting accepts up to 65,536 vertices and 100,000 triangles on one mesh. Polygon and UV editing retain the previous 16,384 vertex, 20,000 polygon and 80,000 corner limits. Large clean indexed triangles use the sculpt workflow. Levels beyond the cap fail atomically. The usual limits of 64 modifier steps, 12 million work units, 16 MiB geometry and bounded undo still apply. High-density strokes can hit work or history limits first.
- Voxel remeshing samples oriented scanlines on a padded grid. The maximum axis span is 252 cells before padding and the total padded grid is capped at 1.5 million samples. Surface nets rebuild indexed triangles. A bounded contact pass bridges ambiguous diagonals, separates disconnected vertex fans and rejects unresolved edge conflicts. Voxel size trades detail for work. Thin walls, tiny holes or narrow gaps can disappear or merge. Smoothing may shrink features. Open meshes are rejected.
- Decimation ranks short interior edges by length and normal agreement. It protects boundaries and steep folds, checks neighbor links and rejects face reversals. Up to ten passes run. The mesh can stop above target. These are local checks. Neither remeshing nor reduction guarantees the absence of self-intersections.
- The renderer reuses indexed scene data for dense sculpt selection, omits the ordinary edge selection cage and caches projected triangle candidates in screen tiles. Orbit invalidates that cache. Mask buffers live only in the optional viewer while needed. A committed geometry edit still uploads the evaluated mesh. The core stores typed edits and the active mask. Inactive levels are rebuilt during replay. See [results](RESULTS.md) and [package checks](PACKAGING.md).
