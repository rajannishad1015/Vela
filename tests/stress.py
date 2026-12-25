"""Phase 2 B06 / B09. Run from the project root with a release binary."""
import tempfile,statistics,time,hashlib,os,platform,json
from bench import memory,measure,summary
from client import Client, BIN, cube, copies
from pathlib import Path
def main(root):
    path=Path(root)
    result={'binary_sha256':hashlib.sha256(BIN.read_bytes()).hexdigest()}
    with Client(path) as c:
        c.edit(0,[cube]);c.edit(1,copies[:999])
        def move(i):
            return c.edit(i+2,[dict(op='transform',id='n500',position_m=[0,.3*(i%2),0])])
        for i in range(100):move(i)
        assert c.call('status')['history_depth']==64
        start=memory(c.p)
        for i in range(100,10100):move(i)
        end=memory(c.p)
        key='private_bytes' if os.name=='nt' else 'private_resident'
        result['B09']={'start':start,'end':end,'delta_bytes':end[key]-start[key],'status':c.call('status')}
        print('B09 delta bytes',result['B09']['delta_bytes'],flush=True)
    with Client(path) as c:
        ops=[]
        for j,(s,r) in enumerate([(125,101),(100,126),(250,51),(50,251)]):
            ops.extend([dict(op='material',name='finish'+str(j),ref='a'+str(j),metallic=j/4,roughness=.3,color=['#337791','#B77844','#9087AA','#ADADAD'][j]),dict(op='sphere',material='$a'+str(j),radius_m=1,position_m=[j*3,0,1],segments=s,rings=r)])
        c.edit(0,ops)
        times=[]
        for i in range(105):
            f='round'+str(i)+'.glb'
            t,r=measure(lambda:c.call('export',project='p1',revision=1,filename=f))
            assert r['triangles']==100000 and (path/f).stat().st_size==r['bytes']
            if i>=5:times.append(t)
            if i==104 and os.getenv('STRESS_GLB'):
                with open(os.environ['STRESS_GLB'],'xb') as dst:dst.write((path/f).read_bytes())
            (path/f).unlink()
        result['B06']=dict(**summary(times),output=r)
        print('B06 p95 ms',result['B06']['p95_ms'],'bytes',r['bytes'])
    result['failures']=0
    Path('evidence/stress-'+platform.system()+'.json').write_text(json.dumps(result,indent=2))
if __name__=='__main__':
    with tempfile.TemporaryDirectory() as root:main(root)
