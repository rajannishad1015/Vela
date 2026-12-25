"""Generate Luma as a procedural closed vessel with editable level-two relief and a protective brush mask."""
from sculpt import *
from math import sin,cos,pi,tau
import shutil
def lathe(name,profile,color,n=64,flute=False,loop=False):
    v=[];indices=[]
    for r,z in profile:
        for j in range(n):
            a=tau*j/n
            h=r+(.037*cos(16*a+1.4*z)*max(0,min(1,(r-.48)*3.8)) if flute else 0)
            v.append([h*sin(a),-h*cos(a),z])
    for i in range(len(profile) if loop else len(profile)-1):
        for j in range(n):
            a=i*n+j;b=i*n+(j+1)%n
            c=(b+n)%len(v);d=(a+n)%len(v)
            indices.extend([a,b,c,a,c,d])
    if not loop:
        for side in [0,1]:
            k=len(v);v.append([0,0,profile[-1 if side else 0][1]])
            for j in range(n):
                base=(len(profile)-1)*n*side
                a=base+j;b=base+(j+1)%n
                indices.extend([a,b,k] if side else [b,a,k])
    return dict(op='mesh',name=name,color=color,vertices_m=v,indices=indices)
def torus(r,z,t):
    return lathe('Brass inlay',[(r+t*cos(tau*j/10),z+t*sin(tau*j/10)) for j in range(10)],'#F6B452',96,loop=True)
def make():
    profile=[(.44,.17),(.52,.18),(.54,.23),(.52,.32),(.65,.44),(.81,.63),(.92,.85),(.97,1.06),(.975,1.2),(.95,1.35),(.89,1.5),(.78,1.65),(.6,1.79),(.45,1.89),(.36,1.99),(.34,2.09),(.35,2.21),(.4,2.32),(.49,2.39),(.5,2.44),(.46,2.47),(.41,2.45),(.39,2.41),(.31,2.31),(.26,2.18),(.25,2.04),(.3,1.93),(.46,1.78),(.72,1.56),(.85,1.31),(.87,1.06),(.81,.85),(.58,.52),(.38,.38)]
    ops=[lathe('Luma',profile,'#179C99',flute=True),torus(.486,2.445,.022),torus(.345,2.135,.014),torus(.35,2.18,.009),torus(.54,.224,.019)]
    for h,r,z,color in [(.15,1.27,.065,'#122F3D'),(.025,1.28,.134,'#E4A954'),(.026,1.24,.156,'#273C4B')]:
        ops.append(dict(op='cylinder',radius_m=r,height_m=h,segments=96,position_m=[0,0,z],color=color))
    ops.extend([dict(op='plane',name='Ground',size_m=[24,24,1],position_m=[0,0,-.012],color='#475567'),
         dict(op='box',name='Studio',size_m=[22,.1,9],position_m=[0,4,3],color='#1D293E'),
         dict(op='light',name='Rim',position_m=[-1.7,1,2.7],color='#B3FFFD',intensity=350),
         dict(op='light',name='Gold',position_m=[2.7,-2.2,2.6],color='#FFEDA7',intensity=150),
         dict(op='camera',name='Luma portrait',position_m=[0,-5.5,2.69],rotation_deg=[74.3,0,0],fov_deg=36)])
    points=[]
    for j in range(32):
        a=pi*j/32
        r=.962+.037*cos(16*a+1.45)
        points.append([r*sin(a),-r*cos(a),1.13+.14*cos(6*a)])
    with TemporaryDirectory() as tmp,Client(tmp) as c:
        root=Path(tmp);c.edit(0,ops)
        c.edit(1,[modify([dict(op='multires',level=2)])])
        c.edit(2,[modify([brush('draw',points_m=points,radius_m=.145,strength=.43,hardness=.24)])])
        c.edit(3,[modify([brush('mask',points_m=points,radius_m=.115,strength=1,hardness=.61)])])
        m=cage(c)
        print('Luma',m['vertices'],m['faces'],len(ops))
        project(c,'save_copy',4,'Luma.vela')
        c.call('export',project='p1',revision=4,filename='Luma.glb')
        c.call('preview',project='p1',revision=4,action='snapshot',camera='n13',preset='studio',filename='Luma.png')
        for f in root.glob('Luma.*'):shutil.copy(f,'evidence' if f.suffix=='.png' else 'examples')
if __name__=='__main__':make()
