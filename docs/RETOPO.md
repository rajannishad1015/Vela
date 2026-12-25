# Phase 16 · Retopology and normal baking

See [rigging](RIGGING.md) for armature, auto_weights, weight_paint, pose_bone, ik, clear_ik, reset_pose, unbind and rig inspection. Rig after modeling. Save .vela to keep live IK constraints. GLB and Studio transfer the solved pose and editable skin.

## Try the Solis flacon

1. On Windows extract a fresh folder and run Check-Vela.cmd. In Start-Viewport.cmd choose **T** for SolisHigh.vela or **B** for the finished Solis.vela. On Linux use `./bin/vela-mcp --root "$PWD/exports" --view SolisHigh.vela`. Both projects use camera n14.
2. Click the turquoise body, press **Tab**, then **T**. On the high mesh the active object has 36,480 triangles. Save a copy before topology edits. On a multires sculpt first use Detail to Apply the desired level and Clear its mask. Finish topology before authoring UVs.
3. With SolisHigh choose **Auto retopology** at 768 target faces. The demo produces 742 quads. Alternatively undo, set edge spacing to 0.16 m and choose **Quad remesh** for 734 quads. Both modes rebuild the surface. Density depends on geometry and lattice alignment.
4. Compare **Surface**, **Split** and **Cage** on the low mesh. Split shows the active polygon cage at left and normal shading at right. The overlay uses the active mesh's front-facing edges and can show through adjacent parts. Choose **Optimize mesh order** before UVs. This may renumber vertices and faces. Refresh any external selections.
5. Keep Source at **Stack** and select **512**. **Unwrap & bake** creates one UV chart per polygon and transfers the high surface normals in one undoable edit. Existing UVs use **Bake normal map**. Enter a separate source's numeric node ID to transfer from another aligned object. Return to 0 for Stack. Use **Rebake & replace map** only when ready to replace an existing image.
6. **Export PNG** writes a fresh VelaNormal file in exports. Ctrl+S saves a new .vela generation. Ctrl+Z undoes one transaction and Ctrl+Y redoes it. T leaves the panel. Tab exits Edit mode. Reopen a saved generation with Windows choice 8. The included Solis.vela is already baked.

## Reproduce through MCP

For a fresh p1 at revision 0 send this to vela_edit. Use the active project, revision and IDs for an existing scene. The nine tools are unchanged. The viewer makes linked geometry unique for edits. In MCP, modify_mesh affects all linked copies. Use make_unique before the edit when needed.

```json
{
  "project": "p1",
  "expected_revision": 0,
  "request_id": "retopo-1",
  "operations": [
    {"op":"sphere","name":"Fluted blank","radius_m":1,"segments":48,"rings":24,"ref":"form"},
    {"op":"modify_mesh","id":"$form","steps":[
      {"op":"retopology","target_faces":384},
      {"op":"optimize_mesh"},
      {"op":"unwrap","padding":0.11}
    ]},
    {"op":"bake_normals","id":"$form","resolution":512}
  ]
}
```

Send this to vela_export using the returned revision and target ID. Choose a fresh filename for every output. For a GLB use format glb and the .glb extension. GLB triangulates the quads and embeds the tangent frame and PNG. Keep the .vela project for polygon editing and modifier history.

```json
{"project":"p1","revision":1,"ids":["n1"],"format":"normal","filename":"Form-Normal.png"}
```

- To specify spacing instead of a count use `{"op":"quad_remesh","edge_m":0.21}` in place of retopology. Use vela_inspect with fields cage and stack, then page cage_start by 32. Actual quads have four polygon indices. The surface draws as two triangles per quad.
- For separate meshes use `{"op":"bake_normals","id":"n2","source":"n1","resolution":512,"max_distance_m":0.05}`. The source is mapped into target-local metres using both world transforms. The bound applies to sampled positions. BAKE_MISS aborts the entire edit when any covered sample has no point within the limit. The default radius is 100,000 m. Use a suitable explicit bound for nearby shells.
- Without source the high mesh is reconstructed immediately before the latest retopology, quad_remesh, voxel_remesh or decimate step. Baking uses evaluated geometry and interpolated normals. Source texture maps are ignored. Only the target's material receives the map. A shared material is detached. An existing map needs replace set to true. Recheck the map after changing geometry or UVs. Rebaking is manual.

## Cost and limits

- Both remesh modes require a consistently wound closed solid. Automatic spacing estimates the square root of total axis-projected triangle area divided by the target. Surface nets rebuild connectivity, followed by quad relaxation and nearest-surface projection with local checks for folded corners. Use targets 24–16,000 or spacing 0.00001–100,000 m. Input after triangulation is limited to 65,536 vertices and 100,000 triangles. The grid permits 1.5 million cells and a maximum extent of 252 intervals per axis. Output must fit 16,384 vertices and 20,000 faces. Increase spacing or reduce density for a grid limit. Adjust spacing for ambiguous contacts. Thin walls can fuse or vanish. Poles, sharp edges, boundaries, original topology and animation-ready loop flow are not guaranteed.
- optimize_mesh walks incident faces, estimates misses with a 16-entry LRU cache and keeps the original order unless the candidate improves it. Positions are compacted in order of first use. It preserves polygon winding. It does not reduce triangle count. Use decimate for reduction. Separate UV islands can eliminate vertex sharing in render buffers. Complete all topology work before seams or UVs. Authored layouts are protected by the existing conflict checks.
- Baking samples the closest source triangle to each covered texel centre with a temporary CPU bounding volume hierarchy. The default is 512 square. Options are 128, 256, 512 and 1024. Output is tangent-space RGB with +Y green, linear data, opaque alpha and two pixels of padding growth. Use packed non-overlapping unit-square UVs, identity material UV transforms and enough pixels for each chart. Sampled interior overlaps, zero-area UVs and empty coverage are rejected. Subpixel overlaps can escape detection. Small charts can miss all samples. Nearest-surface transfer can cross thin walls. Inspect seams and fine ridges at grazing angles. Normals change shading only.
- Both bake inputs are capped at 100,000 triangles. There are 120 million transfer work units and a separate 12 million source replay units per edit batch. Existing modifier, history, geometry and PNG limits apply, including 2 MiB encoded per map. Try a lower resolution when an image or transfer exceeds its limit. No persistent acceleration structure or additional runtime dependency is needed.
- Schema 10 carries the new topology steps. The PNG remains an ordinary embedded normal map. Earlier projects keep the minimum schema their data needs. See [recovery](RECOVERY.md) and [results](RESULTS.md).
