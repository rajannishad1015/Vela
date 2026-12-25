"""B01–B05. Run from package root with the path to a release executable."""
from client import Client, BIN, cube, copies
import json,os,platform,time,math,statistics,tempfile,hashlib
from pathlib import Path

def memory(p):
    if os.name=='nt':
        import ctypes as c
        from ctypes import wintypes as w
        class Stats(c.Structure):
            _fields_=[('cb',w.DWORD),('faults',w.DWORD)]+[(k,c.c_size_t) for k in 'peak rss a b d e f g private sharedprivate shared'.split()]
        st=Stats();st.cb=c.sizeof(st)
        if not c.windll.psapi.GetProcessMemoryInfo(w.HANDLE(int(p._handle)),c.byref(st),st.cb):
            raise c.WinError()
        return dict(working_set=st.rss,private_bytes=st.private,private_working_set=st.sharedprivate or None)
    stats={a.split(':')[0]:int(a.split()[1])*1024 for a in Path(f'/proc/{p.pid}/smaps_rollup').read_text().splitlines()[1:]}
    return dict(private_resident=stats['Private_Clean']+stats['Private_Dirty'],rss=stats['Rss'])

def measure(fn,*args):
    t=time.perf_counter_ns()
    r=fn(*args)
    return (time.perf_counter_ns()-t)/1e6,r
def summary(times):
    return dict(n=len(times),median_ms=statistics.median(times),p95_ms=sorted(times)[math.ceil(.95*len(times))-1],max_ms=max(times),raw_ms=times)

def main(root):
    data={'host':platform.system()+' '+platform.release()+' '+platform.machine(),'cpus_visible':os.cpu_count(),'python':platform.python_version(),'binary_sha256':hashlib.sha256(BIN.read_bytes()).hexdigest(),'B01_bytes':BIN.stat().st_size}
    with Client(root) as idle:
        time.sleep(30)
        data['B02_bytes']=memory(idle.p)
    launches=[]
    for i in range(31):
        t,client=measure(Client,root)
        with client:
            launches.append(t)
    data['warmup_launch_ms']=launches.pop(0)
    data['B03']=summary(launches)
    edits=[]; batches=[]
    with Client(root) as c:
        c.edit(0,[cube])
        c.edit(1,copies[:999])
        for i in range(105):
            t,r=measure(c.edit,i+2,[dict(op='transform',id='n400',position_m=[10,1,(i%2)*.3])])
            assert r['nodes']==1000 and r['affected']==['n400']
            if i>=5:edits.append(t)
    for i in range(105):
        with Client(root) as c:
            c.edit(0,[cube])
            t,r=measure(c.edit,1,copies)
            assert r['nodes']==1001 and c.call('inspect',id='n1001')['nodes'][0]['resource']=='g1'
            if i>=5:batches.append(t)
    data['B04']=summary(edits);data['B05']=summary(batches)
    data['failures']=0
    data['method']='Local synchronous JSON including serialization, process pipes and reply decode. B03 through status including discovery, cache warm. B04 1000 nodes. B05 fresh pre-seeded process each time, spawn excluded. Assertions abort the run on failure.'
    Path('evidence').mkdir(exist_ok=True)
    Path('evidence/benchmark-'+platform.system()+'.json').write_text(json.dumps(data,indent=2))
    for k,v in data.items():print(k,{a:b for a,b in v.items() if a!='raw_ms'} if isinstance(v,dict) else v)
if __name__=='__main__':
    with tempfile.TemporaryDirectory() as root:main(root)
