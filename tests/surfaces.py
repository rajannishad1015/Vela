"""End-to-end material, resource lifetime and negative tests over MCP."""
from client import Client, cube
from finishes import ceramic, finish, png
from phase2 import project
from pathlib import Path
from jsonschema import Draft202012Validator
import tempfile, shutil

def snapshot(c,rev,cam='n4',unchanged=False):
    args=dict(action='snapshot',project='p1',revision=rev,preset='studio')
    if cam:args['camera']=cam
    result=c.rpc('tools/call',dict(name='vela_preview',arguments=args))
    d=result['structuredContent']
    assert not result['isError'],d
    if unchanged:assert d['sent_geometry']==d['sent_maps']==d['texture_uploads']==0,d
    return result['content'][1]['data'],d

with tempfile.TemporaryDirectory() as temp:
    root=Path(temp)
    ceramic(root)
    (root/'bad.png').write_bytes(b'Not a PNG')
    (root/'wide.png').write_bytes(png(1025,1,bytes(3075)))
    mat=dict(op='material',name='Glazed',color='#FFFFFF',base_map='Ceramic.png',normal_map='CeramicNormal.png',uv_scale=[1,1])
    mesh=dict(op='mesh',vertices_m=[[0,0,0],[1,0,0],[0,0,1]],indices=[0,1,2],material='n1',position_m=[1,0,0])
    valid=[mat,dict(cube,material='n1'),dict(mesh,uvs=[[0,0],[1,0],[0,1]]),dict(op='camera',name='Front',fov_deg=44,position_m=[.3,-3,0],rotation_deg=[90,0,0])]
    with Client(root) as c:
        schema=Draft202012Validator(next(t['inputSchema'] for t in c.tools if t['name']=='vela_edit'))
        schema.validate(dict(project='p1',expected_revision=0,request_id='req0',operations=valid))
        cases=[('INVALID_PATH',dict(base_map='../bad.png')),('OPEN_FAILED',dict(base_map='absent.png')),
               ('INVALID_TEXTURE',dict(normal_map='bad.png')),('INVALID_TEXTURE',dict(base_map='wide.png')),
               ('INVALID_SURFACE',dict(normal_strength=5)),('INVALID_SURFACE',dict(uv_scale=[0,1])),
               ('INVALID_SURFACE',dict(transmission=-1)),('INVALID_SURFACE',dict(ior=3)),
               ('INVALID_PATTERN',dict(pattern='bad')),('INVALID_SURFACE',dict(pattern='wood'))]
        for i,(code,patch) in enumerate(cases):
            c.edit(0,[mat|patch],key='failed'+str(i),expect=code)
        c.edit(0,[mat,mesh],key='missing',expect='MISSING_UV')
        c.edit(0,[mat,dict(mesh,uvs=[[0,0]])],key='mismatch',expect='INVALID_UV')
        c.edit(0,[dict(op='material',pattern='wood')]*9,key='batch',expect='TEXTURE_LIMIT')
        c.edit(0,valid,key='dry',dry_run=True)
        assert c.call('status')['node_count']==0
        print('PASS path, image limits, malformed textures, surface ranges, UV requirements, batch limit and dry run')
        c.edit(0,valid)
        def surface():return c.call('inspect',id='n1')['nodes'][0]['surface']
        original=surface()
        assert original['base_map']==dict(name='Ceramic.png',width=256,height=256)
        c.edit(1,[finish(1,uv_scale=[2,1]),finish(1,ior=.5)],key='rollback',expect='INVALID_SURFACE')
        assert original==surface()
        project(c,'save_copy',1,'Packed.vela')
        c.call('export',project='p1',revision=1,filename='before.glb')
        for p in root.glob('*.png'):p.unlink()
        baseline,d=snapshot(c,1)
        assert d['texture_count']==d['texture_uploads']==2
        c.edit(1,[finish(1,normal_strength=0)])
        flat,_=snapshot(c,2,unchanged=True)
        assert baseline!=flat
        c.edit(2,[finish(1,uv_offset=[.117,0])])
        moved,_=snapshot(c,3,unchanged=True)
        assert moved!=flat
        for rev,want in [(3,flat),(4,baseline)]:
            c.call('history',project='p1',expected_revision=rev,request_id='back'+str(rev),action='undo')
            assert snapshot(c,rev+1,unchanged=True)[0]==want
        c.edit(5,[finish(1,base_map=None)])
        assert surface()['base_map'] is None and surface()['normal_map']==original['normal_map']
        assert snapshot(c,6)[1]['texture_count']==1
        c.edit(6,[finish(1,pattern='linen')])
        assert snapshot(c,7)[1]['texture_count']==2
        c.edit(7,[finish(1,pattern='none')])
        assert snapshot(c,8)[1]['texture_count']==0
        print('PASS schema, rollback, map effect, UV offsets, pixel-identical undo, cache reuse and eviction')
    with Client(root) as c:
        project(c,'open',0,'Packed.vela')
        c.call('export',project='p1',revision=1,filename='after.glb')
        assert (root/'before.glb').read_bytes()==(root/'after.glb').read_bytes()
        assert snapshot(c,1)[0]==baseline
        print('PASS packed textures after source removal, identical preview and GLB across restarts')
    with Client(root) as c:
        shutil.copy('examples/SurfaceBoard.vela',root)
        project(c,'open',0,'SurfaceBoard.vela')
        glass,d=snapshot(c,2,'n38')
        assert d['texture_count']==14
        c.edit(2,[finish(4,ior=1.)])
        changed,_=snapshot(c,3,'n38',True)
        assert changed!=glass
        c.edit(3,[finish(4,transmission=0)])
        opaque,_=snapshot(c,4,'n38',True)
        assert opaque!=changed
        print('PASS 14 maps and distinct glass IOR and transmission renders with zero map uploads')
