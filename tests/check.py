from client import *
import tempfile,struct,os

def main(root):
    with Client(root) as c:
        print('OK handshake, discovery, status')
        c.p.stdin.write(b'{bad}\n');c.p.stdin.flush()
        assert json.loads(c.p.stdout.readline())['error']['code']==-32700
        c.p.stdin.write(b' '*4194305+b'\n');c.p.stdin.flush()
        assert json.loads(c.p.stdout.readline())['error']['code']==-32600
        assert c.rpc('ping',{})=={}
        print('OK malformed and oversize input recovery')
        axes=[dict(op='group',ref='axes',name='Axes',position_m=[0,0,0]),cube]
        for i,axis in enumerate('XYZ'):
            p=[0,0,0];s=[.08]*3;p[i]=i+1;s[i]=i+1
            axes.append(dict(op='box',name='Axis'+axis,position_m=p,size_m=s,parent='$axes',color=['#FF0000','#00FF00','#0000FF'][i]))
        axes.append(dict(op='instance',name='Linked',source='n2',position_m=[-2,0,0]))
        dry=c.edit(0,axes,dry_run=True)
        assert dry['revision']==0 and c.call('status')['node_count']==0
        r=c.edit(0,axes)
        assert r['revision']==1 and r['nodes']==6 and r['refs']=={'axes':'n1'}
        assert c.edit(0,axes)==r
        c.edit(0,[cube],expect='REQUEST_ID_REUSED')
        c.edit(0,[cube],'late','REVISION_CONFLICT')
        print('OK dry run, local references, exactly-once replay, stale revision and changed payload')
        before=c.call('inspect')['nodes']
        assert before[1]['resource']==before[5]['resource']
        assert before[1]['bounds_m']==[[-.5]*3,[.5]*3]
        op=dict(op='transform',id='n6',position_m=[-2,.3,0])
        c.edit(1,[op]+[dict(op='instance',source='n2')]*1022+[dict(op='box',size_m=[1,0,1])],expect='OUT_OF_RANGE')
        c.edit(1,[op]*1025,expect='BATCH_LIMIT')
        for invalid,code in [(dict(op='group',parent='n2'),'INVALID_PARENT'),(dict(op='instance',source='$later'),'UNKNOWN_REF'),(dict(cube,command='ls'),'UNKNOWN_FIELD'),(dict(cube,color='red'),'INVALID_COLOR')]:
            c.edit(1,[invalid],expect=code)
        assert c.call('inspect')['nodes']==before
        assert c.call('status')['revision']==1
        print('OK 1024-operation rollback, batch and argument limits')
        c.edit(1,[op])
        after=c.call('inspect')['nodes']
        assert after[:-1]==before[:-1] and after[-1]['world_m']==[-2,.3,0]
        assert c.call('inspect',limit=3)['next_after']=='n3'
        assert c.call('inspect',after='n3')['nodes']==after[3:]
        for rev,action,want in [(2,'undo',before),(3,'redo',after)]:
            c.call('history',project='p1',expected_revision=rev,request_id=action,action=action)
            assert c.call('inspect')['nodes']==want
        print('OK selected instance 30 cm edit, pagination, undo and redo')
        def export(file,err=None):return c.call('export',err,project='p1',revision=4,filename=file)
        for f in ['..\\escaped.glb','../escaped.glb','NUL.glb','x.obj','C:foo.glb','/tmp/ab.glb','a:b.glb','sub/a.glb']:
            export(f,'INVALID_PATH')
        export('axes.glb')
        b=(Path(root)/'axes.glb').read_bytes()
        export('axes.glb','OUTPUT_EXISTS')
        assert (Path(root)/'axes.glb').read_bytes()==b
        assert struct.unpack('<4sII',b[:12])==(b'glTF',2,len(b))
        doc=json.loads(b[20:20+struct.unpack('<I',b[12:16])[0]])
        assert doc['nodes'][0]['children']==[2,3,4]
        assert doc['nodes'][1]['mesh']==doc['nodes'][5]['mesh']
        assert doc['nodes'][5]['translation']==[-2,0,-.3]
        assert len(list(Path(root).iterdir()))==1
        print('OK exclusive GLB export, path restrictions, hierarchy and shared mesh')
        if os.getenv('VELA_FIXTURE'):
            with open(os.environ['VELA_FIXTURE'],'xb') as f:f.write(b)
    with Client(root) as c:
        c.edit(0,[cube]);r=c.edit(1,copies)
        assert r['nodes']==1001
        buf=[];kw={}
        while True:
            p=c.call('inspect',limit=100,**kw);buf.extend(p['nodes'])
            if p['next_after'] is None:break
            kw={'after':p['next_after']}
        assert len(buf)==1001 and len({x['id'] for x in buf})==1001
        assert {x['resource'] for x in buf}=={'g1'}
        print('OK 1000 unique linked placements share one geometry')
if __name__=='__main__':
    with tempfile.TemporaryDirectory() as root:main(root)
