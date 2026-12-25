"""Generate the Phase 9 Twin Bore example in a clean Vela root, using only MCP."""
from modifiers import *
import shutil
def demo():
    rows=[dict(op='material',name='Deep lagoon',color='#176762',metallic=.6,roughness=.31),
          dict(op='material',name='Satin brass',color='#DDA15B',metallic=.87,roughness=.28),
          dict(op='material',name='Graphite',color='#1D262D',metallic=.38,roughness=.4),
          dict(op='box',name='Chassis',size_m=[4,2.5,.96],material='n1',position_m=[0,0,.61],ref='body'),
          modify(bracket(),id='$body')]
    def circle(r):return [[r*math.cos(i*math.tau/32),r*math.sin(i*math.tau/32)] for i in range(32)]
    for i,x in enumerate([-1.13,1.13]):
        for r,t,z,h,b in [(.475,.072,.155,.95,.012),(.562,.16,1.09,.046,.01)]:
            rows.append(dict(op='profile',outline_m=circle(r),wall_m=t,height_m=h,position_m=[x,0,z],bevel_m=b,name='Bushing '+str(i+1),material='n2'))
    for x in [-1.5,1.5]:
        for y in [-.85,.85]:
            k='foot'+str(len(rows))
            rows.extend([dict(op='box',name='Pad',size_m=[.48,.38,.2],position_m=[x,y,.095],material='n3',ref=k),modify([dict(op='bevel',width_m=.045),dict(op='subdivide',levels=2)],id='$'+k)])
    for i in range(5):
        rows.append(dict(op='box',name='Index',material='n2',size_m=[.024,.17 if i==2 else .09,.006],position_m=[(i-2)*.105,-.875,1.091]))
    rows.extend([dict(op='plane',name='Stage',size_m=[60,60,1],color='#A7B7BB',position_m=[0,0,-.005]),
                 dict(op='camera',name='Hero',position_m=[3.3,-6.6,6.45],rotation_deg=[51.4,0,26.565],fov_deg=25),
                 dict(op='light',position_m=[-3,-3,5],intensity=125,color='#FFEAD8'),
                 dict(op='light',position_m=[2,4,5],intensity=98,color='#E0F6FF')])
    with TemporaryDirectory() as tmp,Client(tmp) as c:
        root=Path(tmp);c.edit(0,rows)
        camera=c.call('inspect',kind='camera')['nodes'][0]['id']
        print('camera',camera,'body',c.call('inspect',name='Chassis')['nodes'][0]['id'])
        project(c,'save_copy',1,'TwinBore.vela')
        c.call('export',project='p1',revision=1,filename='TwinBore.glb')
        c.call('preview',action='snapshot',project='p1',revision=1,camera=camera,preset='studio',filename='TwinBore.png',lighting=dict(ao=1,gi=.65,ssr=.4,softness=1.5))
        for path in root.glob('TwinBore.*'):
            shutil.copy(path,Path('evidence' if path.suffix=='.png' else 'examples')/path.name)
if __name__=='__main__':demo()
