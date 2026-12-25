"""Measure the standalone renderer with graphics initialization disabled."""
import json,resource,sys,subprocess,os,hashlib,shutil,tempfile,time,platform
from pathlib import Path
exe=Path(sys.argv[1] if len(sys.argv)>1 else 'target/release/vela-render').resolve()
fixture=Path('examples/Aurelia.vela')
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
data=dict(binary=sha(exe),scene=sha(fixture),system=platform.platform(),cpu=os.cpu_count(),runs=[])
with tempfile.TemporaryDirectory() as tmp:
 shutil.copy(fixture,tmp)
 for i in range(3):
  name=f'run{i}.png'
  start=time.perf_counter()
  run=subprocess.run([exe,tmp,fixture.name,name,'cpu','480','288','6','4','clean','first','68'],env=dict(os.environ,SDL_VIDEODRIVER='unavailable'),capture_output=True,text=True,check=True)
  data['runs'].append(dict(seconds=time.perf_counter()-start,sha256=sha(Path(tmp,name)),report=run.stdout.strip()))
 assert len({r['sha256'] for r in data['runs']})==1
data['max_rss_KiB']=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
print(json.dumps(data,indent=2))
