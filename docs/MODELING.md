# Phase 11 · Loop Cut, Knife and snapping

See [manual seams, UV editing and paint layers](LAYERS.md). Schema 7 preserves these edits. Previews, GLB and Studio receive the visible base color composite.

Finish topology edits before [UV unwrapping and texture painting](PAINTING.md). Select a mesh, press Tab, then U to unwrap or P to open the paint workspace. A stack with only Phase 12 unwrap and earlier steps uses schema 6.

## Start in Workshop

On Windows choose option **7** in Start-Viewport.cmd. On Linux open the extracted project with the following command.

```sh
./bin/vela-mcp --root "$PWD/exports" --view Workshop.vela
```

Click the teal Keycap, then press **Tab**. Keep the original camera while learning. Use Esc to cancel a preview and Ctrl+Z after a commit. Save a fresh generation with Ctrl+S. The Windows launcher opens the latest editor save with option 8. See [editing](EDITING.md) for navigation and [recovery](RECOVERY.md) for session behavior.

## Loop Cut

1. Press **Ctrl+R** or choose Loop Cut. Hover the long horizontal seam above the front base. The orange lines show which quads will split.
2. Slide the pointer along that edge to offset the cuts. Hold Shift for centered spacing. Use the wheel or Cuts slider to choose 1 through 16 parallel loops. The status shows the number of crossed quads and slide position.
3. Click once to commit. New positions are selected as vertices. Drag the local arrows to shape the selected loops or clear the selection first.

The walk follows opposite edges through connected four-sided faces. It stops at an open boundary or a non-quad. A cut endpoint is inserted into the neighboring polygon so the two surfaces share the same edge segments. Front-facing previews can hide part of a loop. X-ray shows the reverse side. A nonmanifold, inconsistently wound, twisted or self-crossing strip can be rejected. Move the view closer when a dense mesh makes targeting difficult.

## Knife

Press **K**, click the left end of the long front seam, then click halfway up the right sloping edge of the same face. A gold line marks a candidate cut. A pink guide means another endpoint is needed. Shift centers a point on an edge. A nearby corner wins over an edge. Click the second endpoint to commit. A new cut needs a new K press.

This tool splits one convex polygon per stroke. It accepts corner-to-corner diagonals, corner-to-edge cuts and two edge points. Collinear boundary splits propagate into adjacent faces. Both endpoints must be on the same active polygon. It does not cut through an entire solid, trace a freehand path across multiple faces or weld unrelated vertices. Use the existing Boolean tools for solid removal.

## Snapping

In Select mode use the Snap menu. Shift+Tab toggles between Off and Grid. Select vertices, edges or faces. Drag a selection or press G and move the pointer. Choose X, Y or Z to restrict movement. A turquoise ring marks an acquired target. The snap settings belong to the current window.

| Mode | Behavior |
|---|---|
| Grid | Set the spacing in local metres from 0.001 to 10. The selection center lands on the nearest multiple. To grid aligns the selection immediately. Locked axes preserve the other coordinates. |
| Vertex | Move the selection center to an unselected corner near the pointer. |
| Edge midpoint | Move to a nearby edge midpoint. This mode also centers edge marks in Loop Cut and Knife. |
| Face center | Move to the arithmetic mean of the corners of a nearby polygon. |

Geometry targets are in the active mesh and exclude components touching selected vertices. Their search radius is 15 screen pixels. The overlay uses facing masks, so overlapping targets may need a different camera angle. An axis lock projects displacement onto that local axis. Snapping translates the entire selection together. It preserves relative offsets and does not merge indices. A collapsed edge or concave face can fail validation. Self-intersection is still possible. Grid applies to moves, not to cut fractions. Other feature targets become ordinary move modifiers when committed.

## MCP example

The existing nine tools are unchanged. In a new empty p1 at revision 0 call vela_edit with the following batch. For an existing scene first read vela_status and use its project and revision. Vertex indices and polygon indices are zero-based and refer to the cage at that point in the stack. Use vela_inspect with cage_start and fields cage and stack before referencing a changed mesh.

```json
{
  "project": "p1",
  "expected_revision": 0,
  "request_id": "cut-study",
  "operations": [
    {"op":"box","name":"CutBlock","size_m":[2,2,2],"color":"#18918F","ref":"block"},
    {"op":"modify_mesh","id":"$block","steps":[
      {"op":"snap","vertices":[4,5,6,7],"step_m":0.25,"axis":"z","delta_m":[0,0,0.18]},
      {"op":"loop_cut","edge":[0,1],"cuts":2,"factor":0.5},
      {"op":"knife","face":3,"from":[1,2],"to":[5,6],"factors":[0.35,0.65]}
    ]}
  ]
}
```

The result has 18 cage positions, 15 polygons and 9 cubic metres of volume. Windows option **9** opens the equivalent CutBlock.vela. Click the block and enter edit mode to see internal edges. A saved project restores the stack. The undo queue starts fresh.

| Step | Parameters |
|---|---|
| loop_cut | edge is an ordered pair of neighboring indices. factor defaults to 0.5 and accepts 0.001 to 0.999. cuts defaults to 1 and accepts 1 to 16. Offset i is measured from the first endpoint at fraction (i + 2 × factor) / (cuts + 1), starting with i equal to 0. |
| knife | face identifies a polygon. from and to are directed pairs on its boundary. factors supplies one fraction in [0,1] for each pair. Zero and one reuse the corresponding corner. |
| snap | vertices is a nonempty unique list. step_m accepts 0.000001 to 1000000. Optional delta_m is applied to the selection center before rounding. Optional axis is x, y or z. No displacement returns an error. |

## Scope and storage

The GUI automatically isolates linked instances on the first modification. MCP modifies linked resources together unless make_unique is used. The usual optimistic revisions, history budget and atomic rollback apply. All three new typed steps require schema 5. Earlier projects remain readable. Stacks containing only earlier steps still save as schema 4. Keep older versions in their own folders.

The two cut operations accept up to 200,000 input polygon corners within the native work budget. Existing [modifier limits](MODIFIERS.md) apply, including the 64-step stack cap. The interactive cage limit remains 16,384 vertices, 20,000 polygons and 80,000 corners. Grid snapping preserves custom UVs. The two cuts preserve the UV guard. A custom UV topology change requires explicit reproject through MCP and can alter seams.

Preview uses the same directed quad traversal as the Rust core. The viewer remembers the last hovered edge path. Moving over that edge changes projected line positions without evaluating the entire stack or updating the scene texture. Committing revalidates authoritative geometry and publishes the revision. Results and timings appear in [release evidence](RESULTS.md).
