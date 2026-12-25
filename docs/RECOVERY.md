# Recovery and migration

Vela 0.17 reads schemas 1–11. [Rigged meshes](RIGGING.md) require schema 11. Their original resource, rest bones, weights, rotations and goals are saved together. Posed positions are rebuilt on open. Unbind restores the rest resource. [Retopology, quad remeshing and cache optimization](RETOPO.md) require schema 10. A baked normal map uses the existing embedded PNG format. Reopen the project to edit the stack. Rebake explicitly after geometry changes. Ordinary sculpting requires at least schema 8. [Multires, masks, voxel remeshing, dense sculpting and decimation](DETAIL.md) use schema 9. Inactive levels are reconstructed on replay. The base and editable strokes survive a restart. Undo history belongs to the running session. See [sculpting](SCULPT.md).

Use a trusted single-user folder on a local filesystem that supports hard links. Keep each version in its own directory. Copy your saved .vela files to the new exports folder under unused names. Leave old generations and old registrations in place until you verify the copies. Schema 1 remains supported. Editable profiles save as schema 2 and require 0.6 or later. Explicit surface fields or custom UVs take precedence and require schema 3 in Vela 0.7. These saves embed their maps. Projects without either feature or profiles still use schema 1. Older sessions, request IDs, history and worker jobs do not migrate. GLB is export-only.

Lighting choices belong to the request. Keep custom .hdr files and request settings with the project if you plan to reproduce a look. Editable Studio files pack the active sky.

## Interactive changes

Use Ctrl+S to publish a fresh VelaEdit generation. The [editor guide](EDITING.md) covers session boundaries, closing, history and known limits. Server termination and the MCP close command can bypass the window prompt. Save first. The same recovery counter covers GUI and protocol commits.

## Phase 13 migration

Vela 0.13 reads schemas 1–7. Any manual seam, unfold, uv_edit, uv_pack step or a live paint stack requires schema 7. The project and recovery copies contain the source maps, the visible composite and active layer. Open checks image dimensions and reconstructs the composite to detect mismatches. Earlier versions cannot open these saves. Keep earlier generations in a separate folder.

## Phase 12 migration

Vela 0.12 reads schemas 1 through 6. An unwrap step takes precedence over earlier rules and requires schema 6, including checkpoints. A paint operation stores its finished PNG inside the material. Brush history is session-only. Keep older saves before repacking. Use a fresh output name when exporting the PNG separately.

## Phase 11 migration

A saved loop_cut, knife or snap modifier requires schema 5 and Vela 0.11 or later. This covers checkpoints as well. Older stacks still use schema 4. Keep the original generations in their own folder. Opening a file never upgrades it in place. Reopening a stack restores the operations. It does not restore session undo or viewport preferences.

## Phase 9 migration

Phase 9 and 10 mesh stacks take precedence over the older schema rules. They save as schema 4, including the original control cage, UVs and modifier parameters. A new process rebuilds derived arrays and validates the scene. Open these generations in 0.9 or later. Preserve original saves and keep separate installation roots. Plain scenes, profiles and mapped scenes without stacks keep the earlier formats.

## Before work

Run the executable with `--root PATH --doctor` using an existing directory. The probe publishes and removes a tiny file by the same exclusive path as a save. Check writable_hardlinks and installed flags. Presence checks do not launch Blender or initialize OpenGL. The worker still needs an appropriate driver. Check available space before producing large outputs.

## Protect work

The default automatic interval is zero. Append `--recover-every 5` to the server arguments for a verified generation after every five successful edit or history commits. Acceptable intervals are 1 through 10,000. One atomic batch counts once. Dry runs, replays, reads and failed edits do not count. Switching project, a successful save or a manual checkpoint resets the counter. Closing the application does not force a save. Up to four edits since the last successful checkpoint could be lost at interval five, and more if a write fails.

Use vela_project with the actual project and current expected_revision. A manual checkpoint leaves the dirty flag and history unchanged.

```json
{"action":"checkpoint","project":"p1","expected_revision":2}
```

A checkpoint serializes the scene, publishes a new plain .vela file, reopens it with normal validation and compares project, revision and node IDs. This is synchronous work. The optional automatic path adds recovery or recovery_warning to the commit reply. A warning leaves the edit in memory. Save immediately with save_copy under a new name. A replay returns the original engine result. Check list_recovery for actual files.

## After interruption

1. Start a fresh server pointing to the same folder. Read vela_status. Query vela_project using the current empty session's identifiers.

```json
{"action":"list_recovery","project":"p1","expected_revision":0}
```

2. Select a returned filename. Names include the wall clock, process and revision. The list covers all projects in the folder and is sorted by descending name. It is an inventory, so validate a candidate by opening it. Do not discard dirty work to switch projects.
3. Use action open and that exact filename with the current project and expected_revision. Verify the returned project, revision and target nodes. An opened generation starts clean with empty history. If it fails to load, preserve the file and try an earlier copy. Never open .part files.
4. Use save_copy with a fresh meaningful name. Archive important generations to separate storage. Remove the matching Codex entry with `codex mcp remove vela17` only if you registered it and are uninstalling. Back up exports before removing an installation folder.

## Capacity

The recovery budget is 32 files or 128 MiB in the selected folder, checked before writing. One project is limited to 32 MiB. Reserve VelaRecovery- for recovery copies. The server never rotates or deletes those copies. On RECOVERY_FULL move older generations to an archive folder and retry. Use one writing server per root. The quota scan cannot serialize simultaneous writers. Recovery helps with process interruption. Disk failure, power loss and hostile changes to a shared directory require separate safeguards.
