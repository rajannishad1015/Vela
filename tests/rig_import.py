"""Read Atlas with Blender and compare every deformed position to native Vela.
Run after tests/atlas_arm.py and after exporting Atlas.blend and AtlasAuto.blend with tests/studio_output.py.
"""
from pathlib import Path
import json,bpy
from mathutils import Vector
for name,ext in [('Atlas','glb'),('Atlas','blend'),('AtlasAuto','glb'),('AtlasAuto','blend')]:
    ref=json.loads(Path('evidence/phase17/'+name.lower()+'-positions.json').read_text())
    bpy.ops.wm.read_factory_settings(use_empty=True)
    if ext=='glb':
        bpy.ops.import_scene.gltf(filepath=str(Path('examples/'+name+'.glb').resolve()))
    else:
        bpy.ops.wm.open_mainfile(filepath=str(Path('studio-output/'+name+'.blend').resolve()))
    o=next(o for o in bpy.data.objects if 'Manipulator' in o.name and o.type=='MESH')
    arm=o.find_armature()
    assert arm and len(arm.pose.bones)==5
    assert arm.data.bones['Forearm'].parent.name=='Shoulder'
    assert arm.data.bones['Jaw.R'].parent.name=='Wrist'
    assert len(o.vertex_groups)==5 and all(abs(sum(g.weight for g in v.groups)-1)<1e-5 for v in o.data.vertices)
    if name=='AtlasAuto':
        assert any(len(v.groups)>1 and max(g.weight for g in v.groups)<.95 for v in o.data.vertices)
    ev=o.evaluated_get(bpy.context.evaluated_depsgraph_get())
    verts=[ev.matrix_world@v.co for v in ev.data.vertices]
    assert len(verts)==len(ref)
    from mathutils.kdtree import KDTree
    tree=KDTree(len(verts))
    for i,v in enumerate(verts):tree.insert(v,i)
    tree.balance()
    err=max(tree.find(Vector(v))[2] for v in ref)
    print(name,ext,len(verts),'vertices, max nearest position error in m',err)
    assert err<1e-5
    print('PASS',ext,'hierarchy, groups and evaluated deformation')
