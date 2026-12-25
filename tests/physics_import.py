"""Compare the rigid bake against Blender's independent glTF reader."""
import bpy,json,math
from pathlib import Path
bpy.ops.wm.read_factory_settings(use_empty=True)
scene=bpy.context.scene
scene.render.fps=30
bpy.ops.import_scene.gltf(filepath=str(Path('examples/Cascade.glb').resolve()))
positions=json.loads(Path('evidence/phase21/cascade.json').read_text())
errors=[]
for name,keys in positions.items():
 ob=bpy.data.objects[name]
 for frame,value in keys.items():
  scene.frame_set(int(frame)-1)
  errors.append(math.dist(ob.matrix_world.translation,value))
print('Maximum sampled transform error in metres',max(errors))
assert max(errors)<.0001
sail=bpy.data.objects['Sail'];jet=bpy.data.objects['Fountain']
assert len(sail.data.polygons)==720 and len(jet.data.polygons)==334*8
print('PASS Cascade motion plus baked cloth and particle geometry')
