"""Verify animated wrist origins against both Vela IK traces in Blender."""
import bpy,json,math
from pathlib import Path
bpy.ops.wm.read_factory_settings(use_empty=True)
scene=bpy.context.scene
scene.render.fps=24
bpy.ops.import_scene.gltf(filepath=str(Path('examples/Duet.glb').resolve()))
paths=json.loads(Path('evidence/phase20/paths.json').read_text())
arms={o.name.split()[0]:o for o in bpy.data.objects if o.type=='ARMATURE'}
assert set(arms)==set(paths),list(arms)
for name,arm in arms.items():
 bone=arm.pose.bones['Tool' if name=='Echo' else 'Wrist']
 errors=[]
 for f,point in paths[name]:
  scene.frame_set(int(f)-1)
  q=(arm.matrix_world@bone.matrix).translation
  errors.append(math.dist(point,q))
 print(name,len(errors),'max wrist error in metres',max(errors))
 assert max(errors)<.0001
print('PASS Duet joint trajectories')
