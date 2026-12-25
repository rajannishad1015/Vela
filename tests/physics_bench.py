"""Report sequential solver and geometry timings separately from MCP viewport readback."""
from cascade import *
from bench import measure,summary
import hashlib,subprocess
def bench():
 src=Path('examples/Cascade.vela')
 def digest(f):return hashlib.sha256(f.read_bytes()).hexdigest()
 exe=BIN.parent/'examples'/('physics_step'+BIN.suffix)
 samples=json.loads(subprocess.check_output([exe]))
 data=dict(binary=digest(BIN),worker=digest(BIN.with_name('vela-view'+BIN.suffix)),fixture=digest(src),solver=summary(samples['solver_ms']),geometry=summary(samples['geometry_ms']),warmups=5,last=samples['last'])
 with TemporaryDirectory() as tmp,Client(tmp) as c:
  shutil.copy(src,tmp)
  r=project(c,'open',0,src.name)['revision']
  def render(f):
   result=c.rpc('tools/call',dict(name='vela_preview',arguments=dict(action='snapshot',project='p1',revision=r,camera='n41',preset='studio',physics_frame=f)))
   assert not result['isError'] and result['structuredContent']['simulation']['frame']==f
   return result['content'][1]['data']
  times=[];prev=render(1)
  for i in range(2,107):
   ms,image=measure(render,i)
   assert prev!=image
   prev=image
   if i>6:times.append(ms)
  assert c.call('status')['revision']==r
  data['preview']=summary(times)
 for k in ['solver','geometry','preview']:
  a=data[k]
  print(k,a['n'],a['median_ms'],a['p95_ms'],a['max_ms'])
 Path('evidence/physics-Linux.json').write_text(json.dumps(data,indent=2))
if __name__=='__main__':bench()
