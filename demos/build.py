"""Run from the source root with the Vela release binary as the first argument."""
from pathlib import Path
from math import *
import sys,random,tempfile,shutil
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/'tests'))
from phase2 import Client,project
root=Path(__file__).resolve().parent
ops=[]
def obj(kind,name,p,c,rot=(0,0,0),**kw):
 ops.append(dict(op=kind,name=name,position_m=p,rotation_deg=rot,color='#'+c,**kw))
def box(n,p,s,c,r=(0,0,0)):obj('box',n,p,c,r,size_m=s)
def cyl(n,p,r,h,c,rot=(0,0,0),segs=24):obj('cylinder',n,p,c,rot,radius_m=r,height_m=h,segments=segs)
def ball(n,p,r,c,scale=(1,1,1)):obj('sphere',n,p,c,radius_m=r,segments=18,rings=12,scale=scale)
def camera(p,to,fov):
 x,y,z=[a-b for a,b in zip(p,to)]
 return [degrees(atan2(hypot(x,y),z)),0,degrees(atan2(x,-y))]
def save(name,p,to,fov):
 obj('camera','Lens',p,'FFFFFF',camera(p,to,fov),fov_deg=fov)
 ops[-1].pop("color")
 with tempfile.TemporaryDirectory() as td,Client(td) as c:
  for i in range(0,len(ops),700):rev=c.edit(i//700,ops[i:i+700])['revision']
  project(c,'save_copy',rev,name+'.vela')
  c.call('export',project='p1',revision=rev,filename=name+'.glb')
  for ext in ['.vela','.glb']:shutil.copy(Path(td,name+ext),root)
  print(name,len(ops))
 ops.clear()
def tide():
 white='FFF1D8';stone='D5BFA0';wood='AC5A34';ink='18313A';sea='338A9A';rust='F15B30'
 box('Bay',(0,0,-1.18),(200,200,.3),sea)
 box('Plinth',(0,0,-.56),(21,16,1.02),stone)
 box('Deck',(0,0,-.08),(21.2,16.2,.16),white)
 box('Infinity pool',(.1,-5.27,.024),(13.6,4.9,.05),'16B8C6')
 for i in range(7):box('Underwater tread',(-6.56+i*.37,-5.25,.055),(.34,4.8,.022),['B6E7DC','82DFD7','66D7D6','41CED1','2AC6CA','20BEC8','1AB9C5'][i])
 for j,(x,w,front) in enumerate([(0,16,-1.8),(-.72,14.4,-1.2),(-2.2,10,.35)]):
  z=j*3.12
  box('Glazing',(x,(front+6)/2,z+1.5),(w,6-front,3),ink)
  for k in range(round(w)+1):
   xx=x-w/2+k*w/round(w)
   box('Mullion',(xx,front-.04,z+1.5),(.062,.135,2.99),'AD9170')
   if k%5 in [0,1]:box('Curtain',(xx+.44,front-.02,z+1.5),(.8,.04,2.88),'B58966')
  for k in range(22):
   box('Cedar screen',(x+w/2+.08,front+.23*k,z+1.52),(.26,.088,3.02),wood)
  for k in range(18):box('Fin',(x-w/2+.16*k,front-.19,z+1.52),(.082,.39,3.03),wood)
  box('Cantilever',(x,2,z+2.98),(w+1.4,9.1-j*.49,.34),white)
  box('Soffit',(x,2,z+2.79),(w+1.23,8.94-j*.49,.065),wood)
  box('Parapet',(x,2,z+3.19),(w+1.4,9.1-j*.49,.11),white)
  for k in [-1,1]:box('Pier',(x+k*(w/2+.38),1.1,z+1.43),(.38,6.4,2.86),white)
  if j:
   for h in [.45,.84]:box('Handrail',(x,-2.4+.23*(j-1),z+h),(w+.8,.045,.048),ink)
   for k in range(12):box('Post',(x-w/2+k*w/11,-2.4+.23*(j-1),z+.45),(.032,.032,.8),ink)
 for k in range(26):box('Pergola',(-3.1+.21*k,2,9.66),(.088,5,.38),wood)
 for x in [7.67,9.05,-8.8]:
  for h,r in [(.21,0),(.55,28)]:
   box('Cushion',(x,-5.3+(h>.3)*.94,h),(.95,2.1 if h<.3 else .91,.21),white,(r,0,0))
  box('Daybed',(x,-5.28,.1),(1.03,2.35,.17),wood)
 for x,y in [(8.43,-3.68),(-8.65,-3.6)]:
  cyl('Pole',(x,y,1.2),.04,2.4,wood)
  for k in range(16):
   def pt(i):return [1.4*cos(i*pi/8),1.4*sin(i*pi/8),-.37]
   obj('mesh','Canopy',(x,y,2.6),rust if k%2 else white,vertices_m=[[0,0,0],pt(k),pt(k+1)],indices=[0,1,2])
 for x,y,h in [(-9.4,1,7.4),(-8.8,4,9),(9.55,.2,5.8),(9.27,4,7.6),(-9,-6.9,3.7)]:
  cyl('Trunk',(x,y,h*.5),.13,h,'78503B')
  for k in range(11):
   a=k*137.5
   v=[];idx=[]
   for j in range(9):
    t=j/8;w=.32*sin(pi*t)+.013;z=sin(t*pi)*.59-t*t*.53+.32*(k%3)*t
    v.extend([[t*(1.75+.19*(k%4)),q*w,z-abs(q)*.14] for q in [-1,0,1]])
    if j:
     for i in [3*j-3,3*j-2]:idx.extend([i,i+3,i+1,i+1,i+3,i+4])
   obj('mesh','Frond',(x,y,h),['27664D','477C42','73904B'][k%3],(0,0,a),vertices_m=v,indices=idx)
 for p,c,intensity in [((-8,-9,17),'FFF0D1',4800),((10,-7,6),'C1EAFF',1800),((0,6,15),'FFBA77',2900)]:obj('light','Daylight',p,c,intensity=intensity)
 save('Tide',(14,-29,14),(0,0,3.3),36)
if __name__=='__main__':tide()

def flight():
 random.seed(13)
 def poly(n,c,v,idx):
  obj('mesh',n,[0,0,0],c,vertices_m=v,indices=idx)
 def fin(n,c,v):
  poly(n,c,v,[0,1,2,0,2,3])
 red='FF4623';ivory='FFF3D5';dark='18304D';amber='FFB21B'
 for side in [-1,1]:
  def wing(c,vs):fin('Jet',c,[[side*x,y,z] for x,y,z in vs])
  wing(ivory,[(.14,1.02,0),(2.24,-1.04,.1),(2.13,-1.48,.1),(.16,-.73,.02)])
  wing(red,[(1.58,-.355,.096),(2.24,-1.04,.12),(2.13,-1.48,.12),(1.51,-1.24,.1)])
  wing(red,[(.24,.53,.035),(1.42,-1.18,.106),(1.12,-1.09,.1),(.22,-.21,.06)])
  wing(dark,[(.46,-.36,.055),(.66,-1.45,.78),(.71,-1.78,.8),(.48,-1.27,.04)])
  wing(amber,[(.63,-1.27,.66),(.666,-1.45,.8),(.716,-1.78,.81),(.687,-1.68,.68)])
  cyl('Jet',(side*.41,-.63,0),.2,1.62,red,(90,0,0),10)
  cyl('Jet',(side*.41,-1.41,0),.174,.26,dark,(90,0,0),10)
  cyl('Jet',(side*.41,-1.55,0),.134,.04,'82FFFD',(90,0,0),10)
  wing('52EFFE',[(.32,-1.57,0),(.51,-1.57,0),(.44,-3.7,0),(.4,-3.7,0)])
 ball('Jet',(0,.47,.07),.39,ivory,(1,4.5,.73))
 ball('Jet',(0,.33,.26),.318,'14334E',(.9,2.53,.86))
 for i in range(10):
  y=15+18*i
  lane=[0,-1,1,0,1,-1,0,1,0,-1][i]
  for j in range(24):
   a=(j+.5)*tau/24
   box('Gate '+str(i),(lane*4+2.85*sin(a),y,2.85*cos(a)),(.762,.52,.31),ivory if j%6==0 else 'FF7418',(0,degrees(a),0))
  for sign in (-1,1):
   x=sign*(10+random.random()*2)
   box('Spire',(x,y,-6),(1.1,1.4,21),dark)
   for z in [1.6,3.1,4.4]:box('Band',(x,y,z),(1.19,1.5,.52),amber)
   box('Cable',(sign*10,y,-3.9),(.32,18,.36),'3EB8AD')
   box('Bridge',(sign*6,y,-5.2),(12,1.8,.6),dark)
   for k in range(4):
    r=random.uniform(3,6)
    cyl('Cliff',(sign*random.uniform(17,32),y+k*4,random.uniform(-13,-4)),r,random.uniform(18,38),random.choice(['3C6977','204259','31586F','427B83']),(0,0,random.randrange(45)),6)
   for k in range(3):
    box('Streak',(sign*6.7,y+k*6,-2.8),(.22,2.5,.1),'F7D17D')
 box('River',(0,90,-10),(130,300,.3),'40B3B6')
 obj('light','Sun',(-7,-4,14),'FFE4BD',intensity=3200)
 save('Slipstream',(0,-9,3),(0,6,0),48)
if __name__=='__main__':flight()
if __name__=='__main__':
 import base64
 (root/'Slipstream.html').write_text((root/'game.template').read_text().replace('GLBDATA',base64.b64encode((root/'Slipstream.glb').read_bytes()).decode()))
