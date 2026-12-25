# Phase 17 · Armatures, weight painting and inverse kinematics

## Phase 18 · Reach

Use [animation](ANIMATION.md) to key a live IK target or local bone rotations. Delete dependent tracks before removing goals.


## Pose the Atlas arm

1. On Windows extract to a new writable directory and run Check-Vela.cmd. In Start-Viewport.cmd press **A** for Atlas or **W** for AtlasAuto. On Linux use `./bin/vela-mcp --root "$PWD/exports" --view Atlas.vela`. Both demos use camera n12 and the same five bones.
2. Click the amber arm, then press **Tab**. A bound mesh opens directly in the Armature panel. Select Forearm. Drag the gold IK ring near the wrist. The shoulder and forearm follow the target with constant bone lengths. Esc cancels a drag and release commits a single edit. The drag plane follows the view. Orbit to change the depth direction.
3. Change the **Chain** length before dragging. The target belongs to the selected bone. Pole −X or +X changes the bend direction. Auto uses the initial bend where possible. The target error is in local metres. At an unreachable target the arm cannot extend past its length. Each bone can belong to one IK chain at a time. Release an existing chain before creating an overlapping one.
4. **Release IK** keeps the solved rotations. The XYZ controls set absolute local rotation offsets in degrees. Apply XYZ after releasing IK on a constrained bone. **Reset pose** clears all IK targets and rotation offsets. Ctrl+Z and Ctrl+Y undo and redo edits. Ctrl+S saves a new .vela generation. Tab exits.
5. Choose **Weight Paint**. Select a bone in the hierarchy. Blue means little influence, red means full influence. Set weight and radius. Drag to assign a value or hold Ctrl through release to erase. The brush projects through the active mesh and affects back-facing vertices as well. It can affect nearby parts. Limit a stroke to 8,192 vertices. Rebuild automatic weights replaces manual edits. Review both versions before saving.
6. AtlasAuto uses distance weights and two smoothing passes. Atlas uses the same initial binding, followed by weight painting to rigidly assign the mechanical pieces. The two examples show why a hard joint may require manual correction.

## Create or change a rig

On an unbound mesh press Tab then **R** or click Armature. Choose X, Y or Z and the number of segments. Create armature places an evenly spaced chain from the negative end of the local bounding box to the positive end. Pick an axis with nonzero extent. Use the MCP bone list for arbitrary heads, tails, names and branches.

Under **Edit armature**, adjust a tip in rest coordinates. Moving it also moves the heads of attached children. Extrude child extends the selected bone's direction. Both actions rebind, regenerating weights and clearing the pose. **Unbind to rest** restores the original resource including its editable modifier stack. Save a copy before rebinding or unbinding. Topology operations require unbinding. Rig edits detach the selected object's geometry from linked instances. The object ID and material binding remain stable.

## MCP example

Send the following to vela_edit on a fresh p1 at revision 0. For an existing scene use the current IDs and revision. A binding automatically computes weights.

```json
{
  "project":"p1",
  "expected_revision":0,
  "request_id":"rig-example-1",
  "operations":[
    {"op":"sphere","name":"Flex","radius_m":1,"rings":12,"segments":24,"ref":"body"},
    {"op":"armature","id":"$body","smooth":1,"bones":[
      {"name":"Upper","head_m":[0,0,-1],"tail_m":[0,0,0]},
      {"name":"Lower","parent":0,"head_m":[0,0,0],"tail_m":[0,0,1]}
    ]},
    {"op":"ik","id":"$body","bone":1,"length":2,"target_m":[0.5,0,0.6],"pole_m":[-1,0,0.5]}
  ]
}
```

Use vela_inspect on one object. The full rig includes rest bones, local quaternions in XYZW order, posed heads and tails, IK goals, residual errors and a page of 32 vertex influences. Increment cage_start by 32. With fields set to armature only, inspection returns just the counts. Use these indexed vertices for painting. UV seams can give one physical point multiple indices.

```json
{"id":"n1","fields":["rig","cage"],"cage_start":0}
```

Send this second vela_edit request to freeze the pose, adjust a joint and paint three vertices. Each successful batch advances one revision. Use vela_history to undo the whole batch.

```json
{
  "project":"p1",
  "expected_revision":1,
  "request_id":"rig-example-2",
  "operations":[
    {"op":"clear_ik","id":"n1","bone":1},
    {"op":"pose_bone","id":"n1","bone":1,"rotation_deg":[0,24,0]},
    {"op":"weight_paint","id":"n1","bone":0,"vertices":[0,1,2],"weight":0.95,"strength":0.7}
  ]
}
```

| Operation | Fields besides op and id | Effect |
|---|---|---|
| armature | bones, optional smooth and replace | Bind a mesh. Rebinding requires replace set to true. |
| auto_weights | optional smooth from 0 to 4, default 1 | Recompute all weights in rest space. Keep current pose. |
| weight_paint | bone, vertices, weight, optional strength | Assign weight in 0–1 and rebalance other influences. Strength defaults to 1. |
| pose_bone | bone, rotation_deg | Set an XYZ offset relative to the parent, with axes aligned to object space at rest. |
| ik | bone, length, target_m, optional pole_m | Set or replace an end target. Length counts the tip bone. |
| clear_ik | bone | Release a target while retaining the solved rotation offsets. |
| reset_pose | None | Return to rest without changing painted weights. |
| unbind | None | Remove the skin and return the original shape. |

## Interchange, performance and limits

- Up to 64 bones per binding with distinct names up to 63 UTF-8 bytes. Parent indices start at 0 and must precede children. The minimum length is 0.00001 m. IK requires connected segments. Separate roots and offset branches are allowed. There is one rig per bound mesh, with up to 8,192 displayed bones in a scene.
- Automatic weighting uses inverse squared point-to-segment distance with a length-dependent softening term, squared again for falloff. Optional neighbor averaging smooths weights along triangles. Coincident seam positions share the initial result. Four influences are retained and quantized into four joint bytes and four normalized weight bytes summing to 255. Linear blend skinning can lose volume under twist. A single bone always has full influence. This first version has no envelope editing, joint limits, collision constraints, animation timeline or keyframes.
- The solver aims one bone directly and uses the cosine rule with a bend plane for two. Longer chains use up to 32 FABRIK iterations and a pole-guided initial arc. Inspect the residual for near-straight, folded or unreachable goals. Chain length is 1–16. Several disjoint chains can be active. Geometry validation rejects collapsed triangles and cancelling normals. A pose can still self-intersect.
- A binding accepts up to 65,536 evaluated vertices and 100,000 triangles. A batch has 32 million rig work units, including smoothing passes. The 16 MiB scene geometry budget and 16 MiB history budget still apply. Auto weighting temporarily allocates up to two vertex-by-bone float arrays. Rest geometry and packed weights are shared between poses. The viewport computes drag previews on the CPU and displays the weight heatmap on the GPU. The authoritative edit occurs on release.
- Keep the schema 11 .vela for exact rest geometry, rotation offsets, weights and live goals. Earlier unbound projects retain their previous schema. GLB exports rest geometry, JOINTS_0, WEIGHTS_0, inverse bind matrices and the solved joint hierarchy. Studio creates native Blender bones, groups, an armature modifier and a solved rotation pose. Both omit Vela's live IK controls. Use the original project to adjust those controls.

See [results](RESULTS.md), [recovery](RECOVERY.md) and [acceptance](ACCEPTANCE.md).
