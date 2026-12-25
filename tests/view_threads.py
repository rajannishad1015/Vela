import os
os.environ["LP_NUM_THREADS"]="4"
"""B07/B08 using MCP pipes including parsing the image response."""
from client import Client,BIN
from bench import measure,summary
import hashlib,json,platform,tempfile,shutil,base64
from pathlib import Path
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
scene=Path('examples/Courtyard.vela')
worker=BIN.with_name('vela-view'+BIN.suffix)
out=dict(host=platform.platform(),python=platform.python_version(),binary=digest(BIN),worker=digest(worker),fixture=digest(scene),lock=digest(Path('Cargo.lock')),power='unknown',shader_cache='default driver cache, not cleared or verified. First invocation reported separately.',texture_bytes=0,failures=0)
def peak(c):
    if platform.system()!='Linux':return None
    import psutil
    return [next(int(s.split()[1]) for s in Path('/proc',str(k),'status').read_text().splitlines() if s.startswith('VmHWM:')) for k in [c.p.pid]+[child.pid for child in psutil.Process(c.p.pid).children()]]
with tempfile.TemporaryDirectory() as tmp,Client(tmp) as c:
    shutil.copy(scene,tmp)
    c.call('project',action='open',project='p1',expected_revision=0,filename=scene.name)
    def snap(rev):
        args=dict(action='snapshot',project='p1',revision=rev,preset='studio',camera='n583')
        v=c.rpc('tools/call',dict(name='vela_preview',arguments=args))
        d=v['structuredContent']
        assert not v['isError'] and d['revision']==rev and (d['width'],d['height'])==(960,540),d
        b=base64.b64decode(v['content'][1]['data'],validate=True)
        assert b[:2]==b'\xff\xd8' and b[-2:]==b'\xff\xd9' and len(v['content'][1]['data'])<=262144
        return d,b
    launches=[]
    for i in range(31):
        c.call('preview',action='close')
        t,(d,b)=measure(snap,1)
        assert d['changed_nodes']==584
        launches.append(t)
    out['first_ms']=launches.pop(0)
    out['B08']=summary(launches)
    out['scene']=d
    samples=[];worker_samples=[]
    def step(i):
        c.edit(i+1,[dict(op='transform',id='n65',position_m=[.28*(-1)**i,.15,5.025])])
        return snap(i+2)
    for i in range(105):
        t,(d,image)=measure(step,i)
        assert d['sent_geometry']==0 and d['changed_nodes']==1 and b!=image
        b=image
        if i>=5:samples.append(t);worker_samples.append(d["worker_ms"])
    out["B07"]=summary(samples);out["worker_ms"]=summary(worker_samples)
    out['peak_KiB_core_then_worker']=peak(c)
Path('evidence/phase13/view-4threads-'+platform.system()+'.json').write_text(json.dumps(out,indent=2))
for k,v in out.items():print(k,{a:b for a,b in v.items() if a!='raw_ms'} if isinstance(v,dict) else v)
