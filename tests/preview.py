"""Independent GLB visual inspection only. Runs in Blender 4.3 with Cycles."""
import bpy, math, os
from mathutils import Vector
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=os.path.abspath('examples/Vela-Pavilion.glb'))
s=bpy.context.scene
s.world=bpy.data.worlds.new('Studio')
s.world.use_nodes=True
s.world.node_tree.nodes.get('Background').inputs[0].default_value=(.68,.77,.92,1)
s.world.node_tree.nodes.get('Background').inputs[1].default_value=.72
s.render.engine='CYCLES'
s.cycles.samples=48
s.cycles.use_denoising=False
s.cycles.max_bounces=3
s.render.resolution_x=1280
s.render.resolution_y=800
s.render.resolution_percentage=100
s.render.filepath=os.path.abspath('evidence/Pavilion.png')
s.view_settings.look='AgX - Medium High Contrast'
bpy.ops.mesh.primitive_plane_add(size=400,location=(0,0,-.426))
m=bpy.data.materials.new('Backdrop')
m.diffuse_color=(.42,.46,.53,1)
bpy.context.object.data.materials.append(m)
bpy.ops.object.light_add(type='SUN',location=(-6,-8,10))
o=bpy.context.object
o.rotation_euler=(-o.location).to_track_quat('-Z','Y').to_euler()
o.data.energy=3.35
o.data.angle=.11
o.data.color=(1,.875,.735)
bpy.ops.object.camera_add(location=(12,-24,14))
s.camera=c=bpy.context.object
c.data.type='ORTHO'
c.data.ortho_scale=24.8
c.rotation_euler=(Vector((0,0,2.5))-c.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.render.render(write_still=True)
