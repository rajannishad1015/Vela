"""Round trips, validation, isolated history and actual animation frame output."""
from motion import *
import copy,os
def sample(f):return action('apply_frame',frame=f)
def setclip(x):return action('set_clip',clip=x)
def props(c):return c.call('inspect',id='n1',fields=['clip','position_m','rotation_xyzw','scale','rig'])['nodes'][0]
def run():
 import re
 recipe=json.loads(re.search(r"```json(.*?)```",Path('docs/ANIMATION.md').read_text(),re.S)[1])
 with TemporaryDirectory() as tmp:
  root=Path(tmp)
  with Client(tmp) as c:
   c.call('edit',**recipe)
   assert props(c)['position_m']==[0,-6,2]
  with Client(tmp) as c:
   shutil.copy('examples/Reach.vela',root)
   r=project(c,'open',0,'Reach.vela')['revision']
   assert props(c)['clip']==clip
   for f in [1,25,46,70,96,120]:
    r=c.edit(r,[sample(f)])['revision']
    target=next(k['value'] for k in clip['tracks'][0]['keys'] if k['frame']==f)
    assert math.dist(props(c)['rig']['posed'][1]['tail'],target)<1e-7
   c.edit(r,[action('clear_ik',bone=1)],key='clear',expect='INVALID_CLIP')
   c.edit(r,[setclip(None),action('clear_ik',bone=1)])

  with Client(tmp) as c:
   r=setup(c,tmp)
   schema=Draft202012Validator(next(t['inputSchema'] for t in c.tools if t['name']=='vela_edit'))
   schema.validate(dict(project='p1',expected_revision=r,request_id='key',operations=[setclip(clip),sample(2.5),setclip(None)]))
   first=props(c)
   assert first['clip']==clip and c.call('status')['animation']['schema']==14
   for i,bad in enumerate([dict(clip,fps=0),dict(clip,end=42),dict(clip,tracks=clip['tracks']*2),dict(clip,tracks=[curve('target',[(1,[0,0,0])],3)]),dict(clip,tracks=[curve('position',[(2,[0,0,0]),(1,[0,0,0])])]),dict(clip,tracks=[curve('scale',[(1,[0,1,1])])]),dict(clip,tracks=[curve('position',[(k,[0,0,0]) for k in range(1,1026)])],end=1200)]):
    c.edit(r,[sample(25),setclip(bad)],expect='INVALID_CLIP',key='bad'+str(i))
    assert props(c)==first
   c.edit(r,[action('unbind')],expect='INVALID_CLIP',key='bound')
   c.edit(r,[sample(121)],expect='INVALID_FRAME',key='past')
   c.edit(r,[sample(25)],key='trial',dry_run=True)
   assert props(c)==first
   r=c.edit(r,[sample(25)])['revision']
   second=props(c)
   assert second!=first
   assert history(c,r)==r+1 and props(c)==first
   r=history(c,r+1,'redo');assert props(c)==second
   project(c,'save_copy',r,'clip.vela')
   c.call('export',project='p1',revision=r,filename='at25.glb')
   if os.getenv('VELA_TEST_PREVIEW'):
    imgs=[]
    for frame in [1,46,120]:
     r=c.edit(r,[sample(frame)])['revision']
     name=f'pose{frame}.png'
     c.call('preview',action='snapshot',project='p1',revision=r,camera='n12',preset='studio',filename=name)
     imgs.append((root/name).read_bytes())
    assert imgs[0]==imgs[2] and imgs[0]!=imgs[1]
   c.edit(r,[setclip(None),action('unbind')])
  with Client(tmp) as c:
   data=json.loads((root/'clip.vela').read_bytes());assert data['schema']==12
   data['schema']=11;(root/'old.vela').write_text(json.dumps(data))
   project(c,'open',0,'old.vela','INVALID_PROJECT')
   r=project(c,'open',0,'clip.vela')['revision']
   assert props(c)==second
   c.call('export',project='p1',revision=r,filename='again.glb')
   assert (root/'at25.glb').read_bytes()==(root/'again.glb').read_bytes()
  with Client(tmp) as c:
   tr=[curve('position',[(1,[0,0,0]),(3,[4,0,0])]),curve('rotation',[(1,[0,0,0]),(3,[0,0,180])]),curve('scale',[(1,[1,1,1]),(3,[2,2,2])])]
   c.edit(0,[dict(op='camera'),setclip(dict(clip,tracks=tr)),sample(2)])
   state=props(c)
   assert state['position_m']==[2,0,0] and state['scale']==[1.5]*3 and abs(state['rotation_xyzw'][2]-2**-.5)<1e-8
   c.edit(1,[sample(1.5)])
   assert props(c)['position_m']==[.625,0,0]
 print('PASS animation, key ordering, bounds, atomic rollback, dry run, undo, rig guards, camera and GLB replay')
if __name__=='__main__':run()
