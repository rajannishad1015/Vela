"""MCP roundtrip on stacked paint and manual layout. Five warmups then 100 measured per workload."""
from modifiers import *
from bench import measure,summary
import hashlib,platform,shutil
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
result=dict(binary=digest(BIN),worker=digest(BIN.with_name('vela-view'+BIN.suffix)),fixture=digest(Path('examples/Reef.vela')),host=platform.platform(),warmups=5)
edges=[[i,i//4*4+(i+1)%4] for i in range(8)]+[[0,4]]
def sample(name,action):
    data=[measure(action,i)[0] for i in range(105)]
    timing=summary(data[5:])
    print(name,timing['median_ms'],timing['p95_ms'],flush=True)
    result[name]=timing
with TemporaryDirectory() as tmp,Client(tmp) as c:
    c.edit(0,[cube,modify([dict(op='seams',edges=edges),dict(op='unfold')])])
    sample('unfold_cube',lambda i:c.edit(i+1,[modify([dict(op='unfold',padding=.06+.01*(i%2))],index=1,remove=1)]))
    c.edit(106,[modify([dict(op='uv_edit',faces=[1],degrees=90)])])
    sample('uv_island',lambda i:c.edit(i+107,[modify([dict(op='uv_edit',faces=[1],degrees=90*(1+i%2))],index=2,remove=1)]))
    c.edit(212,[dict(op='paint_layer',action='add',id='n1',resolution=512),dict(op='paint_layer',action='add',id='n1')])
    sample('two_512',lambda i:c.edit(213+i,[dict(op='paint_texture',id='n1',radius_px=10,color=['#CC4400','#4455AA'][i%2],paths=[[[.08,.08],[.14,.18],[.25,.18]]])]))
with TemporaryDirectory() as tmp,Client(tmp) as c:
    shutil.copy('examples/Reef.vela',tmp)
    rev=project(c,'open',0,'Reef.vela')['revision']
    def stroke(i):
        c.edit(rev+i,[dict(op='paint_texture',id='n4',radius_px=10,color=['#FC1244','#22EE66'][i%2],paths=[[[.32,.36],[.49,.38],[.57,.34]]])])
    sample('reef_four_1024',stroke)
    rev+=105
    def view(n):
        r=c.rpc('tools/call',dict(name='vela_preview',arguments=dict(project='p1',action='snapshot',revision=n,camera='n13',preset='studio')))
        assert not r['isError']
        return r['structuredContent'],r['content'][1]['data']
    _,prev=view(rev)
    def frame(i):
        global prev
        stroke(i)
        d,img=view(rev+i+1)
        assert d['sent_geometry']==0 and d['sent_maps']==1 and img!=prev,d
        prev=img
        result['last']=d
    # End the previous series on the opposite color.
    c.edit(rev,[dict(op='paint_texture',id='n4',radius_px=10,color='#22EE66',paths=[[[.32,.36],[.49,.38],[.57,.34]]])])
    rev+=1
    _,prev=view(rev)
    sample('reef_four_1024_snapshot',frame)
Path('evidence/layers-Linux.json').write_text(json.dumps(result,indent=2))
