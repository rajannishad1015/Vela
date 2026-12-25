# 02 · Architecture and scene ownership

## Proposed system

One MCP client launches one local server for a session. The server holds the active scene in memory and owns changes. The AI client interprets language. The engine receives explicit operations with typed arguments. No model weights, network listener, renderer or asset library must load for a core edit.

```mermaid
flowchart TD
    A["AI client"] --> B["MCP over stdio"]
    B --> C["Validation and revision check"]
    C --> D["Scene and undo history"]
    D --> E["Changed geometry"]
    D --> F["Project checkpoint"]
    E --> G["GLB export"]
    E --> H["Optional preview"]
    E --> I["Optional Blender bridge"]
    I --> J["Editable scene and final render"]
```

## Ownership boundaries

| Component | Owns | May fail without corrupting |
|---|---|---|
| Protocol adapter | Negotiation, tool schema, errors, request lifetime | Project files |
| Scene core | Stable IDs, units, relationships, revision and bounded history | Previous saved checkpoint |
| Geometry engine | Mesh construction, shared resources, bounds, dependency invalidation | Unchanged meshes |
| Exporter | Format conversion, validation and loss report | Authoring scene |
| Preview worker | GPU resources and disposable image cache | Headless editing |
| Blender worker | Conversion, optional detailed assets, final render and .blend copy | Core and preview |

## Data model

| Record | Required meaning |
|---|---|
| Project | Schema version, project ID, revision, units, root collections, asset index, active camera |
| Node | Stable opaque ID, display name, parent, local transform, visibility, tags, geometry and material references |
| Geometry | Immutable resource ID, procedural parameters or indexed mesh, UV sets, normals, bounds and version |
| Appearance | Linear base color, roughness, metallic, opacity, texture IDs and optional extension parameters |
| Asset | Content ID, project-relative path, usage rights, original scale, pivot, proxy and detail variants |
| Camera | Transform, projection, sensor width, focal length or orthographic size, clipping, shift and aspect |
| Light | Type, transform, color, defined intensity unit, dimensions and optional bridge mapping |
| Revision | Base revision, ordered operations, inverse changes, affected IDs and dependency changes |
| Job | Job ID, source revision, backend, quality preset, progress state, artifact paths and diagnostics |

**Conventions.** Metres, right-handed coordinates, +Z up, local front −Y for architectural assets. Expose explicit degrees for rotation commands and normalize stored quaternions. Cameras look down local −Z with local +Y up. Compose translation, rotation and positive scale in parent space. Reject invalid transforms and implicit shear. Use named mirror operations when available.

**Interchange.** For the proposed glTF path rotate positions from (x, y, z) to (x, z, −y). Apply the same basis change to transforms, normals, cameras and animation data once. Validate with a non-symmetric fixture, a camera target and a 1 m cube. Preserve original IDs as extras and treat display names as non-unique.

## One edit through the system

1. Resolve the project ID and expected revision. Validate limits, units, target IDs and parent relationships.
2. Stage changes using copy-on-write resources. A local reference can address an object created earlier in the same batch.
3. Check final invariants. Abort all staged changes on any failure. Only a successful commit increments the revision once.
4. Mark affected resources dirty. A transform changes world matrices and bounds. A color changes a material binding. A bevel changes mesh topology. A camera change invalidates the view only.
5. Send the client a short change report. Send only changed resources to an active preview worker. Existing render jobs keep their own immutable snapshot.
6. Save only on explicit request or to an opted-in recovery location. Never claim a memory-only edit is saved.

## Lifecycle and lightweight behavior

- Start with transport, scene, validation and simple geometry. Load asset bytes lazily. Shared copies refer to one mesh until explicitly detached.
- Limit caches by bytes. Evict old previews before geometry needed for the active view. Keep pinned job references until completion. Reject jobs that cannot fit the configured limit.
- Preview module starts on first use. Reuse pipeline state, vertex buffers and textures. Report first frame separately from subsequent frames.
- Start Blender only for an explicit Studio action. Default to one job per worker. Release the process after the job. Evaluate an optional warm worker with a visible idle timeout only after measuring repeated rendering.
- A closed client releases its in-memory session. Long jobs follow the cancellation policy. A later process reopens a saved checkpoint with the same IDs.
- Initial bridge direction is Vela to Blender. External Blender edits live in the exported copy. No automatic reverse sync is promised.

## Project portability

A future project folder contains a versioned manifest, immutable geometry and asset blobs, optional recovery snapshots and a separate outputs directory. Store relative references. Caches can be discarded. Save a complete generation before changing the current manifest. Never rewrite the only valid prior generation. Unknown newer versions open for safe inspection when possible or fail with a clear version error.
