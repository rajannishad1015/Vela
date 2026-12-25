"""Independent Blender verification of the actual combined export."""
import bpy,bmesh
from pathlib import Path
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=str(Path('examples/CutBlock.glb').resolve()))
obj=next(o for o in bpy.context.scene.objects if o.type=='MESH')
assert all(abs(a-b)<1e-6 for a,b in zip(obj.dimensions,(2,2,2.25)))
m=bmesh.new()
m.from_mesh(obj.data)
bmesh.ops.remove_doubles(m,verts=list(m.verts),dist=1e-6)
assert all(e.is_manifold and e.is_contiguous for e in m.edges)
assert len(m.verts)-len(m.edges)+len(m.faces)==2
assert abs(m.calc_volume(signed=True)-9)<1e-5
assert all(f.calc_area()>1e-7 for f in m.faces)
print('PASS CutBlock Blender import, continuous manifold edges, positive face areas, 2 x 2 x 2.25 m and 9 m3 volume')
