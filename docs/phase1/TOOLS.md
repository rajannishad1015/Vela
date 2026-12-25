# Vela tool card

The local MCP server uses newline-delimited JSON-RPC over stdio. Start one process for each disposable project. Use the MCP client's discovered schemas for exact field types. Read current revision via vela_status before submitting edits.

| Tool | Arguments | Effect |
|---|---|---|
| vela_status | Empty object | Returns p1, revision, count, limits and operations |
| vela_inspect | Optional id or after and limit | Get local and world positions, mesh IDs, dimensions, box bounds and colors. Default page 25, maximum 100. |
| vela_edit | project, expected_revision, request_id, operations, optional dry_run | Validate and commit as one step. Changes are in memory. |
| vela_history | project, expected_revision, request_id, action | Undo or redo the most recent batch. Successful actions increment revision. |
| vela_export | project, revision, filename | Write a new GLB to the existing root. No overwrite, file read or subdirectories. |

## Edit example

```json
{
  "project": "p1",
  "expected_revision": 0,
  "request_id": "study-001",
  "operations": [
    {"op":"group","name":"Windows","ref":"wall"},
    {"op":"box","name":"Sill","ref":"sill","parent":"$wall","size_m":[4,0.32,0.12],"position_m":[0,0,3.8],"color":"#E5D8C4"},
    {"op":"instance","source":"$sill","name":"Head","parent":"$wall","position_m":[0,0,6.9]}
  ]
}
```

In an empty process the group becomes n1 and the boxes become n2 and n3. A subsequent operation such as `{"op":"transform","id":"n3","position_m":[0,0.3,6.9]}` moves the head to its new parent-local center. Supply expected_revision 1 and a different request_id. Positions are absolute XYZ in metres, +Z up. GLB positions use X,Z,−Y. Full dimensions are positive. Only groups may parent nodes. Instances copy the geometry resource and color. Their transforms remain independent. IDs are session-local. Parent moves also affect children's world positions.

Use dry_run for validation with provisional IDs. It does not reserve the request ID. Retrying an identical committed request ID returns the original result without another mutation. A changed payload with the same ID fails. Unknown fields, invalid references and stale revisions fail. The replay budget rejects new mutations once full. Export an artifact before ending the session. Use a fresh file stem of 1–72 letters, digits, hyphens or underscores and a lowercase .glb suffix. Publication requires hard-link support.

This alpha implements only initialize, initialized, ping, tools/list and tools/call. Calls run sequentially. It has no background jobs, notification-based cancellation, remote listener, script execution, file import or permanent project storage.
