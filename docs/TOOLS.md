# Vela 0.28 · Tool reference

## Phase 28 · Geometry Nodes

Use the [node guide](NODES.md) for the Helix example, socket types, limits and a complete vela_edit request. Add geometry_nodes through modify_mesh or press Tab, H and add a Geometry Nodes modifier. The graph is editable until applied. Update commits the draft. Use vela_inspect with the stack field to read the saved graph. This step requires schema 18 even when disabled.

Read [the modifier stack guide](STACK.md) for mirror and array, the editable modifier panel, stack operations in modify_mesh and schema 17. In Edit mode press H to open or close Modifiers.

See [Phase 26 mesh editing](REGIONS.md) for multi-face extrusion, inset and deletion, fill, bridge, dissolve and collapse. The commands use modify_mesh. Geometry using these steps requires schema 16.

## Phase 25 · Outdoor rendering

Use a saved .vela copy and the existing mesh ID for water. All additional key=value options belong to the standalone [render worker](RENDER.md). The nine MCP schemas and saved camera properties remain unchanged.

## Phase 24 · Surface detail and reflections

The same saved material slots drive the native renderer. Use base_map, normal_map, normal_strength, uv_scale and uv_offset on a material, then save_copy before launching the renderer. There are no new MCP arguments. See [surface inputs](SURFACES.md).

## Phase 23 · Adaptive rendering

Use the existing save_copy workflow below. Pass adaptive or fine as the final argument of the standalone renderer after the radius. Sampling and the reported path count are per render. Project history, MCP requests and schema versions stay unchanged.

## Phase 22 · Native rendering

For a [native final render](RENDER.md), save a committed .vela with vela_project save_copy, then run vela-render in the same output directory. No new tools or schemas are needed.

## Phase 21 · Cascade

See the [physics guide](PHYSICS.md) for set_physics and bake_physics operations, simulation inspection and physics_frame snapshots. These extend the existing nine tools. Use current revision guards and preserve the recipe before baking.

## Phase 20 · Duet

The [sequencing guide](SEQUENCING.md) documents save_pose, key_pose, delete_pose, retarget, the extended set_clip data and motion_path inspection. All changes use the existing revision-guarded vela_edit batch.

## Phase 19 · Relay

Use set_clip with optional layers and Bézier controls. Batch apply_frame across objects by elapsed seconds. vela_export includes sampled GLB motion by default. Pass animated=false to write the committed pose only. See the [animation contract](ANIMATION.md) for the fields and limits.

## Phase 18 · Reach

vela_edit accepts set_clip and apply_frame. Request clip on a single ID via vela_inspect. See [animation](ANIMATION.md) for the complete format and current frame export.


See [rigging](RIGGING.md) for armature, auto_weights, weight_paint, pose_bone, ik, clear_ik, reset_pose, unbind and rig inspection. Rig after modeling. Save .vela to keep live IK constraints. GLB and Studio transfer the solved pose and editable skin.

See [Phase 16 retopology and baking](RETOPO.md) for retopology, quad_remesh, optimize_mesh, bake_normals and PNG normal export. Press T in Edit or Sculpt to open the panel.

See [Phase 15 detail tools](DETAIL.md) for multires levels, masks, voxel remeshing, decimation, dense mesh support and schema 9.

See [sculpt mode](SCULPT.md) for local brush strokes, adaptive triangle splits, Simplify and schema 8. Complete sculpting before seams and UV work. Use the sculpt step inside modify_mesh through vela_edit.

Start one stdio process in a trusted, writable local root. The default disposable project is p1, revision 0. Read status after starting or switching. Never assume the current revision from a previous session.

