"""Compare one committed pose against the pose plus a changed encoded preview."""
from motion import *
from bench import measure,summary
from hashlib import sha256
def main():
 src=Path('examples/Reach.vela')
 def digest(p):return sha256(p.read_bytes()).hexdigest()
 results=dict(binary=digest(BIN),worker=digest(BIN.with_name('vela-view'+BIN.suffix)),fixture=digest(src),warmups=5)
 for image in (False,True):
  with TemporaryDirectory() as tmp,Client(tmp) as c:
   shutil.copy(src,tmp)
   rev=project(c,'open',0,src.name)['revision']
   def snap():
    res=c.rpc('tools/call',dict(name='vela_preview',arguments=dict(action='snapshot',project='p1',revision=rev,camera='n12',preset='studio')))
    assert not res['isError'] and res['structuredContent']['width']==960
    return res['content'][1]['data']
   original=snap() if image else None
   def step(frame):
    nonlocal rev
    rev=c.edit(rev,[action('apply_frame',frame=frame)])['revision']
    if image:return snap()
   times=[]
   for i in range(105):
    ms,reply=measure(step,i+6)
    if image:assert reply!=original
    if i>=5:times.append(ms)
    rev=history(c,rev)
   if image:assert snap()==original
   results['preview' if image else 'commit']=s=summary(times)
   print('preview' if image else 'commit',s['median_ms'],s['p95_ms'],s['max_ms'])
 Path('evidence/animation-Linux.json').write_text(json.dumps(results,indent=2))
if __name__=='__main__':main()
