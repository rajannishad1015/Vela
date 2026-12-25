"""Independent Blender import. Weld UV splits only for topology checks."""
from pathlib import Path
import bpy,bmesh
vol=[]
for name,count in [('SolisHigh',36480),('Solis',1484)]:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(Path('examples',name+'.glb').resolve()))
    obj=next(o for o in bpy.data.objects if 'Fluted body' in o.name)
    if name=='Solis':
        assert obj.data.uv_layers.active
        nodes=obj.active_material.node_tree.nodes
        n=next(n for n in nodes if n.type=='NORMAL_MAP')
        assert n.space=='TANGENT' and n.outputs[0].is_linked
        img=n.inputs['Color'].links[0].from_node.image
        assert tuple(img.size)==(512,512) and img.colorspace_settings.name=='Non-Color'
        assert img.packed_file and bytes(img.packed_file.data)==Path('examples/Solis-Normal.png').read_bytes()
    m=bmesh.new();m.from_mesh(obj.data)
    if name=='Solis':bmesh.ops.remove_doubles(m,verts=list(m.verts),dist=1e-6)
    assert len(m.faces)==count
    assert all(e.is_manifold and e.is_contiguous for e in m.edges)
    assert all(v.is_manifold for v in m.verts)
    assert all(f.calc_area()>1e-12 for f in m.faces)
    assert len(m.verts)-len(m.edges)+len(m.faces)==2
    vol.append(m.calc_volume(signed=True))
    print('PASS',name,len(m.verts),len(m.faces),vol[-1])
    m.free()
assert vol[0]>0 and abs(vol[1]/vol[0]-1)<.08