| Tool | Arguments | Behavior |
|---|---|---|
| vela_render | project, revision, filename, preset, camera, optional size, samples, crop and denoise | Schedule a local Cycles PNG. |
| vela_job | job_id and action status or cancel | Poll a frozen revision or cancel its worker. |
| vela_preview | action, optional scene and view arguments | Live window, encoded snapshot, status or close. See below. |
| vela_status | Empty object | Project, revision, dirty state, saved revision, limits, remaining history, capabilities and operations |
| vela_project | action, project, expected_revision, filename for open/save_copy, optional discard | new creates a fresh project ID. open restores a generation. save_copy creates a new .vela file. Switching with unsaved edits requires explicit discard=true or a save first. |
| vela_inspect | Optional id or ids, exact tag, kind, name, fields, after, limit | Local transforms, world matrix, position, conservative world bounds and resource metadata. Use next_after for pages. Default 25 and maximum 100. |
| vela_edit | project, expected_revision, request_id, operations, optional dry_run | All operations commit together or roll back together. One revision per batch. Preview proposed edits with dry_run. |
| vela_history | project, expected_revision, request_id, action | undo or redo a batch. History is local to the session and a new edit clears the redo branch. |
| vela_export | project, revision, filename, format glb, texture, normal or blend | For texture or normal supply exactly one mesh or material in ids and a fresh .png filename. For blend use a camera ID and preset. GLB accepts optional ids for the selection with ancestor transforms, descendants and material bindings. Include at least one geometry node. |

See [recovery](RECOVERY.md) for checkpoint and list_recovery actions. Both take project and expected_revision. Use [acceptance](ACCEPTANCE.md) for the tested feature limits.

## Native meshes

See [seams and layers](LAYERS.md) for seams, unfold, uv_edit and uv_pack steps, paint_layer actions and overlay erasing. The native project stores the editable stack. PNG, GLB and Studio receive the composite.

See [UV and paint](PAINTING.md) for the unwrap modifier, paint_texture operation, cage.uv_faces and PNG export.

See [Phase 11 modeling](MODELING.md) for loop_cut, knife and snap steps. The existing top-level snap moves a node. The nested snap moves selected mesh vertices together. Use [modify_mesh](MODIFIERS.md) inside vela_edit for local polygon workflows. Use vela_inspect with a single id and cage_start to inspect a page. Request fields containing stack for the complete ordered steps.

## Operations

Use the schema returned by tools/list for the exact fields. Names are display labels. Use stable IDs such as n4 or an earlier operation's local alias such as $arm. Tags and names are separate. A group acts as a collection and can contain other groups. Only groups can parent scene nodes.

| Operation | Fields and rules |
|---|---|
| modify_mesh | Supply id, steps, optional index, remove and reproject. Linked geometry changes together. |
| profile | Create a convex XY extrusion with outline_m, height_m and optional modifiers. See [profiles](PROFILES.md). |
| set_profile | Supply id and changed profile fields. Regeneration affects all linked copies. |
| set_material | Supply a material id and at least one of color, metallic, roughness, tags or a [surface field](SURFACES.md). All bound objects use the new finish. |
| group | Optional name, tags, parent, ref and transform. Uniform group scale avoids implicit shear. |
| box / plane | size_m is an XYZ triple in metres. The local XY plane takes [width,depth,1] where 1 is a placeholder. The plane is double sided and has zero thickness. |
| cylinder / sphere | radius_m, optional segments. Cylinder needs height_m. Sphere optionally accepts rings. Defaults are 32 segments and 16 rings. Range 3–512. |
| mesh | vertices_m is an array of XYZ triples. indices is a flat zero-based triangle array. Use consistent winding. Unused vertices, bad indices and degenerate triangles fail. Smooth normals are generated. For mapped meshes supply uvs with one pair per vertex. |
| material | Optional color as #RRGGBB, metallic and roughness in [0,1]. Supports base_map, normal_map, pattern, uv_scale, uv_offset, normal_strength, transmission and ior. This creates a reusable material ID. Geometry can specify material or a fallback color. |
| camera / light | Perspective vertical fov_deg in 1–175, or point light intensity in candela and optional color. |
| instance | source shares geometry and inherits material by default. Placement is independent. |
| array | id, count of additional copies and step_m vector in parent space. Copies also inherit tags and local rotation. |
| make_unique / resize | Detach id before resizing just one copy. Otherwise resize propagates to all linked geometry. Use equal diameters on circular axes and transform scale for custom indexed meshes. |
| transform | id and any of position_m, pivot_m, rotation_deg, scale. Values replace the specified local properties. Rotation order X then Y then Z. The pivot is in unscaled object space. |
| snap / align | Snap id to a positive local grid step_m. Align copies the target sibling's position component on axis x, y or z. |
| rename / tag | Replace name or tags on id. Up to 16 tags per node. |
| parent / bind_material | id plus parent or material ID. Pass null to detach. Reparenting retains local properties. Recheck world transforms. |
| replace_linked | id and source must reference distinct geometries. Every node sharing the target geometry takes the source geometry and kind. Transforms, names and materials stay local. Use make_unique first to isolate one object. |
| remove | Use id and preview with dry_run before removal. Groups with children require cascade=true. Unbind referenced materials before deleting them. |

