"""Atlas reach, entirely editable in the timeline."""
from rig import *
def curve(channel,points,bone=None):
 t=dict(channel=channel,keys=[dict(frame=f,value=v,ease='smooth') for f,v in points])
 if bone is not None:t['bone']=bone
 return t
clip=dict(fps=24,end=120,tracks=[
 curve('target',[(1,[1.27,0,2.16]),(25,[1.95,.38,1.45]),(46,[1.72,-.3,2.65]),(70,[.74,-.47,2.24]),(96,[1.43,.25,1.32]),(120,[1.27,0,2.16])],1),
 curve('bone',[(1,[0,37,0]),(25,[0,56,0]),(46,[0,6,0]),(70,[0,41,0]),(96,[0,55,0]),(120,[0,37,0])],2),
 *[curve('bone',[(f,[0,a*d,0]) for f,a in [(1,9),(21,9),(28,-5),(85,-5),(97,12),(120,9)]],k) for k,d in [(3,-1),(4,1)]]])
def setup(c,root):
 shutil.copy('examples/Atlas.vela',root)
 rev=project(c,'open',0,'Atlas.vela')['revision']
 return c.edit(rev,[action('set_clip',clip=clip),action('apply_frame',frame=1)])['revision']
if __name__=='__main__':
 with TemporaryDirectory() as tmp,Client(tmp) as c:
  rev=setup(c,tmp)
  project(c,'save_copy',rev,'Reach.vela')
  shutil.copy(Path(tmp)/'Reach.vela','examples')
