"""Independent Blender check. Normals and UVs can split vertices at hard edges."""
import bpy,bmesh,math
from pathlib import Path
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=str(Path('examples/TwinBore.glb').resolve()))
objects=[o for o in bpy.context.scene.objects if o.type=='MESH']
target=next(o for o in objects if 'Chassis' in o.name)
assert max(abs(a-b) for a,b in zip(target.dimensions,(4,2.5,.96)))<1e-5
assert target.data.uv_layers.active and target.active_material
m=bmesh.new()
m.from_mesh(target.data)
bmesh.ops.remove_doubles(m,verts=list(m.verts),dist=1e-6)
assert all(e.is_manifold and e.is_contiguous for e in m.edges)
assert len(m.verts)-len(m.edges)+len(m.faces)==-2
w,d,h,t=4,2.5,.96,.14
# Each edge prism has area t²/2 and length L-2t. Each of eight corner cubes retains a t³/6 tetrahedron.
expected=w*d*h-2*t*t*(w+d+h)+16*t**3/3-2*h*16*.48**2*math.sin(math.pi/16)
print('volume',m.calc_volume(signed=True),'analytic',expected,'triangles',len(m.faces))
assert abs(m.calc_volume(signed=True)-expected)<1e-5
print('PASS welded manifold, two through-bores, dimensions, volume, material and UVs')
