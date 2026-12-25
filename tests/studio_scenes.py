"""Original procedural product and architectural details. Use only public Vela edits."""
from client import Client
from pathlib import Path
from math import sin,cos,pi,sqrt
from random import Random
import shutil,json,tempfile

def add(p,q):return tuple(a+b for a,b in zip(p,q))
def mul(p,f):return tuple(a*f for a in p)
def unit(v):return mul(v,1/sqrt(sum(a*a for a in v)))
def cross(a,b):return (a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0])
def tube(v,idx,points,radii,sides=8):
    normal=(0,0,1) if abs(points[0][2]-points[-1][2])<.01 else (1,0,0)
    for i,p in enumerate(points):
        tangent=unit(add(points[min(i+1,len(points)-1)],mul(points[max(i-1,0)],-1)))
        b=unit(cross(tangent,normal));normal=unit(cross(b,tangent))
        start=len(v)
        for j in range(sides):
            a=j*2*pi/sides
            v.append(add(p,mul(add(mul(normal,cos(a)),mul(b,sin(a))),radii[i])))
            if i:
                k=start+j;l=start+(j+1)%sides
                idx.extend((k-sides,l-sides,k,k,l-sides,l))
def tag(i,*tags):ops.append(dict(op='tag',id='n'+str(i),tags=tags))
def box(name,pos,size,mat,parent=None,rot=(0,0,0),tags=()):
    ops.append(dict(op='box',name=name,position_m=pos,size_m=size,material=mat,parent=parent,rotation_deg=rot,tags=tags))
def mesh(name,v,idx,mat,**kw):
    ops.append(dict(op='mesh',name=name,vertices_m=[[round(c,6) for c in p] for p in v],indices=idx,material=mat,**kw))
def lamp(d):
    for i,t in [(2,'brushed'),(4,'opal'),(5,'stone'),(7,'fabric')]:tag(i,t)
    path=[(-.064,.09,.013),(-.084,.12,.004),(-.16,.172,.003),(-.245,.16,.003),(-.31,.128,.003),(-.37,.129,.003),(-.43,.193,.003),(-.59,.32,.003),(-1.5,.45,.003)]
    for _ in range(3):
        path=[path[0]]+[add(mul(a,t),mul(b,1-t)) for a,b in zip(path,path[1:]) for t in (.75,.25)]+[path[-1]]
    v=[];idx=[]
    tube(v,idx,path,[.0027]*len(path),12)
    mesh('Braided cord',v,idx,'n3',parent='n9')
    for i in range(2):
        for j in range(10):
            box('Deckle',(.001,-.1562,.006+.0031*j),(.23,.0004,.00022),'n8','n'+str(28+4*i))
