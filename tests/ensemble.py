"""Relay. Test multi-rate playback and generate the Phase 19 sample."""
from motion import *
import copy,struct,sys
def prop(x,y,rate,direction):
 end=rate*5
 p=[x,y,.2]
 top=[x,y,1.18]
 move=curve('position',[(1,p),(rate+1,top),(rate*2+1,p),(3*rate+1,top),(4*rate+1,p),(end,p)])
 for i,k in enumerate(move['keys'][:4]):
  k.update(ease='bezier',outgoing=[x,y,1.28 if i%2==0 else 1.18])
  move['keys'][i+1]['incoming']=[x,y,1.18 if i%2==0 else 1.28]
 drift=curve('position',[(1,[0,0,0]),(rate+1,[.4*direction,0,0]),(2*rate+1,[0,0,0]),(3*rate+1,[-.4*direction,0,0]),(4*rate+1,[0,0,0])])
 spin=curve('rotation',[(1,[0,0,0]),(end,[0,0,720*direction])])
 return dict(fps=rate,end=end,tracks=[move,spin],layers=[dict(name='Drift',weight=.5,mute=False,additive=True,tracks=[drift])])
def build():
 with TemporaryDirectory() as tmp,Client(tmp) as c:
  r=setup(c,tmp)
  ops=[]
  for i,(x,y,rate,col,name) in enumerate([(1.46,-.55,24,'#36D6C1','Jade'),(-1.31,-.42,30,'#FF6143','Ember')]):
   pc=prop(x,y,rate,1-i*2)
   ops.extend([dict(op='box',name=name,size_m=[.38,.38,.38],position_m=[x,y,.2],color=col),dict(op='set_clip',id='n'+str(i+24),clip=pc)])
  Draft202012Validator(next(t['inputSchema'] for t in c.tools if t['name']=='vela_edit')).validate(dict(project='p1',expected_revision=r,request_id='relay',operations=ops))
  r=c.edit(r,ops)['revision']
  project(c,'save_copy',r,'Relay.vela')
  assert c.call('export',project='p1',revision=r,filename='Relay.glb')['animated']
  assert not c.call('export',project='p1',revision=r,filename='Static.glb',animated=False)['animated']
  def gltf(name):
   data=Path(tmp,name).read_bytes()
   return json.loads(data[20:20+struct.unpack_from('<I',data,12)[0]])
  assert 'animations' not in gltf('Static.glb')
  assert len(gltf('Relay.glb')['animations'][0]['channels'])==19
  assert c.call('export',project='p1',revision=r,filename='Jade.glb',ids=['n24'])['animated']
  subset=gltf('Jade.glb')
  assert len(subset['nodes'])==1 and len(subset['animations'][0]['channels'])==3
  for suffix in ['vela','glb']:
   source=Path(tmp,'Relay.'+suffix)
   if len(sys.argv)>1:assert source.read_bytes()==Path('examples',source.name).read_bytes()
   else:shutil.copy(source,'examples')
  with Client(tmp) as reopened:
   doc=json.loads(Path(tmp,'Relay.vela').read_bytes())
   doc['schema']=12
   Path(tmp,'Down.vela').write_text(json.dumps(doc))
   project(reopened,'open',0,'Down.vela','INVALID_PROJECT')
   rv=project(reopened,'open',0,'Relay.vela')['revision']
   reopened.call('export',project='p1',revision=rv,filename='Reload.glb')
   assert Path(tmp,'Reload.glb').read_bytes()==Path(tmp,'Relay.glb').read_bytes()
  assert json.loads(Path(tmp,'Relay.vela').read_bytes())['schema']==13
  def pos():return c.call('inspect',id='n24',fields=['position_m'])['nodes'][0]['position_m']
  batch=[dict(op='apply_frame',id='n24',frame=13),dict(op='apply_frame',id='n25',frame=16)]
  r=c.edit(r,batch)['revision']
  check(pos(),[1.56,-.55,1.095])
  r=history(c,r)
  check(pos(),[1.46,-.55,.2])
  pc=ops[1]['clip']
  for j,bad in enumerate([dict(pc,layers=pc['layers']*9),dict(pc,layers=[dict(pc['layers'][0],weight=2)]),dict(pc,tracks=pc['tracks'][1:])]):
   c.edit(r,batch+[dict(op='set_clip',id='n24',clip=bad)],expect='INVALID_CLIP',key='no'+str(j))
   check(pos(),[1.46,-.55,.2])
  for mute,add,x in [(True,True,1.46),(False,False,.93)]:
   alt=copy.deepcopy(pc)
   alt['layers'][0].update(mute=mute,additive=add)
   r=c.edit(r,[dict(op='set_clip',id='n24',clip=alt),dict(op='apply_frame',id='n24',frame=25)])['revision']
   assert abs(pos()[0]-x)<1e-7,pos()
  print('Relay passed')
 with TemporaryDirectory() as tmp,Client(tmp) as c:
  hold=dict(fps=24,end=10000,tracks=[dict(channel='position',keys=[dict(frame=1,ease='hold',value=[0,0,0])])])
  r=c.edit(0,[op for i in range(21) for op in [dict(op='box',size_m=[1,1,1]),dict(op='set_clip',id=f'n{i+1}',clip=hold)]])['revision']
  c.call('export','EXPORT_LIMIT',project='p1',revision=r,filename='Limit.glb')
  assert not Path(tmp,'Limit.glb').exists()
  c.call('export',project='p1',revision=r,filename='Hold.glb',ids=['n1'])
  assert all(s['interpolation']=='STEP' for s in gltf('Hold.glb')['animations'][0]['samplers'])
  print('PASS GLB budget and hold interpolation')
if __name__=='__main__':build()
