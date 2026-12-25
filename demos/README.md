# Example projects

## Slipstream

Download [Slipstream.html](Slipstream.html) using GitHub’s **Download raw file** button. Open the saved file in a WebGL 2 browser. The aircraft, course and game code are included. No web server or package manager is required.

Press Space to launch. Use left and right arrows, A and D, or tap either side of the canvas to change lanes. Press P to pause. Fly through ten rings before missing three.

![Slipstream gameplay](../media/slipstream.jpg)

The level and aircraft are authored in Vela. The game template reads the embedded GLB, extracts the centers of the numbered rings and draws the geometry with WebGL 2. The game handles steering and scoring. It is specific to this export layout.

## Tide House

![Tide House viewport](../media/tide.png)

Open [Tide.vela](Tide.vela) in the viewport. Switch between Clay and Studio to compare the cantilevers and facade details. In build.py, change the width and front offset for the third floor to see how the roof and screens follow the new footprint.

## Kilofield

![Kilofield viewport](../media/kilofield.png)

[Kilofield.vela](Kilofield.vela) uses a single box and a 40 by 25 array of linked copies. Adjust the height function in field.py to change the waves. The optional capture animates transforms after the initial copy batch. That animation is separate from the copy benchmark.

## Rebuild

From the project root after a release build, with Python 3.10 or newer, run the following commands in a disposable checkout. These generators replace their named demo files. The optional frame sequence needs the viewport worker.

```sh
python3 demos/build.py target/release/vela-mcp
python3 demos/field.py target/release/vela-mcp
python3 demos/field.py target/release/vela-mcp --capture
```

Build.py writes the villa, flight course and standalone game. Field.py writes the grid. Each GLB has a corresponding validator report. The game uses the same GLB bytes as the standalone course file.
