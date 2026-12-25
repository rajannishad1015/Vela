# Vela MCP 0.22.0 · Windows x64

## Phase 22 · Native rendering

Extract the ZIP, run Check-Vela.cmd and open **Start-Render.cmd**. Choose A for Aurelia, C for CPU and 1 for a draft. Choose 3 for the fine render. See the [Aurelia render](../evidence/Aurelia.png), [native rendering guide](../docs/RENDER.md) and [measurements](../docs/RESULTS.md). Distribution and renderer version 0.22 include the unchanged 0.21 MCP and viewport binaries.

## Phase 21 · Cascade

Extract the ZIP into a new directory, run Check-Vela.cmd and select **P** in Start-Viewport.cmd. Press **B** to enter [Physics](../evidence/Cascade.png), then **Space** to play. Change the wind on Sail or the bounce on Drop 0. Save the recipe before baking. See the [physics guide](../docs/PHYSICS.md) and [measured results](../docs/RESULTS.md).

## Phase 20 · Duet

Extract into a new directory, run Check-Vela.cmd and choose **N** in Start-Viewport.cmd. Choose the Atlas camera if the view is set to Fit. Press **A** to animate, **N** to open the [NLA editor](../evidence/Duet.png), **P** for the motion path and **Space** to play. See [sequencing, poses, retargeting and constraints](../docs/SEQUENCING.md) and [performance and verification](../docs/RESULTS.md).

## Phase 19 · Relay

Extract to a new folder. Run Check-Vela.cmd and choose **J** in Start-Viewport.cmd. Press **A** for Animate, **D** for the [Dope Sheet](../evidence/DopeSheet.png) and **Space** to play. Select Jade’s Position row, then press D to see its [Bézier curve](../evidence/Bezier.png). Try muting Drift or adjusting its weight. Export animated GLB writes a new file in exports. Keep the .vela project to edit the curves. See the [guide](../docs/ANIMATION.md) and [measurements](../docs/RESULTS.md).

## Phase 18 · Reach

Extract to a fresh directory, run Check-Vela.cmd and choose **M** in Start-Viewport.cmd. In the viewport press **A** to open Animate and **Space** to play. Drag a diamond to retime a key. Use **I** to key XYZ, **Delete** to remove a key and **Ctrl+S** to save a new generation. The [timeline guide](../docs/ANIMATION.md) covers playback, graph editing, interchange and limits. See the [viewport](../evidence/Timeline.png) and [measurements](../docs/RESULTS.md). Reach uses schema 12. Keep the .vela file for curves.


## Phase 17 · Atlas

Extract to a fresh writable directory. Run Check-Vela.cmd. In Start-Viewport.cmd choose **A** for the posed arm or **W** for automatic weights. Click the amber arm and press **Tab**. Drag the gold IK ring at the wrist. Choose **Weight Paint** and select a bone. For a new rig on an unbound mesh press **Tab** then **R**. See the [rigging guide](../docs/RIGGING.md), [pose view](../evidence/Armature.png), [weight view](../evidence/Weights.png) and [results](../docs/RESULTS.md). Vela 0.17 reads schemas 1–11 and saves rigs in schema 11. Preserve original projects.

## Phase 16 · Solis

Extract to a fresh writable folder. Run Check-Vela.cmd and choose **B** in Start-Viewport.cmd for the baked result or **T** for the original. Click the turquoise flacon and press **Tab**, then **T**. Compare Surface, Split and Cage. On the original use Auto retopology, Optimize mesh order and Unwrap & bake. On the baked version use Export PNG. The [guide](../docs/RETOPO.md) includes a complete MCP example. See the [viewport capture](../evidence/Retopo.png) and [measurements](../docs/RESULTS.md). Projects with new modifier steps require schema 10.

## Phase 15 · Luma

Extract the full ZIP to a fresh writable folder. Run Check-Vela.cmd and choose **L** in Start-Viewport.cmd. Click the turquoise body and press **Tab**. Choose **Detail** for Lower, Higher, Apply, mask controls, voxel remeshing and decimation. Use **M** for the mask brush. Purple protects vertices. Open the [guide](../docs/DETAIL.md), [viewport capture](../evidence/Multires.png) or [test report](../docs/RESULTS.md). Compare Voxel.vela and Reduced.vela from the same source. Windows shortcuts are V and D. Active masks and multires levels lock topology changes. Keep an original save before applying a level or rebuilding a mesh.

## Sculpt Kiko

Extract to a new writable folder, run Check-Vela.cmd and choose S in Start-Viewport.cmd. Click the turquoise forehead above the eyes, press Tab then S, and drag. Hold Shift for Smooth. Release commits one stroke. Esc cancels a drag. Ctrl+S saves a new copy. Read the [sculpt guide](../docs/SCULPT.md), [test results](../docs/RESULTS.md) and [viewport capture](../evidence/Sculpt.png).

