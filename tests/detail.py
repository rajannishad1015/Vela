"""Phase 15. Schema, topology, edit isolation, multires displacement and mask persistence."""
from sculpt import *
import shutil
def level(n):return dict(op='multires',level=n)
def mask(action):return dict(op='mask',action=action)
def voxel(h=.095):return dict(op='voxel_remesh',voxel_m=h,smoothing=2)
def reduce_mesh(r=.65):return dict(op='decimate',ratio=r)
apply=dict(op='apply_multires')
def data(c):
    m=cage(c)
    v=[];w=[]
    for start in range(0,m['vertices'],32):
        q=m if not start else c.call('inspect',id='n1',fields=['cage'],cage_start=start)['nodes'][0]['cage']
        v.extend(q['vertices_m']);w.extend(q['mask'])
    return v,w
def save(c,r,name):
    project(c,'save_copy',r,name+'.vela')
    c.call('export',project='p1',revision=r,filename=name+'.glb')
def run():
 with TemporaryDirectory() as tmp:
    root=Path(tmp)
    with Client(tmp) as c:
        schema=Draft202012Validator(next(t['inputSchema'] for t in c.tools if t['name']=='vela_edit'))
        for steps in [[level(1),brush('mask'),mask('invert'),mask('clear'),apply,voxel(),reduce_mesh()]]:
            schema.validate(dict(project='p1',expected_revision=0,request_id='detail',operations=[ball,modify(steps)]))
        c.edit(0,[ball])
        base,_=data(c)
        c.edit(1,[modify([level(1)])])
        v,_=data(c);assert len(v)==1058
        c.edit(2,[modify([brush('draw',strength=.42)])])
        fine,_=data(c);assert fine!=v
        c.edit(3,[modify([level(0)])])
        assert data(c)[0]==base and cage(c)['highest']==1
        c.edit(4,[modify([level(1)])])
        assert data(c)[0]==fine
        c.edit(5,[modify([level(0),brush('inflate',strength=.2)])])
        coarse,_=data(c)
        c.edit(6,[modify([level(1)])])
        detailed,_=data(c)
        for i,a in enumerate(base):
            for j in range(3):
                assert abs((detailed[i][j]-fine[i][j])-(coarse[i][j]-a[j]))<1e-12
        c.edit(7,[modify([brush('mask',strength=1,hardness=.9)])])
        v,w=data(c)
        assert min(w)==0 and max(w)==255 and any(0<x<255 for x in w)
        c.edit(8,[modify([brush(radius_m=.57,strength=.15)])])
        after,keep=data(c)
        assert w==keep and any(a!=b for a,b in zip(after,v)) and all(a==b for a,b,k in zip(after,v,w) if k==255)
        c.edit(9,[modify([level(0)])])
        assert not data(c)[1]
        c.edit(10,[modify([level(1)])])
        assert data(c)==(after,w)
        for i,step in enumerate([voxel(),reduce_mesh(),brush(detail_m=.09),dict(op='subdivide')]):
            c.edit(11,[cube,modify([step])],key='blocked'+str(i),expect='MULTIRES_CONFLICT')
        c.edit(11,[modify([mask('invert')])]);assert data(c)[1]==[255-x for x in w]
        c.edit(12,[modify([mask('blur')])]);assert data(c)[1]!=w
        c.edit(13,[modify([mask('fill')])])
        c.edit(14,[modify([brush()])],expect='INVALID_MODIFIER',key='all-protected')
        c.edit(14,[modify([apply])]);assert cage(c)['highest']==0
        c.edit(15,[modify([voxel()])],expect='MASK_CONFLICT',key='masked')
        c.edit(15,[modify([brush('mask',invert=True)])])
        assert min(data(c)[1])<255
        save(c,16,'Mask')
        assert json.loads((root/'Mask.vela').read_text())['schema']==9
        cp=project(c,'checkpoint',16)['recovery']['filename']
        stored=data(c)
        c.edit(16,[modify([mask('clear'),voxel()])])
        n=cage(c)['faces'];assert n>500
        topology(c)
        c.edit(17,[modify([reduce_mesh()])]);n2=cage(c)['faces']
        assert .64*n<=n2<=.7*n
        topology(c)
        for i,act in enumerate(['undo','redo']):
            c.call('history',project='p1',expected_revision=18+i,request_id='h'+str(i),action=act)
            assert cage(c)['faces']==[n,n2][i]
        save(c,20,'Rebuilt')
        doc=json.loads((root/'Rebuilt.vela').read_text());doc['schema']=8
        (root/'Invalid.vela').write_text(json.dumps(doc))
    with Client(tmp) as c:
        project(c,'open',0,'Invalid.vela','INVALID_PROJECT')
        project(c,'open',0,cp);assert data(c)==stored
    with Client(tmp) as c:
        rev=project(c,'open',0,'Rebuilt.vela')['revision']
        c.call('export',project='p1',revision=rev,filename='Reopen.glb')
        assert (root/'Rebuilt.glb').read_bytes()==(root/'Reopen.glb').read_bytes()
    with Client(tmp) as c:
        c.edit(0,[ball])
        for i,(step,err) in enumerate([(voxel(.0001),'MODIFIER_LIMIT'),(level(4),'MODIFIER_LIMIT'),(level(5),'INVALID_MODIFIER'),(voxel(20),'INVALID_MODIFIER'),(reduce_mesh(0),'INVALID_MODIFIER')]):
            c.edit(1,[cube,modify([step])],expect=err,key='bad'+str(i))
            assert c.call('status')['node_count']==1
        c.edit(1,[modify([dict(op='unwrap')])])
        c.edit(2,[modify([level(1)])],expect='UV_CONFLICT')
    with Client(tmp) as c:
        c.edit(0,[dict(op='plane',size_m=[1,1,1])])
        c.edit(1,[modify([voxel()])],expect='INVALID_MODIFIER')
    with Client(tmp) as c:
        shutil.copy('examples/Luma.vela',root)
        r=project(c,'open',0,'Luma.vela')['revision']
        assert cage(c)['faces']==69632
        c.edit(r,[modify([level(1)])]);assert cage(c)['faces']==17408
        c.edit(r+1,[modify([level(2)])]);assert cage(c)['faces']==69632
        c.call('export',project='p1',revision=r+2,filename='Luma.glb')
        def content(path,revision):
            raw=path.read_bytes()
            end=20+int.from_bytes(raw[12:16],'little')
            info=json.loads(raw[20:end])
            assert info['asset']['extras'].pop('revision')==revision
            # Each edit assigns a fresh resource ID. All node IDs and actual buffers must match.
            assert info['nodes'][0]['extras'].pop('vela_resource').startswith('g')
            return info,raw[end:]
        assert content(root/'Luma.glb',r+2)==content(Path('examples/Luma.glb'),r)
    print('PASS multires displacement and reversible levels, mask protection, blur, invert, fill, erase, clear and recovery')
    print('PASS closed voxel and reduced mesh',n,n2,'atomic rejection, UV guard, schema 9, undo and 69632-triangle replay')
if __name__=='__main__':run()
