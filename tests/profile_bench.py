"""Modeling and finish edits on the 685-node Veranda example without rendering."""
from client import Client,BIN
from bench import summary,measure
import tempfile, shutil, json, hashlib, platform
from pathlib import Path
with tempfile.TemporaryDirectory() as tmp, Client(tmp) as c:
    scene=Path('examples/Veranda.vela')
    shutil.copy(scene,tmp)
    status=c.call('project',project='p1',expected_revision=0,filename=scene.name,action='open')
    base=status['revision']
    data=dict(host=platform.platform(),nodes=status['node_count'],binary=hashlib.sha256(BIN.read_bytes()).hexdigest(),
              fixture=hashlib.sha256(scene.read_bytes()).hexdigest())
    for name,limit,operation in [
        ('screen',5,lambda i:dict(op='set_profile',id='n682',count=24,outline_m=[[3.23,-.17],[3.27,-.17],[3.29,.04],[3.25,.04]],step_m=[.072,0,0],height_m=2.93-.02*(i%2))),
        ('finish',1,lambda i:dict(op='set_material',id='n680',roughness=.4+.3*(i%2)))]:
        samples=[]
        for i in range(105):
            elapsed,r=measure(c.edit,base,[operation(i)])
            assert r['affected_count']==1
            base+=1
            if i>=5:samples.append(elapsed)
        data[name]=summary(samples)|dict(target_p95_ms=limit)
        print(name,round(data[name]['median_ms'],4),round(data[name]['p95_ms'],4))
    assert not c.call('status')['preview_module']['running']
    Path('evidence/profile-Linux.json').write_text(json.dumps(data,indent=2))
