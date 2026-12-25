"""Phase 17. Rig editing and schema coverage in a disposable stdio session."""
from detail import *
from atlas_arm import bone,bind,rotate,goal
def inspect(c,node='n1',start=0):
    return c.call('inspect',id=node,fields=['rig'],cage_start=start)['nodes'][0]['rig']
def simple(n=2):
    return dict(op='armature',id='n1',bones=[bone('Link'+str(i),i-1 if i else None,-1+2*i/n,-1+2*(i+1)/n) for i in range(n)])
def action(name,**kw):return dict(op=name,id='n1',**kw)
def history(c,r,act='undo'):
    return c.call('history',project='p1',expected_revision=r,request_id=act+str(r),action=act)['revision']
def check(a,b,tol=1e-7):assert math.dist(a,b)<tol,(a,b)
def run():
 with TemporaryDirectory() as tmp:
    root=Path(tmp)
    import re
    demo=[json.loads(s) for s in re.findall(r'```json(.*?)```',Path('docs/RIGGING.md').read_text(),re.S)]
    with Client(tmp) as c:
        c.call('edit',**demo[0])
        assert c.call('inspect',**demo[1])['nodes'][0]['rig']['error_m'][0]<1e-7
        c.call('edit',**demo[2])
    with Client(tmp) as c:
        assert c.call('status')['rigging']['schema']==11
        schema=Draft202012Validator(next(t['inputSchema'] for t in c.tools if t['name']=='vela_edit'))
        paint=action('weight_paint',bone=1,weight=.6,vertices=[0,1,2])
        ik=action('ik',bone=1,length=2,target_m=[1,0,0],pole_m=[-1,0,0])
        release=action('clear_ik',bone=1)
        reset=action('reset_pose')
        auto=action('auto_weights',smooth=2)
        unbind=action('unbind')
        schema.validate(dict(project='p1',expected_revision=0,request_id='bind',operations=[ball,simple(),paint,auto,rotate(0,10),ik,release,reset,unbind]))
        c.edit(0,[ball,dict(op='instance',source='n1',position_m=[3,0,0])])
        orig=c.call('inspect')['nodes']
        c.edit(1,[simple()],dry_run=True,key='dry')
        c.edit(1,[simple(),dict(ik,length=3)],key='rollback',expect='INVALID_RIG')
        assert c.call('inspect')['nodes']==orig
        c.edit(1,[simple()])
        assert c.call('inspect')['nodes'][1]==orig[1]
        state=inspect(c);assert state['vertices']==323
        weights=sum([inspect(c,start=s)['weights'] for s in range(0,323,32)],[])
        assert all(sum(w['weights'])==255 and len(w['joints'])==4 for w in weights)
        assert all(w==weights[0] for w in weights[:24])
        assert any(0<w['weights'][1]<255 for w in weights)
        start=data(c)[0]
        for i,(op,err) in enumerate([(simple(),'RIG_CONFLICT'),(modify([dict(op='triangulate')]),'RIG_CONFLICT'),(dict(ik,bone=3),'INVALID_RIG'),(dict(ik,length=17),'INVALID_RIG'),(dict(ik,pole_m=[0]),'INVALID_VECTOR'),(dict(paint,vertices=[0,323]),'INVALID_RIG'),(dict(paint,weight=1.01),'INVALID_RIG'),(dict(paint,vertices=[0,0]),'INVALID_RIG'),(dict(auto,smooth=9),'INVALID_RIG')]):
            c.edit(2,[op],key='bad'+str(i),expect=err)
        assert state==inspect(c)
        c.edit(2,[paint])
        assert inspect(c)['weights'][0]['weights'][0]==153
        c.edit(3,[auto]);assert inspect(c)['weights'][0]['weights'][0]!=153
        c.edit(4,[ik])
        rig=inspect(c);assert rig['error_m'][0]<1e-8
        check(rig['posed'][0]['tail'],[0,0,0])
        check(rig['posed'][1]['tail'],[1,0,0])
        changed=data(c)[0];assert changed!=start
        c.edit(5,[dict(ik,bone=0,length=1)],key='overlap',expect='INVALID_RIG')
        c.edit(5,[dict(ik,pole_m=[1,0,-1])])
        check(inspect(c)['posed'][0]['tail'],[1,0,-1])
        history(c,6);assert inspect(c)==rig
        history(c,7,'redo');check(inspect(c)['posed'][0]['tail'],[1,0,-1])
        c.edit(8,[release])
        assert not inspect(c)['ik']
        check(inspect(c)['posed'][1]['tail'],ik['target_m'])
        c.edit(9,[reset])
        assert data(c)[0]==start
        c.edit(10,[rotate(0,90)])
        check(inspect(c)['posed'][1]['tail'],[2,0,-1])
        c.edit(11,[reset,dict(ik,target_m=[0,0,6])])
        check(inspect(c)['posed'][1]['tail'],[0,0,1])
        assert abs(inspect(c)['error_m'][0]-5)<1e-8
        c.edit(12,[unbind])
        assert 'armature' not in c.call('inspect',id='n1')['nodes'][0]
        c.edit(13,[simple(4),dict(ik,bone=3,length=4,target_m=[.4,.1,.2])])
        state=inspect(c)
        assert state['error_m'][0]<1e-5,state['error_m']
        for j in state['posed']:assert abs(math.dist(j['head'],j['tail'])-.5)<1e-7
        save(c,14,'Pose')
        bad=json.loads((root/'Pose.vela').read_text())
        assert bad['schema']==11
        bad['schema']=10;(root/'Old.vela').write_text(json.dumps(bad))
        bad['schema']=11;next(iter(bad['rigs'].values()))['weights'][0]['joints'][0]=99
        (root/'Bad.vela').write_text(json.dumps(bad))
    with Client(tmp) as c:
        project(c,'open',0,'Old.vela','INVALID_PROJECT')
        project(c,'open',0,'Bad.vela','INVALID_RIG')
        project(c,'open',0,'Pose.vela')
        assert inspect(c)==state
        c.call('export',project='p1',revision=14,filename='Copy.glb')
        assert (root/'Pose.glb').read_bytes()==(root/'Copy.glb').read_bytes()
        print('PASS automatic weights, isolated binding, painting, pose, IK pole, reach, FABRIK, guards, undo/redo and exact GLB replay')
    with Client(tmp) as c:
        for i,bones in enumerate([[],[bone('A',0,0,1)],[bone('A',None,0,1),bone('A',0,1,2)],[bone('A',None,1,1)],simple(65)['bones']]):
            c.edit(0,[cube,dict(bind,bones=bones)],expect='INVALID_RIG',key='invalid'+str(i))
        c.edit(0,[cube,simple(),dict(ik,bone=0,length=1,target_m=[1,0,-1]),dict(ik,length=1,target_m=[1,0,0])])
        assert len(inspect(c)['ik'])==2
        c.edit(1,[dict(simple(),replace=True),ik])
        assert len(inspect(c)['ik'])==1
        print('PASS invalid armatures, multiple constraints and explicit rebind')
    with Client(tmp) as c:
        shutil.copy('examples/Atlas.vela',tmp)
        project(c,'open',0,'Atlas.vela')
        v=data(c)[0]
        assert all(math.dist(x,y)<1e-9 for x,y in zip(v,json.loads(Path('evidence/phase17/atlas-positions.json').read_text()),strict=True))
        assert len(v)==3424
        if os.getenv('VELA_TEST_PREVIEW'):
            def snap(r):
                c.call('preview',action='snapshot',camera='n12',project='p1',preset='studio',revision=r,filename=f'A{r}.png')
                return (root/f'A{r}.png').read_bytes()
            initial=snap(4);c.edit(4,[dict(goal,target_m=[.87,0,1.77])]);assert snap(5)!=initial
            history(c,5);assert snap(6)==initial
        print('PASS Atlas 3424 vertices, 5 bones and native solved positions')
if __name__=='__main__':run()
