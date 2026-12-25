"""Native modeling contract and combined release fixture. Run from source root."""
from modifiers import *
import shutil
snap=dict(op='snap',vertices=[4,5,6,7],step_m=.25,axis='z',delta_m=[0,0,.18])
loop=dict(op='loop_cut',edge=[0,1],cuts=2,factor=.5)
knife=dict(op='knife',face=3,**{'from':[1,2]},to=[5,6],factors=[.35,.65])
steps=[snap,loop,knife]
def test(tmp):
    import re
    snippet=json.loads(re.search(r'```json(.*?)```',Path('docs/MODELING.md').read_text(),re.S)[1])
    with Client(tmp) as c:
        c.call('edit',**snippet)
        assert abs(volume(c)-9)<1e-8 and cage(c)['vertices']==18 and cage(c)['faces']==15
    root=Path(tmp)
    with Client(tmp) as c:
        c.edit(0,[dict(cube,size_m=[2,2,2],name='CutBlock',color='#18918F')])
        assert c.call('status')['mesh_modifiers']['schema']==10
        before=cage(c)
        schema=Draft202012Validator(next(t['inputSchema'] for t in c.tools if t['name']=='vela_edit'))
        schema.validate(dict(project='p1',expected_revision=1,request_id='a',operations=[modify(steps)]))
        c.edit(1,[modify(steps)],key='dry',dry_run=True)
        for j,bad in enumerate([dict(loop,cuts=17),dict(loop,cuts=0),dict(loop,factor=0),dict(loop,edge=[0,6]),
                                dict(knife,face=99),dict(knife,factors=[-1,1]),dict(knife,to=[2,1]),dict(knife,to=[4,5]),
                                dict(snap,step_m=0),dict(snap,axis='w'),dict(snap,vertices=[4,4]),dict(snap,vertices=[9])]):
            c.edit(1,[modify([bad])],key='fail'+str(j),expect='INVALID_MODIFIER')
        c.edit(1,[modify([snap,loop,dict(knife,face=999)])],key='rollback',expect='INVALID_MODIFIER')
        assert cage(c)==before
        c.edit(1,[modify(steps)])
        after=cage(c)
        assert after['faces']==15 and after['vertices']==18
        assert abs(volume(c)-9)<1e-8
        assert c.call('inspect',id='n1',fields=['stack'])['nodes'][0]['stack']==steps
        for rev,action,expected in [(2,'undo',before),(3,'redo',after)]:
            c.call('history',action=action,project='p1',expected_revision=rev,request_id=action)
            assert cage(c)==expected
        project(c,'save_copy',4,'CutBlock.vela')
        checkpoint=project(c,'checkpoint',4)['recovery']['filename']
        assert json.loads((root/checkpoint).read_text())['schema']==5
        doc=json.loads((root/'CutBlock.vela').read_text())
        assert doc['schema']==5
        doc['schema']=4
        (root/'Wrong.vela').write_text(json.dumps(doc))
        c.call('export',project='p1',revision=4,filename='CutBlock.glb')
    with Client(tmp) as c:
        project(c,'open',0,'Wrong.vela','INVALID_PROJECT')
        project(c,'open',0,'CutBlock.vela')
        assert cage(c)==after and abs(volume(c)-9)<1e-8
        c.call('export',project='p1',revision=4,filename='Again.glb')
        assert (root/'Again.glb').read_bytes()==(root/'CutBlock.glb').read_bytes()
        c.edit(4,[modify([dict(loop,cuts=1)],index=1,remove=1)])
        assert cage(c)['faces']==11
        c.edit(5,[modify([dict(op='move',vertices=[0],delta_m=[0,0,.01])],index=0,remove=3)])
        project(c,'save_copy',6,'Earlier.vela')
        assert json.loads((root/'Earlier.vela').read_text())['schema']==4
    with Client(tmp) as c:
        c.edit(0,[dict(op='mesh',vertices_m=[[0,0,0],[1,0,0],[0,1,0]],indices=[0,1,2],uvs=[[0,0],[1,0],[0,1]])])
        c.edit(1,[modify([dict(snap,vertices=[2])])])
        k=dict(knife,face=0,to=[2,0])
        c.edit(2,[modify([k])],expect='UV_CONFLICT',key='guard')
        c.edit(2,[modify([k],reproject=True)])
        assert cage(c)['faces']==2
    shutil.copy('examples/Workshop.vela',root)
    with Client(tmp) as c:
        project(c,'open',0,'Workshop.vela')
        original=cage(c,'n4')
        assert original['vertices']==24
        c.edit(1,[modify([dict(loop,edge=[4,5],factor=.5318164229393005,cuts=3)],id='n4')])
        result=cage(c,'n4')
        assert result['vertices']==60 and result['faces']==58,result
        c.call('history',action='undo',project='p1',expected_revision=2,request_id='restore')
        assert cage(c,'n4')==original
        c.edit(3,[modify([dict(knife,face=6,**{'from':[4,5]},to=[5,9],factors=[0,.4656676948070526])],id='n4')])
        assert cage(c,'n4')['vertices']==25
        c.call('history',action='undo',project='p1',expected_revision=4,request_id='restore2')
        c.edit(5,[modify([dict(snap,vertices=[20,21,22,23],step_m=.1,delta_m=[0,0,.215000033])],id='n4')])
        assert all(abs(v[2]-1.2)<1e-7 for v in cage(c,'n4')['vertices_m'][20:24])
        if os.getenv('VELA_TEST_PREVIEW'):
            r=c.call('preview',project='p1',revision=6,camera='n13',action='snapshot',preset='studio',filename='Snap.png')
            assert r['sent_geometry']>0
    print('PASS Workshop gestures on the native stack, 3 loops across 12 quads, corner knife and Z grid')
    if os.getenv('VELA_WRITE_CUT_SAMPLE')=='1':
        for ext in ['.glb','.vela']:shutil.copy(root/('CutBlock'+ext),'examples')
    print('PASS loop, knife, grid, work guards, undo/redo, invalid state rollback, UV guard, schema 4/5, volume and GLB replay')
if __name__=='__main__':
    with TemporaryDirectory() as tmp:test(tmp)
