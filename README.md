# Vela

A local 3D engine in Rust for the Model Context Protocol (MCP). Create a scene, change it by object ID, inspect the result and export a GLB. The editor, physics solver and standalone path tracer work without Blender.

![Vela demo reel showing a coastal villa, waves made from linked columns, a flying game and a cloth simulation](media/vela.gif)

**[Play Slipstream](demos/README.md#slipstream)** · **[Build Vela](#build)** · **[Tool reference](docs/TOOLS.md)** · **[Measurements](docs/RESULTS.md)**

## Three projects to try

| Scene | What to look for | Files |
|---|---|---|
| [Tide House](media/tide.png) | The 372-node villa uses separate cedar screens, canopy panels and fronds. Change one without rebuilding the whole house. | [Project](demos/Tide.vela) · [GLB](demos/Tide.glb) |
| [Kilofield](media/kilofield.png) | A grid of 1,000 linked boxes. Every column shares one mesh and has its own transform. | [Project](demos/Kilofield.vela) · [GLB](demos/Kilofield.glb) |
| [Slipstream](media/slipstream.jpg) | A browser game that reads both the jet and the ten gate positions from a Vela export. | [Game file](demos/Slipstream.html) · [Project](demos/Slipstream.vela) · [GLB](demos/Slipstream.glb) |

## Demo Samples

| [3D Villa Booking Website (Villa Soleil)](https://github.com/rajannishad1015/3D-Villa-Booking-Website-Advanced) | [Solar System — Interactive 3D Observatory](https://github.com/rajannishad1015/Solar-System) |
| :---: | :---: |
| [![Villa Soleil 3D Demo](https://raw.githubusercontent.com/rajannishad1015/3D-Villa-Booking-Website-Advanced/main/assets/demo.gif)](https://github.com/rajannishad1015/3D-Villa-Booking-Website-Advanced) | [![Solar System 3D Demo](https://raw.githubusercontent.com/rajannishad1015/Solar-System/main/demo.gif)](https://github.com/rajannishad1015/Solar-System) |

## Build

Use Rust 1.90 or newer. The default build produces the headless MCP executable. Run from the repository root and use a new, local directory for outputs.

```sh
cargo build --locked --release
mkdir -p exports
./target/release/vela-mcp --root "$PWD/exports" --doctor
```

For the viewport and renderer, install the SDL2 development library, then build the workspace. On Windows use a matching SDL2 import library, set VELA_SDL_LIB to its directory and put SDL2.dll next to the worker executables. The .cmd launchers in windows are for the assembled distribution.

```sh
cargo build --locked --release --workspace
cp demos/Tide.vela examples/Aurelia.vela exports/
./target/release/vela-mcp --root "$PWD/exports" --view Tide.vela
./target/release/vela-render exports Aurelia.vela Draft.png cpu 480 288 6 4 clean first 68
```

The CPU command requires no GPU or display. The binary still links SDL2. Pick a fresh output name when repeating a render.

## Connect an MCP client

Start the executable over local stdio using absolute paths. For a client that reads a JSON server map, replace the sample paths with the ones on your machine.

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

Try this request in a new session.

> Create a box named Plinth, 2 m wide, 1 m deep and 0.2 m high. Put its base on the floor. Inspect its position, then save a copy as Plinth.vela and export Plinth.glb.

The server exposes nine tools. Use vela_status for the current revision, vela_edit to submit an atomic batch, and vela_history to undo it. The [protocol guide](docs/TOOLS.md) explains the remaining tools.

## Performance and boundaries

On a Linux x64 host with nine visible CPUs, a local client added 1,000 linked copies in **19.43 ms at p95** across 100 runs. The measurement covers one batch and its reply. Process startup, drawing and GLB export are excluded. See the [raw samples](evidence/benchmark-Linux.json) and [benchmark code](tests/bench.py).

The Windows x64 core in the 0.22 distribution is **2.80 MiB**. The viewport and native renderer are separate executables. The core and viewport retain their 0.21 version strings. Native Windows and physical GPU performance have yet to be verified.

![Vela CPU render of fluted vessels, metal and glass](evidence/Aurelia.png)

**Aurelia** · 1120 × 672 · 96 samples per pixel · CPU render in 229 s during concurrent builds. The [native renderer](docs/RENDER.md) uses a saved project. The MCP tool vela_render still calls the optional [Blender bridge](docs/STUDIO.md).

## Documentation

- [Demos and controls](demos/README.md) · [Release notes](RELEASE_NOTES.md) · [Contributing](CONTRIBUTING.md)
- [Mesh editing](docs/EDITING.md) · [Modeling](docs/MODELING.md) · [Sculpting](docs/SCULPT.md) · [Retopology](docs/RETOPO.md)
- [Materials](docs/SURFACES.md) · [Lighting](docs/LIGHTING.md) · [Texture painting](docs/PAINTING.md)
- [Rigging](docs/RIGGING.md) · [Animation](docs/ANIMATION.md) · [Sequencing](docs/SEQUENCING.md) · [Physics](docs/PHYSICS.md)
- [Recovery](docs/RECOVERY.md) · [Acceptance checks](docs/ACCEPTANCE.md) · [Packaging](docs/PACKAGING.md)

Third-party notices are under [licenses](licenses/). They apply to the listed components. No project-wide reuse license has been selected.
