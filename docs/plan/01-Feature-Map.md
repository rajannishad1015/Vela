# 01 · Capability roadmap

**Priority rule** — P0 defines the usable core. P1 makes the first visual studio. P2 extends production workflows. Research items require a separate scope decision. A feature is complete only when its acceptance test passes on the stated backend.

## Core and visual studio

| ID | Priority | Capability | First acceptance test |
|---|---|---|---|
| F01 | P0 | Create, inspect, save a copy and reopen projects | Reopen in a new process with the same stable IDs and world transforms |
| F02 | P0 | Collections, names, tags, hierarchy and selection | Move a parent. All children follow. Reject a cycle. |
| F03 | P0 | Box, plane, cylinder, sphere and indexed mesh | Unit fixtures have correct extents, winding and normal lengths |
| F04 | P0 | Move, rotate, scale, pivot, snap and align | Set a precise 0.30 m setback without scale drift |
| F05 | P0 | Linked instances, arrays and make-unique | A shared mesh edit propagates only to linked copies |
| F06 | P0 | Atomic batch, undo, redo, before/after report | A bad final action leaves no earlier actions committed |
| F07 | P0 | Metal/roughness material, simple camera and lights | Values persist after save. Unsupported output properties appear in a report. |
| F08 | P0 | GLB export and inspection | Validator accepts a scene. A second viewer confirms orientation and scale. |
| F09 | P0 | Limits, structured errors and capability discovery | Client identifies missing modules without launching them |
| F10 | P1 | Fast preview, named cameras, selected-object overlay | Compare two revisions from the same camera with unchanged exposure |
| F11 | P1 | Bevel, mirror, repeat, solidify and profile extrusion | Changing one parameter regenerates affected meshes only |
| F12 | P1 | UVs, texture slots, normal maps, glass and emissive materials | Compare the same material board in preview and studio |
| F13 | P1 | Asset references, quality levels and linked replacements | Replace a proxy with a detailed chair at the same pivot and scale |
| F14 | P1 | Blender handoff, stills and editable scene save | Open the result after moving the project folder. Verify camera, lights and paths. |
| F15 | P1 | Architectural assemblies | Resize a window while preserving frame width, glass thickness and material IDs |
| F16 | P1 | Product studio | Keep one product fixed and deliver three camera variations using a reusable light rig |

## How we grow toward a general 3D suite

| Domain | First extension | Long-term direction | Hard part to validate |
|---|---|---|---|
| Mesh modeling | P2 face selection, inset, extrude, weld and booleans | Editable topology, retopology and repair | Coplanar cuts, thin shells, UV seams and stable selections |
| Curves and text | P2 splines, profiles, bevel paths and titles | Constraint-based curves and shape editing | Font rights, tessellation and tangent continuity |
| Procedural work | P2 typed parameter graphs and repeatable scatter | Reusable node groups, fields and geometry networks | Cycle checks, deterministic seeds and bounded expansion |
| Shading | P2 texture baking and layered materials | Shader graphs, painting and color pipelines | Matching different renderers without silent loss |
| Animation | P2 transform keys, easing, camera path and frame export | Timeline, constraints, motion editing and layers | Accurate interpolation, frame rate and repeatability |
| Characters | Research skeleton import and simple pose controls | Skin weights, IK, shape keys and rig editing | Deformation quality and pose interoperability |
| Simulation | Research cache playback through a worker | Rigid bodies, cloth, particles, fluids and hair | Stability, cache size, repeatability and cancellation |
| Sculpt and paint | Research brush prototypes on local mesh patches | Multiresolution editing and dynamic topology | Large meshes, responsive strokes and undo memory |
| Rendering | P2 render passes and batch jobs | Native path tracing if justified by tests | Noise, GPU compatibility and memory pressure |
| Finishing | Research pass compositing and image sequences | Compositor and editorial tools | Color, format support and storage |
| Interface | P2 small interactive viewport and inspector | Desktop editor with selection and gizmos | Synchronizing manual and agent edits |

Research does not commit the team to implementing every subsystem. Require a concrete user workflow, a fixture and a resource budget before promotion.

## Three premium behaviors to protect

1. **Change only the requested thing.** “Make the window taller” should preserve its sill, mullion spacing rule, camera and frame finish. If the anchor is ambiguous, present the alternatives first.
2. **Keep looks reversible.** The same scene can switch between warm evening and clean daylight. Applying a look records a revision with a diff and an undo step.
3. **Say what will be lost.** If a target cannot carry a material graph or a light type, explain whether it was baked, approximated or omitted and give the affected IDs.
