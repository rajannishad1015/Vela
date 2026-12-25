# 07 · Delivery plan and decision gates

**Current phase — planning.** No milestone below has been implemented. Each row defines evidence to bring to the next review. Avoid a calendar promise until a real build demonstrates throughput.

| Phase | Build or prepare | Evidence required to proceed |
|---|---|---|
| 0 · Planning | Product direction, feature map, requirements, architecture, visual rubric and benchmark method | Owner reviews proposed scope and authorizes an experiment |
| 1 · Feasibility | Minimal local MCP transport, one cube, 1,000 linked copies, one edit and an export | B01–B05 report, protocol trace, validator result and a decision to keep or change the architecture |
| 2 · Core alpha | Complete P0 features, project generation saves, history, error handling and secure output paths | Restart test, atomic failure test, B06 and B09, scope report for F01–F09 |
| 3 · Visual beta | Isolated preview, material board, linked assets, architecture assemblies and two saved viewpoints | B07–B08, missing-GPU fallback, camera overlay and accepted clay model |
| 4 · Studio beta | Optional Blender adapter, named editable handoff, detailed assets, crop tests and final still | B10 baseline, both visual reviews, relocation and cancellation tests |
| 5 · First release | Reproducible packages, setup guide, examples, module detection and recovery | Clean machine test, full P0 and P1 matrix, documented limitations and user sign-off |
| 6 · Expansion | One chosen extension at a time | A repeatable customer task, a tested budget and a decision on native vs adapter |

### Proposed first experiment

**Question** — can an independent server provide a useful, fast edit without loading Blender or a GPU runtime?

| Ticket | Depends on | Output | Done when |
|---|---|---|---|
| E01 | Owner authorization | Machine and client record, disposable workspace | Baseline conditions and output root are explicit |
| E02 | E01 | Small release binary with local MCP handshake and status | Client discovers it, stdout is clean, startup and idle logs exist |
| E03 | E02 | Unit cube, stable IDs, linked mesh and transform operation | A 30 cm edit changes exactly one selected object |
| E04 | E03 | Atomic batch and one invalid-action test | 1,000 copies share one mesh. Failed batch has zero side effects. |
| E05 | E03 | Single-scene GLB with asymmetric marker | External validator and independent import agree on dimensions and orientation |
| E06 | E04, E05 | Repeatable measurements and comparison note | B01–B05 have raw data, failure counts and a recommendation |

Do not spend this experiment on a desktop shell, a large asset pack, photorealism or Blender installation. If a budget misses, identify the dominant cost and retest a small alternative. If a fixture is invalid, correct it before interpreting numbers.

### Explicit phase decisions

- **Proceed** when scope is working, results are reproducible and risks are understood.
- **Revise** when a target fails. Keep the original budget visible with the reason for any proposed change.
- **Pause** when the architecture cannot meet the priority without a product trade-off. Example — a resident rendering engine conflicts with idle memory goals.
- **Reject a visual milestone** if the geometry passes but the hero view fails the human quality review.

## First-release demo script

1. Start the core on a Windows machine with no Blender installed. Show available capabilities.
2. Open a local courtyard project, request one named wing and inspect its dimensions.
3. Preview a 0.30 m setback of the upper window, commit it once and compare the two camera-locked views if the preview pack is present.
4. Undo the edit. Save a copy, reopen and export GLB. Verify hierarchy, appearance and scale.
5. Use a separate machine or configuration with the Studio pack. Submit a crop and edit an unrelated object while it runs. The crop stays bound to its original revision.
6. Deliver a new editable Blender file and final image. Show any approximation and the measured cost of each stage.

## Future prompts

**For reviewing this plan only**

> Read AGENTS.md and Vela-Master-Plan.md, then inspect the related planning files. Identify the three highest-risk assumptions and any contradictions. Stay in planning. Do not create a repository, install dependencies, change client configuration or write implementation code.

**Use only after explicitly deciding to start Phase 1**

> Start Phase 1 only. Read AGENTS.md, the master plan, requirements, contract, architecture, safety rules and benchmark method. Implement E01 through E06 in a dedicated project workspace. Keep the renderer optional. Return the actual files, validation evidence, raw measurements, failures and recommendation. Stop before Phase 2.
