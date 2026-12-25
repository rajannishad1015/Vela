# 08 · Decisions, open questions and sources

## Architecture choice

These are engineering expectations to validate, not measured comparisons.

| Option | Main benefit | Main cost | Decision |
|---|---|---|---|
| Blender-resident MCP | Early access to mature tools and native scene behavior | Blender required for every session, memory cost even on elementary work | Comparison baseline, viable if native Blender fidelity becomes the top priority |
| Independent core with optional workers | Small edit path and optional high-quality output | Needs a maintained conversion layer and visible loss reporting | Recommended first design |
| Full independent replacement | Maximum long-term control | Rendering, simulation, sculpting and editor work all compete for time | Reconsider one domain at a time |
| Existing geometry engine as mandatory core | Fast initial coverage of supported operations | Product inherits another engine's scene semantics and limitations | Consider an optional adapter after validating needs |

## Open decision register

| Decision | Working assumption | Evidence that changes it |
|---|---|---|
| First client | Codex on Windows | User prefers Antigravity or another client. Rerun handshake and packaging tests. |
| Native runtime | Rust and an official SDK candidate | Dependency size, cold startup or schema behavior misses targets |
| Renderer | Preview package plus optional Blender Studio | User requires final rendering on a machine without Blender. Investigate another backend separately. |
| Project storage | Local manifest, immutable geometry and recovery generations | Measured large-scene saves or relocation problems |
| Native scene ownership | Vela owns IDs and changes | Frequent manual Blender work needs two-way conflict handling |
| Local UI | AI client first, small visual inspector later | Selection accuracy or revision review needs a visual interface earlier |
| Product name | Vela MCP is provisional | Naming conflict, brand review or user preference |

## Major risks and early signals

| Risk | Early signal | First mitigation |
|---|---|---|
| Scope overwhelms delivery | Advanced systems added before a cube round-trip works | Protect E01–E06 and require a fixture for every extension |
| Preview misrepresents final image | Glass and exposure change beyond the review tolerance | Fixed look board, explicit approximations, Studio crop before final |
| Slow agent interaction | Many tiny calls or giant scene dumps | Batch edits, compact deltas, filtered inspection and stable IDs |
| Memory grows with every edit | B09 steadily rises after the history limit | Trace ownership, caches and immutable snapshots |
| Backend divergence | Reopened scene loses orientation, scale or camera | Basis marker, calibrated test image and conversion report |
| Assets defeat lightweight install | Setup starts fetching unrequested texture libraries | Separate user-selected packs with declared size and license |

## Primary technical references

The following references inform the proposal. They do not certify a particular implementation, version combination or speed target. Recheck them before freezing an SDK or renderer version.

1. [MCP transport specification, 2025-11-25](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports) — local subprocess transport, message framing and diagnostic channels.
2. [MCP tool specification, 2025-11-25](https://modelcontextprotocol.io/specification/2025-11-25/server/tools) — discovery, schemas, structured results and tool errors.
3. [Official MCP Rust SDK](https://github.com/modelcontextprotocol/rust-sdk) — candidate protocol integration. Inspect features and license before pinning.
4. [Khronos glTF specification](https://github.com/KhronosGroup/glTF/blob/main/specification/2.0/Specification.adoc#coordinate-system-and-units) — interchange coordinates and dimensions.
5. [Khronos glTF Validator](https://github.com/KhronosGroup/glTF-Validator) — format validation reports and asset statistics. Visual fidelity requires independent review.
6. [wgpu project](https://github.com/gfx-rs/wgpu) — optional graphics backend candidate. Test target devices before promising support.
7. [Blender manual on command-line rendering](https://docs.blender.org/manual/en/latest/advanced/command_line/render.html) — background rendering workflow and argument ordering.

## Decision record template

For each future change, record the date, question, options, evidence, chosen direction, affected files, reversibility and next review trigger. Keep the original benchmark results attached when a budget changes.
