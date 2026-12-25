"""Generate the Aurelia still life via the public MCP protocol."""
from phase2 import Client,project,Path,tempfile,shutil
from math import sin,cos,tau
ops=[]
def add(op,name,pos,mat=None,**kw):
 if mat:kw['material']='$'+mat
 ops.append(dict(op=op,name=name,position_m=pos,**kw))
for name,color,m,r,t in [('jade','187070',.29,.26,0),('brass','E7B064',.94,.23,0),('plaster','D3B799',0,.8,0),('stone','F4E1C6',.04,.46,0),('ink','123137',.14,.39,0),('glass','FFDFAC',0,.06,.98),('pearl','F9DEC1',.08,.28,0)]:
 ops.append(dict(op='material',name=name,ref=name,color='#'+color,metallic=m,roughness=r,transmission=t,ior=1.5))
def lathe(name,x,y,z,mat,rings,n=96,flutes=0):
 p=[];idx=[]
 for j,pair in enumerate(rings):
  for i in range(n):
   a=tau*i/n;r=pair[0]+(pair[2] if len(pair)>2 else 0)*cos(a*flutes)
   p.append([r*cos(a),r*sin(a),pair[1]])
   if j:
    u=(j-1)*n+i;v=(j-1)*n+(i+1)%n
    idx.extend([u,v,v+n,u,v+n,u+n])
 add('mesh',name,[x,y,z],mat,vertices_m=p,indices=idx)
def disc(x,y,z,r,h,mat,b=.015):
 lathe('Turned '+mat,x,y,z,mat,[(.001,0),(r-b,0),(r,.005),(r,h-b),(r-.003,h-.003),(r-b,h),(.001,h)])
add('plane','Floor',[0,0,0],'plaster',size_m=[50,50,1])
add('box','Wall',[0,3,5],'plaster',size_m=[30,.1,11])
for i in range(23):add('cylinder','Reed',[1.9+.19*i,2.76,4],'ink',radius_m=.098,height_m=9,segments=32)
add('cylinder','Sun',[-1.97,2.82,1.57],'ink',radius_m=2.34,height_m=.18,segments=192,rotation_deg=[90,0,0])
disc(-.18,0,0,1.86,.31,'stone',.04)
disc(-.18,0,.12,1.866,.028,'brass',.004)
def vessel(x,y,z,s,mat):
 lathe('Fluted vessel',x,y,z,mat,[(r*s,h*s,b*s)for r,h,b in [(.001,0,0),(.58,0,0),(.64,.05,.01),(.67,.14,.025),(.67,1.52,.025),(.65,1.62,.02),(.61,1.69,.008),(.52,1.74,0),(.31,1.77,0),(.28,1.81,0),(.001,1.81,0)]],288,48)
 disc(x,y,z+1.77*s,.315*s,.17*s,'brass')
 disc(x,y,z+1.93*s,.29*s,.045*s,'ink',.006)
 disc(x,y,z+1.975*s,.43*s,.42*s,'brass',.04)
 for i in range(6):disc(x,y,z+(2.04+.052*i)*s,.434*s,.014*s,'brass',.004)
vessel(-.55,.08,.31,1.16,'jade')
vessel(.86,-.24,.31,.72,'pearl')
for x,y,z,r,m in [(-1.19,-.99,.58,.27,'brass'),(.07,-1.29,.665,.355,'glass'),(2.02,.18,.46,.46,'glass'),(-2.35,.86,.35,.35,'stone')]:
 add('sphere','Orb',[x,y,z],m,radius_m=r,segments=64,rings=40)
for p,c,i in [([-3,-3,5.5],'FFF1D9',1180),([2.6,-3.8,3.3],'DCF1FF',255),([1.25,1.77,4.4],'FFE6BA',880)]:
 add('light','Softbox',p,color='#'+c,intensity=i)
add('camera','Portrait',[1.5,-9.4,3.31],fov_deg=23,rotation_deg=[79,0,9.05])
with tempfile.TemporaryDirectory() as root,Client(root) as c:
 rev=c.edit(0,ops)['revision']
 project(c,'save_copy',rev,'Aurelia.vela')
 shutil.copy(Path(root,'Aurelia.vela'),'examples')
