"""Check world-space motion in Blender's independent glTF reader."""
import bpy, math
from pathlib import Path
bpy.ops.wm.read_factory_settings(use_empty=True)
s=bpy.context.scene
s.render.fps=24
bpy.ops.import_scene.gltf(filepath=str(Path('examples/Relay.glb').resolve()))
ob=bpy.data.objects
arm=next(o for o in ob if o.type=='ARMATURE')
def point(f,name):
 s.frame_set(f-1)
 return list(ob[name].matrix_world.translation)
print('Armature',arm.name,[x.name for x in arm.pose.bones])
for f in (1,13,25,46,120):print(f,point(f,'Jade'),point(f,'Ember'),list((arm.matrix_world@arm.pose.bones[1].matrix).translation))
for f,expected in [(1,[1.46,-.55,.2]),(13,[1.56,-.55,1.095]),(25,[1.66,-.55,1.18]),(120,[1.46,-.55,.2])]:
 assert math.dist(point(f,'Jade'),expected)<1e-4
assert math.dist(point(13,'Ember'),[-1.41,-.42,1.095])<1e-4
def pose(f):
 s.frame_set(f-1)
 return list((arm.matrix_world@arm.pose.bones[1].matrix).translation)
assert math.dist(pose(25),pose(46))>.1 and math.dist(pose(1),pose(120))<1e-4
print('PASS Relay')
