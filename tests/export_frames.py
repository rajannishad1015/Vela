"""Export one .vela clip via a disposable MCP session. No scene is saved."""
import argparse,json,re,shutil,sys,tempfile
from pathlib import Path
p=argparse.ArgumentParser()
p.add_argument('binary',type=Path)
p.add_argument('project',type=Path)
p.add_argument('directory',type=Path,help='new directory for numbered PNG frames')
p.add_argument('--node',default='n1')
p.add_argument('--camera',default='n12')
p.add_argument('--preset',choices=['studio','clay','wire','dusk'],default='studio')
p.add_argument('--first',type=int,default=1)
p.add_argument('--last',type=int)
def export():
 a=p.parse_args()
 if a.node!="all" and not re.fullmatch(r'n[1-9][0-9]*',a.node):p.error('expected --node n<number>')
 sys.argv=[sys.argv[0],str(a.binary)]
 from client import Client
 with tempfile.TemporaryDirectory() as tmp,Client(tmp) as c:
  shutil.copyfile(a.project,Path(tmp)/'input.vela')
  rev=c.call('project',action='open',filename='input.vela',project='p1',expected_revision=0)['revision']
  if a.node=="all":
   clips={"n"+key:n["clip"] for key,n in json.loads(a.project.read_bytes())["nodes"].items() if n.get("clip") and n["clip"]["tracks"]}
   anim=next(iter(clips.values()),None)
   if anim:anim=dict(anim,end=round(max((v['end']-1)/v['fps'] for v in clips.values())*anim['fps'])+1)
  else:
   anim=c.call('inspect',id=a.node,fields=['animation'])['nodes'][0].get('animation')
   clips={a.node:anim}
  if not anim:p.error('selected node has no clip')
  last=anim['end'] if a.last is None else a.last
  if not 1<=a.first<=last<=anim['end'] or last-a.first>=600:p.error('choose 1 to 600 frames within the clip')
  a.directory.mkdir()
  for f in range(a.first,last+1):
   rev=c.edit(rev,[dict(op='apply_frame',id=k,frame=min(v['end'],1+(f-1)*v['fps']/anim['fps'])) for k,v in clips.items()])['revision']
   name=f'frame-{f:05d}.png'
   c.call('preview',project='p1',action='snapshot',revision=rev,camera=a.camera,preset=a.preset,filename=name)
   with (a.directory/name).open('xb') as dest, (Path(tmp)/name).open('rb') as src:shutil.copyfileobj(src,dest)
   (Path(tmp)/name).unlink()
  print('Exported',last-a.first+1,'frames at',anim['fps'],'fps')
if __name__=='__main__':export()