The new optional registration uses vela17. Existing vela16 entries stay in place. Copy earlier .vela projects to exports under unused names. Preserve originals. Ordinary strokes use schema 8. Phase 15 features require schema 9. For diagnostics, set VELA_FULL_REDRAW=1 to disable regional redraw or VELA_FULL_RES=1 to disable adaptive motion resolution before launching.

## Phase 13 · Seam and layer workshop

Extract to a new writable folder. Run Check-Vela.cmd. Launch **Start-Viewport.cmd**, press **R**, click Reef, then press **Tab** and **P**. Toggle the checkbox beside Jade koi, select an overlay and try Erase. Choose Island to move a UV island or UV point for corner edits. Scroll the right panel for brush options. Press **Ctrl+S** for a separate save. Option **8** reopens the latest save. See [the guide](../docs/LAYERS.md) and docs/Layers.png. Keep prior installations separate.

## Phase 12 · UV and paint

Extract to a new writable folder. Run Check-Vela.cmd and open **Start-Viewport.cmd**. Choose **0**, click Dusk Key, press **Tab** then **P** and drag on the model or the texture. Release to apply. Esc cancels the drag. Try **7** for a blank Workshop keycap and use **Tab** then **U** to unwrap it. Export PNG writes the base color image. Ctrl+S saves the project. **8** opens the latest save. See [painting](../docs/PAINTING.md) and docs/Paint.png. Repacking changes the placement of existing textures.

**Interactive mesh editor.** Extract the complete ZIP into a fresh writable folder, run Check-Vela.cmd, then launch **Start-Viewport.cmd** and press **7**. Click the teal keycap, press Tab and choose 1, 2 or 3 for vertex, edge or face selection. Pick the center face and drag the blue Z handle. Ctrl+Z reverses a move. Ctrl+S writes a fresh .vela copy in exports. Option 8 opens the latest editor save.

## Phase 11

In Workshop select the teal keycap and press Tab. Press **Ctrl+R** and hover a long edge. Adjust count with the wheel, then click to commit. Press **K** for a two-point cut across one polygon. Shift+Tab toggles grid snapping. The Snap menu also offers vertex, edge midpoint and face center targets. Option 9 opens Cut Block, a saved example with a snap, two loops and one knife cut. Click it and press Tab to see the edges. Open [the modeling guide](../docs/MODELING.md) for exact limits and the LoopCut.png preview under docs to compare your screen.

See [editing controls and limits](../docs/EDITING.md). Blender is optional.

 Cross-compiled from Rust on Linux. The Windows executable and launcher are unsigned and have not run on a native Windows machine. No administrator access is intended. Verify the included checksums or rebuild from the source package.

## Twin Bore

Extract the entire folder. Run Check-Vela.cmd, then use **Start-Viewport.cmd option 6** to view the new project. Edit through MCP using **Start-Vela.cmd option 2** and restart the client. The viewer menu shows saved generations. For live editing open a window in the MCP session. See [mesh operations](../docs/MODIFIERS.md) for a reversible bevel edit. Keep the older vela16 installation separate. No Node.js, Python or Blender installation is needed for modeling.

## First run

1. Use Extract All into a new local NTFS folder. Run **Check-Vela.cmd** first. It compares package files with the bundled manifest and checks publication in exports. This detects damaged files. It cannot establish publisher identity. The check also reports free space and optional module presence.
2. Run **Start-Viewport.cmd** and choose 1 for Solstice or 3 for the [material board](../docs/SURFACES.md). Dragging uses 640 × 360. The final redraw, pinned image and snapshots use 960 × 540. Set VELA_FULL_RES=1 before launching to keep full resolution throughout.
3. For MCP registration use **Start-Vela.cmd** option 2. This requires confirmation. The default avoids automatic disk writes. To enable recovery every five commits, use the manual registration example below instead and append `--recover-every 5` after `$dir` on the add command.
4. [Recovery and migration](../docs/RECOVERY.md) explains how to switch versions and recover work. [Acceptance](../docs/ACCEPTANCE.md) lists checks that still need a physical Windows computer.

## Phase 8 lighting

Option 1 opens the villa in Dusk mode with the built-in HDR panorama. Turn Environment lighting on or off in the right panel. Set Rotation to −147, Intensity to 0.86 and Softness to 1.25 to match the bundled viewport capture. Use Pin frame to compare the pool reflection before and after reducing Reflection to zero. The AO, reflection and bounce passes resume after you stop dragging. Option 3 opens the board in Studio mode. Enable Environment lighting to try the same controls there.

For MCP, see [lighting](../docs/LIGHTING.md). The first two Studio options use the built-in sky with default settings. The example archive uses the listed custom rotations and sample counts. The application and examples are separate downloads.

## Try the profile workflow

After registration and restart, paste this request in your MCP client.

