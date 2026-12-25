"""Validate connected face fans, winding and volume using Blender's independent glTF importer."""
from pathlib import Path
import bpy,bmesh
volumes=[]
for name in ['Luma','Voxel','Reduced']:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(Path('examples',name+'.glb').resolve()))
    obj=next(o for o in bpy.data.objects if 'Luma' in o.name and o.type=='MESH')
    m=bmesh.new();m.from_mesh(obj.data)
    assert all(e.is_manifold and e.is_contiguous for e in m.edges)
    assert all(v.is_manifold for v in m.verts)
    assert all(f.calc_area()>1e-12 for f in m.faces)
    assert len(m.verts)-len(m.edges)+len(m.faces)==2
    assert m.calc_volume(signed=True)>0
    if name=='Luma':assert len(m.faces)==69632
    if name=='Reduced':assert 41777<=len(m.faces)<=41800
    volumes.append(m.calc_volume())
    print('PASS',name,len(m.verts),len(m.faces),'volume',volumes[-1])
    m.free()
assert abs(volumes[1]/volumes[0]-1)<.10 and abs(volumes[2]/volumes[0]-1)<.03
