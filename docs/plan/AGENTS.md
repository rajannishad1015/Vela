# Vela MCP | Working agreement

**Current state is planning only.** This file is for agents working on the proposed Vela project. The owner controls phase changes. A request to review, continue documentation or explain an idea does not authorize an implementation.

## Start here

1. Read [the master plan](Vela-Master-Plan.md) and [requirements](Vela-Requirements.md).
2. Read the relevant topic files and [delivery gates](07-Delivery-Plan.md). Check [open decisions](08-Decisions-and-Sources.md) before treating a proposal as fixed.
3. Follow the latest explicit user instruction. If it authorizes a development phase, work within that scope. Reconcile planning documents with approved changes.

## During planning

- Edit Markdown, identify unresolved choices, review trade-offs and define acceptance tests.
- Keep code generation, package installation, client configuration changes and implementation benchmarks for an authorized development phase.
- Mark every number as a design target or an observed result. Never fabricate a speedup, compatibility claim or test pass.

## Once engineering is authorized

- Read [architecture](02-Architecture.md), [tool contract](03-MCP-Contract.md) and [safety rules](06-Safety-and-Recovery.md) before changing data flow.
- Preserve core independence from Blender, GPU and cloud services unless the user changes the product direction.
- Keep stable IDs, atomic edits, revision checks, undo and clear conversion warnings. Avoid raw shell and arbitrary script execution tools.
- Match each capability to its [feature ID](01-Feature-Map.md), its tests and its resource cost. Record evidence using [the benchmark method](05-Performance.md).
- For visual work inspect the actual output against [the visual standard](04-Visual-Standard.md). A valid mesh alone does not establish a good image.
- At handoff state the phase, changed files, checks run, failures, open decisions and proposed next milestone. Never silently expand into another phase.

## Communication

Use concise Hinglish with the owner when appropriate. Keep filenames, schemas, units and technical contracts in consistent English. Explain trade-offs in concrete terms and show the result before making claims about quality.
