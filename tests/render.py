"""Native worker acceptance. Pillow reads output pixels. Use --compute for GL 4.3."""
import os,sys,tempfile,subprocess,shutil,hashlib
from pathlib import Path
from PIL import Image,ImageChops,ImageStat
exe=Path(sys.argv[1] if len(sys.argv)>1 else 'target/release/vela-render').resolve()
def error(a,b):return sum(ImageStat.Stat(ImageChops.difference(a,b)).mean)/3
with tempfile.TemporaryDirectory(prefix='Vela Render ') as base:
 dest=Path(base)
 def frame(name,mode='cpu',samples=6,filter='clean',scene='Aurelia',width=128,fail=False,bounces=5):
  f=scene+'.vela'
  if not (dest/f).exists():shutil.copy(Path('examples',f),dest)
  args=[exe,base,f,name+'.png',mode,str(width),'76',str(samples),str(bounces),filter,'first','68']
  env=os.environ.copy()
  if mode!='gpu':env['SDL_VIDEODRIVER']='unavailable'
  p=subprocess.run(args,capture_output=True,text=True,env=env,timeout=150)
  if fail:
   assert p.returncode!=0,(p.stdout,p.stderr)
   return
  assert p.returncode==0,(p.stdout,p.stderr)
  if mode=='auto':assert 'switching to CPU' in p.stderr
  print(p.stdout.strip(),flush=True)
  im=Image.open(dest/(name+'.png')).convert('RGB')
  assert im.size==(width,76) and max(ImageStat.Stat(im).stddev)>10
  return im
 a=frame('cpu')
 assert error(a,frame('replay'))==0
 assert error(a,frame('fallback','auto'))==0
 frame('cpu',fail=True)
 assert error(a,Image.open(dest/'cpu.png'))==0
 frame('invalid',samples=0,fail=True)
 frame('huge',width=4100,fail=True)
 frame('../escape',fail=True)
 assert not (dest/'invalid.png').exists()
 assert error(a,frame('single',bounces=1))>2
 frame('cloth',scene='CascadeBaked',samples=2)
 frame('maps',scene='SurfaceBoard',samples=2)
 if '--compute' in sys.argv:
  for scene in ['Aurelia','SurfaceBoard']:
   x=frame('gl'+scene,'gpu',scene=scene)
   y=a if scene=='Aurelia' else frame('cpu'+scene,scene=scene)
   print('GL CPU mean absolute difference',scene,error(x,y),flush=True)
   assert error(x,y)<8
 if '--quality' in sys.argv:
  raw=frame('raw',filter='raw')
  ref=frame('reference',samples=96,filter='raw')
  print('6 spp vs 96 spp MAE raw and filtered',error(raw,ref),error(a,ref),flush=True)
  assert error(a,ref)<error(raw,ref)
 print('PASS native render, replay, fallback, budgets, protected output, bounces and mapped scene')
