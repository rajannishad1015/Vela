"""Release integration on Linux. Isolate a test worker beside a fresh copy of the real core."""
from client import Client,BIN,cube,Path
from tempfile import TemporaryDirectory
from modifiers import cage
import json, shutil,sys,subprocess,time
import client
worker=r'''#!/usr/bin/env python3
import sys,json
def read():
    f=json.loads(sys.stdin.readline())
    print(json.dumps(dict(revision=f['revision'])),flush=True)
    return f['options']
def ui(intent,**kw):
    print(json.dumps(dict(ui=intent,id=1,revision=rev,epoch=0,**kw)),flush=True)
    return read()['feedback']
try:
    read()
    rev=1
    orig=ui('select')['cage']
    assert len(orig['v'])==8 and len(orig['f'])==6
    bones=[dict(name='Arm',head_m=[0,0,-.5],tail_m=[0,0,0]),dict(name='Tip',parent=0,head_m=[0,0,0],tail_m=[0,0,.5])]
    bound=ui('armature',bones=bones)
    assert len(bound['rig']['weights'])==len(bound['rest'])==24
    rev+=1
    assert ui('weight_paint',bone=1,vertices=[1,2],weight=1)['rig']['weights'][1]['weights'][0]==255
    rev+=1
    assert ui('auto_weights',smooth=1)['rig']['weights']==bound['rig']['weights']
    rev+=1
    assert ui('ik',bone=1,length=2,target_m=[.4,0,.1])['pose']['goals'][0]['bone']==1
    rev+=1
    assert ui('clear_ik',bone=1)['pose']['goals']==[]
    rev+=1
    assert ui('reset_pose')['pose']['rotations'][0]==[0,0,0,1]
    rev+=1
    assert ui('unbind')['cage']==orig
    rev+=1
    for tool,params in [('retopology',dict(target_faces=256)),('quad_remesh',dict(edge_m=.15))]:
        remesh=ui(tool,**params)['cage']
        assert len(remesh['f'])>150 and all(len(f)==4 for f in remesh['f'])
        rev+=1
        assert len(ui('optimize_mesh')['cage']['f'])==len(remesh['f'])
        rev+=1
        assert ui('bake_normals',resolution=128,unwrap=True,replace=False,source=0)['cage']['atlas']
        rev+=1
        assert ui('export_normal')['exported']
        for _ in range(3):
            restored=ui('undo')
            rev+=1
        assert restored['cage']==orig
    assert 'error' in ui('sculpt',stroke={'brush':'draw','radius_m':0})
    sculpt=ui('sculpt',stroke=dict(brush='draw',points_m=[[0,0,.5]],radius_m=.38,strength=.45,detail_m=.09))
    assert len(sculpt['cage']['v'])>8 and max(v[2] for v in sculpt['cage']['v'])>.52
    rev+=1
    assert ui('undo')['cage']==orig
    rev+=1
    assert ui('multires',level=2)['cage']['level']==2
    rev+=1
    assert 'error' in ui('voxel_remesh',voxel_m=.1,smoothing=1)
    assert ui('mask',action='fill')['cage']['mask'][0]==255
    rev+=1
    assert ui('mask',action='clear')['cage']['mask']==[]
    rev+=1
    assert ui('apply_multires')['cage']['highest']==0
    rev+=1
    assert ui('voxel_remesh',voxel_m=.1,smoothing=1)['cage']['indexed']
    rev+=1
    assert ui('decimate',ratio=.7)['cage']['indexed']
    rev+=1
    for _ in range(6):
        last=ui('undo')['cage']
        rev+=1
    assert last==orig
    assert 'error' in ui('move',vertices=[0,99],delta=[0,0,.01])
    assert 'error' in ui('save_as',filename='forbidden.vela')
    for tool,params,n in [('loop_cut',dict(edge=[0,1],factor=.5,cuts=2),16),('knife',{'from':[4,5],'to':[7,6],'factors':[.3,.7],'face':1},10),('snap',dict(vertices=[4,5,6,7],delta=[0,0,.15],axis='z',step_m=.25),8)]:
        result=ui(tool,**params)
        assert len(result['cage']['v'])==n and result['action']==tool
        if tool=='snap':assert result['cage']['v'][4][2]==.75
        rev+=1
        assert ui('undo')['cage']==orig
        rev+=1
    assert ui('unwrap',padding=.06,replace_uv=False)['cage']['atlas']
    rev+=1
    assert ui('paint',paths=[[[.1,.1]]],radius_px=6,color='#FF8044',resolution=256,hardness=.6,opacity=1,clip_islands=True)['action']=='paint'
    rev+=1
    assert ui('export_texture')['exported']
    assert ui('undo')['cage']['atlas']
    rev+=1
    assert ui('undo')['cage']==orig
    rev+=1
    seams=[[i,i//4*4+(i+1)%4] for i in range(8)]+[[0,4]]
    assert len(ui('seams',edges=seams,clear=False)['cage']['seams'])==9
    rev+=1
    assert ui('unfold',padding=.06,replace_uv=False)['cage']['islands']==[0,1,2,2,2,2]
    rev+=1
    assert ui('uv_edit',faces=[0],corners=[],offset=[0,.01],degrees=90,scale_uv=[.8,.8])['cage']['free_uv']
    rev+=1
    assert not ui('uv_pack',padding=.04)['cage']['free_uv']
    rev+=1
    assert ui('layer',action='add',resolution=128)['layers']['active']==1
    rev+=1
    brush=dict(paths=[[[.13,.15]]],radius_px=7,color='#E48745',hardness=.75,opacity=1,clip_islands=True)
    assert ui('paint',**brush)['action']=='paint'
    rev+=1
    assert ui('paint',erase=True,**brush)['action']=='paint'
    rev+=1
    assert ui('layer',action='set',layer=1,visible=False)['layers']['items'][0]['visible']==False
    rev+=1
    for _ in range(8):
        restored=ui('undo')
        rev+=1
    assert restored['cage']==orig
    for vertices in [[4],[5,6],[4,5,6,7]]:
        after=ui('move',vertices=vertices,delta=[0,0,.02])['cage']
        for i in range(8):
            assert abs(after['v'][i][2]-orig['v'][i][2]-(.02 if i in vertices else 0))<1e-7
        rev+=1
        assert ui('undo')['cage']==orig
        rev+=1
    assert ui('redo')['cage']==after
    rev+=1
    assert len(ui('inset',face=1,value=.7)['cage']['v'])==12
    rev+=1
    final=ui('extrude',face=1,value=.18)['cage']
    rev+=1
    assert len(final['v'])==16
    assert len(ui('delete',face=1)['cage']['f'])==13
    rev+=1
    assert ui('undo')['cage']==final
    rev+=1
    rev-=1
    assert 'error' in ui('move',vertices=[2],delta=[0,0,1])
    rev+=1
    print(json.dumps(dict(ui='save',revision=rev,epoch=99)),flush=True)
    assert 'error' in read()['feedback']
    assert ui('timeline')['action']=='timeline'
    assert ui('timeline',simulate=True)['simulate']
    assert 'error' in ui('set_physics',physics=dict(kind='rigid',mass=1,velocity=[0,0,0],spin=[0,0,0],bounce=.2,friction=.5))
    assert 'error' in ui('bake_physics',frame=5,motion=False)
    clip=dict(fps=24,end=30,tracks=[dict(channel='position',keys=[dict(frame=1,value=[.1,0,0],ease='linear')])])
    assert ui('set_clip',clip=clip)['action']=='set_clip'
    rev+=1
    assert ui('apply_frame',frame=2)['action']=='apply_frame'
    rev+=1
    assert 'error' in ui('apply_frame',frame=31)
    assert ui('apply_all',seconds=.5)['action']=='apply_all'
    rev+=1
    assert ui('save_pose',name='Rest',frame=1)['action']=='save_pose'
    rev+=1
    assert ui('key_pose',name='Rest',frame=5,weight=.5)['action']=='key_pose'
    rev+=1
    assert ui('delete_pose',name='Rest')['action']=='delete_pose'
    rev+=1
    assert ui('export_motion')['exported']
    assert ui('save')['saved']
    open('done','w').write(str(rev))
    for _ in sys.stdin: pass
except BaseException:
    import traceback
    open('failed','w').write(traceback.format_exc())
    raise
'''
if sys.platform!='linux':raise SystemExit('Linux fixture')
with TemporaryDirectory(prefix='Vela editor ') as tmp:
    root=Path(tmp)
    exe=root/'vela-mcp';shutil.copy(BIN,exe)
    fake=root/'vela-view';fake.write_text(worker);fake.chmod(0o755)
    client.BIN=exe
    with Client(tmp,'--recover-every','3') as c:
        c.edit(0,[cube,dict(op='instance',source='n1',position_m=[2,0,0])])
        original=cage(c)
        c.call('preview',action='open',project='p1',revision=1,camera='fit',preset='studio')
        for i in range(500):
            if (root/'failed').exists():raise AssertionError((root/'failed').read_text())
            if (root/'done').exists():break
            time.sleep(.02)
        rev=int((root/'done').read_text())
        saved=list(root.glob('VelaEdit-*.vela'))
        assert len(saved)==1 and saved[0].name.startswith('VelaEdit-'),saved
        st=c.call('status')
        assert not st['dirty'] and st['revision']==rev and st['history_depth']>1
        changed=cage(c)
        assert cage(c,'n2')==original and changed['vertices']==16
        c.edit(1,[cube],expect='REVISION_CONFLICT',key='stale')
        rec=c.call('project',action='list_recovery',project='p1',expected_revision=rev)
        assert len(rec['recovery']['generations'])==rev//3,rec
        c.call('export',project='p1',revision=rev,filename='test.glb')
        c.call('preview',action='close')
    client.BIN=BIN
    with Client(tmp) as c:
        opened=c.call('project',action='open',project='p1',expected_revision=0,filename=saved[0].name)
        assert cage(c)==changed and cage(c,'n2')==original
        c.call('export',project='p1',revision=opened['revision'],filename='reopen.glb')
        assert (root/'test.glb').read_bytes()==(root/'reopen.glb').read_bytes()
    (root/'done').unlink()
    with Client(tmp) as c:
        c.edit(0,[cube])
        c.call('project',action='save_copy',project='p1',expected_revision=1,filename='single.vela')
    # Standalone worker exits on its own after the save.
    fake.write_text(worker.replace('for _ in sys.stdin: pass','sys.stdin.close()'))
    subprocess.run([exe,'--root',tmp,'--view','single.vela'],check=True,timeout=8)
    assert (root/'done').exists() and len(list(root.glob('VelaEdit*.vela')))==2
    print('PASS private intents, standalone and idle MCP, reversible V/E/F moves, topology, detached links, rejected stale edits, recovery, save, reopen and identical GLB')
