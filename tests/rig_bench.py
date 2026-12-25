"""Benchmark automatic binding, a weight stroke and IK via released stdio."""
from rig import *
from bench import measure,summary,memory
from hashlib import sha256
import platform
def digest(p):return sha256(p.read_bytes()).hexdigest()
fixture=Path('examples/Atlas.vela')
def run():
    results=dict(binary=digest(BIN),worker=digest(BIN.with_name('vela-view'+BIN.suffix)),fixture=digest(fixture),host=platform.platform(),warmups=5)
    with TemporaryDirectory() as tmp,Client(tmp) as c:
        shutil.copy(fixture,tmp)
        rev=project(c,'open',0,fixture.name)['revision']
        orig=inspect(c)
        assert orig['vertices']==3424
        def snap():
            r=c.rpc('tools/call',dict(name='vela_preview',arguments=dict(action='snapshot',project='p1',revision=rev,camera='n12',preset='studio')))
            assert not r['isError'] and r['structuredContent']['width']==960
            return r['content'][1]['data']
        def workload(name,ops,preview=False):
            nonlocal rev
            times=[]
            if preview:previous=snap()
            for i in range(105):
                def edit():
                    nonlocal rev
                    rev=c.edit(rev,ops(i))['revision']
                    if preview:assert snap()!=previous
                t,_=measure(edit)
                if i>=5:times.append(t)
                rev=history(c,rev)
                if preview:assert snap()==previous
            r=summary(times)
            results[name]=r
            print(name,r['median_ms'],r['p95_ms'],r['max_ms'],flush=True)
        move=lambda i:[dict(goal,target_m=[.8+i*.001,0,1.78])]
        workload('weights',lambda i:[action('auto_weights',smooth=2)])
        workload('paint',lambda i:[action('weight_paint',bone=1,weight=.45+i*.001,vertices=list(range(128)))])
        workload('pose',lambda i:[rotate(2,15+i*.1)])
        workload('ik',move)
        assert inspect(c)==orig
        results['core_after']=memory(c.p)
        if platform.system()=='Linux':
            results['core_peak_KiB']=int(next(l.split()[1] for l in Path(f'/proc/{c.p.pid}/status').read_text().splitlines() if l.startswith('VmHWM:')))
        workload('ik_image',move,True)
        assert inspect(c)==orig
    Path('evidence/rig-Linux.json').write_text(json.dumps(results,indent=2))
if __name__=='__main__':run()
