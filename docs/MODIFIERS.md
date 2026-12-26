# Vela 0.28 · Native polygon editing

## Phase 28 · Geometry Nodes

Use the [node guide](NODES.md) for the Helix example, socket types, limits and a complete vela_edit request. Add geometry_nodes through modify_mesh or press Tab, H and add a Geometry Nodes modifier. The graph is editable until applied. Update commits the draft. Use vela_inspect with the stack field to read the saved graph. This step requires schema 18 even when disabled.

Read [the modifier stack guide](STACK.md) for mirror and array, the editable modifier panel, stack operations in modify_mesh and schema 17. In Edit mode press H to open or close Modifiers.

See [Phase 26 mesh editing](REGIONS.md) for multi-face extrusion, inset and deletion, fill, bridge, dissolve and collapse. The commands use modify_mesh. Geometry using these steps requires schema 16.

See [rigging](RIGGING.md) for armature, auto_weights, weight_paint, pose_bone, ik, clear_ik, reset_pose, unbind and rig inspection. Rig after modeling. Save .vela to keep live IK constraints. GLB and Studio transfer the solved pose and editable skin.

See [Phase 16 retopology and baking](RETOPO.md) for retopology, quad_remesh, optimize_mesh, bake_normals and PNG normal export. Press T in Edit or Sculpt to open the panel.

See [Phase 15 detail tools](DETAIL.md) for multires levels, masks, voxel remeshing, decimation, dense mesh support and schema 9.

See [sculpt mode](SCULPT.md) for local brush strokes, adaptive triangle splits, Simplify and schema 8. Complete sculpting before seams and UV work. Use the sculpt step inside modify_mesh through vela_edit.

See [manual seams, UV editing and paint layers](LAYERS.md). Schema 7 preserves these edits. Previews, GLB and Studio receive the visible base color composite.

Finish topology edits before [UV unwrapping and texture painting](PAINTING.md). Select a mesh, press Tab, then U to unwrap or P to open the paint workspace. A stack with only Phase 12 unwrap and earlier steps uses schema 6.

Vela 0.9 adds modify_mesh to the existing vela_edit tool. It shares the Rust scene, history, selection and project format. The desktop viewer displays changes made through MCP. It offers object picking, orbit, pan and zoom. Phase 10 also supports [direct component selections and edits](EDITING.md). No browser, Node.js, network or Blender process participates in mesh editing.

## Change the Twin Bore chassis

Open the bundled TwinBore.vela in a clean session. If the current project is dirty, save a fresh generation first. Check vela_status and use the actual project and revision in each call. The following calls assume an empty p1 session at revision 0. The example opens at revision 1.

Use vela_project.

```json
{"action":"open","project":"p1","expected_revision":0,"filename":"TwinBore.vela"}
```

Use vela_inspect to read node n4, the Chassis. The first step is a 0.14 m chamfer. Two cylindrical differences and a cleanup step follow. Separate brass bushings are independent geometry.

```json
{"id":"n4","fields":["name","resource","stack","cage","triangles"],"cage_start":0}
```

Use vela_preview to open a synchronized viewport. The Windows launcher also opens an editable copy of the saved sample with option 6.

```json
{"action":"open","project":"p1","revision":1,"preset":"studio","camera":"n24"}
```

Use vela_edit. A dry run returns proposed resource changes without changing the scene.

```json
{"project":"p1","expected_revision":1,"request_id":"check-edge","dry_run":true,"operations":[{"op":"modify_mesh","id":"n4","index":0,"remove":1,"steps":[{"op":"bevel","width_m":0.07}]}]}
```

Commit with a fresh request ID.

```json
{"project":"p1","expected_revision":1,"request_id":"apply-edge","operations":[{"op":"modify_mesh","id":"n4","index":0,"remove":1,"steps":[{"op":"bevel","width_m":0.07}]}]}
```

To keep the changed stack, use vela_project save_copy with expected_revision 2 and a new filename such as TwinBore-Narrow.vela. To revert, call vela_history with action undo, project p1, expected_revision 2 and a fresh request_id. Re-read status after each operation. Repeating a committed request ID requires exactly the same arguments.

## Build from an empty p1 scene

A batch may create and modify the same object. Coordinates are in metres, Z up. Booleans are in the local coordinates of the unscaled target. Node placement is separate.

