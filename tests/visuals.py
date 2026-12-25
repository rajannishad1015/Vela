"""Build editable visual test projects through MCP."""
from client import Client
from pathlib import Path
from math import sin,cos,atan2,degrees,hypot
import shutil,tempfile,json
ops=[]
def emit(op,name,**kw):
    ops.append(dict(op=op,name=name,**kw))
    return 'n'+str(len(ops))
palette=[('plaster','E1E0DB',0,.78),('frame','262A34',.6,.21),('bronze','BE854F',.76,.29),
 ('glass','89ACC8',.5,.09),('linen','BCAC96',0,.72),('oak','996141',0,.62),
 ('velvet','92443D',0,.7),('water','38657A',.53,.15),('light','FFD397',0,.8),
 ('sand','C4C0B6',0,.9),('wall','E4BC8A',0,.7),('slate','545968',.18,.52)]
def materials():
    for m,c,metal,rough in palette:
        tags={'glass':['glass'],'light':['emissive']}.get(m,[])
        emit('material',m.title(),color='#'+c,ref=m,metallic=metal,roughness=rough,tags=tags)
def group(ref,name,pos=(0,0,0),yaw=0):
    global parent
    emit('group',name,ref=ref,position_m=pos,rotation_deg=[0,0,yaw])
    parent='$'+ref
shared={}
def box(name,pos,size,mat,rot=(0,0,0)):
    key=(name,tuple(size))
    args=dict(parent=parent,position_m=pos,rotation_deg=rot,material='$'+mat)
    if key in shared:return emit('instance',name,source='$'+shared[key],**args)
    shared[key]='geo'+str(len(shared))
    return emit('box',name,ref=shared[key],size_m=size,**args)
def cam(name,pos,target,fov):
    dx,dy,dz=[a-b for a,b in zip(pos,target)]
    return emit('camera',name,position_m=pos,rotation_deg=[90-degrees(atan2(dz,hypot(dx,dy))),0,degrees(atan2(dx,-dy))],fov_deg=fov)
def window(x,y,z,width,h,count):
    w=width/count
    for i in range(count):box('Glazing',(x-width/2+(i+.5)*w,y,z),(w-.05,.018,h-.04),'glass')
    for i in range(count+1):box('Mullion',(x-width/2+i*w,y,z),(.052,.09,h),'frame')
    for sign in [-1,1]:box('Track',(x,y,z+sign*(h-.07)/2),(width,.09,.07),'frame')
def sofa(x,y,z,m):
    box('Plinth',(x,y,z+.12),(2.6,.85,.16),'frame')
    for i in range(3):
        box('Seat',(x+(i-1)*.86,y,z+.32),(.84,.88,.22),m)
        box('Backrest',(x+(i-1)*.86,y+.36,z+.62),(.84,.23,.57),m,(-9,0,0))
    for side in [-1,1]:box('Arm',(x+side*1.34,y,z+.45),(.16,.9,.45),m)
