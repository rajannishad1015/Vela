"""Independent GLB chart count via edges with matching 3D and UV endpoints."""
from pathlib import Path
import bpy
path=Path('examples/Reef.glb')
assert Path('examples/Reef-Base.png').read_bytes() in path.read_bytes()
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=str(path.resolve()))
o=next(o for o in bpy.data.objects if 'Reef' in o.name)
m=o.data;uv=m.uv_layers.active.data
edges={};adj=[set() for f in m.polygons]
for f in m.polygons:
    pts=[tuple(round(x,6) for x in (*m.vertices[m.loops[i].vertex_index].co,*uv[i].uv)) for i in f.loop_indices]
    assert all(0<=v<=1 for p in pts for v in p[-2:])
    for i,p in enumerate(pts):
        edge=tuple(sorted([p,pts[i-1]]))
        if edge in edges:
            j=edges[edge];adj[j].add(f.index);adj[f.index].add(j)
        else:edges[edge]=f.index
seen=set();islands=[]
for i in range(len(adj)):
    if i in seen:continue
    todo=[i];count=0
    while todo:
        j=todo.pop()
        if j not in seen:
            seen.add(j);count+=1;todo.extend(adj[j])
    islands.append(count)
assert sorted(islands)==[2,2,10,10,10,10],islands
image=next(n.image for n in o.active_material.node_tree.nodes if n.type=='TEX_IMAGE')
assert tuple(image.size)==(1024,1024) and image.packed_file
print('PASS Blender GLB with 6 UV islands',islands,'triangles, matching embedded PNG, packed 1024 image')