```json
{
 "project":"p1","expected_revision":0,"request_id":"machine-001",
 "operations":[
  {"op":"box","ref":"blank","size_m":[4,2.5,0.96]},
  {"op":"modify_mesh","id":"$blank","steps":[
   {"op":"bevel","width_m":0.14},
   {"op":"boolean","mode":"difference","tool":{"type":"cylinder","center_m":[-1.13,0,0],"radius_m":0.48,"height_m":2,"segments":32}},
   {"op":"boolean","mode":"difference","tool":{"type":"cylinder","center_m":[1.13,0,0],"radius_m":0.48,"height_m":2,"segments":32}},
   {"op":"optimize","tolerance_m":0.0000001}
  ]}
 ]
}
```

## Editing rules

Append steps by omitting index. At zero-based index, remove the specified number of existing steps and insert steps. Use an empty array to remove a nonempty range. The result is a mesh resource with a saved base cage. Existing linked nodes update together. Use make_unique first to isolate a copy. IDs, transforms, pivots, hierarchy and material assignments stay local. A primitive with a stack uses mesh transforms for sizing. A profile keeps its original set_profile workflow.

Request one id with cage_start to inspect 32 indexed vertices and 32 polygons at a time. Increment by 32 for subsequent pages. Vertex and face indices are local to the evaluated step. Recheck them after changes earlier in the stack. A box starts with face 0 on the bottom and 1 on top. Inset and extrusion preserve the cap index.

| Step | Arguments and scope |
|---|---|
| loop_cut | Directed edge, optional cuts and factor. See [modeling](MODELING.md). |
| knife | One face, two directed edges from and to, and two factors. |
| snap | Selected vertices, positive step_m and optional local axis and delta_m. |
| move | vertices contains unique vertex indices. delta_m is a three-vector. |
| inset | face and factor. The polygon scales toward its centroid. |
| extrude | face and signed distance_m along the face normal. Optional factor scales the new cap. |
| unwrap | padding and replace_uv. Creates a planar UV island per polygon. See [UV layout](PAINTING.md). |
| delete | face. Opens the mesh and compacts unused positions. |
| transform | Optional positive scale, XYZ rotation_deg and position_m applied to geometry in that order. |
| bevel | Positive width_m. One straight chamfer across all edges of a closed planar cage. Run before Boolean splits and subdivision. |
| boolean | mode is union, difference or intersection. tool is a box with size_m or a cylinder with radius_m, height_m and optional segments from 3 to 128. Optional center_m and rotation_deg. |
| subdivide | Catmull–Clark with a cubic boundary rule. levels defaults to 1 and accepts 1 through 4. |
| optimize | Weld positions with tolerance_m from 1e-9 to 1, prune duplicate and zero-area faces and compact indices. Large tolerances can merge separate features. |
| quads | Greedily join adjacent coplanar triangles into convex quads along shared diagonals. |
| triangulate | Split convex polygons with additional center points where necessary to retain collinear boundary edges. |

## Compatibility and limits

- The base may be a box, plane, cylinder, sphere or indexed mesh. Converting a primitive creates a local control cage. Primitive UVs are regenerated. For custom UVs, vertex moves, snapping and transforms preserve the supplied pairs. A topology change returns UV_CONFLICT until reproject is explicitly true on modify_mesh. Reprojection uses local planar coordinates with dominant-axis projection on flat faces and XY on smoothed output. Check texture seams after conversion. Per-face material editing is outside this release.
- Without Phase 13 steps or paint layers, unwrap requires schema 6. A stack with loop_cut, knife or snap and no unwrap requires schema 5. Older stacks still save as schema 4. Save under a new filename. Older schemas still load. GLB and Blender receive evaluated geometry. Native stacks remain editable in the .vela file. The earlier standalone Mesh Lab JSON and GLB import workflow is outside the native reader.
- Use consistently wound convex face rings. The polygon BSP checks oriented edges, joins split edges and rejects empty results. Near tangency, self-intersections, slivers and extremely small features can fail. The plane tolerance is 1e-7 m. This is a modeling tool with finite precision. Verify before manufacturing.
- Up to 64 steps, 100,000 cage positions, 100,000 faces, 400,000 corners and 512 vertices per polygon. Evaluated output is limited to 100,000 render vertices and 200,000 triangles per mesh. Hard normals can increase vertex counts. The Boolean inputs share a 4,096-polygon limit plus partition, depth and work guards. Each recipe has an 8 MiB accounting cap. Existing scene, batch, history and project budgets also apply. A failed operation rolls back the batch.

See [tool reference](TOOLS.md), [acceptance](ACCEPTANCE.md) and [results](RESULTS.md).