def villa():
    materials()
    group('upper','Cantilever',(2.75,-.75,0),-14)
    for z in [3.44,6.61]:box('Fascia',(0,3,z),(10.6,6.4,.215),'plaster')
    for x in [-5.19,5.19]:
        box('Return',(x,3,5.03),(.22,6.4,3.04),'plaster')
        for i in range(20):box('Linen fold',((4.96-i*.049)*(1 if x>0 else -1),.36+.061*sin(i*2),5.02),(.058,.12,2.91),'linen',(0,0,20*sin(i*2)))
    box('Upper lining',(0,5.98,5),(10.2,.16,3.08),'wall')
    window(0,.15,5.025,10.15,2.95,4)
    sofa(2,1.61,3.56,'velvet')
    for x in [-4,0,4]:
        for y in [.05,3]:box('Downlight',(x,y,3.325),(.19,.18,.032),'light')
    for i in range(52):box('Ceiling batten',(-4.96+i*.194,3,6.47),(.073,5.6,.063),'oak')
    box('Pendant',(0,2.9,6.3),(3.5,1.6,.05),'light')
    group('base','Gallery',(2.77,.4,0),-4)
    box('Floor',(0,3,.105),(9.55,6,.21),'plaster')
    for x in [-4.69,4.69]:box('Pier',(x,3,1.76),(.18,6,3.15),'plaster')
    box('Gallery wall',(0,5.98,1.78),(9.3,.1,3.18),'wall')
    box('Soffit',(0,3.2,3.30),(9.5,6.45,.14),'plaster')
    window(0,.15,1.72,9.23,3,3)
    for i in range(17):
        x=2.9-i*.26;z=.31+i*.183
        box('Tread',(x,4.4,z),(.286,1.12,.064),'oak')
        if i%2==0:box('Baluster',(x,3.86,z+.44),(.024,.024,.9),'frame')
    box('Rail',(.82,3.86,2.67),(5.17,.044,.05),'frame',(0,35.15,0))
    sofa(-2.69,2.65,.21,'linen')
    sofa(.26,1.88,.21,'linen')
    box('Dining table',(3.05,1.73,1),(2.28,1.08,.093),'oak')
    for i in [-1,1]:
        for j in [-1,1]:
            box('Table support',(3.05+.96*i,1.73+.43*j,.6),(.052,.052,.8),'frame')
            x=3.05+i*.59;y=1.73+j*.73
            box('Dining seat',(x,y,.64),(.46,.44,.07),'oak')
            box('Chair back',(x,y+j*.19,.91),(.46,.05,.49),'oak')
            for a in [-1,1]:
                for b in [-1,1]:box('Chair leg',(x+.19*a,y+.18*b,.42),(.031,.031,.42),'frame')
    for i in range(14):
        x=-.7+.37*sin(i*2.4);y=2.2+.34*cos(i*2.4);h=.39+i*.071
        box('Cable',(x,y,3.22-h/2),(.012,.012,h),'frame')
        emit('sphere','Drop',parent=parent,position_m=[x,y,3.22-h],radius_m=.082,segments=14,rings=8,material='$light')
    group('west','West lantern',(-5.25,.05,0),23)
    box('Lantern',(.6,4.4,4.15),(4.9,3.4,8.3),'plaster')
    box('Pier',(-2.72,3,1.62),(.23,6,3.24),'plaster')
    box('West wall',(0,5.5,1.6),(5.6,.3,3.2),'wall')
    box('Threshold',(0,2.6,.1),(5.7,5.7,.2),'plaster')
    for z in [3.18,6.24]:box('West fascia',(0,2.42,z),(6.29,6.46,.23),'plaster')
    for x,w in [(-1.96,2.37),(1.64,3.01)]:box('West screen',(x,2.4,4.72),(w,6.42,2.92),'plaster')
    box('Slit window',(-.32,-.62,4.72),(.92,.09,2.83),'light')
    window(.1,.42,1.635,5.31,2.87,2)
    sofa(-.3,1.74,.21,'velvet')
    for i in range(3):box('Can light',(-2+i*1.76,-.51,3.05),(.16,.14,.05),'light')
    group('site','Pool court')
    box('Core',(-2.27,2.86,3.05),(1.16,6,6.1),'plaster')
    box('Pool',(-3.8,-8.6,-.09),(8.1,6.3,.14),'water')
    for i in range(23):
        for j in range(11):
            x=(i-11)*.95;y=-.28-j*.94
            if -8.1<x<.72 and y<-5:continue
            box('Paving',(x,y,-.067),(.938,.928,.13),'sand')
    for i in range(84):box('Screen slat',(-10.9+.262*i,7,1.25),(.11,.12,2.5),'oak')
    emit('light','Warm key',position_m=[1,2.3,2.85],intensity=260,color='#FFCF97')
    for i,p in enumerate([(3,1.65,5.78),(-5,1.82,2.63),(-1.15,2.8,5.40)]):
        emit('light','Interior '+str(i),position_m=p,intensity=515,color='#FFBB75')
    assert cam('Pool terrace',(-1.15,-16.4,1.35),(-.25,.3,3.55),36)=='n583'
    cam('Garden oblique',(12,-19,6),(-.3,1.8,2.9),32)
def samples():
    materials()
    group('board','Swatches')
    for i,(mat,*_) in enumerate(palette):
        x=(i%4-1.5)*1.52;z=(1-i//4)*1.45
        box('Tile',(x,.17,z),(1.48,.15,1.41),'slate')
        emit('sphere',mat.title(),parent=parent,position_m=[x,-.23,z],radius_m=.56,segments=64,rings=36,material='$'+mat)
    cam('Material board',(0,-10,0),(0,0,0),27)
def orbit():
    cam('Side elevation',(1.48,.1,.41),(.08,.05,.28),31)
    cam('Switch detail',(.24,-.41,.27),(.061,-.04,.043),23)
if __name__=='__main__':
    for name,fn in [('Courtyard',villa),('Swatches',samples),('OrbitStudio',orbit)]:
        ops.clear();shared.clear();fn()
        with tempfile.TemporaryDirectory() as tmp,Client(tmp) as c:
            rev=0
            if fn is orbit:
                shutil.copy('examples/Orbit.vela',tmp)
                rev=c.call('project',project='p1',expected_revision=0,action='open',filename='Orbit.vela')['revision']
            c.edit(rev,ops)
            c.call('project',action='save_copy',project='p1',expected_revision=rev+1,filename=name+'.vela')
            shutil.copy(Path(tmp,name+'.vela'),'examples')
            print(name,len(ops))
