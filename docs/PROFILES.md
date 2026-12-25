# Editable profiles · Vela 0.17

## Try the Veranda villa

Start the 0.17 server with the extracted exports folder as its root. Read vela_status and save any unsaved changes before switching. In a clean p1 session at revision 0 use vela_project.

```json
{"action":"open","project":"p1","expected_revision":0,"filename":"Veranda.vela"}
```

The bundled Veranda scene opens at revision 3. Use the actual revision after opening. An independent viewer started with --view displays the last saved version. For live changes use vela_preview in the editing session.

```json
{"action":"open","project":"p1","revision":3,"camera":"n583","preset":"dusk"}
```

Click Pin frame to hold the old view on the left. Inspect n682 for the screen parameters, n683 for the hollow gallery surround and n680 for the shared Cedar finish. Use vela_edit to preview reducing the screen to six fins on each side and changing the shared wood finish.

```json
{
  "project":"p1","expected_revision":3,"request_id":"shade-preview","dry_run":true,
  "operations":[
    {"op":"set_profile","id":"n682","count":6},
    {"op":"set_material","id":"n680","color":"#75462D","roughness":0.44}
  ]
}
```

A dry run returns the proposed changes without changing the viewport. To apply once, change dry_run to false and use a fresh request_id. The shared finish affects both the balcony screen and narrow lantern louvers. To isolate the finish, create a material and use bind_material on the target. To isolate a linked shape, use make_unique before set_profile. Save a new generation using vela_project, save_copy and the returned revision. Undo and redo operate on the whole batch.

## Authoring a frame

Use the following operation inside a vela_edit operations array. The result is a hollow frame 2 m wide and 1.2 m tall, with a 60 mm border, 8 mm chamfer and 120 mm depth. Rotation places the local XY outline upright.

```json
{
  "op":"profile","name":"Window surround",
  "outline_m":[[-1,-0.6],[1,-0.6],[1,0.6],[-1,0.6]],
  "height_m":0.12,"wall_m":0.06,"bevel_m":0.008,
  "rotation_deg":[90,0,0],"position_m":[0,0,1.5],"color":"#99724B"
}
```

| Parameter | Behavior |
|---|---|
| outline_m | 3–128 strictly convex counterclockwise XY pairs. Do not repeat the first vertex. Concavity, collinear edges and self-intersections are rejected. |
| height_m | Extrusion along local +Z, starting from z = 0. The base stays fixed on height edits. |
| wall_m | Zero makes a solid. A positive distance offsets the perimeter inward to make an open channel through the solid. A collapsed edge fails the batch. |
| bevel_m | Single straight chamfer on end rims. Must be below half the extrusion height and half any positive wall thickness. Zero disables it. |
| count and step_m | 1–512 copies, including the original. Supply a nonzero local XYZ step for more than one. Copies share one generated mesh. |
| mirror_axis | none, x or y. Adds a reflected copy of the entire array by negating the chosen local coordinate and reversing triangle winding. |
| set_profile | Change one or more parameters with an existing node id. Unspecified values persist. Linked nodes receive one new shared geometry resource. Node IDs, pivots, transforms and materials persist. |
| set_material | Update a material node's color, metallic, roughness or full tags array. Normalized metal and roughness values run from 0 to 1. Tags such as wood and brushed select optional Studio effects. |

Use vela_inspect to retrieve the profile object on a mesh. Recipes are limited to 65,536 generated face vertices each. The transaction or load budget is 16 MiB of generated geometry and the existing scene and history limits still apply. Repeated or reflected components may overlap. No boolean union or automatic welding occurs. Sharp edges use separate face vertices. UVs are local planar projections with one unit per metre and can overlap. These are unsuitable for a unique lightmap atlas.

## Interchange and compatibility

Vela stores only the recipe for each generated resource, then rebuilds and validates buffers on open. Profile projects without explicit surfaces or custom UVs use schema 2 and need version 0.6 or later. New [material features](SURFACES.md) use schema 3. Basic projects keep schema 1. Older Vela files still open. Archive the originals. GLB exports report baked_profiles and contain static mesh geometry and PBR values. Studio keeps a JSON copy of the recipe in the Blender mesh property vela_profile. Parametric editing remains in the .vela file. General modifier stacks remain future work.
