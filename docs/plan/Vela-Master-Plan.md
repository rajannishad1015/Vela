# Vela MCP
## A lightweight 3D studio for AI agents

**Planning edition 0.1 · 22 December 2026 · Working name · No implementation yet**

> Ek hi project mein fast editing aur detailed final render dono milne chahiye. Small edit ke liye poori scene dobara build nahi honi chahiye.

### What we are building

An agent should be able to build an editable 3D scene, show the result, accept a precise change and deliver files that still make sense in another 3D tool. A local, independent scene engine owns the project. MCP carries requests between the AI client and that engine. A separate renderer converts a scene into pixels.

**Recommended first product** — a Windows-first studio for architecture and product scenes. Start with a small native engine that can create and export a scene on a machine without Blender. Bring in Blender on demand for a richer material, lighting and rendering workflow. Users who skip that pack still get an editable project, GLB export and, after the preview milestone, a quick image.

**Why this split matters** — keeping an entire Blender process resident would help repeat calls but would put its memory cost on every session. Building sculpting, simulation and film rendering from scratch at launch would delay the first useful model. The split gives us a measurable lightweight path and a way to reach a demanding visual standard early.

### The first experience worth shipping

| What the user says | What the studio should do |
|---|---|
| “Reference jaisa two-storey ghar banao.” | Show proposed dimensions and uncertain details. Build named wings, floors, glazing and pool. Preserve the original camera. |
| “Sirf upar wali window 30 cm andar karo.” | Resolve the selected window assembly, check its parent axes, preview the change and report what moved. Keep everything else fixed. |
| “Pehle wala angle dikhao.” | Reuse the saved camera, aspect ratio and lighting to compare before and after. |
| “Isko premium dusk look do.” | Apply a versioned look, inspect glass and shadow detail, render a crop and offer the full-resolution job with an estimated cost if measured. |
| “File Blender mein edit karni hai.” | Deliver named objects, materials and cameras through the optional bridge. Report any conversion losses. |

No single photo establishes hidden dimensions. A proposed layout stays labelled as an estimate. These are visual design models, unsuitable for construction or engineering decisions.

### First release promise

- **Core** — native local process, offline scene edits, stable IDs, grouped objects, primitives, linked copies, materials, cameras, lights, undo, save/reopen and validated GLB.
- **Preview** — optional local raster module, fixed camera comparisons, object selection by ID and clear quality labels. CPU-only core remains available.
- **Studio** — optional Blender bridge for editable scene handoff and final stills. Adds its own runtime, memory and render costs.
- **Later** — precise mesh editing, animation, rigging, geometry graphs, simulation, sculpting, compositing and a visual editor. Each gets its own design and performance decision.

### Proposed targets, still unmeasured

| Question | Initial target | Why it matters |
|---|---:|---|
| How large is the installed core? | ≤ 25 MiB | Lightweight download and deployment |
| How much memory at idle? | ≤ 80 MiB private working set | Leaves room for the editor and AI client |
| How soon can an agent issue its first command? | ≤ 750 ms p95 | Includes process launch and discovery on a warm filesystem |
| How long does one transform take? | ≤ 15 ms p95 | Includes local MCP round trip and revision update |
| How long for 1,000 linked objects? | ≤ 200 ms p95 | One batched edit, with a shared mesh |
| How long to see an edit? | ≤ 150 ms p95 | Warm 960 × 540 preview on the defined test GPU |

The numbers are design budgets. No results have been measured. AI reasoning, GPU initialization, final rendering and optional packages are reported separately. See the measurement plan in the pack before making comparisons.

### Decisions for the first review

| Decision | Recommended default | Revisit when |
|---|---|---|
| Runtime | Rust core, local stdio transport | First footprint or startup test misses budget |
| Blender relationship | Optional workstation renderer and file bridge | Users require native Blender editing on every call |
| First platform | Windows x64, local Codex client | A second OS has a named tester |
| Quality bar | Modern villa and a small studio product | Both pass repeatable visual and edit tests |
| Asset strategy | Small procedural set, licensed detail packs on demand | A project requires an offline asset library |
| Name | Vela MCP as an internal label | Before any public release, check name availability |

### Read the planning pack

Start with the requirements list, then follow the decisions needed for your role. The filenames below refer to siblings in the extracted folder.

| File | Main decision |
|---|---|
| [Vela-Requirements.md](Vela-Requirements.md) | What must be prepared and what stays optional |
| [01-Feature-Map.md](01-Feature-Map.md) | What ships first and where Blender-scale features fit |
| [02-Architecture.md](02-Architecture.md) | How the core, renderer and project files interact |
| [03-MCP-Contract.md](03-MCP-Contract.md) | Tool inputs, outputs, retry and error behavior |
| [04-Visual-Standard.md](04-Visual-Standard.md) | How to judge whether the villa actually looks good |
| [05-Performance.md](05-Performance.md) | How to prove speed and resource use |
| [06-Safety-and-Recovery.md](06-Safety-and-Recovery.md) | What an agent can change and how to recover |
| [07-Delivery-Plan.md](07-Delivery-Plan.md) | Milestones, priorities, exit tests and first backlog |
| [08-Decisions-and-Sources.md](08-Decisions-and-Sources.md) | Alternatives, unresolved questions and technical references |
| [AGENTS.md](AGENTS.md) | Working instructions for a future coding agent |

### Current stopping point

Planning only. The recommended next approval is a small performance experiment with a throwaway scene. That experiment would test the design before the full studio is built. No project installation, configuration edit, coding or dependency selection is final in this edition.
