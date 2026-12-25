"""Dusk Key, stroke to encoded image over stdio with a warm worker."""
from modifiers import *
from bench import measure,summary
import hashlib,platform,shutil
scene=Path('examples/DuskKey.vela')
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
with TemporaryDirectory() as tmp, Client(tmp) as c:
    shutil.copy(scene,tmp)
    rev=project(c,'open',0,scene.name)['revision']
    def preview(rev):
        r=c.rpc('tools/call',dict(name='vela_preview',arguments=dict(project='p1',action='snapshot',revision=rev,camera='n13',preset='studio')))
        assert not r['isError']
        return r['structuredContent'],r['content'][1]['data']
    info,previous=preview(rev)
    def apply(i):
        c.edit(rev+i,[dict(op='paint_texture',id='n4',paths=[[[.25,.11],[.3,.15],[.35,.11]]],clip_islands=True,color=('#FF6600','#202736')[i%2],radius_px=10)])
        return preview(rev+i+1)
    samples=[]
    for i in range(105):
        elapsed,(d,image)=measure(apply,i)
        assert d['sent_geometry']==0 and d['sent_maps']==1 and image!=previous,d
        if i>=5:samples.append(elapsed)
        previous=image
    result=dict(binary=digest(BIN),worker=digest(BIN.with_name('vela-view'+BIN.suffix)),fixture=digest(scene),host=platform.platform(),warmups=5,last=d,timing=summary(samples))
    Path('evidence/paint-preview-Linux.json').write_text(json.dumps(result,indent=2))
    print('Stroke and snapshot',result['timing']['median_ms'],result['timing']['p95_ms'])
