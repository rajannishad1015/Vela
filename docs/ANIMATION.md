# Phase 21 · Synchronized animation

## Phase 21 · Cascade

Bake [physics](PHYSICS.md) with Key rigid motion to get editable position and rotation channels at 30 fps. Live playback is separate from clip evaluation. A bake freezes cloth and particles at the chosen frame.

## Phase 20 · Duet

Read the [sequencing guide](SEQUENCING.md) for NLA, motion paths, pose insertion and constraints. Phase 20 adds a per-project metadata charge to the earlier key budget. Select N in the launcher for Duet. Earlier fixtures remain available.

## Relay in five seconds

Choose J in Start-Viewport.cmd or run `./bin/vela-mcp --root "$PWD/exports" --view Relay.vela`. Press A and D. Space plays the Atlas arm, Jade and Ember. Jade runs at 24 fps and Ember runs at 30 fps. Click a row to choose an object and channel. Drag an empty region to scrub. Drag a diamond horizontally to retime it within its two neighbours. The edit is submitted on release. Scroll vertically to reach more tracks. Mint rows are base tracks, amber rows belong to layers and muted rows are dimmed.

The selected object's FPS and End control playback and looping. The Dope Sheet spans the longest duration. Frame 1 means zero seconds. A second object with rate R samples frame `1 + seconds × R`, clamped to its final frame. Select the longest clip to review the full sequence. Apply all at playhead commits all animated nodes together under the ordinary 1,024-operation transaction limit. The viewer budgets 262,144 additional rig vertices. Preview poses never replace saved geometry.

## Curves and layers

- Select Jade's base Position at frame 25. Press D again to return to Graph. Choose X, Y or Z. For a new segment choose Bézier at its left key and press I. Drag the In or Out number for the selected component at the relevant endpoint. Reset clears that handle. The mint lines show the handles. The graph shows the selected track before composition. The viewport shows the result.
- A key may contain `"ease":"bezier"` plus optional `incoming` and `outgoing` XYZ arrays in the same units as value. Each segment uses the left value, left outgoing, right incoming and right value as cubic control points. Missing controls equal their endpoint. Control times are fixed at one third and two thirds of the segment. Hold, linear and smooth ignore the controls.
- Choose + Layer to duplicate the base into an override. Select the layer in the dropdown and edit its keys. Weight runs from 0 to 1. Override blends toward the track value. Add treats track values as offsets, including scale and Euler degrees. Set offset keys near zero before using Add. Mute skips the layer. Remove deletes the selected layer. Delete a dependent track from the layers before removing its base.
- The optional clip array `layers` holds up to eight entries. Each requires `name`, `weight`, `mute`, `additive` and `tracks`. The array order is the evaluation order. Each layer channel and bone pair must match a base track. Missing tracks leave the underlying value unchanged. For example, a base X of 2 and an additive X of 0.4 at weight 0.5 give 2.2. Final scales must stay positive. Edit names and ordering via set_clip.

## Animated GLB

Choose Export animated GLB after committing the keys. The new VelaMotion file is written under the project root. MCP vela_export accepts `"animated":false` for a static GLB. With animation enabled, selected nodes and their included hierarchy share one glTF animation. A scene without keys stays static. Each node uses its own rate. The exporter samples whole frames, converts axes and pivots and writes local translation, rotation and scale plus solved joint translation and rotation. Rotation signs stay continuous. No per-frame mesh copies are exported.

All-hold clips use STEP. Mixed clips use LINEAR between baked samples, so abrupt changes can interpolate over one frame and subframe motion can differ. Keep .vela for layers, IK constraints and curves. Blender 4.3.2 imported time zero at frame 0 in the verification scene. At 24 fps Blender frame 24 corresponds to Vela frame 25. Exports are limited to 200,000 sampled transforms counting joints and 4,096 channels. Shorten clips or export a selection when necessary. Studio .blend remains a still pose.

## Phase 18 · Timeline and graph editor

## Reach in five seconds

Open Reach.vela with M in Start-Viewport.cmd or run `./bin/vela-mcp --root "$PWD/exports" --view Reach.vela` from the Linux package. Press **A** in object mode. With nothing selected, Vela chooses the first animated mesh. The Animate button does the same. **Space** plays the scene on the selected clock. Atlas follows a moving forearm target, rotates its wrist and closes its two jaws. The four tracks share 120 frames at 24 fps. Frames 1 and 120 match.

