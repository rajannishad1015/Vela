"""Run inside Blender after moving a generated project to a fresh folder."""
import bpy,json,sys,math
from pathlib import Path
from mathutils import Vector,Quaternion
source=Path(sys.argv[-1])
doc=json.loads(source.read_bytes())
s=bpy.context.scene
model={o['vela_id']:o for o in s.objects if 'vela_id' in o}
expected={f'n{k}' for k,n in doc['nodes'].items() if n['kind']!='material'}
assert set(model)==expected
assert int(s['vela_revision'])==doc['revision']
assert s['vela_project']==doc['project']
assert not bpy.data.libraries and not [i for i in bpy.data.images if i.source=='FILE' and not i.packed_file]
assert not bpy.data.texts
assert s.camera['vela_id']==json.loads(s['vela_settings'])['camera']
assert s.render.filepath.startswith('//')
resources={}
for k,n in doc['nodes'].items():
    if n['kind']=='material':continue
    o=model['n'+k]
    assert o['vela_name']==n['name']
    assert (o.parent['vela_id'] if o.parent else None)==('n'+str(n['parent']) if n['parent'] else None)
    p=Vector(n['pivot'])
    x,y,z,w=n['rot']
    q=Quaternion((w,x,y,z))
    assert (o.location-(Vector(n['pos'])+p-q@(p*Vector(n['scale'])))).length<1e-4
    assert abs(abs(o.rotation_quaternion.dot(q))-1)<1e-4
    if o.type=='CAMERA':
        assert abs(math.degrees(2*math.atan(o.data.sensor_height/2/o.data.lens))-n['fov'])<.001
    if o.type=='LIGHT':
        assert o.data.type=='POINT' and o.data.energy>=0
    if o.type=='MESH':
        if n['mat']:assert o.active_material['vela_id']=='n'+str(n['mat'])
        assert resources.setdefault(n['gid'],o.data)==o.data
        assert len(o.data.vertices)>0
        if n['kind']=='box':
            g=doc['geometry'][str(n['gid'])]
            assert (o.dimensions-Vector(g['size'])*Vector(n['scale'])).length<.001
print('PASS',source.stem,len(model),'source objects,',len(resources),'linked mesh resources, camera',s.camera.name,'lights',sum(o.type=='LIGHT' for o in s.objects))
for key,g in doc['geometry'].items():
    if 'profile' in g:
        data=resources[int(key)]
        assert json.loads(data['vela_profile'])==g['profile']
        assert len(data.uv_layers.active.data)==len(data.loops)>0
        assert all(not f.use_smooth for f in data.polygons)
        print('PASS profile',key,len(data.polygons),'triangles, face normals, UV and metadata')
maps=0
for key,material in doc['nodes'].items():
    if 'surface' not in material: continue
    surf=material['surface']
    mat=next(m for m in bpy.data.materials if m.get('vela_id')=='n'+key)
    tree=mat.node_tree
    bs=next(node for node in tree.nodes if node.type=='BSDF_PRINCIPLED')
    if surf['transmission']:
        assert abs(bs.inputs['Transmission Weight'].default_value-surf['transmission'])<1e-5
        assert abs(bs.inputs['IOR'].default_value-surf['ior'])<1e-5
    for slot in ['base_map','normal_map']:
        img=surf[slot]
        if not img:continue
        maps+=1
        node=next(node for node in tree.nodes if node.type=='TEX_IMAGE' and node.image.name=='n'+key+' '+slot)
        assert node.image.packed_file and list(node.image.size)==[img['width'],img['height']]
        assert node.image.colorspace_settings.name==('Non-Color' if slot=='normal_map' else 'sRGB')
        assert node.outputs['Color'].is_linked
        assert bs.inputs['Normal' if slot=='normal_map' else 'Base Color'].is_linked
        for obj in model.values():
            if obj.type=='MESH' and obj.active_material==mat:assert obj.data.uv_layers.active
print('PASS packed maps',maps,'and Principled shader inputs')
look=json.loads(bpy.context.scene['vela_lighting'])
assert look['rotation_deg']==(-147 if len(model)>100 else 25)
assert bpy.context.scene.cycles.diffuse_bounces==look['bounces']
tree=bpy.context.scene.world.node_tree
tex=next(t for t in tree.nodes if t.type=='TEX_ENVIRONMENT')
assert tex.image.packed_file and list(tex.image.size)==[256,128]
assert tex.outputs[0].links[0].to_node.type=='BACKGROUND'
mapping=tex.inputs[0].links[0].from_node
assert abs(mapping.inputs['Rotation'].default_value[2]*57.29577951-look['rotation_deg'])<.001
print('PASS packed Radiance environment, mapping and diffuse bounces',look)
