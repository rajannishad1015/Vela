"""A self-contained kinetic installation built using the public operations."""
from motion import *
import sys
def rigid(m=1,v=(0,0,0),w=(0,0,0),bounce=.24,friction=.52):
 return dict(kind='rigid',mass=m,velocity=list(v),spin=list(w),bounce=bounce,friction=friction)
def setup_op(id,p):
 return dict(op='set_physics',id=id,physics=p)
def sim(c,id,f):
 return c.call('inspect',id=id,physics_frame=f,fields=['simulation'])['nodes'][0]['simulation']
def bake(f,motion=False):return dict(op='bake_physics',frame=f,motion=motion)
def fixture():
 ops=[];ids={}
 def add(name,kind,pos,color,phys=None,**other):
  i='n'+str(len(ids)+1);ids[name]=i
  ops.append(dict(op=kind,name=name,position_m=pos,color=color,**other))
  if phys:ops.append(setup_op(i,phys))
 def box(name,pos,size,col,phys=None,rot=(0,0,0)):
  add(name,'box',pos,col,phys,size_m=size,rotation_deg=list(rot))
 def ball(name,pos,r,col,phys=None):
  add(name,'sphere',pos,col,phys,radius_m=r,segments=40,rings=24)
 def cyl(name,pos,r,h,col):
  add(name,'cylinder',pos,col,radius_m=r,height_m=h,segments=64)
 navy='#15243B';blue='#294760';gold='#FFAB34';teal='#14B3A3';ivory='#FFEDCC';coral='#FF623D'
 # The first object is the textile, selected when Physics opens.
 add('Sail','plane',[2.63,.1,3.38],teal,dict(kind='cloth',cols=20,rows=18,pins=[0,5,10,15,20],stiffness=.94,wind=[4,-10,4.8]),size_m=[2.88,3.28,1],rotation_deg=[83,0,0])
 add('Stage','plane',[0,0,0],navy,rigid(0),size_m=[60,60,1])
 box('Backdrop',[0,6,4],[50,.12,22],'#1D334B')
 box('Overhead rail',[2.63,.3,5.05],[3.30,.10,.1],gold,rigid(0))
 for i,x in enumerate([1.06,4.20]):
  cyl('Mast '+str(i),[x,.32,2.51],.048,5.02,ivory)
  cyl('Socket '+str(i),[x,.32,.13],.205,.26,blue)
  ball('Cap '+str(i),[x,.32,5.05],.105,gold)
 ball('Drape form',[2.65,.67,2.94],.79,coral,rigid(0))
 cyl('Pedestal',[2.65,.67,1.11],.23,2.22,blue)
 cyl('Foot',[2.65,.67,.09],.68,.18,teal)
 for i,(x,z,angle) in enumerate([(-3.11,3.03,16),(-2.40,1.42,-16)]):
  box('Ramp '+str(i),[x,-.18,z],[3.28,1.55,.16],teal if i==0 else ivory,rigid(0),[0,angle,0])
  box('Beam '+str(i),[x,.40,z-.15],[2.9,.16,.15],blue,None,[0,angle,0])
  for j,dx in enumerate([-1.1,1.1]):
   h=z-dx*math.tan(math.radians(angle))-.14
   cyl('Pillar '+str(i)+str(j),[x+dx,.46,h*.5],.07,h,blue)
 for i,(x,z,col) in enumerate([(-4.19,4.04,gold),(-3.54,4.82,coral),(-2.97,4.03,ivory),(-4.17,5.32,ivory),(-2.20,4.63,gold)]):
  ball('Drop '+str(i),[x,-.35,z],.281,col,rigid(1,[.25,0,0],bounce=.37))
 for i in range(3):
  box('Block '+str(i),[1.45+i*.88,-1.07,1.73+i*.88],[.59,.59,.59],[gold,coral,ivory][i],rigid(1.2,w=[20+i*37,64,12],bounce=.19))
 box('Left stop',[-5.08,0,.29],[.14,4,.58],blue,rigid(0))
 box('Right stop',[5.08,0,.29],[.14,4,.58],blue,rigid(0))
 box('Front stop',[0,-2.12,.14],[10.3,.14,.28],blue,rigid(0))
 box('Back stop',[0,2.12,.14],[10.3,.14,.28],blue,rigid(0))
 for i,(radius,z,col) in enumerate([(.58,.075,blue),(.46,.19,gold),(.36,.30,blue)]):
  cyl('Jet ring '+str(i),[-.04,.16,z],radius,.14,col)
 ball('Fountain',[-.04,.16,.42],.065,gold,dict(kind='particles',velocity=[0,0,8.6],spread=1.04,rate=143,capacity=360,radius=.033,life=2.32,seed=812))
 add('Key','light',[.3,-4,7.5],'#FFEDD6',intensity=420)
 add('Rim','light',[-5,1.3,5.2],'#ABEDFF',intensity=380)
 add('Sky','light',[4,-2,5.7],'#DEFEFF',intensity=185)
 add('Cascade','camera',[4.05,-13.7,6.2],'#FFFFFF',rotation_deg=[75,0,16.5],fov_deg=26.5)
 ops[-1].pop('color')
 return ops,ids
def build():
 ops,ids=fixture()
 with TemporaryDirectory() as tmp,Client(tmp) as c:
  Draft202012Validator(next(t['inputSchema'] for t in c.tools if t['name']=='vela_edit')).validate(dict(project='p1',request_id='p',expected_revision=0,operations=ops))
  r=c.edit(0,ops)['revision']
  project(c,'save_copy',r,'Cascade.vela')
  assert json.loads(Path(tmp,'Cascade.vela').read_bytes())['schema']==15
  r=c.edit(r,[bake(120,True)])['revision']
  project(c,'save_copy',r,'CascadeBaked.vela')
  result=c.call('export',project='p1',revision=r,filename='Cascade.glb')
  assert result['animated']
  for name in ['Cascade.vela','CascadeBaked.vela','Cascade.glb']:
   file=Path(tmp,name)
   if len(sys.argv)==1:shutil.copy(file,'examples')
   else:assert file.read_bytes()==Path('examples',name).read_bytes(),name
  r=history(c,r)
  refs={}
  for name in ['Drop 0','Block 2']:
   refs[name]={str(f):sim(c,ids[name],f)['object']['position_m'] for f in [1,14,30,60,90,120]}
  if len(sys.argv)==1:Path('evidence/phase21/cascade.json').write_text(json.dumps(refs,indent=2))
  for name in ['Fountain','Sail']:
   a=sim(c,ids[name],120)
   assert a['particles'] in (331,332,333) and a['cloth_points']==399
  print('PASS Cascade',ids['Cascade'],len(ids),'nodes',result['bytes'],'bytes')
if __name__=='__main__':build()