> Use only vela17. Check vela_status and stop if there are unsaved edits. Open Veranda.vela. Inspect Cedar screen and Cedar. Use n583 for a dusk snapshot. Dry-run changing the screen from eight to six louvers per side with set_profile and change the Cedar material to #75462D with set_material. Commit once with a fresh request ID. Show both views and save a new .vela generation under an unused name. Keep all other objects and the camera fixed.

Read [editable profiles](../docs/PROFILES.md) for constraints, IDs and exact tool arguments. Existing 0.5, 0.6 and 0.7 projects open in this build. Keep the old copies.

## Studio and editable Blender files

Extract the complete ZIP to a new writable local folder. For Cycles rendering and editable export, install a trusted official Blender 4.3 or later separately. This build was tested with 4.3.2 on Linux. Start-Studio.cmd uses the first saved camera. Options 1, 3 and 5 write an editable .blend. Options 2, 4 and 6 render a 1280 × 720 PNG. Outputs go to exports. Existing names are protected. See [Studio](../docs/STUDIO.md) for optional custom installation paths and full resolution.

The optional 0.8 Studio archive contains Solstice and SurfaceBoard in .blend, .vela and .glb, plus stills, viewport captures, input maps, two crops and job reports. Neither launcher installs software. The Blender process starts only on a Studio request.

## Explore a sample

Extract the complete ZIP. Double-click **Start-Viewport.cmd** and choose 1 for the villa, 2 for the desk lamp or 3 for the material board. Select Dusk for the evening look. This standalone viewer opens a saved project in a separate editable session. It requires an OpenGL 3.3 driver. For a live view of ongoing edits use the MCP command below in the same client session.

Drag to orbit. Right-drag to pan. Scroll to zoom. Click to select, F to focus, Home to fit, V to cycle display modes and Tab to edit the selected mesh. Guides shows thirds. Pin frame keeps the left half fixed while the right half updates.

## Connect the MCP server

1. Extract the entire ZIP into a writable NTFS folder such as C:\Vela17. Keep the previous version in its own folder. Keep both executables and SDL2.dll together for preview. Only vela-mcp.exe is needed for headless editing.
2. Double-click **Start-Vela.cmd**. Option **1** creates a GLB sample in exports. Existing files stay untouched. The editable Orbit.vela example is already inside exports.
3. Use option **2** if you have Codex CLI on PATH. Confirm the paths before registration. This creates an entry named **vela17**. It does not replace a previous vela entry. If both versions are available, ask Codex to use only the vela17 server. Restart the client.
4. Use the prompt below. Option **3** opens the exports folder. Keep the installation in place after registration.

> Use only vela17. Call vela_status. If the scene is clean, open Solstice.vela with vela_project using the returned project and expected_revision. Inspect cameras. Call vela_preview with action open, the returned project and revision, Pool terrace camera ID and preset dusk with lighting set to {"rotation_deg":-147,"strength":0.86,"softness":1.25}. Inspect n680. Dry-run a set_material edit on n680 with uv_scale [2,1]. Commit once, compare the cedar fins and save_copy as Solstice-Grain.vela if the name is available. Do not discard unsaved changes.

For a product editing test use the following in a fresh session.

> Use the vela17 server only. Call vela_status and confirm version 0.21.0. If the current scene is clean, open Orbit.vela with vela_project using the current project and expected_revision. Inspect the object named Enamel shade. Create a dark green material with color #205447, metallic 0.25 and roughness 0.24. Bind it only to the shade in the same atomic batch. Check the result and save_copy as Orbit-Green.vela, then export Orbit-Green.glb. Use fresh filenames if they exist. Keep the original project unchanged.

Use **save_copy** with a fresh name before closing Codex. Only explicitly saved .vela files can reopen in this version. A GLB is a delivery file. The blank console seen when starting the executable without flags is expected because it waits for MCP requests.

## Manual PowerShell route

Run these commands from the extracted folder to check the version and produce the basic GLB sample.

```powershell
$bin = (Resolve-Path .\vela-mcp.exe).Path
$dir = (New-Item -ItemType Directory -Force .\exports).FullName
& $bin --version
& $bin --root $dir --demo
```

If the name vela17 is unused, the following registers it for your local Codex client.

```powershell
codex mcp add vela17 -- $bin --root $dir
codex mcp get vela17
```

To remove only the entry you created, use `codex mcp remove vela17`. Saved outputs remain on disk. If registration fails, verify the CLI and folder paths. A client running remotely cannot start a local Windows process directly.

## Other local MCP clients

Merge the relevant entry after adjusting the paths. Do not replace unrelated server entries.

```json
{
  "mcpServers": {
    "vela17": {
      "command": "C:\\Vela17\\vela-mcp.exe",
      "args": ["--root", "C:\\Vela17\\exports"]
    }
  }
}
```

See [tools](../docs/TOOLS.md) and [test evidence](../docs/RESULTS.md). The preview runs locally. If a worker cannot start, update the graphics driver and verify that both executables and the bundled DLL are present. Normal modeling does not require a GPU, Python, Node or Blender.
