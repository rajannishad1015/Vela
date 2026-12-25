"""Small-part MCP latency including request/response, without a viewer."""
from modifiers import *
from bench import measure, summary
import platform, hashlib
result={'host':platform.platform(),'binary':hashlib.sha256(BIN.read_bytes()).hexdigest(),'warmups':5,'samples':100}
for size in (0,512,1024):
    with TemporaryDirectory() as tmp,Client(tmp) as c:
        c.edit(0,[cube,modify([dict(op='unwrap')])])
        samples=[]
        for i in range(105):
            if size:
                op=dict(op='paint_texture',id='n1',radius_px=10,paths=[[[.08,.08],[.14,.18],[.25,.18]]],clip_islands=True,color=('#2D8580','#FFC38F')[i%2])
                if not i:op['resolution']=size
            else:op=modify([dict(op='unwrap',padding=.06+.01*(i%2))],index=0,remove=1)
            elapsed,r=measure(c.edit,i+1,[op])
            if i>=5:samples.append(elapsed)
        name='stroke_'+str(size) if size else 'unwrap_cube'
        result[name]=summary(samples)
        print(name,result[name]['median_ms'],result[name]['p95_ms'])
Path('evidence/paint-Linux.json').write_text(json.dumps(result,indent=2))
