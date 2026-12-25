# Vela 0.20 · Duet

Choose **N** in Start-Viewport.cmd or run `./bin/vela-mcp --root "$PWD/exports" --view Duet.vela` on Linux. Choose the Atlas camera in the object sidebar if the view is set to Fit. Press **A** for Animate, **N** for the NLA editor, **P** for the motion path and **Space** for playback. The amber Atlas arm drives the original action. Echo is a smaller turquoise arm with a renamed wrist and independently retimed motion.

## Edit a sequence

1. Select the amber arm and enter Animate. In Graph choose the forearm IK channel. **N** switches between the graph and the NLA panel. **D** switches to the Dope Sheet. The upper ruler in the NLA editor scrubs the selected object's clock.
2. Click an action row to edit it. Drag horizontally to move it within the scene range. Releasing submits one undoable edit. Increase End first if a strip spans the entire timeline. Change Scene bounds to trim or stretch playback. Source bounds select a range of the original action. Up and Down change evaluation order.
3. In Strips choose + Add strip. Source 0 means the base keys. Other choices reference layer keys directly. A muted layer can serve as a source without contributing through its ordinary layer mix. The strip has separate mute, weight, additive, reverse, repeat and linear fade controls. Editing source keys updates every strip that refers to them. Strips live on one object's clip.
4. Use **P** to show or hide a world-space path. A bone or IK channel follows that joint's solved tip. An object channel follows its local origin through its animated parents. Amber shows elapsed motion, mint shows the future. Paths sample committed data at up to 161 evenly spaced points. For long clips the marker trails the playhead by up to one sample interval. A camera change reprojects the cached points.
5. Use Ctrl+Z or Ctrl+Y for history. Press Ctrl+S to save an editable copy. Export animated GLB bakes evaluated motion into the selected project directory. Authoring data stays in the .vela copy. The [animation guide](ANIMATION.md) explains interop, timeline controls and sampling limits.

## Poses

Choose Poses, enter a unique name and select Save base pose. This captures the base values at the current frame for every keyed channel, before layers, strips, constraints and the final IK solve. On a static mesh the first capture seeds object transforms, or FK rotations and live IK targets for a rig. When those exceed 32 channels, key the desired subset first.

Select a new frame, set Mix and click Insert at frame. Vela interpolates from the current base values towards the saved ones. Existing keys keep their handles. New keys use Smooth. Delete removes the stored pose while leaving inserted keys intact. Poses are per clip. Retargeting transfers the library along with the motion. A later strip or constraint can change what appears on screen after insertion.

## Retarget

Exit animation mode, select the destination and reopen Animate. Choose NLA → Retarget and select the source object. If the destination already has a clip, explicitly enable replacement. A transfer creates an independent copy with its original rate, strips, layers, constraints and pose names. Undo restores the destination.

Bone names must match exactly unless an explicit index map overrides them. For example, 0,1,3,2 exchanges the last two indices of a four-bone rig. The destination needs compatible local axes and the corresponding live IK goals. Vela maps FK in local Euler degrees and transforms IK targets relative to the chain roots by the ratio of total chain lengths. Existing destination poles, weights and rest geometry stay in place. Position keys receive the current local origin offset between objects. Additive layer values are deltas. The transfer does not infer bone roles, correct arbitrary rest-axis changes or add foot locking.

## Constraints

Select Constraints and choose the keyed channel to drive. Add a limit, offset or copy rule. Select any rule in the stack to edit its weight, mute state and XYZ parameters. Move rules up or down to change the result. Remove dependent rules and saved poses before deleting a referenced channel.

The evaluator samples base keys, layers, active NLA strips and the constraint stack in order. A limit clamps each component, an offset adds a vector, and a copy reads another local channel, applies a componentwise factor and adds an offset. Copies always read the mix before constraints, so mutual copies are deterministic. Each rule interpolates towards its result by its weight. Bone angles are local FK inputs. The existing IK solver runs last and can override constrained joint rotations. This release supports same-clip constraints. Cross-object parenting continues to use the scene hierarchy.

## MCP contract

The existing nine tools remain available. The following example uses a fresh project. At frame 6 the reversed strip samples source frame 6 and the offset adds one metre in Z.

```json
{
  "project":"p1","expected_revision":0,"request_id":"strip-example",
  "operations":[
    {"op":"box","ref":"prop","size_m":[1,1,1]},
    {"op":"set_clip","id":"$prop","clip":{
      "fps":24,"end":11,
      "tracks":[{"channel":"position","keys":[
        {"frame":1,"value":[0,0,0],"ease":"linear"},
        {"frame":11,"value":[10,0,0],"ease":"linear"}
      ]}],
      "strips":[{"name":"Return","source":0,"start":1,"end":11,"from":1,"to":11,"repeat":1,"reverse":true,"fade_in":0,"fade_out":0,"weight":1,"additive":false,"mute":false}],
      "constraints":[{"target":{"channel":"position"},"rule":{"offset":[0,0,1]},"weight":1,"mute":false}]
    }},
    {"op":"save_pose","id":"$prop","name":"Rest","frame":1},
    {"op":"apply_frame","id":"$prop","frame":6}
  ]
}
```

| Operation | Arguments |
|---|---|
| save_pose | id, name, integer frame |
| key_pose | id, name, integer frame and optional weight from 0 to 1 |
| delete_pose | id and name |
| retarget | destination id, source id, optional replace and bone_map array indexed by source bone. Null entries fall back to names. |
| set_clip | Full clip including any strips, poses and constraints. Use vela_inspect with fields ["clip"] for the editable values. |
| vela_inspect | A single id with fields ["motion_path"], optional path_samples from 2 to 256 and optional zero-based path_bone. Output pairs contain fractional frame and XYZ world metres. |

Strips use inclusive frame ranges. Repeats restart at internal boundaries and end on the last endpoint. Reverse swaps the source endpoints. Fade lengths are in output frames. Overlapping fades use their minimum weight. Add interpolates an offset from zero. A copy rule stores source, factor and offset inside copy. Limits store min and max inside limit. Each slot contains channel and optional bone. Poses store a name and a list of [slot, XYZ] pairs.

Schema 14 is written when sequencing data exists. Files using only earlier features retain their existing formats. Each clip allows 16 strips, 16 constraints, 32 poses, 32 base tracks, eight layers and 1,024 keys. The scene budget is 16,384 units counting keys, two per strip or rule, and two plus the channel count per pose. The 16 MiB history limit remains active. GLB samples whole frames, so subframe repeats, discontinuities and rapidly changing constraints can differ between samples.
