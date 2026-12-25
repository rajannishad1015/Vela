"""Write a complete numbered sequence from the unbaked simulation recipe."""
import sys,shutil,tempfile,argparse
from pathlib import Path
def main():
 p=argparse.ArgumentParser()
 p.add_argument('binary');p.add_argument('scene',type=Path);p.add_argument('out',type=Path)
 p.add_argument('--camera',default='n41');p.add_argument('--frames',type=int,default=150)
 a=p.parse_args()
 if not 1<=a.frames<=300:p.error('use 1 to 300 frames')
 from client import Client
 with tempfile.TemporaryDirectory() as tmp, Client(tmp) as c:
  shutil.copy(a.scene,Path(tmp,'scene.vela'))
  rev=c.call('project',project='p1',expected_revision=0,action='open',filename='scene.vela')['revision']
  a.out.mkdir()
  for f in range(1,a.frames+1):
   name=f'frame-{f:05d}.png'
   report=c.call('preview',project='p1',revision=rev,action='snapshot',filename=name,camera=a.camera,preset='studio',physics_frame=f)
   assert report['simulation']['frame']==f
   shutil.move(Path(tmp,name),a.out/name)
   if f%30==0:print(report['simulation'],flush=True)
  assert c.call('status')['revision']==rev
if __name__=='__main__':main()
