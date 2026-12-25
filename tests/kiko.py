"""Kiko, a pocket owl. Sculpt the head and body directly from one sphere."""
from sculpt import *
import shutil
def make():
    ink='#152139';cream='#FFECC2';gold='#F9A437';jade='#158581';peacock='#105258'
    ops=[]
    def orb(name,at,scale,color,rot=0,**kw):
        ops.append(dict(op='sphere',name=name,position_m=at,scale=scale,radius_m=1,segments=36,rings=20,color=color,rotation_deg=[0,rot,0],**kw))
    orb('Kiko',[0,0,1.15],[1,.84,1.08],jade)
    for sign in [-1,1]:
        x=.345*sign
        orb('Ivory mask',[x,-.664,1.35],[.379,.174,.401],cream,sign*17)
        orb('Amber iris',[x,-.806,1.34],[.229,.069,.229],gold)
        orb('Pupil',[x,-.852,1.342],[.167,.061,.174],ink)
        orb('Catchlight',[x-.049,-.910,1.413],[.047,.024,.047],'#FFFAED')
        orb('Spark',[x+.072,-.91,1.3],[.018,.012,.018],cream)
        orb('Wing',[sign*.851,-.222,.947],[.186,.407,.538],peacock,-sign*15)
        for j in range(3):
            orb('Talon',[sign*(.232+j*.122),-.416,.198],[.078,.169,.092],gold)
    orb('Bill',[0,-.837,1.14],[.104,.134,.165],gold)
    for row,n in enumerate([3,4,3]):
        for j in range(n):
            x=(j-(n-1)*.5)*.175
            z=.895-row*.156
            y=-.84*math.sqrt(1-x*x-((z-1.15)/1.08)**2)
            for side in [-1,1]:
                orb('Feather',[x+.028*side,y+.005,z],[.027,.025,.066],'#8ED6B7',side*33)
    for z,h,r,col in [(.05,.13,1.26,ink),(.112,.029,1.24,gold),(.134,.04,1.19,peacock)]:
        ops.append(dict(op='cylinder',radius_m=r,height_m=h,segments=80,name='Plinth',position_m=[0,0,z],color=col))
    ops.extend([dict(op='plane',name='Studio',size_m=[20,20,1],position_m=[0,0,-.016],color='#D6C8B4'),
        dict(op='box',size_m=[20,.12,8],name='Backdrop',position_m=[0,5,3],color='#213250'),
        dict(op='light',name='Fill',position_m=[2,-3,4],color='#FFF4DE',intensity=165),
        dict(op='light',name='Rim',position_m=[-1.5,1,3],color='#8AF7FF',intensity=210),
        dict(op='camera',name='Portrait',fov_deg=34.5,position_m=[.68,-5.6,2.27],rotation_deg=[78.58,0,6.9])])
    strokes=[
      brush('grab',points_m=[[.675,-.1,.72]],delta_m=[.18,-.06,.36],radius_m=.46,strength=.75,hardness=.18,detail_m=.073),
      brush('grab',points_m=[[.81,-.14,.99]],delta_m=[.08,-.03,.16],radius_m=.30,strength=.8,hardness=.07),
      brush('draw',points_m=[[.35,-.92,.18]],radius_m=.43,strength=.82,invert=True,detail_m=.08),
      brush('clay',points_m=[[.12,-.78,.61],[.32,-.73,.62],[.51,-.65,.58],[.66,-.53,.52]],radius_m=.205,strength=.59,detail_m=.052),
      brush('crease',points_m=[[.17,-.69,.72],[.34,-.63,.7],[.48,-.56,.66]],radius_m=.14,strength=.54,detail_m=.044),
      brush('inflate',points_m=[[.54,-.76,-.32]],radius_m=.367,strength=.34),
      brush('smooth',points_m=[[.21,-.68,.66]],radius_m=.39,strength=.38),
    ]
    with TemporaryDirectory() as tmp,Client(tmp) as c:
        root=Path(tmp)
        c.edit(0,ops)
        for i,s in enumerate(strokes):c.edit(i+1,[modify([s])])
        rev=len(strokes)+1
        m=cage(c);print('Kiko',m['vertices'],m['faces'],'camera',len(ops))
        project(c,'save_copy',rev,'Kiko.vela')
        c.call('export',project='p1',revision=rev,filename='Kiko.glb')
        c.call('preview',project='p1',revision=rev,action='snapshot',camera='n'+str(len(ops)),preset='studio',filename='Kiko.png')
        for f in root.glob('Kiko.*'):shutil.copy(f,'evidence' if f.suffix=='.png' else 'examples')
if __name__=='__main__':make()
