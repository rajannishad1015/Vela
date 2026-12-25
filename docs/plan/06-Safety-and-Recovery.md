# 06 · Project protection and recovery

A design review checklist for a local process that can create and edit files. Validate these controls before using personal projects.

## Default permissions

| Resource | Allowed scope | User-visible behavior |
|---|---|---|
| Scene | Active project and explicit IDs | Preview the change set before substantial removals |
| File reads | Chosen project folder and explicitly imported local copies | Reject path escapes, unexpected file types and oversized inputs |
| File writes | New named outputs and managed recovery generations | Existing deliverables stay intact. Offer an alternative filename. |
| Execution | Core plus locally selected, fixed adapters | No general shell, arbitrary Python, arbitrary executable path or plugin install tool |
| Network | Local stdio in the first release | No listener, background upload, remote texture fetch or telemetry by default |
| Diagnostics | Timings, object counts, error codes and short job IDs | Keep scene contents, user paths and environment secrets out of routine logs |

Validate normalized paths and the final resolved destination, including Windows junctions and symlinks. Use safe file handles and exclusive creation to avoid replacing an existing file between validation and write. Treat external scene names, metadata, texture paths and embedded text as data. Only accept supported formats. Limit decoded image size, recursion, geometry expansion, job duration and cache use.

## Safe edits and job handling

- A missing ID, invalid number, unsupported material slot, duplicate local reference or cyclic relationship rejects the full batch. Preserve the prior scene.
- Bind the operation to a project revision. Keep inverse deltas within a visible byte budget. Show the earliest available undo revision.
- Preserve unsaved work when switching projects. Return an unsaved-change error with choices to save a copy or explicitly discard.
- Worker jobs use immutable input snapshots and dedicated temporary output locations. On cancellation, request a stop, clean up only job-owned temporary files and mark the result accurately.
- Use a trusted installed bridge and controlled startup settings. Do not auto-execute scripts from imported files. The initial bridge writes new files from validated scene data. Arbitrary third-party Blender project ingestion is outside first-release scope.
- Publish the result only after validating file completeness. A successful render of revision 12 stays labelled revision 12 even if the user has moved on to revision 15.

## Release drills

| Injected failure | Pass condition |
|---|---|
| Last action uses an invalid mesh | Scene digest, revision and undo depth stay unchanged |
| Client disconnects after commit | Within the same live session a replay is deduplicated. After restart show saved or recoverable state before retry. |
| Disk fills during save | Previous checkpoint still opens, incomplete generation is identified and original output is preserved |
| Preview driver fails | Core stays responsive, error identifies unavailable preview and suggests export |
| Blender exits or hangs | Job fails or cancels within its configured deadline. No unrelated process is terminated. |
| Path resolves outside project | Read or write is rejected before touching the target |
| Asset missing after relocation | Report asset ID, show a labelled proxy and allow relinking |
| Newer project schema | Refuse destructive downgrade and preserve original bytes |

Backups and undo solve different problems. Undo is session-local in P0. A verified save is the cross-session recovery point.
