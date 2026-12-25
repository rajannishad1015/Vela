"""External studio check. Camera and model come from the exported GLB."""
import bpy,os
from mathutils import Vector
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=os.path.abspath('examples/Orbit.glb'))
s=bpy.context.scene
s.world=bpy.data.worlds.new('Softbox studio')
s.world.use_nodes=True
s.world.node_tree.nodes.get('Background').inputs[0].default_value=(.74,.78,.88,1)
s.world.node_tree.nodes.get('Background').inputs[1].default_value=.32
s.render.engine='CYCLES'
s.cycles.samples=int(os.getenv('SAMPLES',10))
s.cycles.use_denoising=False
s.cycles.max_bounces=5
s.render.resolution_x=int(os.getenv('WIDTH',720))
s.render.resolution_y=int(s.render.resolution_x*.72)
s.render.resolution_percentage=100
s.render.filepath=os.path.abspath('evidence/Orbit.png')
s.view_settings.look='AgX - Medium High Contrast'
s.camera=bpy.data.objects['Portrait lens']
s.camera.data.sensor_fit='VERTICAL'
s.camera.data.lens=54
s.camera.rotation_euler=(Vector((.094,.012,.265))-s.camera.location).to_track_quat('-Z','Y').to_euler()
for p,w,h,energy,col in [((-.75,-.87,1.34),.62,.93,28,(1,.83,.68)),((.7,.86,1.1),.53,.82,24,(1,.9,.77)),((.98,-.45,.64),.28,.87,5,(.75,.83,1))]:
    bpy.ops.object.light_add(type='AREA',location=p)
    o=bpy.context.object;o.data.energy=energy;o.data.shape='RECTANGLE';o.data.size=w;o.data.size_y=h;o.data.color=col
    o.rotation_euler=(Vector((0,0,.2))-o.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.render.render(write_still=True)
