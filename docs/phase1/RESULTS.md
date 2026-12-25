# Phase 1 · Evidence and decision

**Recommendation — keep the independent Rust core for a native Windows trial.** The tested Linux path fits the proposed resource budgets for this limited feature set. Re-test on the intended Windows machine before treating the targets as passed there. No GPU or final-render performance claim follows from these measurements.

## Environment

- Isolated Linux x86-64 workspace, Debian 13 userland, Linux 6.18.64, AMD EPYC 9V74 identifier, nine logical CPUs visible. Host power policy, physical disk and graphics driver were unavailable. This differs from the proposed Windows baseline.
- Rust 1.90.0, release profile, stripped binary with thin LTO. Linux and Windows GNU x64 targets. Rust core uses serde_json and a compact hand-written stdio dispatcher instead of the proposed rmcp dependency. This lets the experiment measure just its narrow tool surface. No full protocol conformance is claimed. Re-evaluate the SDK for cancellation, streaming or concurrent sessions.
- Local synchronous Python 3.12.16 driver including request serialization, pipe IO and response decoding. Independent interoperability via official Python MCP SDK 1.29.0 negotiating 2025-11-25. No AI model or network round trip in these numbers.
- Codex CLI 0.172.0-alpha.2 accepted add and get for the Linux executable using a disposable CODEX_HOME. No change to the user's real Codex configuration. No end-to-end Windows or AI-generated client session was run.

## B01–B05

| Test | Budget | Observed on Linux | Interpretation |
|---|---:|---:|---|
| B01 required core files | 25 MiB | 612,720 bytes | Executable only, system libraries excluded. Windows PE file measured 549,888 bytes. |
| B02 idle after 30 s | 80 MiB | 0.754 MiB private resident, 1.50 MiB RSS | Linux smaps_rollup private clean + dirty. Windows private working set and private bytes remain unmeasured. |
| B03 launch and discovery | 750 ms p95 | 1.49 ms median, 2.46 ms p95 | 30 fresh processes with warm filesystem cache. Initialization, list and status included. |
| B04 absolute translation | 15 ms p95 | 0.079 ms median, 0.106 ms p95 | 1,000 nodes, one selected instance. Includes revision and one-step undo snapshot. |
| B05 1,000 linked instances | 200 ms p95 | 2.39 ms median, 3.31 ms p95 | Each batch starts with one box in a new initialized process. Launch and initial box excluded. |

Five warmups and 100 measured trials each for B04 and B05. Nearest-rank percentiles. Zero failed measured samples. Raw samples, maximums and binary digest are in evidence/benchmark-Linux.json. The idle process had already loaded the executable before the first recorded startup. No reboot-cold claim. This does not benchmark Blender, Sculta, unique mesh generation or rendering. No comparative speedup is established.

## What passed

| Ticket | Evidence |
|---|---|
| E01 | Disposable project directories, environment and separate release targets |
| E02 | Discovery, ping, error reporting and five tools. See evidence/sdk.txt. |
| E03 | 1 m box. Changing one linked copy by 0.30 m leaves all other records unchanged. |
| E04 | 1,000 linked copies share the original geometry ID. Invalid last action in a 1,024-action batch leaves revision and scene unchanged. Replay, stale revision, unknown fields, path and exclusive-write checks passed. |
| E05 | Khronos validator found zero errors or warnings for both GLB files. Independent Blender import confirmed axes, group parent, box dimensions, linked mesh, 0.30 m edit and 73 demo objects. |
| E06 | Linux raw timings and review. Native Windows acceptance remains open. |

## Limits and next decision

- Windows x64 was cross-compiled. Static inspection found only OS DLL imports. The available Linux environment prevented Wine from starting a working Windows session, including a denied wineserver socket. The Windows binary, launcher and registration need native testing. Neither executable is code-signed.
- Single active session, single writer. Staging clones a node map per edit, so edit costs grow with node count. This was an explicit experiment choice. Measure larger scenes before introducing incremental changes. A bounded replay ledger stops new edits when full, and history is only one step.
- Supported geometry is axis-aligned boxes with translation, hierarchy, solid sRGB color and linked placement. No mesh editor, material graph, full suite, persistent save/reopen, interactive viewport or render backend yet. The pavilion is a modeling fixture with solid blue panels, not a glazing or photorealism test.
- Before Phase 2, run the Windows package on a clean host, record native B01–B05, collect a baseline using a comparable warm Blender worker and decide whether the protocol layer and snapshot design should change.
