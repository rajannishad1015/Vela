<a id="vela"></a>
<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="media/vela-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="media/vela-light.svg" />
  <img src="media/vela-light.svg" alt="Vela" width="260" />
</picture>

<br /><br />

**A local 3D engine in Rust for the Model Context Protocol (MCP)**

Create scenes, edit by stable object ID, simulate physics, path-trace locally, and export GLB — all without Blender.

<p>
  <a href="https://github.com/rajannishad1015/Vela/releases/tag/v0.28.0"><img alt="Release v0.28.0" src="https://img.shields.io/badge/Release-v0.28.0%20(Windows%20x64)-0969da" /></a>
  <img alt="Rust 1.90+" src="https://img.shields.io/badge/Rust-1.90%2B-orange?logo=rust&logoColor=white" />
  <img alt="MCP Server" src="https://img.shields.io/badge/MCP-9%20Tools-1f6feb?logo=modelcontextprotocol&logoColor=white" />
  <img alt="Core Size" src="https://img.shields.io/badge/Core-2.80%20MiB%20(Win%20x64)-2da44e" />
  <img alt="p95 Batch Latency" src="https://img.shields.io/badge/p95%20Latency-19.43%20ms-8957e5" />
  <img alt="Export GLB" src="https://img.shields.io/badge/Export-GLB%20%7C%20PNG%20%7C%20.vela-d29922" />
</p>

