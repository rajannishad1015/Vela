"""Phase 16 integration. Exercise real stdio, inspect connectivity and normal bytes."""
from detail import *
import zlib,random
auto=dict(op='retopology',target_faces=384)
quad=dict(op='quad_remesh',edge_m=.21)
opt=dict(op='optimize_mesh')
uv=dict(op='unwrap',padding=.11)
bake=dict(op='bake_normals',id='n1',resolution=128)
def export(c,r,name,node='n1',err=None):
    return c.call('export',project='p1',revision=r,format='normal',ids=[node],filename=name+'.png',expect=err)
def first_pixel(path):
    png=path.read_bytes();offset=8;buf=b''
    while offset<len(png):
        n=int.from_bytes(png[offset:offset+4],'big')
        if png[offset+4:offset+8]==b'IDAT':buf+=png[offset+8:offset+8+n]
        offset+=12+n
    return list(zlib.decompress(buf)[1:5])
def read(c):
    m=cage(c)
    f=[];v=[]
    for start in range(0,max(m['faces'],m['vertices']),32):
        p=m if not start else c.call('inspect',id='n1',fields=['cage'],cage_start=start)['nodes'][0]['cage']
        f.extend(p['polygons']);v.extend(p['vertices_m'])
    return f,v
def misses(faces):
    cache=[];miss=0
    for i in sum(faces,[]):
        if i in cache:cache.remove(i)
        else:miss+=1
        cache=([i]+cache)[:16]
    return miss
def run():
 with TemporaryDirectory() as tmp:
    root=Path(tmp)
    import re
    with Client(tmp) as c:
        demo=[json.loads(t) for t in re.findall(r'```json(.*?)```',Path('docs/RETOPO.md').read_text(),re.S)]
        c.call('edit',**demo[0])
        assert c.call('export',**demo[1])['width']==512
    for step in [auto,quad]:
        with Client(tmp) as c:
            ops=[dict(ball,segments=48,rings=24),modify([step,opt,uv]),bake]
            schema=Draft202012Validator(next(t['inputSchema'] for t in c.tools if t['name']=='vela_edit'))
            schema.validate(dict(project='p1',expected_revision=0,request_id='quad',operations=ops))
            c.edit(0,ops,dry_run=True,key='try')
            assert c.call('status')['node_count']==0
            c.edit(0,ops)
            f,v=read(c)
            assert 300<len(f)<500 and len(v)==len(f)+2
            assert all(len(set(q))==len(q)==4 for q in f)
            edges={(a,b) for q in f for a,b in zip(q,q[1:]+q[:1])}
            assert len(edges)==4*len(f) and all((b,a) in edges for a,b in edges)
            assert max(abs(math.dist(p,[0]*3)-1) for p in v)<.05
            c.edit(1,[modify([opt])],key='uv',expect='UV_CONFLICT')
            c.edit(1,[bake],key='again',expect='MAP_CONFLICT')
            c.edit(1,[dict(bake,replace=True,max_distance_m=1e-8)],key='far',expect='BAKE_MISS')
            if step==auto:
                export(c,1,'Before')
                c.edit(1,[dict(bake,replace=True,resolution=256)])
                assert export(c,2,'After')['width']==256
                for r,label,ref in [(2,'undo','Before'),(3,'redo','After')]:
                    c.call('history',project='p1',expected_revision=r,request_id=label,action=label)
                    export(c,r+1,label)
                    assert (root/(label+'.png')).read_bytes()==(root/(ref+'.png')).read_bytes()
                save(c,4,'Retopo')
                doc=json.loads((root/'Retopo.vela').read_text());assert doc['schema']==10
                doc['schema']=9;(root/'Old.vela').write_text(json.dumps(doc))
        print('PASS',step,len(f),'closed projected quads')
    with Client(tmp) as c:
        project(c,'open',0,'Old.vela','INVALID_PROJECT')
        project(c,'open',0,'Retopo.vela')
        c.call('export',project='p1',revision=4,filename='Reload.glb')
        assert (root/'Retopo.glb').read_bytes()==(root/'Reload.glb').read_bytes()
        export(c,4,'Reload')
        assert (root/'After.png').read_bytes()==(root/'Reload.png').read_bytes()
    with Client(tmp) as c:
        for i,step in enumerate([dict(auto,target_faces=2),dict(quad,edge_m=0)]):
            c.edit(0,[cube,modify([step])],key=str(i),expect='INVALID_MODIFIER')
        c.edit(0,[dict(op='plane',size_m=[1,1,1]),modify([auto])],key='open',expect='INVALID_MODIFIER')
        c.edit(0,[ball,modify([level(1),auto])],key='level',expect='MULTIRES_CONFLICT')
        c.edit(0,[ball,modify([mask('fill'),quad])],key='mask',expect='MASK_CONFLICT')
        c.edit(0,[ball,modify([auto]),bake],key='missing',expect='MISSING_UV')
        assert c.call('status')['node_count']==0
    with Client(tmp) as c:
        low=dict(op='mesh',vertices_m=[[0,0,0],[1,0,0],[1,1,0],[0,1,0]],indices=[0,1,2,0,2,3],uvs=[[0,0],[1,0],[1,1],[0,1]])
        high=dict(op='mesh',vertices_m=[[0,0,0],[1,0,.5],[1,1,.25],[0,1,-.25]],indices=low['indices'],position_m=[4,0,0])
        transfer=dict(bake,id='n2',source='n3',max_distance_m=.6)
        c.edit(0,[dict(op='material',color='#456789'),dict(low,material='n1',position_m=[4,0,0]),high,dict(low,material='n1')])
        c.edit(1,[dict(transfer,source='n2')],key='self',expect='INVALID_SOURCE')
        c.edit(1,[dict(transfer,resolution=42)],key='size',expect='INVALID_BAKE')
        c.edit(1,[transfer])
        export(c,2,'Slope','n2');export(c,2,'Other','n4','MISSING_TEXTURE')
        pix=first_pixel(root/'Slope.png')
        assert all(abs(a-b)<=1 for a,b in zip(pix,[72,155,239,255])),pix
        print('PASS transformed tangent +V slope',pix,'isolated material, rollback, schema 10 and exact reopen')
    with Client(tmp) as c:
        c.edit(0,[dict(low,uvs=[[0,0],[1,0],[1,1],[1,0]]),high,dict(bake,source='n2')],key='overlap',expect='UV_OVERLAP')
        assert c.call('status')['node_count']==0
        f=[];v=[]
        for y in range(10):
            for x in range(10):
                i=len(v);v.append([x,y,0])
                if x*y:f.extend([[i-11,i-10,i],[i-11,i,i-1]])
        random.Random(5).shuffle(f)
        c.edit(0,[dict(op='mesh',vertices_m=v,indices=sum(f,[])),modify([opt])])
        new,pts=read(c)
        assert sorted([[pts[i] for i in t] for t in new])==sorted([[v[i] for i in t] for t in f])
        assert misses(new)<misses(f)
        print('PASS identical oriented surface, LRU misses',misses(f),'to',misses(new))
if __name__=='__main__':run()
