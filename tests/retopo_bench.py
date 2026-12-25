"""Release stdio. Restore the same high surface or low UV cage outside timing."""
from retopo import *
from bench import measure,summary,memory
from hashlib import sha256
import platform
def digest(p):return sha256(p.read_bytes()).hexdigest()
fixture=Path('examples/SolisHigh.vela')
def run():
    report=dict(binary=digest(BIN),worker=digest(BIN.with_name('vela-view'+BIN.suffix)),fixture=digest(fixture),host=platform.platform(),warmups=5)
    with TemporaryDirectory() as tmp,Client(tmp) as c:
        shutil.copy(fixture,tmp)
        rev=project(c,'open',0,fixture.name)['revision']
        m=cage(c);report['triangles']=m['faces']
        assert m['faces']==36480
        steps=[dict(auto,target_faces=768),opt,uv]
        for name,ops in [('optimize',[modify([opt])]),('auto',[modify(steps[:1])]),('quad',[modify([dict(quad,edge_m=.16)])]),('combined',[modify(steps),dict(bake,resolution=512)]),('bake',[dict(bake,resolution=512)])]:
            if name=='bake':rev=c.edit(rev,[modify(steps)])['revision']
            times=[]
            for i in range(105):
                t,r=measure(c.edit,rev,ops)
                rev=r['revision']
                if i>=5:times.append(t)
                if i==0:faces=cage(c)['faces']
                rev=c.call('history',project='p1',expected_revision=rev,request_id='undo'+str(rev),action='undo')['revision']
            assert cage(c)['faces']==(742 if name=='bake' else 36480)
            report[name]=dict(summary(times),result_faces=faces)
            print(name,faces,report[name]['median_ms'],report[name]['p95_ms'],flush=True)
        report['core_after']=memory(c.p)
        Path('evidence/retopo-Linux.json').write_text(json.dumps(report,indent=2))
if __name__=='__main__':run()
