# Vela 0.27 · Connected faces and boundary loops

Read [the modifier stack guide](STACK.md) for mirror and array, the editable modifier panel, stack operations in modify_mesh and schema 17. In Edit mode press H to open or close Modifiers.

## Try it on Facet

1. Open **Start-Viewport.cmd** and choose **Q**. On Linux run `./bin/vela-mcp --root exports --view Facet.vela`.
2. Pick **Key 1** from the object list. Press **F** in object mode to frame it, then **Tab** and **3**. Click the orange top away from the white dot. The printed marks are separate objects.
3. Press **L** to select both top triangles. Set a scale of 0.8 and press **I**. Both triangles stay selected. Set a small positive distance such as 0.02 m and press **E**. Orbit with right drag. Check that the outside rim is continuous.
4. Press **Ctrl+Z** twice. Select both triangles again and press **Delete** to open the top. Press **2**, click one edge of the opening and press **L**, then **F** to cap it with a quad.
5. To keep the original sample, save a new copy. Keep the .vela file for editable history in the modifier stack. GLB exports the evaluated mesh. Session undo history stays local.

## Selection and operations

Use the Select tool in Edit mode. Shift-click toggles individual elements. Face selection with L starts at the lowest selected face ID. To choose a different seed, clear first. Edge selection with L expands all picked boundary edges. The viewer builds adjacency on demand.

| Mode | Key | Step | Valid input |
|---|---|---|---|
| Face | E | extrude_region | One edge-connected planar patch with matching normals, one boundary and a nonzero signed distance in local metres |
| Face | I | inset_region | Same, with a convex perimeter. Scale about the mean of the boundary vertices by a factor from 0.001 to 0.999 |
| Face | Delete | delete_faces | Distinct faces. Leave at least one face |
| Edge | D | dissolve_edge | Two adjacent coplanar faces forming one convex polygon |
| Edge | C | collapse_edge | Merge one edge to its midpoint. The surrounding fan must remain connected and consistently oriented |
| Edge | F | fill_loop | One complete planar convex open loop |
| Edge | B | bridge_loops | Two disjoint open loops with equal vertex counts. Each connecting quad must be planar and convex |

Single-face viewport commands retain their earlier behavior. In edge mode F fills a hole. Use F in object mode to frame. For a bridge, Shift-click one edge on each opening, then press L and B. The bridge minimizes the sum of squared connector lengths over cyclic alignments with the opposite winding. There is no automatic resampling or twist control.

## MCP example

Pass this to vela_edit on an empty project. The box top becomes two triangles with a shared diagonal. The two operations move that diagonal with the cap. Walls are created only at the perimeter.

```json
{
  "project": "p1",
  "expected_revision": 0,
  "request_id": "facet-01",
  "operations": [
    {"op":"box","name":"Key","size_m":[1,1,1]},
    {"op":"modify_mesh","id":"n1","steps":[
      {"op":"knife","face":1,"from":[4,5],"to":[6,7],"factors":[0,0]},
      {"op":"inset_region","faces":[1,6],"factor":0.7},
      {"op":"extrude_region","faces":[1,6],"distance_m":0.25}
    ]}
  ]
}
```

Expect 16 vertices, 15 polygons and 1.1225 cubic metres. Inspect the current cage after topology changes. Face and vertex IDs are zero-based and local to the input to each step. For delete_faces use an array named faces. For collapse_edge and dissolve_edge supply edge as two vertex IDs. For fill_loop or bridge_loops use edges as an array of vertex pairs in any order. Edge direction is recovered from face winding. A failed step rejects the whole transaction.

## Limits

The stack allows 64 steps and 8 MiB. Face lists accept up to 16,384 entries subject to existing cage, request and work limits. Each fill or bridge loop and each convex inset or dissolve perimeter is limited to 512 vertices. Complete modeling before UV seams, unwrapping, multires detail and rigging. Explicit reprojection is required to discard custom UVs. The checks guard local topology. Inspect deep extrusions for intersections with remote faces.

Projects using the new steps require schema 16. Earlier recipes retain their original minimum format. Older engines cannot open schema 16. Preserve a copy when exchanging projects. The nine MCP tool names remain unchanged.
