"""Generate the high and baked versions of a carved perfume flacon."""
from detail import *
from luma import lathe,torus,pi,tau,cos,sin
def body(n=192,rings=96):
    vs=[];idx=[]
    for i in range(1,rings):
        t=pi*(i/rings-.5)
        z=1.15+.98*sin(t)
        for j in range(n):
            a=tau*j/n
            # Alternating flutes, fine engraved grooves and a smooth shoulder.
            x=18*a-5.4*sin(t)
            r=cos(t)*(1+.024*cos(x)-.011*cos(2*x)+.005*cos(3*x))
            vs.append([round(r*sin(a),7),round(-r*cos(a),7),round(z,7)])
        if i>1:
            for j in range(n):
                a=(i-2)*n+j;b=(i-2)*n+(j+1)%n
                idx.extend([a,b,b+n,a,b+n,a+n])
    for side in [0,1]:
        p=len(vs);vs.append([0,0,1.15+.98*(2*side-1)])
        for j in range(n):
            a=side*(rings-2)*n
            x,y=a+j,a+(j+1)%n
            idx.extend([x,y,p] if side else [y,x,p])
    return dict(op='mesh',name='Solis  /  Fluted body',vertices_m=vs,indices=idx,material='$glaze')
def ops():
    gold='#F2B667';ink='#132231'
    return [dict(op='material',ref='glaze',name='Verdigris',color='#1DACA1',roughness=.35,metallic=.31),
            body(),lathe('Neck',[(.43,2),(.43,2.07),(.34,2.1),(.27,2.17),(.27,2.25)],gold),
            lathe('Onyx',[(.277,2.17),(.277,2.26),(.33,2.29),(.33,2.47),(.31,2.5)],ink),
            torus(.32,2.48,.018),torus(.28,2.22,.012),
            lathe('Foot',[(.55,.14),(.56,.21),(.48,.26),(.4,.27)],gold),
            lathe('Plinth',[(1.26,.001),(1.26,.12),(1.24,.15)],ink,96),torus(1.26,.075,.012),
            dict(op='plane',name='Slate',size_m=[32,32,1],position_m=[0,0,-.01],color='#1B2A40'),
            dict(op='box',name='Backdrop',size_m=[32,.2,12],position_m=[0,3.8,3],color='#203149'),
            dict(op='light',name='Rim',position_m=[-1.8,1.1,2.8],color='#BDFFFF',intensity=420),
            dict(op='light',name='Key',position_m=[2.2,-2.7,3.4],color='#FFDFAD',intensity=220),
            dict(op='camera',name='Solis',position_m=[0,-5.35,2.54],rotation_deg=[76.6,0,0],fov_deg=36)]
def build():
    with TemporaryDirectory() as tmp,Client(tmp) as c:
        root=Path(tmp)
        # Put the active object first for scripted selection.
        scene=ops();scene[1].pop('material');scene[1]['color']='#1DACA1'
        scene[0],scene[1]=scene[1],scene[0]
        scene.append(dict(op='bind_material',id='n1',material='$glaze'))
        c.edit(0,scene)
        save(c,1,'SolisHigh')
        c.edit(1,[modify([dict(op='retopology',target_faces=768),dict(op='optimize_mesh'),dict(op='unwrap',padding=.11)])])
        m=cage(c);print(m['vertices'],m['faces'])
        c.edit(2,[dict(op='bake_normals',id='n1',resolution=512)])
        save(c,3,'Solis')
        c.call('export',project='p1',revision=3,filename='Solis-Normal.png',format='normal',ids=['n1'])
        c.call('preview',project='p1',revision=3,action='snapshot',camera='n14',preset='studio',filename='Solis.png')
        for f in root.glob('Solis*'):shutil.copy(f,'evidence' if f.name=='Solis.png' else 'examples')
if __name__=='__main__':build()
