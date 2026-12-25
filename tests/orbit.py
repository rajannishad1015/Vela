"""Create the editable Orbit product fixture via MCP only."""
from client import Client
import math,json,tempfile,shutil
from pathlib import Path
ops=[]
def add(op,name,**kw):ops.append(dict(op=op,name=name,**kw))
def finish(ref,color,metallic,roughness):
    add('material',ref.title(),ref=ref,color='#'+color,metallic=metallic,roughness=roughness)
for row in [('lacquer','BB4627',.24,.26),('rim','EEA752',.85,.25),('stem','25302D',.64,.21),('opal','FFF2CF',.03,.29),('stone','CFBDA3',.05,.62),('paper','EBDBBB',.01,.64),('linen','45645A',.04,.64),('cork','81573E',.05,.82)]:
    finish(*row)
add('group','Orbit 01',ref='lamp',tags=['lamp'])
def disc(name,z,r,h,material,x=0,y=0):
    add('cylinder',name,position_m=[x,y,z],radius_m=r,height_m=h,segments=96,material='$'+material,parent='$lamp')
disc('Rubber foot',.003,.123,.006,'stem')
disc('Lacquer base',.015,.13,.018,'lacquer')
disc('Foot chamfer',.025,.125,.0025,'rim')
disc('Top plate',.027,.121,.002,'lacquer')
disc('Stem socket',.037,.032,.018,'stem')
disc('Socket trim',.046,.031,.003,'rim')
disc('Column',.182,.013,.27,'rim')
disc('Switch seat',.031,.016,.006,'stem',.074,-.054)
disc('Dimmer',.04,.012,.015,'rim',.074,-.054)
add('box','Dial mark',size_m=[.001,.007,.0005],position_m=[.074,-.059,.0476],material='$stem',parent='$lamp')
disc('Lamp holder',.314,.034,.052,'stem')
disc('Upper brass',.343,.035,.006,'rim')
add('sphere','Opal globe',radius_m=.093,segments=64,rings=32,position_m=[0,0,.418],parent='$lamp',material='$opal')
# Annular cross section, wound around Z. One shared indexed mesh.
def lathe(name,profile,finish):
    vs=[];idx=[];N=112;P=len(profile)
    for i in range(N):
        a=2*math.pi*i/N
        for r,z in profile:vs.append([r*math.cos(a),r*math.sin(a),z])
    for i in range(N):
        for j in range(P):
            a=i*P+j;b=((i+1)%N)*P+j;c=((i+1)%N)*P+(j+1)%P;d=i*P+(j+1)%P
            idx.extend([a,b,c,a,c,d])
    add('mesh',name,vertices_m=vs,indices=idx,material='$'+finish,parent='$lamp',tags=['shade'])
profile=[(.205*math.cos(j*math.pi/44),.402+.148*math.sin(j*math.pi/44)) for j in range(22)]
lathe('Enamel shade',profile+[(r-.003,z-.003) for r,z in reversed(profile)],'lacquer')
disc('Crown',.55,.021,.006,'rim')
disc('Cap',.556,.016,.006,'stem')
lathe('Rolled brass rim',[(.204+.003*math.cos(j*math.pi/8),.402+.003*math.sin(j*math.pi/8)) for j in range(16)],'rim')
add('group','Books',ref='books',position_m=[.316,.103,0],rotation_deg=[0,0,-15],tags=['props'])
for i in range(2):
    z=.041*i
    add('group','Volume '+str(i+1),ref='v'+str(i),parent='$books',position_m=[0,0,z],rotation_deg=[0,0,17*i])
    for name,level,height,w,d,mat in [('Cover',.002,.004,.243,.32,'linen' if not i else 'cork'),('Leaves',.0205,.033,.236,.312,'paper'),('Top cover',.039,.004,.243,.32,'linen' if not i else 'cork')]:
        add('box',name,size_m=[w,d,height],position_m=[0,0,level],parent='$v'+str(i),material='$'+mat)
add('box','Spine detail',ref='line',parent='$v1',position_m=[-.095,-.159,.021],size_m=[.003,.003,.029],material='$rim')
ops.append(dict(op='array',id='$line',count=3,step_m=[.007,0,0]))
add('plane','Travertine',position_m=[0,0,-.0002],size_m=[80,80,1],material='$stone')
add('light','Warm bulb',position_m=[0,0,.299],intensity=1.6,color='#FFCA7C')
add('camera','Portrait lens',position_m=[.77,-1.52,.74],rotation_deg=[74,0,22.5],fov_deg=27)
def main():
    with tempfile.TemporaryDirectory() as d,Client(d) as c:
        result=c.edit(0,ops)
        c.call('project',action='save_copy',project='p1',expected_revision=1,filename='Orbit.vela')
        print(result['nodes'],'nodes')
        print(c.call('export',project='p1',revision=1,filename='Orbit.glb'))
        for ext in ['vela','glb']:shutil.copy(Path(d)/('Orbit.'+ext),'examples/')
if __name__=='__main__':main()
