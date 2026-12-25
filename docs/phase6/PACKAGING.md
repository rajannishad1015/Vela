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
python3 tests/profiles.py
python3 tests/release_studio.py
python3 tests/relocate_check.py
python3 tools/package.py --out dist --sdl "$SDL_WIN/bin/SDL2.dll" --studio studio-output
```

SDL_WIN points to the x86_64-w64-mingw32 directory in the SDL2 2.32.10 MinGW distribution. Omit the final --studio argument to package just Windows and source. Refresh release notes, captures, raw logs and reports for new measurements before distributing another build. A new run changes data such as timings. Never package personal scenes or private logs.

The script checks benchmark fingerprints, creates each ZIP twice using sorted filenames and fixed timestamps and compares the complete archive bytes. It checks CRCs, hashes, Markdown links, JSON examples and Windows architecture. An extracted Linux copy runs the protocol, restart, linked replacement, preview, Studio and demo checks. It refuses existing archive paths. This verifies deterministic assembly for identical input bytes and the same compression environment. Independent clean compiler builds and render outputs can differ.

For a user install on Windows, see the Windows README and [acceptance](ACCEPTANCE.md). On Linux use sha256sum -c SHA256SUMS.txt before modifying the extracted files. The manifest detects accidental changes. No code signing or publisher authentication is included.
