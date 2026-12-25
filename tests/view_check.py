"""Window, snapshot, linked window assembly and failure isolation tests."""
from client import Client,BIN,cube
from pathlib import Path
from tempfile import TemporaryDirectory
import os,sys,shutil,json,time
def window_batch(width):
    if not 1.5<=width<=15:raise ValueError('Unsupported opening')
    changes=[dict(op='resize',id='n59',size_m=[width/4-.05,.018,2.91]),dict(op='resize',id='n68',size_m=[width,.09,.07])]
    for i in range(4):changes.append(dict(op='transform',id=f'n{59+i}',position_m=[width*((i+.5)/4-.5),.15,5.025]))
    for i in range(5):changes.append(dict(op='transform',id=f'n{63+i}',position_m=[width*(i/4-.5),.15,5.025]))
    return changes
def test():
    with TemporaryDirectory() as tmp,Client(tmp) as c:
        root=Path(tmp)
        assert not c.call('preview',action='status')['running']
        c.edit(0,[cube])
        def call(a='snapshot',rev=1,expect=None,**kw):
            opts=dict(action=a,project='p1',revision=rev,camera='front',preset='studio')
            return c.call('preview',expect=expect,**(opts|kw))
        call(rev=2,expect='REVISION_CONFLICT')
        call(camera='n1',expect='INVALID_CAMERA')
        call(crop=[0,0,1,541],expect='INVALID_CROP')
        call(preset='bogus',expect='INVALID_PRESET')
        assert not c.call('preview',action='status')['running']
        call(filename='../unsafe.png',expect='INVALID_PATH')
        call(filename='before.png')
        call(filename='before.png',expect='OUTPUT_EXISTS')
        assert (root/'before.png').read_bytes()[:8]==b'\x89PNG\r\n\x1a\n'
        x=call(selected='n1',crop=[200,100,351,181])
        assert x['selected']=='n1' and x['width']==351
        x=call('open',selected=None)
        assert x['objects']==1 and not x['selected']
        c.edit(1,[dict(op='transform',id='n1',position_m=[.3,0,0])])
        assert c.call('preview',action='status')['active']['revision']==2
        x=call(rev=2,camera='current',filename='after.png')
        assert x['changed_nodes']==0 and (root/'after.png').read_bytes()!=(root/'before.png').read_bytes()
        c.call('history',action='undo',expected_revision=2,request_id='undo',project='p1')
        call(rev=3,camera='current',filename='undo.png')
        assert (root/'undo.png').read_bytes()==(root/'before.png').read_bytes()
        c.edit(3,[dict(op='remove',id='n1')])
        assert call(rev=4)['objects']==0
        for file,cam in [('Courtyard.vela','n583'),('Swatches.vela','n38'),('Orbit.vela','n42')]:
            shutil.copy(Path('examples',file),tmp)
            c.call('project',action='open',filename=file,expected_revision=c.call('status')['revision'],project='p1',discard=True)
            for preset in ('studio','clay','wire','dusk'):
                r=call(preset=preset,camera=cam)
                assert r['camera']==cam and r['objects']>0 and r['preset']==preset
            if file=='Courtyard.vela':
                c.edit(1,window_batch(9.8))
                c.call('project',action='save_copy',project='p1',expected_revision=2,filename='changed.vela')
                before,after=[json.loads((root/name).read_bytes()) for name in [file,'changed.vela']]
                for i in range(59,70):
                    key=str(i)
                    n=after['nodes'][key]
                    assert n['mat']==before['nodes'][key]['mat'] and n['gid']==before['nodes'][key]['gid']
                    size=after['geometry'][str(n['gid'])]['size']
                    assert size[1:]==before['geometry'][str(n['gid'])]['size'][1:]
                    assert abs(size[0]-(2.4 if i<63 else .052 if i<68 else 9.8))<1e-8
                print('PASS linked four-bay assembly')
        if sys.platform=='linux':
            import psutil
            worker,=psutil.Process(c.p.pid).children()
            worker.kill()
            for _ in range(100):
                if not c.call('preview',action='status')['running']:break
                time.sleep(.01)
            assert c.call('inspect',id='n42')['nodes']
            assert call(camera='n42')['objects']==28
            print('PASS unexpected worker exit and relaunch')
        assert not c.call('preview',action='close')['running']
        print('PASS live updates, deletion, undo pixels, camera, selection, PNG protection, presets and project switches')
    with TemporaryDirectory() as tmp:
        import client
        client.BIN=Path(shutil.copy(BIN,tmp))
        with Client(tmp) as c:
            assert not c.call('status')['preview']
            c.edit(0,[cube])
            call(expect='PREVIEW_UNAVAILABLE')
            c.call('export',project='p1',revision=1,filename='safe.glb')
        client.BIN=BIN
        print('PASS missing worker recovery with GLB')
    if sys.platform=='linux':
        os.environ['SDL_VIDEODRIVER']='unavailable'
        with TemporaryDirectory() as tmp, Client(tmp) as c:
            c.edit(0,[cube])
            call(expect='PREVIEW_UNAVAILABLE')
            c.edit(1,[cube])
            c.call('export',project='p1',revision=2,filename='safe.glb')
        print('PASS driver failure isolation')
if __name__=='__main__':
    if sys.platform=='linux':os.environ.setdefault('SDL_VIDEODRIVER','offscreen')
    test()