**[Download v0.28.0](https://github.com/rajannishad1015/Vela/releases/tag/v0.28.0)** · **[Demo Samples](#-demo-samples)** · **[Three Projects](#-featured-projects)** · **[Quick Start](#-quick-start)** · **[MCP Tools](#-mcp-tool-reference)** · **[Performance](#-performance--renders)** · **[Docs](#-documentation)**

<br />

<img src="media/vela.gif" alt="Vela demo reel showing a coastal villa, waves made from linked columns, a flying game and a cloth simulation" width="100%" />

<sub><i>Vela demo reel — coastal villa, linked-column wave field, browser flying game, and cloth simulation.</i></sub>

</div>

---

## ✨ Demo Samples

Explore live 3D showcase projects rendered with interactive WebGL2 & custom GLSL shaders:

| [🏡 Villa Soleil — 3D Villa Booking Website](https://github.com/rajannishad1015/3D-Villa-Booking-Website-Advanced) | [🪐 Solar System — Interactive 3D Observatory](https://github.com/rajannishad1015/Solar-System) |
| :---: | :---: |
| [![Villa Soleil 3D Demo](https://raw.githubusercontent.com/rajannishad1015/3D-Villa-Booking-Website-Advanced/main/assets/demo.gif)](https://github.com/rajannishad1015/3D-Villa-Booking-Website-Advanced) | [![Solar System 3D Demo](https://raw.githubusercontent.com/rajannishad1015/Solar-System/main/demo.gif)](https://github.com/rajannishad1015/Solar-System) |
| Real-time Mediterranean villa showcase with planar reflections, caustics, volumetric fire & live booking flow. | Real-time 3D solar system with procedural GLSL shaders, atmospheric scattering, rings & post-processing. |
| **[View Repository →](https://github.com/rajannishad1015/3D-Villa-Booking-Website-Advanced)** | **[View Repository →](https://github.com/rajannishad1015/Solar-System)** |

---

## 🎮 Featured Projects

Ready-to-open `.vela` scenes and GLB exports included right in [`demos/`](demos/):

| Preview | Scene | What to Look For | Assets |
| :---: | :--- | :--- | :--- |
| <img src="media/tide.png" width="180" alt="Tide House" /> | **Tide House** | A 372-node villa with separate cedar screens, canopy panels, and fronds. Edit any part without rebuilding the whole house. | [`.vela`](demos/Tide.vela) · [`.glb`](demos/Tide.glb) |
| <img src="media/kilofield.png" width="180" alt="Kilofield" /> | **Kilofield** | A grid of 1,000 linked columns sharing a single mesh resource, each with its own transform. | [`.vela`](demos/Kilofield.vela) · [`.glb`](demos/Kilofield.glb) |
| <img src="media/slipstream.jpg" width="180" alt="Slipstream" /> | **Slipstream** | A playable browser game reading both the jet and all ten gate positions straight from a Vela export. | [**Play HTML**](demos/Slipstream.html) · [`.vela`](demos/Slipstream.vela) · [`.glb`](demos/Slipstream.glb) |

> See **[demos/README.md](demos/README.md#slipstream)** for controls and instructions to run Slipstream.

---

## 🧩 Key Capabilities

| Category | Highlights |
| :--- | :--- |
| **Scene & Modeling** | Stable object IDs, groups & instancing, linked arrays, profiles, procedural meshes, loop cuts, knife, snapping, and modifier stacks. |
| **Sculpt & Retopo** | Adaptive sculpting, multires detail levels, masks, voxel remeshing, quad remeshing, decimation, and normal map baking. |
| **Materials & Painting** | PBR materials (`color`, `metallic`, `roughness`, `transmission`, `ior`), normal/base maps, UV seams/unfolding/packing, and layered texture painting. |
| **Rigging & Animation** | Armatures, auto-weights, IK constraints, pose libraries, Bézier keyframes, animation layers, motion paths, and retargeting. |
| **Physics & Rendering** | Built-in physics solver with snapshot baking, standalone CPU/GPU path tracer, GLB export, and optional Blender Cycles bridge. |

---

## 🚀 Quick Start

Requires **Rust 1.90+**. Run commands from the repository root and point outputs to a fresh local directory.

<details open>
<summary><b>1. Build the Headless MCP Executable</b></summary>

```sh
cargo build --locked --release
mkdir -p exports
./target/release/vela-mcp --root "$PWD/exports" --doctor
```

</details>

<details>
<summary><b>2. Build the Viewport & Standalone Renderer (SDL2 required)</b></summary>

Install the SDL2 development library, then build the full workspace.  
*On Windows:* use a matching SDL2 import library, set `VELA_SDL_LIB` to its directory, and place `SDL2.dll` next to the worker executables. (The `.cmd` launchers in [`windows/`](windows/) are for the assembled distribution.)

```sh
cargo build --locked --release --workspace
cp demos/Tide.vela examples/Aurelia.vela exports/
./target/release/vela-mcp --root "$PWD/exports" --view Tide.vela
./target/release/vela-render exports Aurelia.vela Draft.png cpu 480 288 6 4 clean first 68
```

> The CPU render command requires no GPU or display (the binary still links SDL2). Use a fresh output filename when repeating a render.

</details>

<details>
<summary><b>3. Connect an MCP Client</b></summary>

Start Vela over local `stdio` using absolute paths. Replace the sample paths below with paths on your machine:

```json
{
  "mcpServers": {
    "vela": {
      "command": "/absolute/path/to/Vela/target/release/vela-mcp",
      "args": ["--root", "/absolute/path/to/Vela/exports"]
    }
  }
}
```

**Try this prompt in a new session:**

> *Create a box named Plinth, 2 m wide, 1 m deep and 0.2 m high. Put its base on the floor. Inspect its position, then save a copy as `Plinth.vela` and export `Plinth.glb`.*

</details>

---

## 🛠️ MCP Tool Reference

Vela exposes **9 revision-guarded tools** over stdio. Every edit batch is atomic — all operations commit together or roll back together.

<details>
<summary><b>Expand all 9 MCP Tools</b></summary>

| Tool | Purpose |
| :--- | :--- |
| `vela_status` | Current project, revision, dirty state, limits, history remaining, and capabilities. |
| `vela_project` | Create (`new`), open (`open`), snapshot (`save_copy`), and recover project generations. |
| `vela_inspect` | Paginated inspection of transforms, world matrices, bounds, tags, stacks, rigs, and clips. |
| `vela_edit` | Submit an atomic revision-guarded batch of operations (supports `dry_run` preview). |
| `vela_history` | Undo or redo committed batches within the local session. |
| `vela_preview` | Open/close the live viewport window, capture snapshots, or check preview status. |
| `vela_export` | Export `glb` (with optional sampled animation), `texture`, `normal`, or `blend` files. |
| `vela_render` | Schedule a local Cycles PNG render via the optional [Blender bridge](docs/STUDIO.md). |
| `vela_job` | Poll status or cancel an active render job. |

Read the complete protocol contract and operation list in **[`docs/TOOLS.md`](docs/TOOLS.md)**.

</details>

---

## 📊 Performance & Renders

<div align="center">

<img src="evidence/Aurelia.png" alt="Vela CPU render of fluted vessels, metal and glass" width="90%" />

<sub><b>Aurelia</b> · `1120 × 672` · `96 spp` · Standalone CPU path tracer in `229 s` during concurrent builds.</sub>

</div>

<br />

| Metric | Measured Result | Notes |
| :--- | :--- | :--- |
| **1,000 Linked Copies Batch** | **`19.43 ms` at p95** | Across 100 runs on Linux x64 (9 visible CPUs). Covers one batch & reply; excludes startup, drawing, and GLB export. |
| **Windows x64 Core Binary** | **`2.80 MiB`** | In the 0.22 distribution. Viewport and native renderer are separate executables. |
| **Verification & Raw Data** | [benchmark-Linux.json](evidence/benchmark-Linux.json) | Benchmark harness in [`tests/bench.py`](tests/bench.py) · Full notes in [`docs/RESULTS.md`](docs/RESULTS.md). |

> **Status Note:** Prebuilt **Vela 0.28.0** Windows x64 binaries (including Phases 23–28: adaptive & outdoor rendering, advanced mesh editing, modifier stack, and geometry nodes) are available under **[Releases](https://github.com/rajannishad1015/Vela/releases/tag/v0.28.0)**, along with updated docs and example GLBs in this repo. The Rust source tree on `main` (`src/`, `modules/`, `Cargo.toml`) remains at **0.22** until the 0.28 source is committed. Native Windows and physical GPU performance have yet to be verified.

---

## 📚 Documentation

| Area | Guides |
| :--- | :--- |
| **Getting Started** | [Demos & Controls](demos/README.md) · [Tool Reference](docs/TOOLS.md) · [Measurements](docs/RESULTS.md) · [Release Notes](RELEASE_NOTES.md) · [Contributing](CONTRIBUTING.md) |
| **Geometry & Detail** | [Geometry Nodes](docs/NODES.md) · [Modifier Stack](docs/STACK.md) · [Mesh Regions](docs/REGIONS.md) · [Mesh Editing](docs/EDITING.md) · [Modeling](docs/MODELING.md) · [Modifiers](docs/MODIFIERS.md) · [Profiles](docs/PROFILES.md) · [Sculpting](docs/SCULPT.md) · [Detail](docs/DETAIL.md) · [Retopology](docs/RETOPO.md) |
| **Look & Rendering** | [Surfaces](docs/SURFACES.md) · [Lighting](docs/LIGHTING.md) · [Texture Painting](docs/PAINTING.md) · [Layers & UVs](docs/LAYERS.md) · [Native Renderer](docs/RENDER.md) · [Blender Bridge](docs/STUDIO.md) |
| **Motion & Sim** | [Rigging](docs/RIGGING.md) · [Animation](docs/ANIMATION.md) · [Sequencing](docs/SEQUENCING.md) · [Physics](docs/PHYSICS.md) |
| **Reliability & Ops** | [Recovery](docs/RECOVERY.md) · [Acceptance Checks](docs/ACCEPTANCE.md) · [Packaging](docs/PACKAGING.md) |

---

<div align="center">

Third-party notices are located under [`licenses/`](licenses/) and apply to the listed components. No project-wide reuse license has been selected.

**[↑ Back to Top](#vela)**

</div>
