"""Numerical, isolation, limits, snapshots, and persistence checks."""
from cascade import *
from client import cube
import os,copy
def run():
 import re
 with TemporaryDirectory() as tmp,Client(tmp) as c:
  recipe=json.loads(re.search(r'```json(.*?)```',Path('docs/PHYSICS.md').read_text(),re.S)[1])
  c.call('edit',**recipe)
  node=c.call('inspect',id='n2',fields=['physics','simulation'],physics_frame=21)['nodes'][0]
  assert node['physics']['mass']==1 and node['simulation']['object']['velocity'][2]>0
 with TemporaryDirectory() as tmp,Client(tmp) as c:
  assert c.call('status')['physics']['schema']==15
  ground=dict(op='plane',size_m=[8,8,1])
  ball=dict(op='sphere',position_m=[0,0,2],radius_m=.25)
  r=c.edit(0,[ground,setup_op('n1',rigid(0)),ball,setup_op('n2',rigid(bounce=.8))])['revision']
  def state(f):return sim(c,'n2',f)['object']
  assert abs(state(10)['position_m'][2]-(2-.5*9.81*.3**2))<.02
  assert state(21)['velocity'][2]>3 and state(25)['position_m'][2]>.6
  assert state(250)['position_m'][2]>=.249
  assert c.call('status')['revision']==r
  c.call('inspect','INVALID_FRAME',id='n2',fields=['simulation'],physics_frame=301)
  c.edit(r,[bake(21)],dry_run=True,key='dry')
  assert state(21)['velocity'][2]>3
  c.edit(r,[bake(21),bake(45)],key='atomic',expect='INVALID_PHYSICS')
  project(c,'save_copy',r,'initial.vela')
  r=c.edit(r,[bake(21)],key='freeze')['revision']
  check(c.call('inspect',id='n2',fields=['position_m'])['nodes'][0]['position_m'],[0,0,sim_before(tmp,21)])
  r=history(c,r)
  assert state(21)['velocity'][2]>3
  r=history(c,r,'redo')
  r=history(c,r)
  for i,config in enumerate([rigid(-1),rigid(bounce=2),rigid(0,v=[1,0,0]),dict(kind='particles',rate=1,capacity=2049,spread=1,radius=.1,seed=99,life=1,velocity=[0,0,1])]):
   c.edit(r,[setup_op('n1',None),setup_op('n2',config)],key='reject'+str(i),expect='INVALID_PHYSICS')
   assert state(21)['velocity'][2]>3
  c.edit(r,[setup_op('n2',None)])
 with TemporaryDirectory() as tmp,Client(tmp) as c:
  r=c.edit(0,[dict(op='sphere',radius_m=.35,position_m=[-1,0,2]),setup_op('n1',rigid(1,[3,0,0],bounce=1)),dict(op='sphere',radius_m=.35,position_m=[1,0,2]),setup_op('n2',rigid(1,[-3,0,0],bounce=1))])['revision']
  a,b=[sim(c,k,12)['object'] for k in ['n1','n2']]
  assert a['velocity'][0]<-2.9 and abs(a['velocity'][0]+b['velocity'][0])<1e-8
 with TemporaryDirectory() as tmp,Client(tmp) as c:
  r=c.edit(0,[dict(cube,position_m=[0,0,-.5],size_m=[5,5,1]),setup_op('n1',rigid(0)),dict(cube,position_m=[0,0,2],rotation_deg=[0,25,14]),setup_op('n2',rigid(w=[0,0,32]))])['revision']
  a=sim(c,'n2',80)['object']
  assert .48<a['position_m'][2]<1.2 and abs(sum(x*x for x in a['rotation_xyzw'])-1)<1e-9
 with TemporaryDirectory() as tmp,Client(tmp) as c:
  ops,ids=fixture()
  r=c.edit(0,ops)['revision']
  cloth=ids['Sail'];jet=ids['Fountain']
  a=sim(c,cloth,1)['object']['points'];b=sim(c,cloth,60)['object']['points']
  assert a[:1]==b[:1] and all(a[i]==b[i] for i in [5,10,15,20])
  assert math.dist(a[-1],b[-1])>.12
  assert min(math.dist(p,[2.65,.67,2.94]) for p in b)>.78
  assert min(p[2] for p in b)>0
  invalid=dict(ops[1]['physics'],pins=[399])
  c.edit(r,[setup_op(cloth,invalid)],key='badpin',expect='INVALID_PHYSICS')
  jetconfig=next(o['physics'] for o in ops if o.get('id')==jet)
  r=c.edit(r,[setup_op(jet,dict(jetconfig,capacity=12,life=.2))])['revision']
  x=sim(c,jet,20)['object']
  assert x['alive']==12 and x==sim(c,jet,20)['object'] and x!=sim(c,jet,30)['object']
  r=c.edit(r,[setup_op(jet,dict(jetconfig,capacity=12,life=.2,seed=44))])['revision']
  assert x!=sim(c,jet,20)['object']
  project(c,'save_copy',r,'save.vela')
  doc=json.loads(Path(tmp,'save.vela').read_bytes());doc['schema']=14
  Path(tmp,'lower.vela').write_text(json.dumps(doc))
  with Client(tmp) as d:
   project(d,'open',0,'lower.vela','INVALID_PROJECT')
   project(d,'open',0,'save.vela')
   assert sim(c,cloth,30)==sim(d,cloth,30)
  if os.getenv('VELA_TEST_PREVIEW'):
   def snap(f,k):
    args=dict(project='p1',revision=r,action='snapshot',camera=ids['Cascade'],preset='studio',filename=k+'.png')
    if f:args.update(physics_frame=f)
    report=c.call('preview',**args)
    if f:assert report['simulation']['frame']==f
    return Path(tmp,k+'.png').read_bytes()
   original=snap(None,'initial')
   first=snap(23,'one')
   assert snap(51,'two')!=first and snap(23,'three')==first and snap(None,'after')==original
   assert c.call('status')['revision']==r
 print('PASS gravity, impacts, OBB, pins, drape, seeded lifetime, undo, rollback, project replay and snapshot isolation')
def sim_before(tmp,f):
 with Client(tmp) as d:
  project(d,'open',0,'initial.vela')
  return sim(d,'n2',f)['object']['position_m'][2]
if __name__=='__main__':run()
