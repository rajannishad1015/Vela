# Phase 28 · Geometry Nodes

A Geometry Nodes modifier runs a graph on the polygon mesh from the preceding row. Wires connect mesh, point and numeric field sockets. The graph remains editable in the .vela project. All 17 node types run in the Rust core without Blender, a GPU or a scripting runtime.

## Change the Helix tower

1. Windows users can run **Start-Viewport.cmd** and choose **G**. On Linux use `./bin/vela-mcp --root exports --view Helix.vela`. Pick camera **Overview** and mesh **Helix floors**.
2. Press **Tab** then **H**. Select **02 Geometry Nodes**. The graph appears below the viewport. Its input is one beveled floor.
3. Click the **Math** card. The multiply operation takes **Index** in A and 5.2 in B. Set B to zero and click **Update**. The floors align. Change B to −4 to twist in the opposite direction. **Ctrl+Z** undoes one committed edit.
4. Click **Line** to edit the number of floors or the vertical step. The glass core and roof belong to separate objects. Adjust those separately if you change the tower height.
5. Use **Ctrl+S** to save a new copy after updating. Keep the .vela for the nodes and layout. GLB, the native renderer and the optional Blender bridge receive evaluated geometry.

## Start a new graph

Select an editable box and press Tab, H, **+ Add modifier**, **Geometry Nodes**. Select the new row if needed. The initial graph passes Group Input straight to Group Output. Click **+ Add node** to add a Line and an Instance on Points node. Drag their headers apart.

- Click the green output dot on Group Input, then the green Mesh input of Instance on Points.
- Connect the blue output on Line to Points. Click Instance on Points and choose **Use as output**. Connecting its green socket to Group Output works too.
- Click **Update** once all required inputs are connected. **Reset** restores the committed graph. **ON/OFF** bypasses the modifier for both display and export.
- To unlink, right-click an input. To replace a link, pick another source and click that input. Use **Delete node** to remove the selected card. Choose another output before deleting the output source.
- Drag the empty canvas to pan. **Home** restores its starting position. Resize the panel by its upper border. Fields and card positions are local drafts until Update. Leaving the editor or switching rows can discard drafts. Correct an invalid graph in place or reset it.

The graph is a standard [modifier row](STACK.md). It can be moved, disabled, duplicated, replaced, removed or applied through the selected row. Applying bakes the current output into the base along with earlier operations. Use a separate save before applying.

## Node reference

Green means mesh, blue means points and gold means a scalar field. An index is zero-based in the receiving point or vertex list. Positions and sizes are in local metres.

| Node op | Ordered links | Parameters and output |
|---|---|---|
| input | — | Current incoming mesh |
| box | — | size_m as three positive dimensions |
| cylinder | — | radius_m, height_m and segments from 3 to 256 |
| transform | Mesh | position_m, rotation_deg and positive scale, each XYZ |
| join | Mesh, Mesh | Combined mesh with distinct vertices |
| set_position | Mesh, optional field | Add delta_m multiplied by the field per vertex |
| line | — | count, start_m and delta_m |
| grid | — | cols, rows and spacing_m as two positive numbers, centered in XY |
| circle | — | count of at least three and positive radius_m in XY |
| mesh_points | Mesh | One point per polygon cage vertex |
| scatter | Mesh | count and seed for repeatable area-weighted surface points |
| offset_points | Points, optional field | Add delta_m multiplied by the field per point |
| instance_on_points | Mesh, Points, optional scale, optional Z rotation | Positive uniform scale defaults to 1 and Z degrees to 0. Produces a realized mesh |
| index | — | Current element number |
| value | — | A constant number named value |
| random | — | Seeded variation between min and max, with unsigned 32-bit seed |
| math | Optional A, optional B | mode and fallback numbers a and b. Modes are add, subtract, multiply, divide, min, max, sine and cosine. Trig takes A in radians |

## MCP example

Pass this request to vela_edit in a fresh project. Inputs use stable local IDs, independent of card position or array order. Zero skips a defaulted field. The order of instance sockets is mesh, points, scale, Z rotation.

```json
{
  "project":"p1","expected_revision":0,"request_id":"tower-1",
  "operations":[
    {"op":"box","name":"Floors","size_m":[3.28,2.08,0.116]},
    {"op":"modify_mesh","id":"n1","steps":[
      {"op":"bevel","width_m":0.047},
      {"op":"geometry_nodes","output":5,"nodes":[
        {"id":1,"op":"input","at":[22,11]},
        {"id":2,"op":"line","count":18,"start_m":[0,0,0],"delta_m":[0,0,0.351],"at":[22,88]},
        {"id":3,"op":"index","at":[215,141]},
        {"id":4,"op":"math","mode":"multiply","inputs":[3],"a":0,"b":5.2,"at":[414,115]},
        {"id":5,"op":"instance_on_points","inputs":[1,2,0,4],"at":[620,20]}
      ]}
    ]}
  ]
}
```

Read the graph with vela_inspect.

```json
{"id":"n1","fields":["stack","modifiers"]}
```

To change the example, copy stack entry 1 and edit node 4's b. Use modify_mesh with action replace, index 1 and the full changed step as the only member of steps. Check expected_revision and use a new request_id. A dry_run checks type, connectivity and resource constraints before committing.

## Evaluation and limits

Node IDs are 1–64 and unique per graph. Each stack accepts 256 nodes total. Point generators stop at 16,384 points. Output must be a mesh. The engine validates links on every branch and evaluates only branches feeding the selected output. It releases intermediate geometry after the last consumer and reuses scalar values for a given element. It records cumulative intermediate payloads against a 32 MiB graph budget. This is an accounting bound, not process RSS. Existing 64-step recipe, 8 MiB storage, polygon, render vertex, work and undo budgets still apply.

Instances expand to real polygons for downstream operations. Split a large setup into smaller objects. The viewport cage is limited to 16,384 positions, 20,000 faces and 80,000 corners for ordinary polygon editing. Larger graphs may need MCP. There is no automatic welding, surface-normal alignment, arbitrary script execution, material node graph or persistent GPU instancing. This version uses explicit Update to avoid solving graphs during pointer motion. Follow [UV protections](MODIFIERS.md) and finish topology before painting or binding rigs.

A saved graph requires project schema 18 even if muted. Older scenes keep their minimum schema. Opening a malformed project or submitting a cyclic or type-incompatible graph fails without publishing a partial edit.