See [materials](SURFACES.md) for per-slot limits, pattern baking, map counters and glass settings.

## Small reproducible edit

```json
{
  "project": "p1",
  "expected_revision": 0,
  "request_id": "table-01",
  "operations": [
    {"op":"group","name":"Table","ref":"table"},
    {"op":"material","ref":"metal","name":"Copper","color":"#BA6C48","metallic":0.9,"roughness":0.28},
    {"op":"cylinder","ref":"leg","radius_m":0.035,"height_m":0.72,"parent":"$table","position_m":[-0.5,0,0.36],"material":"$metal"},
    {"op":"array","id":"$leg","count":1,"step_m":[1,0,0]},
    {"op":"box","parent":"$table","size_m":[1.4,0.6,0.06],"position_m":[0,0,0.75],"color":"#A56F4B"}
  ]
}
```

After this commit pass project p1, expected_revision 1, action save_copy and filename Table-01.vela to vela_project. A new process starts at revision 0. Use that current revision to open the file, then use the returned revision for the next edit.

## Operational boundaries

- Distances are metres. +Z is up. World matrices use column-major order. Local rotations are stored as normalized quaternions. The GLB writer changes the basis to X,Z,−Y. Source pivots are baked into local translation. Procedural parameters, unused materials and undo history do not travel with GLB.
- A batch takes 1–1,024 operations within a 4 MiB message. 20,000 node slots include groups and materials. Up to 10,000 additional array placements per call subject to history and scene budgets. Geometry is capped at 1 million unique triangles and 16 MiB accounted geometry data.
- History stores inverse changes up to 64 steps or 16 MiB of accounting, whichever comes first. A larger single edit is rejected. Detailed before/after changes are reported for up to eight direct changes. Larger batches return counts and up to 1,024 affected IDs. Inspect children explicitly for inherited changes.
- A committed request ID can be replayed with exactly matching arguments. Changed arguments with the same ID fail. The 16 MiB retry ledger is scoped to the loaded project session. Save a copy and reopen before further commits if it fills. Refresh after revision conflicts. Never retry a destructive edit across a session boundary without inspecting the saved state.
- Use one local directory controlled by the current user. File stems are 1–72 ASCII letters, digits, underscores or hyphens. The extension is lowercase .vela, .glb, .blend or .png. Every generation is a new file. No in-place overwrite, network path arguments, scripts or background services. A hard-link capable filesystem is required. The .vela size limit is 32 MiB. Do not point the root at an untrusted shared writable folder.

## Lighting

See [lighting](LIGHTING.md) for ranges and verified requests. Pass lighting as an object to vela_preview on studio or dusk, or to vela_render and vela_export with format blend. Shared fields are hdri, strength, rotation_deg and softness. Preview accepts ao, ssr and gi. Studio accepts bounces. GLB retains authored geometry, surface data and scene lights. The environment and screen effects are per request. No additional tool or scene migration is required.

