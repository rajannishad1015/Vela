"""Five warmups, 100 measured edits on the same initial sculpture, undo outside timer."""
from sculpt import *
from bench import measure,summary,memory
from hashlib import sha256
import platform,shutil
def digest(p):return sha256(p.read_bytes()).hexdigest()
fixture=Path('examples/Kiko.vela')
result=dict(binary=digest(BIN),worker=digest(BIN.with_name('vela-view'+BIN.suffix)),fixture=digest(fixture),host=platform.platform(),warmups=5)
with TemporaryDirectory() as tmp,Client(tmp) as c:
    shutil.copy(fixture,tmp)
    rev=project(c,'open',0,'Kiko.vela')['revision']
    initial=cage(c)
    result['vertices']=initial['vertices']
    result['faces']=initial['faces']
    for name,dynamic,preview in [('draw',False,False),('dyne',True,False),('dyne_image',True,True)]:
        times=[]
        def snap():
            frame=c.rpc('tools/call',dict(name='vela_preview',arguments=dict(action='snapshot',project='p1',revision=rev,camera='n48',preset='studio')))
            assert not frame['isError']
            return frame['content'][1]['data']
        if preview:orig=snap()
        def apply():
            global rev
            points=[[x,-math.sqrt(1-x*x-.54**2),.54] for x in (.15,.20,.25,.30,.35)]
            step=brush(radius_m=.24,points_m=points,strength=.41)
            if dynamic:step['detail_m']=.04
            rev=c.edit(rev,[modify([step])])['revision']
            if preview:assert snap()!=orig
        for i in range(105):
            t,_=measure(apply)
            if i>=5:times.append(t)
            if i==0:
                faces=cage(c)['faces']
                assert faces>initial['faces'] if dynamic else faces==initial['faces']
            rev=c.call('history',project='p1',expected_revision=rev,request_id='u'+str(rev),action='undo')['revision']
            if preview:assert snap()==orig
        result[name]=summary(times)
        print(name,faces,result[name]['median_ms'],result[name]['p95_ms'],flush=True)
    result['core_after']=memory(c.p)
Path('evidence/sculpt-Linux.json').write_text(json.dumps(result,indent=2))