1. Pause at frame 25. Select the IK track and Z. Drag the white or amber diamond to change the time and height of that target. Nearby keys limit horizontal motion. Release to submit one edit. Ctrl+Z undoes it and Ctrl+Y restores it.
2. Drag the ruler to scrub. Arrow keys step one frame. Switch Graph off to retime without changing values. Each diamond holds three values. The axis buttons choose the component shown on the vertical scale. The other two components travel with the key.
3. To animate a new mesh, exit with Esc, select it and press A. Choose a channel. Drag an XYZ value in the sidebar and press **I**. Change the frame and value and insert another key. Reusing the same frame replaces that key. **Delete** removes the current key. Deleting the last key removes its track.
4. Choose Hold, Linear or Smooth and press I at the left key. Hold jumps at the next key. Linear blends at a constant rate. Smooth uses cubic easing with zero endpoint velocity. Values outside the keyed region hold the nearest endpoint. Use degrees beyond 360 for extra turns.
5. Change End and FPS with the drag controls. The last key sets a lower bound on End. Disable Loop to stop at the last frame. The clock uses elapsed time. Slow rendering can skip intermediate frames. Export the sequence for every frame.
6. **Ctrl+S** saves the committed clip in a new VelaEdit file. Press I before saving any edited numbers. Scrubbing and playback are temporary. **Apply all at playhead** commits the sampled poses and transforms in one history step. Esc exits animation mode and restores the last committed scene. Keep the .vela for editable keys. The playhead and loop toggle are session controls.

## MCP recipe

In a fresh project send these arguments to vela_edit. The camera moves in local metres. At frame 25 it sits at [0, -6, 2].

```json
{
  "project":"p1","expected_revision":0,"request_id":"camera-path",
  "operations":[
    {"op":"camera","ref":"cam","rotation_deg":[80,0,0]},
    {"op":"set_clip","id":"$cam","clip":{"fps":24,"end":49,"tracks":[
      {"channel":"position","keys":[
        {"frame":1,"value":[-2,-6,2],"ease":"smooth"},
        {"frame":49,"value":[2,-6,2],"ease":"linear"}
      ]}
    ]}},
    {"op":"apply_frame","id":"$cam","frame":25}
  ]
}
```

Use vela_inspect with a single id and fields ["clip"] for the editable data or ["animation"] for counts. set_clip replaces the full local clip. Pass null to clear it. apply_frame accepts fractional frames from 1 through end. Send one operation per animated node in the same atomic batch for synchronized samples. Read the returned revision before calling vela_preview. A sample changes the scene, so use a disposable session for frame sequences.

- Object channels are position, rotation and scale. They act in local space around the existing pivot. Position is in metres, rotation follows the transform tool’s XYZ degrees and scale must stay positive. Groups require uniform scale. Material nodes cannot own clips.
- target moves an existing IK goal in mesh-local metres. bone sets a local FK rotation using the pose tool’s convention. Both require a zero-based bone index. IK takes precedence on constrained joints. Remove dependent tracks before releasing a goal or unbinding. Rebinding can change bone indices.
- Each track set has up to 32 unique channels including bone indices. Each node has at most 1,024 keys across all layers. Use 1–120 fps, an inclusive end from 2 to 10,000 and strictly increasing integer frames per track. The project limit is 16,384 keys. A plain clip selects schema 12. Layers, Bézier easing or handles select schema 13. Older projects remain readable.
- Playback is temporary. An incoming scene edit or snapshot may interrupt playback.

## Numbered PNG export

Run from the source archive with Python 3.10+ and the bundled Linux binaries. The helper opens a disposable copy and creates a new output directory. It uses the existing preview service. It needs OpenGL and supports 600 frames per invocation. For another project specify --node, --camera, --first and --last. Pass --node all to sample every nonempty clip on the first clip’s clock.

```sh
python3 tests/export_frames.py ./bin/vela-mcp examples/Relay.vela relay-frames --node all --last 120
```

For an optional silent video, use an external FFmpeg installation at the clip rate.

```sh
ffmpeg -n -framerate 24 -start_number 1 -i relay-frames/frame-%05d.png -c:v libx264 -crf 15 -pix_fmt yuv420p -movflags +faststart Relay.mp4
```
