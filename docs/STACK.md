# Phase 27 · Non-destructive modifiers

## Phase 28 · Geometry Nodes

Use the [node guide](NODES.md) for the Helix example, socket types, limits and a complete vela_edit request. Add geometry_nodes through modify_mesh or press Tab, H and add a Geometry Nodes modifier. The graph is editable until applied. Update commits the draft. Use vela_inspect with the stack field to read the saved graph. This step requires schema 18 even when disabled.

## Edit the Finch radio

1. On Windows open **Start-Viewport.cmd** and choose **F**. On Linux run `./bin/vela-mcp --root exports --view Finch.vela`. Choose camera **Front** and pick **Grille** in the object list.
2. Press **Tab** to edit the mesh, then **H** for Modifiers. The radio grille starts with one box. Bevel softens the corners, Array repeats the slat and Transform places the result.
3. Select **02 Array**. Change **Count** from 18 to 12 and **Offset X** from 0.145 to 0.224 m. Use **Update** to commit once. **Reset** restores the last committed values in that row.
4. Click **ON** beside Array to preview one slat. Click **OFF** to restore the copies. The switch affects the viewport, rendering and export together. Save a .vela copy to retain disabled rows and their settings.
5. Use **Up**, **Down**, **Copy** and **Remove** to change the order. Selecting another row discards uncommitted fields. **Ctrl+Z** and **Ctrl+Y** undo and redo commits. Press **H** or **Esc** to leave the panel. Use **Tab** to exit mesh editing.

## Available modifiers

| Modifier | Controls | Behavior |
|---|---|---|
| Bevel | Width in metres | Chamfer an eligible closed convex mesh |
| Subdivision | Levels 1–4 | Smooth the evaluated cage with Catmull–Clark subdivision |
| Array | Count 2–256 and local XYZ offset | Count includes the original. Copies share a recipe but have distinct evaluated vertices |
| Mirror | X, Y or Z, plane coordinate and Merge | Reflect one copy, reverse winding and optionally join seam vertices |
| Boolean | Union, intersection or difference | Edit a box or cylinder cutter in local space. The panel adds a cylinder by default |
| Transform | Translation, Euler angles and positive scale | Change the mesh at this point in the stack without changing the object transform |
| Triangulate | None | Convert polygons to triangles |
| Quads | None | Pair eligible triangles |
| Weld | Tolerance in metres | Merge close vertices using the existing optimize operation |

Mirror requires the input to be on one side of the local plane. Move the plane to the desired boundary and enable Merge to share seam vertices within 0.0000001 m and remove coincident interface caps. There is no automatic bisect. Array does not weld adjacent copies. Check for overlaps before downstream operations. An invalid operation leaves the original revision intact.

## Applying changes

**Update** keeps the row live. **Apply through this row** asks for confirmation, bakes the selected row and everything before it into a new polygon base, and retains subsequent modifiers. Enable or remove muted rows in that prefix first. Applying through sculpt, UV, remeshing and multires data is blocked. Undo can recover applied rows while that history entry remains in memory. Save a separate .vela before baking. GLB contains evaluated geometry.

The panel edits the procedural rows after the last fixed operation. Earlier edits that reference specific vertices or faces form the fixed input. Finish component edits before adding modifiers. A later component edit fixes the rows before it. Use undo or edit the original recipe carefully via MCP. Reordering never silently remaps component IDs. Rig bindings and UV protections still apply. The editor detaches a linked copy on a change. MCP updates linked geometry together unless make_unique is issued first.

## MCP example

Use this vela_edit request in a fresh project.

```json
{
  "project":"p1","expected_revision":0,"request_id":"fins-1",
  "operations":[
    {"op":"box","name":"Fin","size_m":[0.09,0.12,1.69]},
    {"op":"modify_mesh","id":"n1","steps":[
      {"op":"bevel","width_m":0.016},
      {"op":"array","count":18,"delta_m":[0.145,0,0]},
      {"op":"mirror","axis":"y","plane_m":0.2,"merge":false}
    ]}
  ]
}
```

Inspect the saved parameters with vela_inspect.

```json
{"id":"n1","fields":["stack","modifiers"]}
```

The stack is zero-based. Read modifiers.editable_from and modifiers.disabled before changing rows. In this example the following request mutes the mirror and changes the spacing in one transaction.

```json
{
  "project":"p1","expected_revision":1,"request_id":"fins-2",
  "operations":[
    {"op":"modify_mesh","id":"n1","action":"disable","index":2,"steps":[]},
    {"op":"modify_mesh","id":"n1","action":"replace","index":1,
     "steps":[{"op":"array","count":12,"delta_m":[0.224,0,0]}]}
  ]
}
```

For enable, disable, duplicate, delete, move or apply supply index and empty steps. Move also needs to_index, the final index. Replace requires exactly one procedural step. Without action the existing append and splice rules remain available. Use dry_run before substantial changes.

The existing 64-step, 8 MiB recipe, geometry, work and history budgets apply. Muted rows count toward the recipe size. The core stores one original cage and its recipe, with a bounded list of muted indices. It evaluates enabled steps in order on a commit. Reordering a large stack can take longer than editing a small part. There is no background evaluator or per-frame stack replay.

Schema 17 is required for mirror, array, a nonempty disabled list or a baked smooth base. Other projects retain their earlier minimum schema. Open a new-format file with 0.27 or later. Independent viewport and render switches and arbitrary object cutters are outside this version.
