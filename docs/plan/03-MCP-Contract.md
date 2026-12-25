# 03 · Proposed MCP contract

Design specification only. Tool names and payloads below are examples for review. No executable tools are registered by this plan.

## Session rules

Use a negotiated MCP revision and the standard initialize, initialized notification, tools/list and tools/call flow. Begin interoperability tests against the dated specification in the sources document and record what the actual client accepts. Keep stdout reserved for protocol messages and write diagnostics to stderr. Separate invalid protocol requests from valid calls that encounter a scene error.

### Keep discovery small

| Proposed tool | Stage | Key inputs | Result |
|---|---|---|---|
| vela_status | P0 | Optional topic | Version, available modules, limits, session, revision and operation help |
| vela_project | P0 | Action new, open or save_copy. Project-relative path where needed | Project ID, revision, saved revision and warnings |
| vela_inspect | P0 | IDs or filter, requested fields, cursor, page size | Compact nodes, bounds, revision and next cursor |
| vela_edit | P0 | Project, expected revision, request ID, operations and optional dry_run | Revision, affected IDs, local reference map and warnings |
| vela_history | P0 | Project, expected revision, request ID, undo or redo | New revision, affected IDs and remaining history |
| vela_export | P0 | Project, revision, format, relative output and optional selection | Artifact or job ID, size when complete and conversion losses |
| vela_preview | P1 | Revision, camera ID, preset, optional crop and ID overlay | Small image or artifact, rendered revision and timing |
| vela_render | P1 | Revision, backend, camera, preset, size and relative output | Job ID, frozen revision, estimated resources if measured |
| vela_job | P1 | Job ID and status or cancel | Queued, running, cancelling, cancelled, failed or succeeded |

Omit unavailable stage tools during core-only development. A released tool with a missing local backend returns a capability error. P0 exports are synchronous. Job IDs and background exports start with P1. Provide concise schemas for supported operations, reject unknown fields and avoid placing the whole mesh or the whole user project in context.

## Editing vocabulary

- P0 creation — group, box, plane, cylinder, sphere, mesh, material, camera and light.
- P0 edits — transform, parent, bind_material, instance, make_unique, align, rename and remove. Removing a parent with children needs an explicit policy.
- P1 extensions — modifier, profile, window_assembly, texture, look, select_lod and light_rig.
- Every operation defines its required fields, default values, allowed ranges and units. Use absolute transforms unless an explicit delta operation is selected. Defaults for creation are the origin, identity rotation, scale one and no parent.
- Initial guardrails for evaluation are 1,024 operations per call, 4 MiB per JSON message, 100 nodes per inspection page and 256 KiB inline preview data. Measure limits in the intended client. Larger mesh inputs use a validated project asset reference.

## Worked test vector

The client has already opened project p1 at revision 7. The following is a proposed argument object for vela_edit. Numeric dimensions are in metres. A dollar-prefixed ID is a local reference scoped to one batch.

```json
{
  "project": "p1",
  "expected_revision": 7,
  "request_id": "villa-east-008",
  "operations": [
    {"op": "group", "ref": "wing", "name": "East wing"},
    {"op": "box", "ref": "sill", "parent": "$wing", "name": "Window sill",
     "size_m": [4, 0.32, 0.12], "position_m": [0, 0, 3.8]},
    {"op": "instance", "source": "$sill", "parent": "$wing",
     "name": "Window head", "position_m": [0, 0, 6.9]}
  ]
}
```

Expected outcome — revision 8, three created nodes, one shared geometry resource and stable IDs returned for the local references. Changing the second size component to zero must fail the batch at operation index 1 and leave revision 7 intact when run against the original fixture.

## Conflict and retry semantics

| Condition | Required behavior |
|---|---|
| Same request ID and identical payload after a lost reply | Return the recorded result before checking for a revision conflict. Scope deduplication to the active project session. |
| Same request ID with changed payload | Return REQUEST_ID_REUSED. Never silently apply a second edit. |
| Client uses a stale revision | Return REVISION_CONFLICT with current revision and a short change summary when available. Refetch before retrying. |
| Ambiguous name | Return possible IDs. Never choose a destructive target by fuzzy matching. |
| Explicit dry run | Validate and return proposed changes. Do not allocate permanent IDs, modify history or write files. Commit with a new request ID. |
| Undo followed by new edit | Invalidate redo, preserve the monotonic revision counter and report the history boundary. |
| Worker fails | Return BACKEND_FAILED and its job ID. Preserve scene and last good output. |
| Output already exists | Return OUTPUT_EXISTS and suggest a new relative filename. |

For tool failures set isError and include a stable error code, readable message and safe recovery hint. Return structured results with a compact text summary. A cancelled render must never appear as a completed artifact.
