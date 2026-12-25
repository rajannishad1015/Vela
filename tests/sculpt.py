"""Phase 14. Test the published protocol and inspect actual closed triangle connectivity."""
from modifiers import *
ball=dict(op='sphere',name='Clay',radius_m=1,segments=24,rings=12)
def brush(name='draw',**kw):
    return dict(dict(op='sculpt',brush=name,points_m=[[.38,-.92,0]],radius_m=.39,strength=.31,mirror_x=True),**kw)
def topology(c):
    m=cage(c)
    f=[];v=[]
    for start in range(0,m['faces'],32):
        page=c.call('inspect',id='n1',cage_start=start,fields=['cage'])['nodes'][0]['cage']
        v.extend(page['vertices_m']);f.extend(page['polygons'])
    edges=set()
    for face in f:
        assert len(face)==3 and len(set(face))==3
        for a,b in zip(face,face[1:]+face[:1]):
            assert (a,b) not in edges
            edges.add((a,b))
    assert len(v)==m['vertices'] and len(f)==m['faces']
    assert all((b,a) in edges for a,b in edges) and len(v)-len(edges)//2+len(f)==2
    return v
def run():
    with TemporaryDirectory() as tmp:
        root=Path(tmp)
        with Client(tmp) as c:
            schema=Draft202012Validator(next(t['inputSchema'] for t in c.tools if t['name']=='vela_edit'))
            assert c.call('status')['mesh_modifiers']['schema']==10
            c.edit(0,[ball])
            v=topology(c)
            ops=[modify([brush(detail_m=.1)])]
            schema.validate(dict(project='p1',expected_revision=1,request_id='draw',operations=ops))
            c.edit(1,ops,dry_run=True,key='dry')
            assert cage(c)['vertices']==len(v)
            c.edit(1,ops)
            new=topology(c)
            assert len(new)>len(v) and all(a==b for a,b in zip(v,new) if a[1]>0)
            assert all(any(x*sign>0 and math.dist([x,y,z],[0,0,0])>1.01 for x,y,z in new) for sign in [1,-1])
            for rev,act in [(2,'undo'),(3,'redo')]:
                c.call('history',project='p1',expected_revision=rev,request_id=act,action=act)
                assert cage(c)['vertices']==len(v if act=='undo' else new)
            rev=4
            for name in ['clay','inflate','smooth','pinch','crease','flatten','grab','simplify']:
                extras={'delta_m':[.015,0,.01]} if name=='grab' else {'detail_m':.14} if name=='simplify' else {}
                op=modify([brush(name,strength=.21,**extras)])
                schema.validate(dict(project='p1',expected_revision=rev,request_id='demo',operations=[op]))
                c.edit(rev,[op]);rev+=1
            assert len(topology(c))<len(new)
            for i,step in enumerate([brush(radius_m=0),brush(detail_m=.001),brush(points_m=[[0,0,0]]*65),brush('grab'),brush('simplify'),brush('fake'),brush(strength=1.01),brush(points_m=[[50,1,0]])]):
                c.edit(rev,[cube,modify([step])],key='bad'+str(i),expect='INVALID_MODIFIER')
            assert c.call('status')['node_count']==1 and c.call('status')['revision']==rev
            c.call('export',project='p1',revision=rev,filename='Original.glb')
            project(c,'save_copy',rev,'Clay.vela')
            cp=project(c,'checkpoint',rev)['recovery']['filename']
            doc=json.loads((root/'Clay.vela').read_bytes());assert doc['schema']==8
            doc['schema']=7;(root/'Tampered.vela').write_text(json.dumps(doc))
        with Client(tmp) as c:
            project(c,'open',0,'Tampered.vela','INVALID_PROJECT')
            r=project(c,'open',0,'Clay.vela')['revision']
            c.call('export',project='p1',revision=r,filename='Replay.glb')
            assert (root/'Original.glb').read_bytes()==(root/'Replay.glb').read_bytes()
        with Client(tmp) as c:
            project(c,'open',0,cp)
            assert len(topology(c))<len(new)
        with Client(tmp) as c:
            c.edit(0,[cube,modify([dict(op='unwrap')])])
            c.edit(1,[modify([brush()])],expect='UV_CONFLICT')
        with Client(tmp) as c:
            c.edit(0,[cube,modify([dict(op='seams',edges=[[0,1]])])])
            c.edit(1,[modify([brush()])],expect='UV_CONFLICT')
        print('PASS nine brushes, local split and collapse, winding, mirror, dry-run, undo, atomic failures, UV guards, checkpoint, schema 8 and GLB replay')
if __name__=='__main__':run()
if __name__=='__main__':
    with TemporaryDirectory() as tmp,Client(tmp) as c:
        c.edit(0,[ball])
        for i in range(64):
            c.edit(i+1,[modify([brush(strength=.04,invert=i%2==1)])])
        c.edit(65,[modify([brush()])],key='full',expect='MODIFIER_LIMIT')
        assert c.call('status')['revision']==65
        c.edit(65,[modify([brush()],index=63,remove=1)],key='replace')
        project(c,'save_copy',66,'Long.vela')
        project(c,'open',66,'Long.vela')
        assert cage(c)['vertices']==266
        print('PASS 64 successive strokes, atomic stack limit, replacement and replay')
