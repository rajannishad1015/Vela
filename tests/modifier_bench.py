"""Core MCP end-to-end on small editable parts, no workers."""
from modifiers import *
from bench import measure, summary
import platform, hashlib
result={'host':platform.platform(),'binary':hashlib.sha256(BIN.read_bytes()).hexdigest(),'warmups':5,'samples':100}
for name,init,op in [
 ('loop_cut',[dict(op='loop_cut',edge=[0,1])],lambda i:modify([dict(op='loop_cut',edge=[0,1],cuts=4,factor=.45+.1*(i%2))],index=0,remove=1)),
 ('knife',[dict(op='knife',face=1,**{'from':[4,5]},to=[7,6],factors=[.4,.6])],lambda i:modify([dict(op='knife',face=1,**{'from':[4,5]},to=[7,6],factors=[.4+.1*(i%2),.6])],index=0,remove=1)),
 ('snap',[dict(op='snap',vertices=[4,5,6,7],step_m=.1,axis='z')],lambda i:modify([dict(op='snap',vertices=[4,5,6,7],step_m=.1,axis='z',delta_m=[0,0,.1*(i%2)])],index=0,remove=1)),
 ('bevel',[dict(op='bevel',width_m=.1)],lambda i:modify([dict(op='bevel',width_m=.1+.01*(i%2))],index=0,remove=1)),
 ('twin_bore',bracket(),lambda i:modify([bore(-1.13,.42+.06*(i%2))],index=1,remove=1)),
 ('subdivision',[dict(op='bevel',width_m=.1),dict(op='subdivide',levels=3)],lambda i:modify([dict(op='bevel',width_m=.1+.02*(i%2))],index=0,remove=1))]:
    with TemporaryDirectory() as tmp,Client(tmp) as c:
        c.edit(0,[dict(cube,size_m=[4,2.5,.96]),modify(init)])
        samples=[]
        for i in range(105):
            elapsed,r=measure(c.edit,i+1,[op(i)])
            assert r['affected_count']==1
            if i>=5:samples.append(elapsed)
        result[name]=summary(samples)
        result[name]['triangles']=c.call('inspect',id='n1')['nodes'][0]['triangles']
        print(name,result[name]['p95_ms'],result[name]['triangles'])
Path('evidence/modifiers-Linux.json').write_text(json.dumps(result,indent=2))
