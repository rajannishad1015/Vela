"""Timed material edits and 960x540 snapshots on the packed villa."""
from client import Client, BIN
from bench import measure, summary
from pathlib import Path
import os,hashlib, json, platform, shutil, tempfile, base64

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

lighting=os.getenv('VELA_BENCH_LIGHT')=='1'
scene=Path('examples/Solstice.vela')
out=dict(host=platform.platform(),binary=digest(BIN),worker=digest(BIN.with_name('vela-view'+BIN.suffix)),
         fixture=digest(scene),lock=digest(Path('Cargo.lock')),failures=0,
         method='105 alternating cedar UV edits, first 5 discarded per series. Includes stdio and JPEG decoding from base64. Default shader cache.')
with tempfile.TemporaryDirectory() as tmp,Client(tmp) as c:
    shutil.copy(scene,tmp)
    rev=c.call('project',action='open',project='p1',expected_revision=0,filename=scene.name)['revision']
    assert rev==4
    def snap(r):
        args=dict(action='snapshot',project='p1',revision=r,camera='n583',preset='dusk')
        if lighting:args["lighting"]=dict(rotation_deg=-147,strength=.86,softness=1.25)
        res=c.rpc('tools/call',dict(name='vela_preview',arguments=args))
        d=res['structuredContent']
        assert not res['isError'] and d['revision']==r and (d['width'],d['height'])==(960,540),d
        return d,base64.b64decode(res['content'][1]['data'],validate=True)
    def step(r,preview):
        c.edit(r,[dict(op='set_material',id='n680',uv_offset=[.33 if r%2==0 else 0,0])])
        if preview:return snap(r+1)
    for key in ['edit_only','edit_and_snapshot']:
        samples=[]
        active=key=='edit_and_snapshot'
        if active:
            out['first_ms'],(first,last)=measure(snap,rev)
            out['initial']=first
            if lighting:assert first["lighting"]["hdr_uploaded"]
            assert first['sent_maps']==first['texture_uploads']==first['texture_count']==12,first
        for i in range(105):
            t,result=measure(step,rev,active)
            rev+=1
            if active:
                d,image=result
                assert d['sent_maps']==d['sent_geometry']==d['texture_uploads']==0 and d['changed_nodes']==1,d
                assert d['shadow_updates']==first['shadow_updates']
                if lighting:assert not d['lighting']['hdr_uploaded'] and d['sent_hdr_bytes']==0
                assert image!=last
                last=image
            if i>=5:samples.append(t)
        out[key]=summary(samples)
    out['warm']=d
    if platform.system()=='Linux':
        import psutil
        def peak(pid):
            rows=Path('/proc',str(pid),'status').read_text().splitlines()
            return next(int(s.split()[1]) for s in rows if s.startswith('VmHWM:'))
        out['peak_KiB_core_then_worker']=[peak(c.p.pid)]+[peak(p.pid) for p in psutil.Process(c.p.pid).children()]
Path('evidence/'+('lighting-' if lighting else 'surface-')+platform.system()+'.json').write_text(json.dumps(out,indent=2))
for k,v in out.items(): print(k,{a:b for a,b in v.items() if a!='raw_ms'} if isinstance(v,dict) else v)
