"""Numerical and transaction checks for timeline editing."""
from duet import *
from client import cube
def run():
 import re
 with TemporaryDirectory() as tmp,Client(tmp) as c:
  recipe=json.loads(re.search(r'```json(.*?)```',Path('docs/SEQUENCING.md').read_text(),re.S)[1])
  c.call('edit',**recipe)
  check(c.call('inspect',id='n1',fields=['position_m'])['nodes'][0]['position_m'],[5,0,1])
 with TemporaryDirectory() as tmp,Client(tmp) as c:
  track=curve('position',[(1,[0,0,0]),(11,[10,0,0])])
  track['keys'][0]['ease']='linear'
  base=dict(fps=24,end=11,tracks=[track])
  layer=dict(name='Library',tracks=[curve('position',[(1,[4,0,0]),(11,[4,0,0])])],weight=1,additive=False,mute=True)
  st=strip('Repeat',1,11,1,11,repeat=2)
  r=c.edit(0,[cube,action('set_clip',clip=base)])['revision']
  def sample(x,f,expected):
   nonlocal r
   r=c.edit(r,[action('set_clip',clip=x),action('apply_frame',frame=f)])['revision']
   val=c.call('inspect',id='n1',fields=['position_m'])['nodes'][0]['position_m']
   check(val,[expected,0,0])
  sample(dict(base,strips=[st]),3.5,5)
  sample(dict(base,strips=[st]),6,0)
  sample(dict(base,strips=[st]),11,10)
  sample(dict(base,strips=[dict(st,reverse=True)]),2,8)
  sample(dict(base,strips=[dict(st,fade_in=4)]),3,3)
  sample(dict(base,strips=[dict(st,fade_out=4)]),9,7)
  sample(dict(base,strips=[dict(st,mute=True)]),6,5)
  sample(dict(base,layers=[layer],strips=[dict(st,source=1,additive=True,weight=.5)]),6,7)
  off=constraint(slot('position'),dict(offset=[6,0,0]),.5)
  lim=constraint(slot('position'),dict(limit=dict(min=[-1,-1,-1],max=[6,1,1])))
  sample(dict(base,constraints=[off,lim]),6,6)
  sample(dict(base,constraints=[lim,off]),6,8)
  sample(dict(base,constraints=[dict(off,mute=True)]),6,5)
  for j,x in enumerate([dict(strips=[st]*17),dict(strips=[dict(st,repeat=0)]),dict(strips=[dict(st,source=3)]),dict(strips=[dict(st,start=11)]),dict(constraints=[off]*17),dict(constraints=[dict(off,target=slot('rotation'))]),dict(constraints=[dict(lim,rule=dict(limit=dict(min=[7,0,0],max=[3,0,0])))])]):
   c.edit(r,[action('apply_frame',frame=3),action('set_clip',clip=dict(base,**x))],expect='INVALID_CLIP',key='bad'+str(j))
   assert c.call('status')['revision']==r
  r=c.edit(r,[dict(op='save_pose',id='n1',name='Peak',frame=11)])['revision']
  r=c.edit(r,[dict(op='key_pose',id='n1',name='Peak',frame=6,weight=.5)])['revision']
  check(worldpath(c,'n1',None,11)[5][1],[7.5,0,0])
  r=history(c,r)
  check(worldpath(c,'n1',None,11)[5][1],[5,0,0])
  r=history(c,r,'redo')
  check(worldpath(c,'n1',None,11)[5][1],[7.5,0,0])
  c.call('inspect','INVALID_PATH',id='n1',fields=['motion_path'],path_samples=257)
  c.edit(r,[dict(op='delete_pose',name='Peak',id='n1')])
 with TemporaryDirectory() as tmp,Client(tmp) as c:
  c.edit(0,[dict(op='group',ref='g'),dict(cube,parent='$g'),action('set_clip',clip=base),dict(op='set_clip',clip=dict(base,fps=12),id='n2')])
  check(worldpath(c,'n2',None,11)[5][1],[15,0,0])
 with TemporaryDirectory() as tmp,Client(tmp) as c:
  c.edit(0,[cube,dict(op='save_pose',id='n1',name='Start',frame=1)])
  assert len(c.call('inspect',id='n1',fields=['clip'])['nodes'][0]['clip']['poses'][0]['values'])==3
 print('PASS strip remap, fades, constraints, pose history, static capture, bounds and animated parents')
if __name__=='__main__':run()
