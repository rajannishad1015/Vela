# Vela 0.2.0 · Phase 2 evidence

**Decision** — retain the independent core. The measured Linux fixtures fit the planning budgets. Native Windows acceptance remains open. Hold Phase 3 until separately authorized. See [the tool reference](TOOLS.md) for limits.

## Performance

| Metric | 0.1 archived run | 0.2 release | Budget |
|---|---:|---:|---:|
| B01 Linux executable | 612,720 bytes | 900,672 bytes | 25 MiB |
| B01 Windows executable | 549,888 bytes | 817,664 bytes | 25 MiB |
| B02 idle private resident, Linux | 0.754 MiB | 1.531 MiB | 80 MiB |
| B03 warm-filesystem start, discovery and status p95 | 2.46 ms | 5.10 ms | 750 ms |
| B04 single translation in 1,000 nodes p95 | 0.106 ms | 0.123 ms | 15 ms |
| B05 1,000 new linked placements p95 | 3.31 ms | 5.58 ms | 200 ms |
| B06 100,000-triangle GLB p95 | — | 8.11 ms | 1,500 ms |
| B09 private resident growth over 10,000 edits | — | 5.92 MiB | 10 MiB |

The previous numbers come from an earlier workspace run, not a simultaneous A/B test. Startup, the transaction tail and binary size rose with the larger tool surface, math and serialization support. Median single-transform latency dropped from 0.079 to 0.036 ms. No speedup is assumed across machines. The 0.2 Linux process reported 2.28 MiB RSS at idle. Retry data contributes to growth even after the undo window reaches its cap. Cache and history have separate byte limits. Neither idle nor delta is a peak RAM figure.

Linux x86-64, kernel 6.18.64, AMD EPYC 9V74 identifier, 9 visible logical CPUs, Python 3.12.16, Rust 1.90.0 stripped release build. Disk, power profile and host GPU were not controlled. A local synchronous Python driver includes serialization, pipe transport and reply decoding. Startup uses 30 fresh processes with warm caches. Timing tests use five warmups followed by 100 measurements and nearest-rank p95. B05 seeds one mesh before timing. B06 exports four distinct sphere tessellations with UVs and four materials. It uses the workspace temporary filesystem (tmpfs), so disk latency is not represented. It times the closed file and MCP reply, excludes validation and produced 2,855,316 bytes. B09 uses the same 1,000-node scene after 100 edits, then another 10,000 translations. Linux private resident memory uses smaps_rollup private clean plus dirty pages. No failures occurred in the measured trials.

No client reasoning, network time, GPU rendering or Blender is included in the core benchmarks. An additional warm Blender 4.3.2 data-API diagnostic used the same placement counts and local JSON pipes with no undo, schema checks or dependency graph evaluation. It recorded 0.068 ms for one translation and 35.23 ms for the batch at p95. The protocols, reply sizes and validation work differ. Do not infer a general speed ratio. Raw results are included in the source archive.

## Phase 2 scope and checks

| ID | Delivered | Verification |
|---|---|---|
| F01 | Self-contained .vela generations with deduplicated geometry | Fresh process restored identical node records and byte-identical GLB for both Components and Orbit. No implicit autosave. |
| F02 | Groups as collections, parent links, tags, names and selection | Parent transform propagated. Cycles, orphaned material references and ambiguous destructive group removal were refused. |
| F03 | Box, plane, cylinder, sphere, indexed triangles | Winding and unit-normal tests, bad mesh rejection, UV inspection and Blender import |
| F04 | Local translation, rotation, scale, pivot, snap and sibling alignment | 30 cm edit, hierarchy with 90° rotation and transformed pivot checked after import |
| F05 | Linked instances, arrays, unique copies, shared primitive resize | Changed two shared placements and preserved a detached copy. Custom meshes use transform scale. |
| F06 | Atomic batches, deltas, dry run, multi-step undo and redo | Bad final operation in a 1,024-action batch, three-step undo and branch invalidation passed |
| F07 | Basic metallic/roughness, point lights, perspective cameras | Reopened records and Blender light, camera and material checks |
| F08 | Full or selected GLB with conversion notes | Five validation reports with zero errors and warnings. Informational unused UV entries are expected for untextured surfaces. |
| F09 | Status, limits, guarded outputs, retry ledger and error codes | Python MCP SDK 1.29.0 negotiated 2025-11-25 and called all six tools. Missing modules stay unloaded. |

A forced OS file-size limit interrupted a write after 128 bytes. The server returned IO_ERROR, removed its incomplete temporary output, kept the scene dirty and reopened the previous checkpoint. The tests also reject an occupied staging path, malformed file, missing geometry, a newer schema and a Linux symlink. These tests do not simulate every power-loss or filesystem failure.

## Boundaries and release status

Windows GNU x64 was cross-compiled. Static inspection found only standard OS DLL imports. Native Windows, PowerShell, the launcher and Windows-specific filesystem behavior are unverified. No background process or user configuration was installed. Developer binaries are unsigned.

The process is single-writer with one active scene. Data is kept in a versioned, self-contained generation file. History and replay are session-local. The application uses strict names and a trusted root. It does not support editing arbitrary imported files, unrestricted mesh topology tools, texture painting, rendering or interactive preview. Orbit is a sample designed with Vela. The evidence image uses an independent Blender studio setup and reframed camera for visual inspection only.
