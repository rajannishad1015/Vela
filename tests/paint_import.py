"""Independent Blender GLB import, face/chart orientation and embedded color check."""
from pathlib import Path
import bpy
bpy.ops.wm.read_factory_settings(use_empty=True)
path=Path('examples/DuskKey.glb')
assert Path('examples/DuskKey-Base.png').read_bytes() in path.read_bytes()
bpy.ops.import_scene.gltf(filepath=str(path.resolve()))
o=next(x for x in bpy.context.scene.objects if 'Dusk Key' in x.name)
uv=o.data.uv_layers.active.data
cells=set()
for f in o.data.polygons:
    chart={(int(uv[i].uv.x*5),int(uv[i].uv.y*5)) for i in f.loop_indices}
    assert len(chart)==1,chart
    cells.update(chart)
assert cells=={(i%5,i//5) for i in range(22)},cells
image=next(n.image for n in o.active_material.node_tree.nodes if n.type=='TEX_IMAGE')
assert tuple(image.size)==(1024,1024) and image.packed_file
def pixel(u,v):
    i=4*(int(1024*v)*1024+int(1024*u))
    return tuple(round(255*a) for a in image.pixels[i:i+3])
print('sample pixels',pixel(.3,.14),pixel(.9,.9))
assert pixel(.3,.14)==(255,179,77) and pixel(.9,.9)==(23,41,69)
print('PASS DuskKey 22 disjoint atlas cells, upright UV, 1024 packed base map and exact exported PNG')
