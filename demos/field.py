"""One seed and 1,000 linked copies. Optional --capture writes a 120-frame reveal."""
from build import *
out=root/'field-frames'
if '--capture' in sys.argv:out.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory() as td,Client(td) as c:
 p=(17,-22,17)
 r=c.edit(0,[dict(op='box',size_m=[.442,.442,1],name='Seed',color='#71F7C8',position_m=[0,0,-6]),dict(op='camera',position_m=p,rotation_deg=camera(p,[0,0,1],32),fov_deg=32),dict(op='light',position_m=[-7,-5,14],intensity=3300,color='#C4FFFF'),dict(op='light',position_m=[11,2,8],intensity=2500,color='#FF8244'),dict(op='box',size_m=[120,120,.32],position_m=[0,0,-.2],color='#142637')])['revision']
 copies=[]
 for col in range(40):
  for row in range(25):
   x=(col-19.5)*.51;y=(row-12)*.51
   h=.25+(1.1+cos(x*.53+y*.42))**2*.88+.72*(sin(x*.7-y*.6)+1)
   copies.append(dict(op='instance',source='n1',position_m=[x,y,h/2],scale=[1,1,h]))
 r=c.edit(r,copies)['revision']
 project(c,'save_copy',r,'Kilofield.vela')
 c.call('export',project='p1',revision=r,filename='Kilofield.glb')
 for ext in ['.glb','.vela']:shutil.copy(Path(td,'Kilofield'+ext),root)
 if '--capture' in sys.argv:
  for i in range(120):
   t=i/119;a=.2+.91*t
   p=(sin(a)*29,-cos(a)*29,16+cos(t*4)*3)
   batch=[dict(op='transform',id='n2',position_m=p,rotation_deg=camera(p,[0,0,1.8],32))]
   for j,op in enumerate(copies):
    x,y,z=op['position_m'];f=max(.1,min(1,(t*1.88-(x+10)*.039-y*.018)*3.8))
    h=z*f*f*(3-2*f)
    batch.append(dict(op='transform',id='n'+str(j+6),position_m=[x,y,h],scale=[1,1,2*h]))
   r=c.edit(r,batch)['revision']
   c.call('preview',action='snapshot',project='p1',revision=r,camera='n2',preset='dusk',filename='f.png')
   shutil.move(td+'/f.png',out/('K%03d.png'%i))
