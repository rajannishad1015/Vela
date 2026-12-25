# 05 · Speed, size and memory

All figures below are hypotheses to test. No run has been made. Report misses as clearly as passes.

## Reference conditions

Proposed baseline machine — Windows 11 x64, six CPU cores, 16 GiB RAM, SSD and integrated graphics. Record exact hardware and driver before selecting a reference machine. Run a second track on an 8 GiB machine if available. Core tests run with no Blender or graphics process. Preview and Studio tests include their worker costs.

| ID | Workload | Initial target | Measurement boundary |
|---|---|---:|---|
| B01 | Core install | ≤ 25 MiB | Uncompressed executable and every required non-system runtime file |
| B02 | Ready idle | ≤ 80 MiB | Private working set of core process tree after 30 seconds with empty scene. Also report private bytes. |
| B03 | New process, warm disk cache | p95 ≤ 750 ms | Spawn to successful discovery and ready status |
| B04 | Transform one object | p95 ≤ 15 ms | Local client send through decoded commit reply on a 1,000-instance scene |
| B05 | Add 1,000 linked copies | p95 ≤ 200 ms | One batch, existing mesh, revision update and reply. No drawing. |
| B06 | GLB export | p95 ≤ 1.5 s | Existing 100,000-triangle scene to closed local file. Report validator time separately. |
| B07 | Warm preview | p95 ≤ 150 ms | Same fixed scene, one transform through 960 × 540 encoded image received by local client |
| B08 | First preview | p95 ≤ 3 s | Core already running, preview process absent, request through first image. Report shader cache state. |
| B09 | Repeated edits | ≤ 10 MiB growth | Compare private bytes after history reaches cap and after 10,000 more small edits, same scene and cache state |
| B10 | Studio still | Baseline first | Report bridge launch, scene transfer, time to first usable crop, final frame, peak RAM and VRAM separately |

A first-run shader compile, a reboot-cold launch and a warm-cache launch are three different events. Keep their results separate. A 150 ms image reply does not establish viewport frame rate.

## Fixtures and method

- **Empty** — new project, no assets or user preferences. For startup use 30 fresh processes. Report the first run independently.
- **Linked** — one indexed seat mesh and 1,000 transforms in a grid. Also run a unique-mesh variant to expose memory and copy costs.
- **Mesh** — exact 100,000 triangles, UVs, normals and four materials. Record input bytes and output bytes.
- **Villa** — fixed approved revision and camera, approximately 600 objects as a starting scale. Record exact triangle count, texture bytes, draw calls and light count for every run.
- **Stress** — 10,000 instances, alternating undo and redo, invalid last action, worker cancellation, low storage and a missing asset. Stress tests establish limits independently of the normal targets.

Use an optimized release build on AC power. Record commit, OS build, client, dependency lock, fixture ID and power profile. Run five untimed warmups and 100 measured iterations for warm edits, exports and previews. For expensive module launches run at least 30 samples. Reset to the same input state outside the timing window. Change one parameter per run to avoid measuring a cached reply. Report median, nearest-rank p95, maximum, failures, peak memory and raw sample file. Any failed run requires disclosure and investigation before claiming a pass.

### Fair comparison

| Track | Comparison | Control |
|---|---|---|
| Editing | Vela vs a warm Blender worker using equivalent direct data operations | Same object count, hierarchy, edits, update boundary and local transport |
| Startup | Fresh Vela vs fresh Blender with no personal startup files | Same disk state, defined readiness check and process accounting |
| Batching | One edit batch vs many individual requests | Same final scene and equivalent validation. Disclose differing history semantics. |
| Rendering | Vela bridge vs direct Blender render of the same delivered scene | Identical renderer, hardware, samples, lighting, resolution and denoising |
| Optional geometry baseline | Sculta on a supported common fixture | Compare only overlapping operations and validate equal output before timing |

Publish comparative ratios only with matching quality and semantics. A faster preview cannot establish faster final rendering. Track agent planning time and network time independently.

## What to change when a budget fails

- Large binary — inspect feature flags, remove unused codecs, measure stripped release and split the optional worker.
- High idle memory — inspect eager caches, runtime threads and retained buffers. Do not unload essential validation.
- Slow edits — trace deserialization, scene lookup, dependency updates and reply encoding separately.
- Slow preview — measure upload volume, shader compilation, draw calls, readback and PNG encoding. Test proxies with the quality label visible.
- Slow Studio — separate scene transfer from rendering before changing worker reuse or sample settings.

### Results template

| Build / machine / fixture | Metric | n | Median | p95 | Peak memory | Failures | Verdict |
|---|---|---:|---|---|---|---|---|
| Pending | B01–B10, one row per metric | 0 | — | — | — | — | Unmeasured |
