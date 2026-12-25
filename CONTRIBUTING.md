# Working on Vela

Open an issue with a minimal scene, the Vela component version, OS, graphics driver if relevant, and the steps that reproduce the problem. Keep private project files and credentials out of reports.

## Before a change

Read the [architecture](docs/plan/02-Architecture.md), [tool contract](docs/TOOLS.md) and [recovery model](docs/RECOVERY.md). Build the workspace with Rust and SDL2 as described in the [README](README.md). The original planning files capture earlier proposals. Use the current component guides for implemented behavior.

## Check a change

```sh
cargo fmt --all --check
cargo test --locked --workspace
cargo build --locked --release --workspace
python3 tests/recovery.py
python3 tests/render.py target/release/vela-render
```

The renderer check requires Pillow. Run the focused suites in the affected component’s guide. For a visual change include the scene, camera, settings and comparable before and after frames. For performance changes include the hardware, raw sample counts, measurement boundaries and any regressions.

Keep output writes inside the selected root, preserve stable IDs and test rollback after invalid edits. Changes to saved data need a compatibility test. Do not commit local exports, build products, authentication files or machine-specific paths.
