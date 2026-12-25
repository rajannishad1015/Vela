"""Release latency, measured over stdio. Undo and fixture verification are outside the timer."""
from detail import *
from bench import measure,summary,memory
from hashlib import sha256
import platform
def digest(p):return sha256(p.read_bytes()).hexdigest()
fixture=Path('examples/Luma.vela')
report=dict(binary=digest(BIN),worker=digest(BIN.with_name('vela-view'+BIN.suffix)),fixture=digest(fixture),host=platform.platform(),warmups=5)
def run():
 with TemporaryDirectory() as tmp,Client(tmp) as c:
    shutil.copy(fixture,tmp)
    rev=project(c,'open',0,'Luma.vela')['revision']
    initial=cage(c)
    assert initial['faces']==69632
    report['vertices']=initial['vertices'];report['faces']=initial['faces']
    draw=brush(strength=.32,mirror_x=False,radius_m=.18,points_m=[[x,-.85,1.54] for x in [-.1,-.05,0,.05,.1]])
    def snap():
        r=c.rpc('tools/call',dict(name='vela_preview',arguments=dict(action='snapshot',project='p1',revision=rev,camera='n13',preset='studio')))
        assert not r['isError'] and r['structuredContent']['width']==960
        return r['content'][1]['data']
    for name,steps in [('draw',[draw]),('mask',[dict(draw,brush='mask')]),('coarse',[level(1)]),('remesh',[apply,mask('clear'),voxel(.05)]),('reduce',[apply,mask('clear'),reduce_mesh(.6)]),('draw_image',[draw])]:
        timings=[]
        if name=='draw_image':original=snap()
        def edit():
            nonlocal rev
            rev=c.edit(rev,[modify(steps)])['revision']
            if name=='draw_image':assert snap()!=original
        for i in range(105):
            t,_=measure(edit)
            if i>=5:timings.append(t)
            if i==0:faces=cage(c)['faces']
            rev=c.call('history',project='p1',expected_revision=rev,request_id='u'+str(rev),action='undo')['revision']
            if name=='draw_image':assert snap()==original
        assert cage(c)['faces']==69632
        report[name]=dict(summary(timings),result_faces=faces)
        print(name,faces,report[name]['median_ms'],report[name]['p95_ms'],flush=True)
    report['core_after']=memory(c.p)
    Path('evidence/detail-Linux.json').write_text(json.dumps(report,indent=2))
if __name__=='__main__':run()
