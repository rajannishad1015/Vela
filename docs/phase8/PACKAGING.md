# Package verification

Run from an extracted source tree on Linux x64. Keep a separate unmodified copy. Use Rust 1.90, the Windows GNU target, MinGW-w64 including objdump with PE x64 support, Python 3.12 with psutil, mcp and jsonschema, SDL2 development libraries and an official Blender 4.3.2 executable configured in VELA_BLENDER. Follow the root README for the independent importer, validator, workspace builds and full regression tests. Use an offscreen SDL driver for hidden Linux graphics checks if required.

## Build and measure

Use the local Linux SDL library for the first build. Substitute actual developer paths below. Use a new empty output directory. The sample job script writes into studio-output and is intended for a disposable working copy.

```sh
cargo build --workspace --release --locked
VELA_SDL_LIB="$SDL_WIN/lib" cargo build --workspace --release --locked --target x86_64-pc-windows-gnu
python3 tests/bench.py
python3 tests/stress.py
python3 tests/view_bench.py
python3 tests/profile_bench.py
python3 tests/surfaces.py
python3 tests/surface_bench.py
VELA_TEST_STUDIO=1 VELA_CAPTURE_LIGHTING=1 python3 tests/lighting.py
python3 tests/lighting_bench.py
python3 tests/profiles.py
python3 tests/release_studio.py
python3 tests/relocate_check.py
cp studio-output/*.json evidence/studio/
python3 tools/package.py --out dist --sdl "$SDL_WIN/bin/SDL2.dll" --studio studio-output
```

Build the server and viewer from the same locked sources. This release used separate Linux cargo build invocations for the default core and -p vela-view, both with --release --locked. The Windows build used --workspace. Do not change a measured executable before assembling the release. For a fresh debug viewport screenshot run cargo build --workspace --locked and then python3 tests/viewport_lighting.py target/debug/vela-mcp. Regenerate the packaged panorama with tests/sky.py only in a copy with the old examples/Twilight.hdr moved aside before compiling. The environment is embedded in both binaries.

The source package includes ready-to-use fixtures. To regenerate the materials in a disposable copy, move the Solstice and SurfaceBoard .vela and .glb files, both Ceramic PNGs and the two corresponding preview PNGs in evidence to an archive outside the tree. Keep Swatches.vela and Veranda.vela in examples. Run python3 tests/finishes.py before measuring or rendering. Repeat the GLB validator and independent imports. Run the Studio generator once in a fresh output directory. The six job reports must match the current binary and input projects.

SDL_WIN points to the x86_64-w64-mingw32 directory in the SDL2 2.32.10 MinGW distribution. Omit the final --studio argument to package just Windows and source. Refresh release notes, captures, raw logs and reports for new measurements before distributing another build. A new run changes data such as timings. Never package personal scenes or private logs.

The script checks benchmark fingerprints, creates each ZIP twice using sorted filenames and fixed timestamps and compares the complete archive bytes. It checks CRCs, hashes, Markdown links, JSON examples and Windows architecture. An extracted Linux copy runs the protocol, restart, linked replacement, preview, Studio and demo checks. It refuses existing archive paths. This verifies deterministic assembly for identical input bytes and the same compression environment. Independent clean compiler builds and render outputs can differ.

For a user install on Windows, see the Windows README and [acceptance](ACCEPTANCE.md). On Linux use sha256sum -c SHA256SUMS.txt before modifying the extracted files. The manifest detects accidental changes. No code signing or publisher authentication is included.
