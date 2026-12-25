"""Build DuskKey with only native MCP strokes. No external texture asset."""
from modifiers import *
import shutil
with TemporaryDirectory() as tmp,Client(tmp) as c:
    root=Path(tmp)
    shutil.copy('examples/Workshop.vela',root)
    project(c,'open',0,'Workshop.vela')
    navy='#172945';cyan='#8BE5DB';coral='#FF7257';gold='#FFB34D';cream='#FFF0C4'
    c.edit(1,[dict(op='set_material',id='n1',color=navy,metallic=.08,roughness=.42),dict(op='rename',id='n4',name='Dusk Key'),modify([dict(op='unwrap',padding=.06)],id='n4')])
    atlas=cage(c,'n4')['uv_faces']
    strokes=[]
    def stroke(i,r,color,paths):
        a,b,d,e=atlas[i]
        def uv(x,y):return [sum(k*p[j] for k,p in zip(((1-x)*(1-y),x*(1-y),x*y,(1-x)*y),(a,b,d,e))) for j in range(2)]
        strokes.append(dict(op='paint_texture',id='n4',radius_px=r,hardness=1,color=color,clip_islands=True,paths=[[uv(x,y) for x,y in path] for path in paths]))
    # Retro sun, narrow gaps and ridges. Local face coordinates start at lower left.
    stroke(1,47,gold,[[(.5,.566)]])
    stroke(1,3.4,coral,[[ (.5-d,y),(.5+d,y)] for y,d in [(.535,.238),(.463,.225),(.391,.201),(.319,.148)]])
    stroke(1,1.75,navy,[[ (.205,y),(.795,y)] for y in [.504,.431,.358]])
    ridge=[(.042,.31),(.25,.57),(.39,.38),(.47,.48),(.565,.36),(.715,.625),(.958,.32)]
    def fill(pts):
        result=[]
        for (x0,y0),(x1,y1) in zip(pts,pts[1:]):
            for j in range(math.ceil((x1-x0)*133)):
                x=x0+j/133;y=y0+(x-x0)/(x1-x0)*(y1-y0)
                result.append([(x,.09),(x,y)])
        return result
    stroke(1,1.45,navy,fill(ridge))
    stroke(1,2.25,cream,[ridge,[(.191,.495),(.25,.47),(.292,.51)],[(.644,.5),(.708,.47),(.74,.522),(.802,.515)]])
    stroke(1,1.7,cyan,[[ (.13,.26),(.335,.312),(.52,.185),(.69,.33),(.88,.24)],[(.27,.16),(.416,.16)],[(.604,.16),(.72,.16)]])
    stroke(1,1.6,cream,[[(x,y)] for x,y in [(.1,.6),(.168,.852),(.295,.815),(.88,.83),(.82,.665),(.923,.534),(.375,.919),(.655,.915)]])
    for x,y in [(.17,.7),(.835,.77)]:
        stroke(1,1.2,cream,[[(x-.03,y),(x+.03,y)],[(x,y-.04),(x,y+.04)]])
    for i in [6,7,8,9]:
        for j,col in enumerate([coral,gold,cream]):
            y=.24+j*.155
            stroke(i,2.3,col,[[(0.001,y),(.4,y),(.475,y+.195),(.999,y+.195)]])
        stroke(i,1.6,cyan,[[(.07+.047*j,.75),(.07+.047*j,.88)] for j in range(5)])
    for i in [2,3,4,5]:
        stroke(i,1.7,cyan,[[ (.01,.52),(.99,.52)]])
    strokes[0]['resolution']=1024
    rev=2
    for i in range(0,len(strokes),8):
        c.edit(rev,strokes[i:i+8]);rev+=1
    project(c,'save_copy',rev,'DuskKey.vela')
    c.call('export',project='p1',revision=rev,filename='DuskKey.glb')
    c.call('export',project='p1',revision=rev,filename='DuskKey-Base.png',format='texture',ids=['n4'])
    c.call('preview',project='p1',revision=rev,action='snapshot',camera='n13',preset='studio',filename='DuskKey.png')
    for f in root.glob('DuskKey*'):
        shutil.copy(f,'evidence' if f.name=='DuskKey.png' else 'examples')
    print('DuskKey',rev,len(strokes),'strokes,',len(atlas),'islands')
