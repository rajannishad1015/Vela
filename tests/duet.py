"""Build Duet with the release MCP. Check the scaled second rig independently."""
from motion import *
import atlas_arm as atlas
import copy,sys,struct
def strip(name,start,end,lo,hi,**kw):
 s=dict(name=name,start=start,end=end,source=0,repeat=1,weight=1,reverse=False,fade_in=0,fade_out=0,additive=False,mute=False,to=hi)
 s['from']=lo
 s.update(kw)
 return s
def slot(k,i=None):
 return dict(channel=k,**({} if i is None else dict(bone=i)))
def constraint(target,rule,w=1):return dict(target=target,rule=rule,weight=w,mute=False)
def worldpath(c,id,bone=1,num=120):
 args=dict(id=id,fields=['motion_path'],path_samples=num)
 if bone is not None:args.update(path_bone=bone)
 return c.call('inspect',**args)['nodes'][0]['motion_path']
def build():
 with TemporaryDirectory() as tmp, Client(tmp) as c:
  r=setup(c,tmp)
  main=copy.deepcopy(clip)
  main.update(strips=[strip("Gather",1,43,1,46),strip("Counterturn",35,85,25,70,reverse=True,fade_in=10,fade_out=10,weight=.82),strip("Release",78,120,70,120,fade_in=12)],
   constraints=[constraint(slot("target",1),dict(limit=dict(min=[.4,-.6,1.34],max=[1.88,.6,2.6]))),constraint(slot('bone',4),dict(copy=dict(source=slot('bone',3),factor=[-1,-1,-1],offset=[0,0,0])))])
  cmds=[action('set_clip',clip=main),dict(op='save_pose',id='n1',name='Ready',frame=1),dict(op='save_pose',id='n1',name='Grip',frame=25),dict(op='save_pose',id='n1',name='Lift',frame=46)]
  schema=Draft202012Validator(next(t['inputSchema'] for t in c.tools if t['name']=='vela_edit'))
  schema.validate(dict(project='p1',request_id='seq',expected_revision=r,operations=cmds))
  r=c.edit(r,cmds)['revision']
  arm,owned=atlas.groups()
  scale=.76
  origin=[-1.85,-.70,0]
  def scaled(a):return [v*scale for v in a]
  arm.update(name='Echo',ref='echo',position_m=origin,vertices_m=list(map(scaled,arm['vertices_m'])),color='#26BFB6')
  bones=[dict(b,head_m=scaled(b['head_m']),tail_m=scaled(b['tail_m'])) for b in atlas.bones]
  bones[2]['name']='Tool'
  r=c.edit(r,[arm,dict(bind,id='$echo',bones=bones)])['revision']
  echo='n24'
  r=c.edit(r,[dict(op='weight_paint',id=echo,vertices=v,bone=i,weight=1) for i,v in enumerate(owned)]+[dict(goal,id=echo,target_m=scaled(goal['target_m']),pole_m=scaled(goal['pole_m']))])['revision']
  transfer=dict(op='retarget',source='n1',id=echo)
  c.edit(r,[transfer],key='missing',expect='INVALID_RETARGET')
  transfer.update(bone_map=[None,None,2])
  r=c.edit(r,[transfer])['revision']
  a,b=worldpath(c,'n1'),worldpath(c,echo)
  for (f,p),(g,q) in zip(a,b):
   assert f==g
   check([v*scale+o for o,v in zip(origin,p)],q,1e-5)
  c.edit(r,[transfer],key='overwrite',expect='INVALID_RETARGET')
  data=c.call('inspect',id=echo,fields=['clip'])['nodes'][0]['clip']
  assert [p['name'] for p in data['poses']]==['Ready','Grip','Lift']
  for s in data['strips']:s['reverse']=not s['reverse']
  data['strips'][0].update(fade_in=12,fade_out=12)
  data['strips'][2].update(fade_in=15,fade_out=14)
  data['constraints'].append(constraint(slot('target',1),dict(offset=[-.18,0,.04]),.5))
  base=atlas.fixture()[0][2:7]
  for part in base:
   part.update(position_m=origin,scale=[scale]*3,name="Echo "+part['name'])
  ops=[dict(op='set_clip',id=echo,clip=data),dict(op='transform',id='n12',position_m=[3.06,-7.12,3.15],rotation_deg=[76,0,24]),*base,action('apply_frame',frame=1),dict(op='apply_frame',id=echo,frame=1)]
  schema.validate(dict(project='p1',request_id='second',expected_revision=r,operations=ops))
  r=c.edit(r,ops)['revision']
  project(c,'save_copy',r,'Duet.vela')
  assert json.loads(Path(tmp,'Duet.vela').read_bytes())['schema']==14
  assert c.call('export',project='p1',revision=r,filename='Duet.glb')['animated']
  refs={k:worldpath(c,i) for k,i in [('Atlas','n1'),('Echo',echo)]}
  if len(sys.argv)==1:
   for ext in ['glb','vela']:shutil.copy(Path(tmp,'Duet.'+ext),'examples')
   Path('evidence/phase20/paths.json').write_text(json.dumps(refs))
  else:
   for ext in ['glb','vela']:assert Path('examples/Duet.'+ext).read_bytes()==Path(tmp,'Duet.'+ext).read_bytes()
  with Client(tmp) as d:
   doc=json.loads(Path(tmp,'Duet.vela').read_bytes());doc['schema']=13
   Path(tmp,'lower.vela').write_text(json.dumps(doc))
   project(d,'open',0,'lower.vela','INVALID_PROJECT')
   rv=project(d,'open',0,'Duet.vela')['revision']
   d.call('export',project='p1',revision=rv,filename='Round.glb')
   assert Path(tmp,'Duet.glb').read_bytes()==Path(tmp,'Round.glb').read_bytes()
   for f in [1,25,46,70,120]:
    rv=d.edit(rv,[dict(op='apply_frame',id=echo,frame=f)])['revision']
    endpoint=inspect(d,echo)['posed'][1]['tail']
    check([x+y for x,y in zip(origin,endpoint)],refs['Echo'][f-1][1],1e-5)
  print('PASS Duet schema, guarded remap, scaled IK, pose transfer, paths and replay')
if __name__=='__main__':build()
