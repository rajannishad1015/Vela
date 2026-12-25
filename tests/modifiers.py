"""Phase 9 through normal MCP stdio. No JS runtime or worker required for editing."""
from client import Client,BIN,cube
from phase2 import project
from pathlib import Path
from jsonschema import Draft202012Validator
from tempfile import TemporaryDirectory
import json,math,os
def modify(steps,id='n1',**kw):return dict(op='modify_mesh',id=id,steps=steps,**kw)
def bore(x,r=.48):
    return dict(op='boolean',mode='difference',tool=dict(type='cylinder',center_m=[x,0,0],radius_m=r,height_m=2,segments=32))
def bracket():return [dict(op='bevel',width_m=.14),bore(-1.13),bore(1.13),dict(op='optimize')]
def cage(c,id='n1'):
    return c.call('inspect',id=id,cage_start=0,fields=['cage','stack'])['nodes'][0]['cage']
def volume(c):
    m=cage(c);v=m['vertices_m'];faces=m['polygons']
    assert len(v)==m['vertices'] and len(faces)==m['faces']
    total=0;edges=set()
    for f in faces:
        for a,b in zip(f,f[1:]+f[:1]):
            assert (a,b) not in edges
            edges.add((a,b))
        for i in range(1,len(f)-1):
            a,b,d=[v[x] for x in (f[0],f[i],f[i+1])]
            total+=sum(a[j]*(b[(j+1)%3]*d[(j+2)%3]-d[(j+1)%3]*b[(j+2)%3]) for j in range(3))/6
    assert all((b,a) in edges for a,b in edges)
    return total
def test(tmp):
    root=Path(tmp)
    with Client(tmp) as c:
        seed=[dict(cube,size_m=[4,2.5,.96],ref='body'),dict(op='instance',source='$body',position_m=[5,0,0]),dict(op='instance',source='$body',position_m=[10,0,0]),dict(op='make_unique',id='n3')]
        c.edit(0,seed)
        before=c.call('inspect')['nodes']
        ops=[modify(bracket())]
        validator=Draft202012Validator(next(t['inputSchema'] for t in c.tools if t['name']=='vela_edit'))
        validator.validate(dict(project='p1',expected_revision=1,request_id='a',operations=ops))
        assert c.edit(1,ops,key='test',dry_run=True)['affected_count']==2
        assert before==c.call('inspect')['nodes']
        c.edit(1,[*ops,dict(op='rename',id='n999',name='oops')],key='bad',expect='UNKNOWN_ID')
        assert before==c.call('inspect')['nodes']
        c.edit(1,ops)
        after=c.call('inspect')['nodes']
        assert after[0]['resource']==after[1]['resource'] and after[2]==before[2]
        assert after[0]['modifiers']['steps']==4
        assert c.call('inspect',id='n1',fields=['stack'])['nodes'][0]['stack'][1]['tool']['radius_m']==.48
        assert cage(c)['faces']>100
        for rev,act,expected in [(2,'undo',before),(3,'redo',after)]:
            c.call('history',project='p1',expected_revision=rev,request_id=act,action=act)
            assert c.call('inspect')['nodes']==expected
        c.edit(4,[modify([bore(-1.13,.34)],index=1,remove=1)])
        if os.getenv('VELA_TEST_PREVIEW'):
            def shot(i):
                return c.call('preview',action='snapshot',camera='iso',preset='studio',project='p1',revision=i,filename=f'p{i}.png')
            shot(5)
            c.edit(5,[modify([bore(-1.13,.43)],index=1,remove=1)])
            assert shot(6)['sent_geometry']==1
            c.call('history',project='p1',expected_revision=6,request_id='u2',action='undo')
            shot(7)
            assert (root/'p5.png').read_bytes()==(root/'p7.png').read_bytes()!=(root/'p6.png').read_bytes()
        rev=c.call('status')['revision']
        project(c,'save_copy',rev,'Test.vela')
        snap=project(c,'checkpoint',rev)['recovery']['filename']
        assert json.loads((root/snap).read_bytes())['schema']==4
        c.call('export',project='p1',revision=rev,filename='A.glb')
        doc=json.loads((root/'Test.vela').read_bytes());assert doc['schema']==4
        g=next(g for g in doc['geometry'].values() if 'recipe' in g)
        assert not g['vertices'] and not g['indices']
        g['recipe']['base']['f'][0][0]=10000
        (root/'Invalid.vela').write_text(json.dumps(doc))
    with Client(tmp) as c:
        project(c,'open',0,'Test.vela')
        c.call('export',project='p1',revision=rev,filename='B.glb')
        assert (root/'A.glb').read_bytes()==(root/'B.glb').read_bytes()
        project(c,'open',rev,'Invalid.vela','INVALID_MODIFIER')
        c.edit(rev,[modify([bore(1.13,.35)],index=2,remove=1)])
    print('PASS atomic batch, linkage, undo, redo, checkpoint, restart, exact GLB and invalid file')
    for mode,want in [('union',12),('intersection',4),('difference',4)]:
        with Client(tmp) as c:
            c.edit(0,[dict(cube,size_m=[2]*3),modify([dict(op='boolean',mode=mode,tool=dict(type='box',size_m=[2]*3,center_m=[1,0,0]))])])
            assert abs(volume(c)-want)<1e-6
    print('PASS closed edges, analytic volumes for all three Boolean modes')
    with Client(tmp) as c:
        c.edit(0,[dict(cube,size_m=[2]*3),modify([dict(op='inset',face=1,factor=.5),dict(op='extrude',face=1,distance_m=.5)])])
        assert abs(volume(c)-8.5)<1e-6
        c.edit(1,[modify([dict(op='subdivide',levels=2)])])
        assert cage(c)['faces']==224
        c.edit(2,[modify([dict(op='subdivide',levels=5)])],expect='MODIFIER_LIMIT')
    with Client(tmp) as c:
        c.edit(0,[cube,modify([dict(op='triangulate'),dict(op='quads'),dict(op='optimize')])])
        assert cage(c)['faces']==6 and abs(volume(c)-1)<1e-6
        c.edit(1,[modify([dict(op='bevel',width_m=4)])],expect='INVALID_MODIFIER')
        c.edit(1,[modify([dict(op='delete',face=0)])])
        assert cage(c)['faces']==5
    with Client(tmp) as c:
        c.edit(0,[dict(op='mesh',vertices_m=[[0,0,0],[1,0,0],[0,1,0]],indices=[0,1,2],uvs=[[0,0],[1,0],[0,1]]),modify([dict(op='move',vertices=[2],delta_m=[0,0,.1])])])
        c.edit(1,[modify([dict(op='subdivide')])],expect='UV_CONFLICT')
        c.edit(1,[modify([dict(op='subdivide')],reproject=True)])
        assert cage(c)['faces']==3
    print('PASS face, vertex, open boundary, explicit UV guard, bevel and subdivision limits')
if __name__=='__main__':
    with TemporaryDirectory() as tmp:test(tmp)
