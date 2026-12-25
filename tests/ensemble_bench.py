"""One atomic multi-rate sample over stdio and one independent GLB bake."""
from motion import *
from bench import measure, summary
from hashlib import sha256
def run():
 src=Path("examples/Relay.vela")
 with TemporaryDirectory() as tmp,Client(tmp) as c:
  shutil.copy(src,tmp)
  rev=project(c,'open',0,src.name)['revision']
  result=dict(binary=sha256(BIN.read_bytes()).hexdigest(),fixture=sha256(src.read_bytes()).hexdigest(),warmups=5)
  def step(f):
   return c.edit(rev,[dict(op="apply_frame",id=k,frame=1+f*rate/24) for k,rate in [('n1',24),('n24',24),('n25',30)]])
  def bake(f):
   name=f"sample{f}.glb"
   return c.call('export',project='p1',revision=rev,filename=name)
  for key,fn in [('commit',step),('bake',bake)]:
   times=[]
   for f in range(1,106):
    ms,reply=measure(fn,f)
    if fn==step:rev=history(c,reply['revision'])
    else:
     assert reply['animated']
     Path(tmp,reply['filename']).unlink()
    if f>5:times.append(ms)
   result[key]=s=summary(times)
   print(key,s['median_ms'],s['p95_ms'],s['max_ms'])
 Path('evidence/ensemble-Linux.json').write_text(json.dumps(result,indent=2))
if __name__=='__main__':run()