## Live viewport and snapshots

Use action status or close alone. Status checks installation and returns the active worker renderer and revision after successful initialization. It never starts a graphics context. Open and snapshot both require project, revision, camera and preset. Read the latest status after opening a saved project. For the unmodified Courtyard.vela generation use the following arguments to vela_preview.

```json
{"action":"open","project":"p1","revision":1,"camera":"n583","preset":"dusk"}
```

```json
{"action":"snapshot","project":"p1","revision":1,"camera":"current","preset":"dusk","selected":"n65","crop":[240,60,480,360],"filename":"Facade-01.png"}
```

- Choose a camera node ID, fit, iso, current, front, side or top. Use a saved camera for repeatable framing across revisions. The villa includes n583 and n584. Presets are studio, clay, wire and dusk. Studio here is a raster preview.
- Drag to orbit, right or middle drag to pan, scroll to zoom, click to select. F focuses, Home fits, 1/3/7 select front/side/top, V cycles presets and Tab switches to [mesh editing](EDITING.md). Guides shows thirds and center. Pin frame keeps one reference on the left. The right half shows the current view. Use the same saved camera and preset for comparison.
- Selection uses drawable node IDs. Omit selected to keep selection or send null to clear. The viewport shows the ID and highlights the object. Files include the highlight only. Crop uses integer x, y, width and height from the top left of 960 × 540. UI and comparison guides stay out of snapshots.
- Without filename, the client receives a separate image block. Frames over 140,000 pixels use JPEG. Smaller crops use PNG. Inline base64 is limited to 256 KiB. For larger images use an unused PNG filename in the configured root. All file snapshots are lossless. Snapshot shares the active view and updates its camera, selection and preset.
- A live window follows successful edits, undo, redo and project switches from its own server. A hidden worker refreshes on the next snapshot. Both windows can edit their in-memory scene. Standalone --view runs its own session. Ctrl+S publishes a new file. After human input, read vela_status before sending a new revision-dependent change. The diagnostic scene_renders counts main loop 3D redraws. An overlay-only redraw can reuse the last scene texture. Close releases the worker, including its GPU resources.
- A missing worker or driver returns PREVIEW_UNAVAILABLE. A failed live refresh can return preview_warning on an otherwise successful edit. Inspect current revision before retrying. Active requests time out after 12 seconds. Displayed geometry is capped at 10 million triangles including all instances. The MCP process accepts no worker path argument.

See [Studio](STUDIO.md) for render arguments, blend export, output limits and job semantics.

### Motion quality

Orbit, pan and wheel zoom reuse the lower 640 × 360 region of the 960 × 540 render target. The footer shows the active resolution. One full-size redraw follows a 60 ms quiet interval. Picking, pins, synchronized requests and captures use full size. Set VELA_FULL_RES=1 in the worker environment via its parent to disable adaptive motion. An idle window waits for events.

## Partial viewport redraw in 0.13.1

The optional OpenGL worker retains the complete viewport between edits. For an eligible local object transform it draws only the projected union of old and new bounds and the region where their directional shadows may fall. It can also localize paint and opaque material edits to the affected objects. All batches are submitted in their original order, including geometry revealed behind a moving object. PNG and JPEG capture still read the requested output size.

The preview reply includes redraw_pixels, the color pass area in the last draw. A full 960 × 540 color pass reports 518400. This is a conservative rectangle size, independent of how many pixels changed color. It does not count shadow texels. The original full draw path handles geometry replacements, changed parent transforms, view changes, large areas, near-eye projection failures, wire mode, picking, moving cameras, optical refraction and HDR lighting. These conditions can affect pixels outside a local rectangle.

For driver troubleshooting set the environment variable VELA_FULL_REDRAW=1 before starting the server. Close and reopen the worker when changing process configuration. This option is independent of VELA_FULL_RES, which controls the resolution during camera motion. No settings are persisted to the project.
