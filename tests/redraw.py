"""Lossless comparison with a separate full-render worker across edit sequences."""
from client import Client,BIN
from pathlib import Path
import tempfile,os,shutil,hashlib,json,math
FULL=960*540
def run(scene,force):
    if force:os.environ['VELA_FULL_REDRAW']='1'
    else:os.environ.pop('VELA_FULL_REDRAW',None)
    with tempfile.TemporaryDirectory() as tmp,Client(tmp) as c:
        src=Path('examples',scene+'.vela')
        shutil.copy(src,tmp)
        rev=c.call('project',action='open',project='p1',expected_revision=0,filename=src.name)['revision']
        camera='n583' if scene!='Reef' else 'n13'
        frames=[]
        def snap(ops=(),**extra):
            nonlocal rev
            if ops:
                rev=c.edit(rev,ops)['revision']
            path='Frame'+str(len(frames))+'.png'
            args=dict(project='p1',revision=rev,action='snapshot',camera=camera,preset='studio',filename=path)
            result=c.call('preview',**(args|extra))
            png=(Path(tmp)/path).read_bytes()
            pixels=result.get('redraw_pixels',FULL)
            assert not force or pixels==FULL
            frames.append((hashlib.sha256(png).hexdigest(),pixels))
        snap()
        if scene=='Courtyard':
            def shift(x,y=.15,z=5.025,id='n65',**kw):
                return dict(op='transform',id=id,position_m=[x,y,z],**kw)
            for k in range(16):
                snap([shift(.28*(-1)**k if k<4 else .36*math.cos(k),.15+.15*math.sin(k),5+.2*math.cos(k*.7),rotation_deg=[k*1.1,0.,12.5*k])])
            snap([shift(.1),shift(.45,id='n66')])
            snap([shift(.12)],preset='clay')
            snap([shift(.4)],preset='clay')
            snap([shift(.18)],camera='front')
            snap([shift(.11)],selected='n65')
            snap([shift(-.2)],preset='wire')
            snap([shift(-.12)],preset='wire')
            snap([shift(.12)],preset='dusk')
            snap([shift(-.19)],preset='dusk')
            snap([shift(.15,id='n13')])
            snap([shift(39)])
            snap([shift(0)])
            snap([dict(op='box',size_m=[.5,.7,.4])])
            snap([dict(op='set_material',id='n2',color='#807060')])
        elif scene=='Reef':
            for k in [1,2,3,4,1,3]:
                snap([dict(op='paint_layer',id='n4',action='set',layer=k,visible=k in [1,3] and len(frames)>4)])
            snap([dict(op='paint_texture',id='n4',layer=1,color='#DA523C',paths=[[[.4,.3],[.57,.42]]],radius_px=16)])
        else:
            snap([dict(op='transform',id='n65',position_m=[.1,.15,5.025])])
            snap([dict(op='transform',id='n65',position_m=[.15,.15,5.025])],lighting=dict(rotation_deg=20))
            snap([dict(op='transform',id='n65',position_m=[.2,.15,5.025])],lighting=dict(rotation_deg=20))
        return frames
if __name__=='__main__':
    for scene in ['Courtyard','Reef','Solstice']:
        normal,reference=run(scene,False),run(scene,True)
        bad=[i for i,(a,b) in enumerate(zip(normal,reference)) if a[0]!=b[0]]
        areas=[x[1] for x in normal]
        print(scene,len(normal),'frames, changed pixels budget',areas,'mismatches',bad,flush=True)
        assert not bad
        if scene=='Courtyard':
            assert min(areas)<FULL and len(set(a[0] for a in normal))>15
            assert all(areas[i]==FULL for i in (18,20,21,22,23,24,26,27,28,29))
        if scene=='Solstice':assert all(a==FULL for a in areas)
