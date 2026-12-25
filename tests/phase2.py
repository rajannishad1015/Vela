"""Phase 2 acceptance checks. Run in a disposable root via the release MCP binary."""
from client import Client,cube
from pathlib import Path
from math import dist
import tempfile,sys,os,json,shutil

def project(c,action,rev,file=None,err=None,**kw):
    if file:kw['filename']=file
    return c.call('project',err,action=action,project='p1',expected_revision=rev,**kw)

def test(root):
    with Client(root) as c:
        seed=[
          dict(op='group',name='North',ref='top',tags=['studio'],position_m=[2,3,0],rotation_deg=[0,0,90]),
          dict(op='group',name='Shelf',ref='inner',parent='$top'),
          dict(cube,ref='unit',parent='$inner',position_m=[1,0,0],tags=['linked']),
          dict(op='array',id='$unit',step_m=[2,0,0],count=2),
          dict(op='material',ref='gold',name='Brass',color='#DEB973',metallic=.88,roughness=.26),
          dict(op='bind_material',id='n3',material='$gold'),
          dict(op='sphere',name='Ball',radius_m=.5,segments=32,rings=16,position_m=[-1,0,1]),
          dict(op='cylinder',name='Cylinder',radius_m=.4,height_m=1.5,position_m=[0,0,.75]),
          dict(op='plane',name='Floor',size_m=[4,4,1]),
          dict(op='mesh',name='Triangle',vertices_m=[[0,0,0],[1,0,0],[0,1,0]],indices=[0,1,2]),
          dict(op='camera',name='Lens',fov_deg=47,position_m=[0,-5,1],rotation_deg=[90,0,0]),
          dict(op='light',name='Key',intensity=60,color='#FFEAC4',position_m=[1,0,4])]
        assert c.edit(0,seed)['nodes']==12
        get=lambda x:c.call('inspect',id='n'+str(x))['nodes'][0]
        assert dist(get(3)['world_m'],[2,4,0])<1e-9
        assert len(c.call('inspect',tag='linked')['nodes'])==3
        assert get(3)['metallic']==.88
        c.edit(1,[dict(op='make_unique',id='n5'),dict(op='resize',id='n3',size_m=[1.5,.4,.7])])
        assert get(4)['size_m']==[1.5,.4,.7] and get(5)['size_m']==[1,1,1]
        assert get(5)['resource']!=get(4)['resource']
        c.edit(2,[dict(op='transform',id='n1',position_m=[3,3,0]),dict(op='transform',id='n5',position_m=[4.82,0,0],pivot_m=[.5,0,0],scale=[2,1,1]),dict(op='snap',id='n5',step_m=.5),dict(op='align',id='n5',target='n4',axis='z'),dict(op='rename',id='n5',name='Unique'),dict(op='tag',id='n5',tags=['only'])])
        assert get(5)['position_m']==[5,0,0] and dist(get(5)['world_m'],[3,7.5,0])<1e-8
        assert c.call('inspect',name='Unique',fields=['tags'])['nodes']==[{'id':'n5','tags':['only']}]
        print('OK F02–05 tags, linked resize, detach, parent rotation, pivot, snap and scale')
        before=c.call('inspect')
        for op,code in [
            (dict(op='parent',id='n1',parent='n2'),'HIERARCHY_CYCLE'),
            (dict(op='remove',id='n6'),'INVALID_MATERIAL'),
            (dict(op='remove',id='n1'),'HAS_CHILDREN'),
            (dict(op='transform',id='n1',scale=[2,1,1]),'SHEAR_RISK'),
            (dict(op='mesh',vertices_m=[[0,0,0]],indices=[0,1,2]),'INVALID_MESH')]:
            c.edit(3,[dict(op='rename',id='n3',name='rollback'),op],expect=code)
            assert c.call('inspect')==before
        assert c.edit(3,[dict(op='remove',id='n1',cascade=True)],dry_run=True)['nodes']==7
        assert c.call('inspect')==before
        project(c,'new',3,err='UNSAVED_CHANGES')
        project(c,'save_copy',3,'../test.vela','INVALID_PATH')
        project(c,'save_copy',3,'scene.vela')
        project(c,'save_copy',3,'scene.vela','OUTPUT_EXISTS')
        original=(root/'scene.vela').read_bytes()
        assert c.call('status')['dirty'] is False
        c.call('export',project='p1',revision=3,filename='all.glb')
        r=c.call('export',project='p1',revision=3,filename='sel.glb',ids=['n3'])
        assert r['nodes']==3 and r['triangles']==12
        print('OK F06 rollback, cycle, material guard, dry-run cascade, subset and exclusive output')
        for i in range(3):
            c.call('history',project='p1',expected_revision=3+i,request_id=f'u{i}',action='undo')
        assert c.call('status')['node_count']==0
        c.call('history',project='p1',expected_revision=6,request_id='r',action='redo')
        c.edit(7,[dict(op='remove',id='n1',cascade=True)])
        c.call('history','HISTORY_BOUNDARY',project='p1',expected_revision=8,request_id='r2',action='redo')
        assert c.call('status')['node_count']==7
        project(c,'open',8,'scene.vela','UNSAVED_CHANGES')
        project(c,'open',8,'scene.vela',discard=True)
        assert c.call('inspect')==before
        print('OK three-step undo, redo branch invalidation, unsaved-switch guard')
    with Client(root) as c:
        project(c,'open',0,'scene.vela')
        assert c.call('inspect')==before
        assert c.call('status')['history_depth']==0
        c.call('export',project='p1',revision=3,filename='reload.glb')
        assert (root/'all.glb').read_bytes()==(root/'reload.glb').read_bytes()
        print('OK F01 F07 F08 fresh process, stable IDs, matrices, materials, camera, light and identical GLB')
        doc=json.loads(original)
        for name,content,err in [('broken',b'{','INVALID_PROJECT'),('newer',b'{"schema":99}','UNSUPPORTED_SCHEMA'),('incomplete',json.dumps(dict(doc,geometry={})).encode(),'MISSING_GEOMETRY')]:
            (root/(name+'.vela')).write_bytes(content)
            project(c,'open',3,name+'.vela',err)
            assert c.call('inspect')==before
        if os.name=='posix':
            (root/'link.vela').symlink_to(root/'scene.vela')
            project(c,'open',3,'link.vela','OPEN_FAILED')
        c.edit(3,[dict(op='rename',id='n3',name='newname')])
        (root/f'.vela-{c.p.pid}-next.vela.part').write_bytes(b'partial')
        project(c,'save_copy',4,'next.vela','IO_ERROR')
        assert not (root/'next.vela').exists() and c.call('status')['dirty']
        assert original==(root/'scene.vela').read_bytes()
        project(c,'save_copy',4,'last.vela')
        status=project(c,'new',4)
        assert status['project']!='p1' and status['node_count']==0
        c.edit(0,[cube],expect='PROJECT_MISMATCH')
        print('OK F09 invalid project, missing geometry, interrupted staging, preservation and project isolation')
        if os.getenv('PHASE2_FIXTURE'):
            shutil.copyfile(root/'all.glb',os.environ['PHASE2_FIXTURE'])
if __name__=='__main__':
    with tempfile.TemporaryDirectory() as d:test(Path(d))
