"""Atlas, brush transactions, viewport delta and cross-process persistence."""
from modifiers import *
unwrap=dict(op='unwrap',padding=.06)
stroke=dict(op='paint_texture',id='n2',color='#DB6545',radius_px=8,paths=[[[.1,.1],[.2,.1]]],clip_islands=True)
with TemporaryDirectory() as tmp:
    root=Path(tmp)
    import re
    demo=[json.loads(x) for x in re.findall(r'```json(.*?)```',Path('docs/PAINTING.md').read_text(),re.S)]
    with Client(tmp) as c:
        c.call('edit',**demo[0])
        assert len(c.call('inspect',**demo[1])['nodes'][0]['cage']['uv_faces'])==6
        assert c.call('export',**demo[2])['width']==512
    with Client(tmp) as c:
        c.edit(0,[dict(op='material',color='#202040'),dict(cube,material='n1'),dict(cube,material='n1',position_m=[2,0,0])])
        before=cage(c,'n2')
        def step(s):return modify([s],id='n2')
        schema=Draft202012Validator(next(t['inputSchema'] for t in c.tools if t['name']=='vela_edit'))
        schema.validate(dict(project='p1',expected_revision=1,request_id='a',operations=[step(unwrap),stroke]))
        c.edit(1,[step(dict(unwrap,padding=.49))],key='margin',expect='INVALID_MODIFIER')
        c.edit(1,[step(unwrap),dict(stroke,resolution=128)],key='dry',dry_run=True)
        assert before==cage(c,'n2')
        c.edit(1,[step(unwrap)])
        after=cage(c,'n2')
        assert after['polygons']==before['polygons'] and after['vertices_m']==before['vertices_m']
        assert len(after['uv_faces'])==6
        for j,face in enumerate(after['uv_faces']):
            assert len(face)==4 and all(.0599<=u*3-j%3<=.9401 and .0599<=v*3-j//3<=.9401 for u,v in face)
        c.edit(2,[step(unwrap)],key='again',expect='UV_CONFLICT')
        c.edit(2,[step(dict(op='subdivide',levels=1))],key='topology',expect='UV_CONFLICT')
        c.edit(2,[step(dict(op='move',vertices=[0,1,2,3],delta_m=[0,0,.1]))])
        assert cage(c,'n2')['uv_faces']==after['uv_faces']
        for i,args in enumerate([dict(radius_px=0),dict(paths=[]),dict(paths=[[[.5,1.1]]]),dict(hardness=-.01),dict(opacity=2),dict(resolution=2048)]):
            c.edit(3,[dict(stroke,**args)],key='fail'+str(i),expect='INVALID_BRUSH')
        c.edit(3,[stroke,dict(stroke,paths=[[[.2,.2],[.6,.6]]])],key='rollback',expect='UV_CONFLICT')
        def export(c,rev,name,id='n2',err=None):
            return c.call('export',expect=err,project='p1',revision=rev,format='texture',ids=[id],filename=name+'.png')
        export(c,3,'None',err='MISSING_TEXTURE')
        c.edit(3,[dict(stroke,resolution=256)])
        export(c,4,'Shared','n3','MISSING_TEXTURE')
        assert export(c,4,'One')['width']==256
        def snap(rev):return c.call('preview',project='p1',revision=rev,camera='fit',action='snapshot',preset='studio',filename=f'R{rev}.png')
        live=os.getenv('VELA_TEST_PREVIEW')
        if live:assert snap(4)['sent_geometry']>0
        c.edit(4,[dict(stroke,resolution=512)],key='overwrite',expect='INVALID_BRUSH')
        assert c.edit(4,[dict(stroke,color='#FFBA34',hardness=.25,opacity=.7)])['affected_count']==1
        if live:
            frame=snap(5)
            assert frame['sent_geometry']==0 and frame['sent_maps']==1,frame
        export(c,5,'Two')
        assert (root/'One.png').read_bytes()!=(root/'Two.png').read_bytes()
        for rev,action,ref in [(5,'undo','One'),(6,'redo','Two')]:
            c.call('history',project='p1',expected_revision=rev,action=action,request_id=action)
            export(c,rev+1,action)
            assert (root/(action+'.png')).read_bytes()==(root/(ref+'.png')).read_bytes()
        project(c,'save_copy',7,'Art.vela')
        assert json.loads((root/'Art.vela').read_bytes())['schema']==6
        c.call('export',project='p1',revision=7,filename='Art.glb')
    with Client(tmp) as c:
        project(c,'open',0,'Art.vela')
        export(c,7,'Reload')
        assert (root/'Reload.png').read_bytes()==(root/'Two.png').read_bytes()
        c.call('export',project='p1',revision=7,filename='Reload.glb')
        assert (root/'Reload.glb').read_bytes()==(root/'Art.glb').read_bytes()
    with Client(tmp) as c:
        c.edit(0,[dict(op='mesh',vertices_m=[[0,0,0],[1,0,0],[0,1,0]],indices=[0,1,2],uvs=[[0,0],[1,0],[0,1]])])
        c.edit(1,[modify([unwrap])],key='protect',expect='UV_CONFLICT')
        c.edit(1,[modify([dict(unwrap,replace_uv=True)])])
        assert len(cage(c)['uv_faces'])==1
print('PASS UV layout, bounds, custom UV protection, isolated material, transaction rollback, paint, undo/redo, PNG and GLB reload')
