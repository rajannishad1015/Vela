import bpy,os
from mathutils import Vector
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=os.path.abspath('examples/axes.glb'))
for key,pos,size in [('Unit',[0,0,0],[1,1,1]),('AxisX',[1,0,0],[1,.08,.08]),('AxisY',[0,2,0],[.08,2,.08]),('AxisZ',[0,0,3],[.08,.08,3]),('Linked',[-2,.3,0],[1,1,1])]:
 o=bpy.data.objects[key]
 assert (o.matrix_world.translation-Vector(pos)).length<1e-5,key
 assert (o.dimensions-Vector(size)).length<1e-5,key
 print(key,'position and size verified',pos,size)
assert bpy.data.objects['AxisY'].parent.name=='Axes'
assert bpy.data.objects['Linked'].data==bpy.data.objects['Unit'].data
print('OK shared geometry and group')
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=os.path.abspath('examples/Vela-Pavilion.glb'))
assert len(bpy.context.scene.objects)==73
print('OK 73 pavilion objects')
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=os.path.abspath('examples/Components.glb'))
objs=bpy.data.objects
assert (objs['Unique'].matrix_world.translation-Vector((3,7.5,0))).length<.0001
assert objs['Lens'].type=='CAMERA'
assert objs['Key'].type=='LIGHT'
assert objs['Ball'].data.uv_layers
assert (objs['Ball'].dimensions-Vector((1,1,1))).length<.0001
assert objs['Unit'].active_material.name.startswith('Brass')
print('OK Phase 2 rotated hierarchy and pivot, sphere dimensions, UVs, material, camera and light')
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=os.path.abspath('examples/Orbit.glb'))
assert bpy.data.objects['Enamel shade'].type=='MESH'
assert len(bpy.data.objects['Enamel shade'].data.polygons)==9856
print('OK Orbit indexed shade')
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=os.path.abspath('examples/Chairs.glb'))
chair=bpy.data.objects['Chair']
assert chair.data==bpy.data.objects['Companion'].data
assert abs(chair.dimensions.z-.915)<.0001 and abs(chair.dimensions.x-.60)<.0001
assert len(chair.data.polygons)==15*28
print('OK Chairs, linked data, scale, height and 420 triangles per chair')
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=os.path.abspath('examples/Veranda.glb'))
obj=bpy.data.objects['Cedar screen']
assert len(obj.data.polygons)==16*28 and obj.data.uv_layers.active
assert abs(obj.dimensions.z-2.94)<1e-4 and abs(obj.dimensions.x-9.888)<1e-4
assert obj.active_material.name.startswith('Cedar')
trim=bpy.data.objects['Gallery surround']
assert len(trim.data.polygons)==64 and trim.data.uv_layers.active
assert trim.active_material.name.startswith('Champagne bronze')
print('OK Veranda profiles, width, height, triangle counts, UVs and finishes')
for fixture,total in [('SurfaceBoard',14),('Solstice',12)]:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=os.path.abspath('examples/'+fixture+'.glb'))
    maps=0
    for m in bpy.data.materials:
        if not m.use_nodes: continue
        maps+=len([n for n in m.node_tree.nodes if n.type=='TEX_IMAGE' and n.image and n.image.packed_file])
    assert maps==total,(fixture,maps)
    glass=bpy.data.materials['Glass']
    shader=next(n for n in glass.node_tree.nodes if n.type=='BSDF_PRINCIPLED')
    assert abs(shader.inputs['IOR'].default_value-1.48)<1e-4
    assert abs(shader.inputs['Transmission Weight'].default_value-.985)<1e-4
    print('PASS independent GLB',fixture,maps,'embedded maps, IOR and transmission')
