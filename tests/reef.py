"""Recreate Reef with native seam, UV and transparent layer operations."""
from modifiers import *
import shutil
cuts=[[i+j,i+(j+1)%4] for i in (0,20) for j in range(4)]+[[i,i+4] for i in range(20)]
with TemporaryDirectory() as tmp,Client(tmp) as c:
    root=Path(tmp)
    shutil.copy('examples/Workshop.vela',root)
    project(c,'open',0,'Workshop.vela')
    navy='#102845'
    def mesh(*steps):return modify(list(steps),id='n4')
    c.edit(1,[dict(op='set_material',id='n1',color=navy,metallic=.12,roughness=.38),dict(op='rename',id='n4',name='Reef'),mesh(dict(op='seams',edges=cuts),dict(op='unfold'))])
    assert len(set(cage(c,"n4")["islands"]))==6
    def place(i,x,y,s=1.,d=0):
        return dict(op='uv_edit',faces=[i],offset=[x-(i%3+.5)/3,y-(i//3+.5)/3],scale_uv=[s,s],degrees=d)
    c.edit(2,[mesh(place(3,.167,.838),place(0,.101,.34,.53),place(4,.5,.838),place(5,.833,.838),place(2,.891,.375,1.06,90),place(1,.49,.375,1.88))])
    atlas=cage(c,'n4')['uv_faces']
    rev=3
    def commit(op):
        global rev
        c.edit(rev,[op]);rev+=1
    def layer(name,**kw):commit(dict(op='paint_layer',id='n4',action='add',name=name,**kw))
    def draw(i,r,col,paths,opacity=1):
        a,b,d,e=atlas[i]
        def uv(x,y):return [sum(k*p[j] for k,p in zip(((1-x)*(1-y),x*(1-y),x*y,(1-x)*y),(a,b,d,e))) for j in range(2)]
        commit(dict(op='paint_texture',id='n4',radius_px=r,color=col,opacity=opacity,hardness=1,paths=[[uv(x,y) for x,y in path] for path in paths]))
    from math import pi,sin,cos
    teal='#1DD5BE';cream='#FFF1BC';gold='#FFB33C';peach='#FF6140';blue='#1689AA'
    layer('Ocean',resolution=1024)
    for i in range(6,10):
        for j,color in enumerate([blue,teal,cream]):
            draw(i,2.5,color,[[(k/70,.39+.115*j+.15*sin(k*pi/35+.48*j)) for k in range(71)]])
        draw(i,2,gold,[[(.08*j,.81)] for j in range(1,12)])
    for i in range(2,6):draw(i,2,gold,[[(0,.46),(1,.46)]])
    for i in range(14,18):draw(i,1.5,teal,[[(0,.58),(1,.58)]])
    def circle(x,y,r,a=0,b=2*pi):return [(x+r*cos(a+(b-a)*k/70),y+r*1.23*sin(a+(b-a)*k/70)) for k in range(71)]
    draw(1,2,blue,[circle(.5,.5,.378),circle(.5,.5,.361),circle(.5,.5,.105),circle(.5,.5,.086)],.9)
    draw(1,2.2,teal,[circle(.5,.5,.369,a,a+.72) for a in [0,pi/2,pi,3*pi/2]])
    # Curving fish with tapered body and forked tail, drawn entirely with brush dabs and paths.
    for f,(name,body,shade,fin) in enumerate([('Ember koi',gold,peach,cream),('Jade koi',teal,blue,cream)]):
        layer(name)
        def pt(t,r):
            a=.18+pi*f+2.23*t
            return (.5+r*cos(a),.5+1.23*r*sin(a))
        def stroke(r,c,paths):draw(1,r,c,[[pt(t,d) for t,d in path] for path in paths])
        for sign in [-1,1]:
            stroke(3,shade,[[(.14,.227),(.2+j*.009,.227+sign*(.112+j*.002)),(.38,.23)] for j in range(16)])
            stroke(3,body,[[(.8,.223),(1,.223+sign*j*.004),(1.15+j*.004,.223+sign*(.125-j*.003))] for j in range(26)])
            stroke(1.5,fin,[[(.97,.223+sign*j*.007),(1.16+j*.008,.223+sign*(.121-j*.007))] for j in (1,4,7)])
        stroke(3.3,body,[[(k/161,.226-.098*cos(k*pi/343)**1.55),(k/161,.226+.098*cos(k*pi/343)**1.55)] for k in range(162)])
        stroke(55,body,[[(0,.226)]])
        stroke(26,shade,[[(.16,.216),(.21,.229)],[(.43,.246)],[(.61,.219)]])
        stroke(2,fin,[[(.28+j*.12,.226+sign*.026),(.31+j*.12,.226+sign*.015),(.28+j*.12,.226)] for j in range(4) for sign in [-1,1]])
        stroke(11,navy,[[(-.04,.226+r)] for r in [-.051,.051]])
        stroke(4,fin,[[(-.046,.226+r)] for r in [-.051,.051]])
        stroke(2.2,fin,[[(-.1,.22),(-.09,.23),(-.1,.24)],[(.03,.147),(.1,.153),(.16,.164)]])
    layer('Starlight',blend='screen',opacity=.93)
    draw(1,25,gold,[[(.5,.5)]])
    draw(1,2.8,cream,[circle(.5,.5,.062)]+[circle(x,y,r) for x,y,r in [(.11,.82,.026),(.16,.88,.012),(.885,.18,.03),(.956,.25,.01),(.12,.13,.017),(.88,.85,.017)]])
    draw(1,2.6,cream,[[(x-.025,y),(x+.025,y)] for x,y in [(.09,.24),(.91,.76),(.43,.525),(.57,.475)]]+ [[(x,y-.036),(x,y+.036)] for x,y in [(.09,.24),(.91,.76),(.43,.525),(.57,.475)]])
    project(c,'save_copy',rev,'Reef.vela')
    c.call('export',project='p1',revision=rev,filename='Reef.glb')
    c.call('export',project='p1',revision=rev,filename='Reef-Base.png',format='texture',ids=['n4'])
    c.call('preview',project='p1',revision=rev,action='snapshot',camera='n13',preset='studio',filename='Reef.png')
    for f in root.glob('Reef*'):shutil.copy(f,'evidence' if f.name=='Reef.png' else 'examples')
    print('Reef revision',rev)
