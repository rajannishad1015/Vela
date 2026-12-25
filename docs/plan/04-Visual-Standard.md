# 04 · Premium visual standard

**Design test** — would a user recognize the reference silhouette, believe the materials, and still be able to change the design? Mesh validity is only one check. Review the actual pixels.

## Reference A · Courtyard villa at blue hour

The working reference is the user-supplied photograph of a two-storey white villa. The image itself is not redistributed in this pack. These notes are visual estimates from a single view.

| Visible cue | Direction for the artist or agent | Reject when |
|---|---|---|
| Composition | Low poolside camera, slight upward view, offset wings and asymmetric roofline. Match the original crop near 1.9:1. | The house looks like a centered miniature or the pool dominates the lower frame. |
| Upper wing | Thin pale surround, four tall glazed bays, darker slim profiles, visible curtain folds at the sides | Glass appears empty, opaque black or uniformly transparent. |
| Lower wing | Recessed lounge and dining area, delicate stair treads, subtle balustrade and readable ceiling depth | Upper and lower facades read as one flat plane. |
| Left volume | Heavy offset upper mass, single vertical slit, wraparound glazing below and a bright upper lantern | Left wing loses its silhouette or merges with the right wing. |
| Surface | Fine mineral finish, thin joints, restrained variation and believable edge highlights | Every wall has the same plastic finish or repeated stains. |
| Interior | Rounded cushions with seams, chair backs, table edges, curtains with irregular folds and a composed pendant cluster | Furniture reads as stacked cubes or props float above the floor. |
| Exterior | Cool lavender sky, trees with natural branching, planter edges, broad stone paving and water at the frame edge | Repeated balls represent plants or reflections ignore the surrounding scene. |
| Light | Warm rooms, cooler exterior, small localized light pools, soft contact shadows and controlled glare | Entire interior glows uniformly, fixtures clip or highlights hide detail. |

### Match the camera before detailing

1. Keep a read-only reference and a separate annotation layer. Identify roof corners, underside of the cantilever, vertical slit, mullion centers, terrace line and nearest pool corner.
2. Normalize image positions to frame width and height. Starting estimates for the reference are upper facade left near 39% width, right near 92%, terrace near 85% height and pool corner near 35% width and 90% height. Recheck against the original crop.
3. Fit a neutral clay model by varying camera position, field of view, shift and the two wing angles. Avoid changing materials to hide a silhouette mismatch.
4. For this matching exercise, target a median landmark error below 2% of the frame diagonal and no primary corner over 5%. These proposed thresholds judge the visible view only.
5. Lock the accepted camera, aspect and exposure. Save a named comparison view. Document estimated dimensions and the unseen side separately.

### Three quality levels

| Level | Use | Required output |
|---|---|---|
| Clay | Check form and scale | Neutral geometry, contact shadows, foreground coverage and landmark overlay |
| Look development | Iterate materials and lighting | 960 × 540 benchmark view plus a reference-aspect view, texture proxies, glass and object ID selection |
| Studio | Judge final image | Full reference aspect, minimum 2,400 px on the long side for review, detailed assets, sampled reflections and 100% crops of glass, fabric and planting |

Keep a low-cost material preview and a higher-quality render of the same camera. A render preset records the backend, color transform, exposure, samples, denoising, texture resolution and lighting version. A preview records any approximations. Increase sampling until a crop comparison shows stable noise and preserved fine detail. No fixed sample count guarantees quality.

## Reference B · Tabletop product

Use a simple original product such as a cylindrical desk lamp. Require one brushed metal finish, a translucent diffuser, a cable, a soft radius and a small switch. Test a close-up, a side view and a three-quarter view. Change only the metal from black to brass. Geometry IDs, camera framing, shadow direction and diffuser must remain unchanged.

## Proposed review score

| Criterion | Points | Evidence |
|---|---:|---|
| Silhouette and camera | 25 | Landmark overlay and clay comparison |
| Material credibility | 20 | Glazing, metal, concrete and fabric crops |
| Lighting and contact | 20 | Light falloff, bounce, occlusion and highlights |
| Scale and fine geometry | 15 | Furniture, glazing thickness, seams and stair edges |
| Landscape and composition | 10 | Ground contact, foreground balance and reflection |
| Editability | 10 | Change one object and undo, with a scene diff |

**Review gate** — target at least 85/100 from a human reviewer and no blocking defect. Missing geometry, visible intersections, broken texture paths, an incorrect target edit or a visibly mismatched primary silhouette block acceptance regardless of score. Attach reviewer notes. Do not let the generating agent award itself a pass.