def garden(d):
    for i,t in [(1,'plaster'),(5,'fabric'),(6,'wood'),(7,'fabric'),(8,'water'),(10,'stone')]:tag(i,t)
    for i,n in d['nodes'].items():
        if n['name']=='Plinth':
            x,y,z=n['pos']
            for dx in [-1.1,1.1]:
                for dy in [-.35,.35]:box('Foot',(x+dx,y+dy,z-.1),(.08,.08,.055),'n2','n'+str(n['parent']))
        if n['name'] in ('Seat','Arm','Backrest'):tag(i,'cushion')
    for m,c in [('leaf','384C2D'),('trunk','514031'),('moss','66713F'),('accent','A46334')]:
        ops.append(dict(op='material',name=m,ref=m,color='#'+c,roughness=.69))
    for x,y,z,parent in ((2,1.61,3.56,'n13'),(-.3,1.74,.21,'n255'),(.26,1.88,.21,'n138'),(-2.69,2.65,.21,'n138')):
        for a in [-1,1]:box('Throw pillow',(x+.92*a,y-.07,z+.61),(.44,.24,.44),'$accent' if a>0 else 'n5',parent,(-12,7*a,9*a),['cushion'])
    for x in [-.6,-.3,0,.3,.6]:
        box('Gallery fin',(x+1.3,2.56,1.61),(.16,.18,2.8),'n6','n255')
    box('Oak console',(0,2.48,.61),(2.7,.4,.8),'n6','n255')
    box('Frame',(-.33,2.63,1.84),(1.15,.08,1.09),'n2','n255')
    for i,mat in enumerate(['n7','n12','n8','n2']):
        box('Print',(-.33,2.58,1.49+.235*i),(1.03,.015,.235),mat,'n255')
    for i in range(22):
        box('Oak acoustic fin',(4.2-i*.145,5.79,5.02),(.082,.092,2.91),'n6','n13')
    for i in range(7):
        box('Pool edge',(-7.52+i*1.19,-5.36,-.002),(1.182,.3,.06),'n1')
    for i in range(6):
        box('Pool edge',(.31,-6.11-i*1.15,-.002),(.28,1.142,.06),'n1')
    box('Boundary wall',(0,8.5,1.3),(43,.24,2.6),'n1')
    for sign in [-1,1]:
        box('Boundary return',(sign*12,3,1.1),(.24,12,2.2),'n1')
    box('Lawn',(-5.61,-1.93,.07),(5.85,1.17,.15),'$leaf')
    for y in [-2.54,-1.31]:box('Planter',(-5.61,y,.09),(5.98,.09,.2),'n1')
    for x in [-8.55,-2.67]:box('Planter',(x,-1.93,.09),(.09,1.23,.2),'n1')
    rng=Random(521)
    def leaf(v,idx,p,length):
        a=rng.random()*2*pi
        width=length*.145
        u=(length*cos(a),length*sin(a),length*rng.uniform(-.52,.9))
        w=(-width*sin(a),width*cos(a),0)
        middle=add(p,mul(u,.46));i=len(v)
        v.extend([p,add(middle,w),add(p,u),add(middle,mul(w,-1)),add(middle,(0,0,width*.27))])
        idx.extend([i,i+4,i+1,i+1,i+4,i+2,i+2,i+4,i+3,i+3,i+4,i])
    v=[];idx=[]
    for i in range(820):leaf(v,idx,(rng.uniform(-8.41,-2.8),rng.uniform(-2.39,-1.41),rng.uniform(.14,.25)),rng.uniform(.09,.22))
    mesh('Ground cover',v,idx,'$moss')
    branches=[];faces=[];leaves=[];ids=[]
    def branch(p,dir,length,r,depth):
        q=add(p,mul(dir,length))
        mid=add(add(p,mul(dir,length*.5)),(rng.uniform(-.09,.09),rng.uniform(-.09,.09),0))
        tube(branches,faces,[p,mid,q],[r,.8*r,.55*r],6)
        if not depth:
            for i in range(26):
                leaf(leaves,ids,add(q,tuple(rng.uniform(-.33,.33) for j in range(3))),rng.uniform(.12,.28))
            return
        for i in range(3):
            a=i*2*pi/3+rng.uniform(-1,1)+depth
            v=unit(add(dir,(cos(a)*.86,sin(a)*.86,rng.uniform(-.32,.27))))
            branch(q,v,length*rng.uniform(.53,.83),r*.6,depth-1)
    branch((0,0,0),(.03,.06,1),2.3,.15,4)
    for title,vertices,indices,m,ref in [('Branches',branches,faces,'$trunk','branches'),('Canopy',leaves,ids,'$leaf','foliage')]:
        mesh(title,vertices,indices,m,position_m=[11.2,3.9,0],ref=ref)
        for x,y,scale,angle in [(-11.1,4,.86,88),(-11,6,1.12,125),(11,7,1.18,25),(10.9,9,.87,165),(-9,8,.81,178)]:
            ops.append(dict(op='instance',name=title,source='$'+ref,position_m=[x,y,0],rotation_deg=[0,0,angle],scale=[scale]*3))
if __name__=='__main__':
    for src,dst,fn in [('Courtyard','Terrace',garden),('OrbitStudio','Aster',lamp)]:
        ops=[]
        d=json.loads(Path('examples',src+'.vela').read_text())
        fn(d)
        with tempfile.TemporaryDirectory() as tmp,Client(tmp) as c:
            shutil.copy('examples/'+src+'.vela',tmp)
            rev=c.call('project',action='open',project='p1',expected_revision=0,filename=src+'.vela')['revision']
            print(dst,len(ops),len(json.dumps(ops)))
            c.edit(rev,ops)
            c.call('project',action='save_copy',project='p1',expected_revision=rev+1,filename=dst+'.vela')
            shutil.copy(Path(tmp,dst+'.vela'),'examples')
