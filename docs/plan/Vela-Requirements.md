# Vela MCP | Requirements and preparation

**Status — proposed checklist.** Check a box only after the corresponding evidence exists. The planning pack requires only a Markdown reader.

## 1 · What the user would need

| Path | Required after implementation | Optional | What must work without it |
|---|---|---|---|
| Core | Windows x64, local MCP client with stdio support, signed or verified Vela executable, a writable project folder | Network access for the chosen AI client | Geometry editing, file save and GLB export must run offline |
| Preview | Compatible graphics driver and preview package | Dedicated GPU | Core must remain usable if graphics initialization fails |
| Studio | A supported Blender installation selected by the user and matching bridge | Supported render GPU, licensed texture packs | Preview and project editing must survive a missing bridge |
| Development | Rust stable toolchain, Cargo, Windows MSVC build tools and SDK, Git, test harness | Editor, profiler, separate Linux runner | End users should never need the compiler |

No mandatory cloud account, hosted database, Node runtime, separate Python runtime, GPU or always-running service in the core design. A client may have its own requirements. Minimum hardware remains unverified.

## 2 · Preparation register

| ID | Prepare before | Owner role | Evidence to collect |
|---|---|---|---|
| R01 | First experiment | Product | First platform, client, native vs optional tools and performance budgets accepted or revised |
| R02 | First benchmark | Test | Record OS build, CPU, cores, RAM, disk, GPU, VRAM or shared memory, driver and power plan. Record no usernames or serial numbers. |
| R03 | Scaffold | Engineering | Reproducible release build, pinned dependencies, license register and baseline binary size |
| R04 | Protocol testing | Integration | Client name and version, negotiated protocol, discovered tools, no unsolicited stdout |
| R05 | File tools | Engineering | Disposable local project root, access rules, free-space check, failed-write fixture and recovery test |
| R06 | Export | Geometry | Unit cube, asymmetric axis marker, five-object hierarchy, material chart and glTF validator |
| R07 | Preview | Graphics | Driver check, 960 × 540 target, fixed camera and reference screenshot |
| R08 | Studio | Art | Approved villa reference, separate product reference, matched camera, materials and rights records |
| R09 | Bridge | Integration | Tested Blender version, executable location, scripting policy, supported feature list and round-trip report |
| R10 | Release | QA | Clean Windows user account, install/uninstall test, dependency notices, crash recovery and performance report |

Owner roles describe responsibilities. No team or staffing is assumed.

## 3 · Proposed component selection

| Component | First candidate | Decision test |
|---|---|---|
| MCP | Official Rust SDK, rmcp, with only needed features | Measure negotiated handshake, callable tools, schema bytes and dependency cost |
| Scene data | Rust structs, stable numeric handles internally, opaque IDs externally | Reopen and undo preserve identity. Cross-project references fail clearly. |
| Math and serialization | glam and serde family as candidates | Axis, rotation, units, deterministic round trips and build size |
| Geometry | Small procedural primitive builders and indexed meshes | Validate normals, UVs, winding, bounds and reuse before adding a kernel |
| Export | glTF 2.0 GLB writer with validator in development | Shared meshes survive, zero validation errors, named hierarchy imports correctly |
| Raster | Separate wgpu process or package | Compare adapter support, warm edit-to-image time, memory and shader startup |
| Final output | Blender background worker using a fixed, versioned adapter | Reopen a saved scene, compare camera and material output, inspect peak memory |
| Storage | Versioned scene manifest with project-local assets and checkpoints | Save, interrupted save, migration and missing-asset handling |

Run a license and maintenance review before adopting any dependency. Versions and installation commands intentionally remain open until the first experiment.

## 4 · Asset and content manifest

- [ ] **Fixtures** — 1 m cube, asymmetric orientation marker, repeated windows, 1,000 linked chairs, courtyard villa and tabletop product. Keep all performance fixtures deterministic and redistributable.
- [ ] **Reference pack** — camera crop, aspect, intended mood, foreground occupancy, visible features, hidden assumptions and review notes. Personal photos stay local unless the user asks otherwise.
- [ ] **Surfaces** — plaster, honed stone, coated metal, clear glass, oak, woven upholstery, pool water and leaf material. Start procedural. Add texture packs independently.
- [ ] **Lighting** — neutral daylight and blue hour. Record world settings, exposure, color transform, emitters, render samples and random seed.
- [ ] **Licensing** — record creator, source URL, license, redistribution terms, modifications, local content ID and attribution for every external asset.
- [ ] **Delivery** — project manifest, editable geometry, preview, GLB, optional Blender file and conversion report. Mark which outputs were actually produced.

## 5 · Suggested implementation workspace

| Future directory | Contents |
|---|---|
| docs/ | These planning documents and subsequent decisions |
| crates/core/ | Scene, validation, change history and geometry |
| crates/mcp/ | Transport and user-facing contracts |
| crates/export/ | Coordinate conversion and GLB output |
| modules/preview/ | Optional real-time renderer |
| bridges/blender/ | Local, versioned conversion and rendering adapter |
| fixtures/ | Small reproducible scenes and expected measurements |
| benches/ | Benchmark harness, raw runs and summaries |
| tests/ | Protocol, geometry, visual, safety and recovery coverage |

These are proposed locations. No directories or software from this checklist need to be installed for planning.
