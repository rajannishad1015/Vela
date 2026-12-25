# Vela 0.8 · Tool reference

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
| vela_export | project, revision, filename, format glb or blend | For blend use a camera ID and preset. GLB accepts optional ids for the selection with ancestor transforms, descendants and material bindings. Include at least one geometry node. |

See [recovery](RECOVERY.md) for checkpoint and list_recovery actions. Both take project and expected_revision. Use [acceptance](ACCEPTANCE.md) for the tested feature limits.

## Operations

Use the schema returned by tools/list for the exact fields. Names are display labels. Use stable IDs such as n4 or an earlier operation's local alias such as $arm. Tags and names are separate. A group acts as a collection and can contain other groups. Only groups can parent scene nodes.

| Operation | Fields and rules |
|---|---|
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
- Drag to orbit, right or middle drag to pan, scroll to zoom, click to select. F focuses, Home fits, 1/3/7 select front/side/top, Tab cycles presets and Esc closes the worker. Guides shows thirds and center. Pin frame keeps one reference on the left. The right half shows the current view. Use the same saved camera and preset for comparison.
- Selection uses drawable node IDs. Omit selected to keep selection or send null to clear. The viewport shows the ID and highlights the object. Files include the highlight only. Crop uses integer x, y, width and height from the top left of 960 × 540. UI and comparison guides stay out of snapshots.
- Without filename, the client receives a separate image block. Frames over 140,000 pixels use JPEG. Smaller crops use PNG. Inline base64 is limited to 256 KiB. For larger images use an unused PNG filename in the configured root. All file snapshots are lossless. Snapshot shares the active view and updates its camera, selection and preset.
- A live window follows successful edits, undo, redo and project switches from its own server. A hidden worker refreshes on the next snapshot. A standalone --view process reads one saved generation. Neither window edits the file. Close releases the worker, including its GPU resources.
- A missing worker or driver returns PREVIEW_UNAVAILABLE. A failed live refresh can return preview_warning on an otherwise successful edit. Inspect current revision before retrying. Active requests time out after 12 seconds. Displayed geometry is capped at 10 million triangles including all instances. The MCP process accepts no worker path argument.

See [Studio](STUDIO.md) for render arguments, blend export, output limits and job semantics.

### Motion quality

Orbit, pan and wheel zoom reuse the lower 640 × 360 region of the 960 × 540 render target. The footer shows the active resolution. One full-size redraw follows a 60 ms quiet interval. Picking, pins, synchronized requests and captures use full size. Set VELA_FULL_RES=1 in the worker environment via its parent to disable adaptive motion. An idle window waits for events.
