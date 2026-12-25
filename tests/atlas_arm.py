"""A five-bone desktop manipulator built from local revolved sections."""
from detail import *
from luma import lathe,torus
from math import sin,cos,pi
def bone(name,parent,z,end,x=0):
    return dict(name=name,parent=parent,head_m=[x,0,z],tail_m=[x,0,end])
bones=[bone('Shoulder',None,.52,2.16),bone('Forearm',0,2.16,3.72),bone('Wrist',1,3.72,4.22),
       bone('Jaw.L',2,4.22,4.7,-.18),bone('Jaw.R',2,4.22,4.7,.18)]
bind=dict(op='armature',id='n1',bones=bones,smooth=2)
goal=dict(op='ik',id='n1',bone=1,length=2,target_m=[1.27,0,2.16],pole_m=[-2,0,2])
def rotate(k,a):return dict(op='pose_bone',id='n1',bone=k,rotation_deg=[0,a,0])
def groups():
    v=[];idx=[];owned=[[] for b in bones]
    def part(k,profile,axle=None,x=0,n=40,sx=1,sy=1):
        m=lathe('Component',profile,'#FF0000',n)
        base=len(v)
        for a,b,z in m['vertices_m']:
            owned[k].append(len(v))
            v.append([a*sx+x,b*sy,z] if axle is None else [a+x,-z,axle+b])
        idx.extend(j+base for j in m['indices'])
    def joint(k,z,r):
        part(k,[(r*.8,-r*.94),(r,-r*.81),(r,r*.81),(r*.8,r*.94)],axle=z)
        for sign in [-1,1]:
            def disc(radius,a,b,count):
                p=sorted([sign*a*r,sign*b*r])
                part(k,[(r*radius,p[0]),(r*radius,p[1])],axle=z,n=count)
            disc(.69,.92,1.,40);disc(.52,.997,1.06,40);disc(.31,1.055,1.105,8)
    for k,start,end,r in [(0,.52,2.16,.238),(1,2.16,3.72,.19)]:
        joint(k,start,r*1.43)
        h=end-start
        part(k,[(r*m,start+f*h) for f,m in [(.04,.76),(.19,1.05),(.22,1.06),(.24,.98),(.29,.94),(.74,.73),(.76,.78),(.78,.77),(.94,.68)]],sx=1.25,sy=.77)
        for f in [.32,.36,.40]:
            part(k,[(r*.97,start+h*f),(r*.97,start+h*f+.023)],sx=1.25,sy=.78)
        for sign in [-1,1]:
            part(k,[(.039,start+.31),(.039,end-.21)],x=r*sign*1.08,n=12)
    joint(2,3.72,.208)
    part(2,[(.16,3.77),(.148,4.02),(.2,4.06),(.19,4.12),(.24,4.15),(.24,4.24)],sx=1.23,sy=.69)
    for k,x in [(3,-.18),(4,.18)]:
        part(k,[(.08,-.17),(.104,-.16),(.104,.16),(.08,.17)],axle=4.22,x=x,n=24)
        part(k,[(.086,4.22),(.078,4.54),(.06,4.7)],x=x,n=8,sy=1.32)
        part(k,[(.064,4.61),(.058,4.72)],x=x*.62,n=8)
    return dict(op='mesh',name='Atlas  /  Manipulator',vertices_m=v,indices=idx,color='#FBA342'),owned
def fixture():
    arm,owned=groups()
    dark='#192D42';light='#42607B'
    ops=[arm,dict(op='material',name='Anodized amber',color='#E98935',metallic=.44,roughness=.34),
         lathe('Drive base',[(.64,.08),(.64,.19),(.57,.26),(.49,.29),(.43,.41),(.42,.52)],dark,80),
         torus(.627,.208,.024),torus(.44,.404,.018),
         lathe('Turret',[(.43,.421),(.425,.54),(.39,.57)],light,72),
         lathe('Plinth',[(.91,.001),(.91,.09),(.87,.114)],light,96),
         dict(op='plane',size_m=[36,36,1],name='Stage',color='#253A53',position_m=[0,0,-.004]),
         dict(op='box',size_m=[24,.1,14],name='Cyclorama',position_m=[0,5,2],color='#263B56'),
         dict(op='light',position_m=[-2,1.7,3.5],color='#A9F0FF',intensity=430),
         dict(op='light',position_m=[1.6,-2.4,4.2],color='#FFE7C7',intensity=166),
         dict(op='camera',name='Atlas',position_m=[3.25,-6.25,2.93],rotation_deg=[76.5,0,23],fov_deg=32),
         dict(op='bind_material',id='n1',material='n2')]
    rigid=[dict(op='weight_paint',id='n1',vertices=ids,bone=k,weight=1) for k,ids in enumerate(owned)]
    return ops,rigid
def build():
    with TemporaryDirectory() as tmp,Client(tmp) as c:
        ops,rigid=fixture()
        c.edit(0,ops)
        c.edit(1,[bind])
        c.edit(2,rigid)
        c.edit(3,[goal,rotate(2,46),rotate(3,-9),rotate(4,9)])
        save(c,4,'Atlas')
        rig=c.call('inspect',id='n1',fields=['rig'])['nodes'][0]['rig']
        print(rig['vertices'],cage(c)['faces'],rig['error_m'])
        c.call('preview',project='p1',revision=4,action='snapshot',camera='n12',preset='studio',filename='Atlas.png')
        Path('evidence/phase17').mkdir(exist_ok=True)
        Path('evidence/phase17/atlas-positions.json').write_text(json.dumps(data(c)[0]))
        c.edit(4,[dict(op='auto_weights',id='n1',smooth=2)])
        save(c,5,'AtlasAuto')
        Path('evidence/phase17/atlasauto-positions.json').write_text(json.dumps(data(c)[0]))
        for f in Path(tmp).glob('Atlas*'):shutil.copy(f,'evidence' if f.suffix=='.png' else 'examples')
if __name__=='__main__':build()
