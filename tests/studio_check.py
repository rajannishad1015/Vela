"""Studio integration tests on an installed Blender 4.3+ and a disposable project root."""
from client import Client,BIN
from pathlib import Path
import tempfile,time,os,shutil,json,struct,subprocess
def await_job(c,j):
    deadline=time.monotonic()+35
    while j['state'] in ('running','cancelling'):
        assert time.monotonic()<deadline
        time.sleep(.05)
        response=c.rpc('tools/call',dict(name='vela_job',arguments=dict(job_id=j['job_id'],action='status')))
        j=response['structuredContent']
        assert response['isError']==(j['state']=='failed')
    return j
def assert_clean(root):
    assert not list(root.glob('.vela-*')),list(root.glob('.vela-*'))
with tempfile.TemporaryDirectory(prefix='Vela studio ') as tmp:
    root=Path(tmp)
    shutil.copy('examples/OrbitStudio.vela',root)
    def setup(c):
        c.call('project',project='p1',expected_revision=0,action='open',filename='OrbitStudio.vela')
        assert c.call('status')['blender_bridge']
    args=dict(project='p1',revision=2,backend='blender',camera='n42',width=256,height=160,preset='product',samples=1,filename='out.png')
    with Client(root) as c:
        setup(c)
        for code,params in [('REVISION_CONFLICT',dict(revision=6)),('INVALID_CROP',dict(crop=[0,0,999,1])),('INVALID_CAMERA',dict(camera='n11')),('INVALID_PATH',dict(filename='../out.png')),('OUT_OF_RANGE',dict(width=5000))]:
            c.call('render',expect=code,**(args|params))
        c.call('job',expect='UNKNOWN_JOB',action='status',job_id='j99')
        j=c.call('render',**args,crop=[21,13,117,91])
        c.call('render',expect='JOB_BUSY',**args)
        c.edit(2,[dict(op='rename',id='n10',name='New name')])
        j=await_job(c,j)
        assert j['state']=='succeeded' and j['revision']==2 and c.call('status')['revision']==3,j
        before=(root/'out.png').read_bytes()
        assert struct.unpack('>II',before[16:24])==(117,91)
        assert c.call('job',job_id=j['job_id'],action='cancel')['state']=='succeeded'
        args['revision']=3
        c.call('render',expect='OUTPUT_EXISTS',**args)
        args['filename']='other.png'
        j=c.call('render',**args)
        (root/'other.png').write_bytes(b'keep')
        j=await_job(c,j)
        assert j['code']=='OUTPUT_EXISTS' and (root/'other.png').read_bytes()==b'keep'
        print('PASS immutable revision, crop dimensions, bad arguments, busy state and concurrent output collision')
        slow=args|dict(filename='cancel.png',samples=256,width=3000,height=2000)
        j=c.call('render',**slow)
        time.sleep(.42)
        assert c.call('status')['revision']==3
        j=await_job(c,c.call('job',action='cancel',job_id=j['job_id']))
        assert j['state']=='cancelled' and not (root/'cancel.png').exists()
        j=await_job(c,c.call('render',**slow,timeout_s=1))
        assert j['state']=='failed' and j['code']=='TIMEOUT',j
        assert (root/'out.png').read_bytes()==before
        c.call('export',format='glb',filename='after.glb',revision=3,project='p1')
        assert_clean(root)
        c.call('render',**slow)
        time.sleep(.22)
    assert_clean(root)
    assert not (root/'cancel.png').exists()
    print('PASS cancellation, timeout, continued export and disconnect cleanup')
    os.environ['VELA_BLENDER']=str(root/'unavailable'/'blender')
    with Client(root) as c:
        assert not c.call('status')['blender_bridge']
        c.call('project',project='p1',expected_revision=0,action='open',filename='OrbitStudio.vela')
        c.call('render',expect='BACKEND_UNAVAILABLE',**(args|dict(filename='missing.png',revision=2)))
        assert not (root/'missing.png').exists()
        print('PASS missing Blender detection')
