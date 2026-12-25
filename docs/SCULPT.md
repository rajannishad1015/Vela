# Sculpt mode · Vela 0.17

See [rigging](RIGGING.md) for armature, auto_weights, weight_paint, pose_bone, ik, clear_ik, reset_pose, unbind and rig inspection. Rig after modeling. Save .vela to keep live IK constraints. GLB and Studio transfer the solved pose and editable skin.

See [Phase 16 retopology and baking](RETOPO.md) for retopology, quad_remesh, optimize_mesh, bake_normals and PNG normal export. Press T in Edit or Sculpt to open the panel.

See [Phase 15 detail tools](DETAIL.md) for multires levels, masks, voxel remeshing, decimation, dense mesh support and schema 9.

## Try the owl

Windows users can open Start-Viewport.cmd and choose **S**. On Linux run `./bin/vela-mcp --root "$PWD/exports" --view Kiko.vela` from the extracted package. Click the turquoise forehead above the eyes. The eye parts, feathers, bill, wings and base are separate objects. Press **Tab** to edit the selected mesh, then **S** to sculpt.

1. Start with **Draw**. Turn on Mirror X and drag from one eyebrow toward the ear. The rings indicate the outer radius and the hard center. The second ring on the opposite side shows the mirrored sample while dragging.
2. Release to commit. Press **Ctrl+Z** to undo the whole stroke. **Ctrl+Y** redoes it. Hold **Shift** before pressing the mouse button to smooth. Hold **Ctrl** before starting to reverse the brush. The gesture keeps its starting modifiers.
3. Select **Wire** in the top bar to see the triangles. Toggle dynamic topology with **D**. With it on, increase Edges per radius to add finer detail. With it off, a stroke moves existing vertices. The first sculpt operation triangulates a polygon cage even when refinement is off.
4. To reduce local detail, choose **Simplify** and decrease Edges per radius. Drag over a dense patch. Repeat for another pass. Switch back to Studio or Clay to inspect the result.
5. **Esc** cancels an active drag. **S** returns to mesh editing. **Tab** leaves edit mode. **Ctrl+S** saves a new .vela generation. Windows launcher option **8** reopens the newest numbered editor save.

Right-drag orbits, middle-drag pans and the wheel zooms between strokes. **[** and **]** resize the brush. **X** toggles local X symmetry. **G** selects Grab. Control radius, strength and hardness independently. The selected surface receives the stroke even when another object is in front of it. Orbit to an unobstructed view.

## Brush reference

| Brush | Effect |
|---|---|
| Draw | Raise a ridge along the weighted patch normal. Invert to carve. |
| Clay | Build toward an offset plane. High points receive less material. |
| Inflate | Push along the individual vertex normals. |
| Smooth | Average neighboring positions with a falloff at the rim. |
| Pinch | Pull points toward the brush axis. |
| Crease | Cut a narrow groove and pinch its banks. |
| Flatten | Move toward the plane through each sample. |
| Grab | Drag the initial patch in the view plane, up to four radii. |
| Simplify | Merge short interior edges in one pass. Strength limits the number of candidates. |

## Native MCP

Use the existing vela_edit tool. The example assumes a unit-radius sphere named n1 at revision 1. Its mirrored stroke raises two patches on the negative Y side. Read the current revision and ID before editing a different scene.

```json
{
  "project": "p1",
  "expected_revision": 1,
  "request_id": "owl-brows-1",
  "operations": [{
    "op": "modify_mesh",
    "id": "n1",
    "steps": [{
      "op": "sculpt",
      "brush": "draw",
      "points_m": [[0.38, -0.92, 0]],
      "radius_m": 0.39,
      "strength": 0.31,
      "hardness": 0.5,
      "mirror_x": true,
      "detail_m": 0.1
    }]
  }]
}
```

- Use the lowercase brush names above and 1–64 local XYZ samples in metres. Radius ranges from 0.00001 to 100,000 m. Strength is greater than zero through 1. Hardness is 0–1 and defaults to 0.5. Both mirror_x and invert default to false. Invert has no effect on Simplify. Grab requires one sample and a nonzero delta_m vector of at most four radii. Other brushes omit delta_m.
- Omit detail_m to work on existing triangles. Supply a target length between radius_m / 32 and radius_m for local splitting. Simplify requires detail_m. The desktop slider divides the sampled radius by 2–14. A larger divisor produces a smaller target length.
- The viewport detaches linked geometry on the first successful stroke. MCP follows the normal linked modifier rules. Include make_unique before modify_mesh in the same batch to isolate one instance. Inspect the stack and paged cage through vela_inspect. Use [splicing](MODIFIERS.md) to replace a stroke.
- The core writes the original cage and typed steps to schema 8 for ordinary sculpting or schema 9 for Phase 15 features. Projects without any Phase 15 feature keep their previous minimum schema. [Recovery](RECOVERY.md) saves the same editable data. GLB and Studio receive the evaluated geometry. Keep the .vela file to retain brushes and history of the recipe.

## Limits and safeguards

Sculpt before painting and UV work. Existing manual seams and UV islands block a stroke. The viewport also blocks explicit mesh UVs. MCP can discard original vertex UVs only with the explicit reproject flag described in [modifiers](MODIFIERS.md). The shape receives smooth indexed normals and generated planar coordinates. Profiles keep their own editor. Texture reprojection across a changing mesh and pressure input remain outside this implementation.

The brush samples the front surface of the selected cage and affects a sphere in local space. Very thin surfaces can also move on their opposite side. On a nonuniformly scaled object a circle on screen approximates this local footprint. Mirror X reflects brush samples around the local origin. It does not rebuild an asymmetric mesh. The default drag uses a temporary mesh in the viewer. The authoritative double-precision edit runs on release. A changed scene, focus loss or cancellation discards the temporary mesh.

Refinement considers triangle bounds around the samples. It shares each midpoint across adjacent triangles and uses transition triangles at the boundary. Up to eight rounds run per stroke. Detail is a target and does not guarantee uniform spacing. Simplify uses disjoint interior collapses and checks the neighboring vertices and face orientation. Edges on open boundaries are protected. Folds, missed strokes and invalid sizes reject the edit. These local checks do not detect global self-intersections.

Sculpting accepts 65,536 vertices and 100,000 triangles. Polygon editing retains limits of 16,384 vertices and 20,000 faces. There are up to 64 modifier steps per mesh including previous modeling operations. A drag samples at roughly one quarter of a radius, with a 3 px minimum, and stops accepting samples at 64. Release and begin another stroke to continue a long path. The existing total work budget of 12 million units, memory limits and 16 MiB undo budget also apply. At a full stack use undo or replace a step. Saving and reopening preserves the stack length. Reduce detail or shorten strokes if a limit is reached. See [measured results](RESULTS.md).
