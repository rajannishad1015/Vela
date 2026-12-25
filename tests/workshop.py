"""A simple polygon practice model. All parts use native Vela operations."""
from modifiers import Client,modify,Path,project,TemporaryDirectory
import shutil
rows=[dict(op='material',name='Petrol enamel',color='#148D95',metallic=.23,roughness=.32),
      dict(op='material',name='Copper',color='#EB984B',metallic=.67,roughness=.3),
      dict(op='material',name='Graphite',color='#273346',metallic=.4,roughness=.36)]
def block(name,mat,z,w,d,h,steps):
    rows.extend([dict(op='box',name=name,size_m=[w,d,h],position_m=[0,0,z],material='n'+str(mat),ref=name),modify(steps,id='$'+name)])
def cap(h,k):return dict(op='extrude',face=1,distance_m=h,factor=k)
block('Keycap',1,.46,3.2,2.6,.22,[cap(.85,.82),cap(.095,.93),dict(op='inset',face=1,factor=.76),cap(-.07,.94)])
for name,mat,z,w,d,h,b in [('Base',3,.115,3.56,2.96,.22,.075),('Trim',2,.243,3.45,2.85,.06,.025),('Seat',3,.313,3.4,2.8,.08,.03)]:
    block(name,mat,z,w,d,h,[dict(op='bevel',width_m=b)])
rows.extend([dict(op='plane',name='Stage',size_m=[40,40,1],color='#AEBBC9',position_m=[0,0,-.005]),
             dict(op='camera',name='Workbench',position_m=[3.3,-6.6,6.55],rotation_deg=[50.2,0,26.565],fov_deg=26.5),
             dict(op='light',position_m=[-3,-3,5],intensity=140,color='#FFEAD8'),
             dict(op='light',position_m=[2,4,5],intensity=112,color='#E0F6FF')])
with TemporaryDirectory() as tmp,Client(tmp) as c:
    c.edit(0,rows)
    project(c,'save_copy',1,'Workshop.vela')
    for name in ('examples','exports'):shutil.copy(Path(tmp,'Workshop.vela'),name)
    print(c.call('inspect',kind='camera')['nodes'][0]['id'])
