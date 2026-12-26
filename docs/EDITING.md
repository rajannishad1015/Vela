# Vela 0.28 · Interactive mesh editing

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

See [Loop Cut, Knife and snapping](MODELING.md) for Phase 11 controls.

## First edit

On Windows extract the entire archive to a writable local NTFS folder. Run Check-Vela.cmd and open Start-Viewport.cmd. Choose **7** for Workshop. On Linux run the command below from the extracted folder with SDL2 and OpenGL 3.3 available.

```sh
./bin/vela-mcp --root "$PWD/exports" --view Workshop.vela
```

1. Click the teal Keycap or its object list entry. The camera label shows n4. Press **Tab** or click **Edit mesh**. The panel should show 24 vertices, 44 edges and 22 faces.
2. Press **3**, then click the recessed center of the top. Drag the blue Z handle a little downward to deepen the recess. The wire outline previews the move. Release to update geometry, lighting and shadows. Use Ctrl+Z to restore the shape.
3. Press **2**, pick a long side edge and drag a handle. Undo. Press **1**, choose a corner, then Shift-click another. Press G then X, move the pointer and click or press Enter. Esc cancels an unfinished move.
4. Select one face again. Adjust the scale and press I for an inset. Change the distance and press E to extrude the inner cap. Check the result from several angles.
5. Press **Ctrl+S**. Wait for a new VelaEdit filename. The original remains untouched. Option **8** opens the editor save with the greatest timestamp in exports. For a specific generation use --view with the plain filename under the same root. Recoveries are handled separately in [recovery](RECOVERY.md).

## Controls

| Action | Input |
|---|---|
| Select a whole object | Left-click in object mode or use the object list |
| Enter or exit mesh editing | Tab or the toolbar |
| Select components | 1 vertex, 2 edge, 3 face. Changing mode clears the selection |
| Add or subtract | Shift-click, A selects all, Esc clears. Click empty space to clear |
| Move | Left drag, or G then move and click or press Enter. Esc cancels before commit |
| Local direction | Drag an arrow or its letter. X, Y or Z sets an axis. Repeat the key or click Free to unlock |
| Measured movement | Select an axis and adjust the signed metre slider. Move + applies that value and Move − reverses it |
| One face | E extrudes by the signed distance, I scales a new inner cap, Delete removes the face and opens the boundary |
| Navigate | Right drag orbits in edit mode. In object mode left drag orbits and right drag pans. Middle drag pans in either mode. Wheel zooms, F frames the object outside edge mode, Home fits the scene |
| Display | V cycles presets. Numpad 1, 3 and 7 select front, side and top. Entering edit mode clears a pinned comparison |
| History | Ctrl+Z undoes. Ctrl+Shift+Z or Ctrl+Y redoes. History steps clear component selection |
| Save | Ctrl+S writes a fresh .vela generation. The title-bar close button prompts for outstanding edits |

## Behavior and limits

- This is single-object polygon editing in local metres. A nonuniform parent scale also scales local movement. An edge moves its two endpoints. A face moves its boundary. Multi-selection moves shared vertices once. Linked duplicates separate in the same transaction on first edit. Undo restores the link. Use [native operations](MODIFIERS.md) through MCP to intentionally update all linked instances.
- Front-facing rings guide selection. Face picking uses nearest projected depth on the active mesh. Point and edge hit tests also check active-mesh depth. X-ray includes back-facing rings and relaxes point and edge depth rejection. It cannot cycle overlapping faces. Other objects do not mask the edit overlay. An outline can show a partially occluded feature. Orbit, zoom or use X-ray. A face crossing the near plane is skipped.
- Box, plane, sphere, cylinder and indexed mesh inputs use the same evaluated polygon cage as vela_inspect. Profiles keep their parameter editor through set_profile. The first primitive edit converts the primitive to a mesh and may change its generated UVs. Custom UVs survive moves. Topology changes that require explicit reprojection are rejected in the GUI. The original [modifier limits](MODIFIERS.md) apply including 64 steps per resource. Save does not reset that count. Unsupported or degenerate edits leave the previous revision intact. Self-intersection is possible.
- The polygon editor is capped at 16,384 vertices, 20,000 polygons and 80,000 corners. Larger geometry remains viewable within the scene limits and can use MCP. Phase 11 modifier steps use schema 5. Vertex welding, stack reordering and boolean construction remain available through the existing tools.
- In a live MCP window, the GUI and client share one scene, revision and undo queue. A successful external revision clears active component editing. Refresh vela_status before the next call. A standalone window has an independent session. Closing a live window leaves the server scene in memory. Save before stopping a client, closing via MCP or ending a session. Automatic recovery is opt-in.
- Only the bounded active cage is requested on entry or refreshed after edits. Pointer movement updates an overlay on the existing scene texture. Geometry is committed once per completed gesture. Camera, preset, scene, lighting and object selection changes trigger a fresh 3D pass. The preview tool still exports the scene without the editor controls.
