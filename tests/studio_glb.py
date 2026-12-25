"""Independently import both new GLBs in Blender and compare object metadata."""
from pathlib import Path
import bpy,json
for title in ['Terrace','Aster']:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    path=Path('studio-output',title+'.glb')
    bpy.ops.import_scene.gltf(filepath=str(path.resolve()))
    doc=json.loads(Path('examples',title+'.vela').read_bytes())
    nodes={f'n{k}':n for k,n in doc['nodes'].items() if n['kind']!='material'}
    objects={o['vela_id']:o for o in bpy.context.scene.objects if 'vela_id' in o}
    assert set(nodes)==set(objects),set(nodes)-set(objects)
    for id_,n in nodes.items():
        o=objects[id_]
        if n['gid'] is not None:assert o.type=='MESH' and len(o.data.vertices)
        if n['kind']=='camera':assert o.type=='CAMERA'
        if n['kind']=='light':assert o.type=='LIGHT'
    print('PASS GLB',title,len(objects),'nodes')
