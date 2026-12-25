"""Check the exported sculpture in an independent importer."""
from pathlib import Path
import bpy,bmesh
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=str(Path('examples/Kiko.glb').resolve()))
owl=next(o for o in bpy.data.objects if 'Kiko' in o.name and o.type=='MESH')
m=bmesh.new()
m.from_mesh(owl.data)
assert len(m.verts)==3498 and len(m.faces)==6992
assert all(e.is_manifold and e.is_contiguous for e in m.edges)
assert all(f.calc_area()>0 for f in m.faces)
assert len(m.verts)-len(m.edges)+len(m.faces)==2 and m.calc_volume(signed=True)>0
assert max(v.co.z for v in m.verts)>1.05
print('PASS Kiko closed sculpture, consistent winding, positive volume',m.calc_volume(),len(m.verts),len(m.faces))
m.free()
