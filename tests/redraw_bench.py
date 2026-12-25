"""ABBA comparison on Courtyard. Optional second executable is the original build."""
from client import Client,BIN
from bench import measure,summary
from pathlib import Path
import client,sys,os,base64,tempfile,shutil,hashlib,json,platform
def digest(path):return hashlib.sha256(path.read_bytes()).hexdigest()
original=Path(sys.argv[2]).resolve() if len(sys.argv)>2 else BIN
scene=Path('examples/Courtyard.vela')
def run(updated):
    exe=BIN if updated else original
    client.BIN=exe
    if updated:os.environ.pop('VELA_FULL_REDRAW',None)
    else:os.environ['VELA_FULL_REDRAW']='1'
    with tempfile.TemporaryDirectory() as tmp,Client(tmp) as c:
        shutil.copy(scene,tmp)
        rev=c.call('project',action='open',project='p1',expected_revision=0,filename=scene.name)['revision']
        def snap(n):
            r=c.rpc('tools/call',dict(name='vela_preview',arguments=dict(project='p1',revision=n,action='snapshot',preset='studio',camera='n583')))
            d=r['structuredContent']
            assert not r['isError'] and d['revision']==n and (d['width'],d['height'])==(960,540)
            return d,base64.b64decode(r['content'][1]['data'],validate=True)
        def step(i):
            c.edit(rev+i,[dict(op='transform',id='n65',position_m=[.28*(-1)**i,.15,5.025])])
            return snap(rev+i+1)
        _,prev=snap(rev)
        times=[];worker=[];pixels=[];frames=hashlib.sha256()
        for i in range(105):
            t,(d,image)=measure(step,i)
            assert d['sent_geometry']==0 and d['changed_nodes']==1 and image!=prev
            frames.update(image);prev=image
            if i>=5:
                times.append(t);worker.append(d['worker_ms']);pixels.append(d.get('redraw_pixels',960*540))
        assert all(0<p<960*540 if updated else p==960*540 for p in pixels)
        r=dict(incremental=updated,binary=digest(exe),worker=digest(exe.with_name('vela-view'+exe.suffix)),frames=frames.hexdigest(),renderer=d['renderer'],timing=summary(times),worker_ms=summary(worker),pixels=sorted(set(pixels)))
        print(updated,r['timing']['median_ms'],r['timing']['p95_ms'],r['pixels'],flush=True)
        return r
runs=[run(x) for x in [False,True,True,False]]
assert len(set(r['frames'] for r in runs))==1
out=dict(host=platform.platform(),fixture=digest(scene),warmups=5,runs=runs)
for label,flag in [('before',False),('after',True)]:
    m=summary([v for r in runs if r['incremental']==flag for v in r['timing']['raw_ms']])
    out[label]={k:v for k,v in m.items() if k!='raw_ms'}
    print(label,out[label],flush=True)
path=Path('evidence/phase13_1/paired.json')
path.parent.mkdir(exist_ok=True)
path.write_text(json.dumps(out,indent=2))
