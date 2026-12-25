"""First release drill using the shipped four-bay window, locked camera and a fresh process."""
from client import Client
from pathlib import Path
from phase2 import project
from tempfile import TemporaryDirectory
import shutil, json, struct

with TemporaryDirectory() as tmp:
    root=Path(tmp)
    shutil.copy('examples/Courtyard.vela',root)
    with Client(tmp) as c:
        project(c,'open',0,'Courtyard.vela')
        wing=c.call('inspect',name='Cantilever')['nodes'][0]
        assert wing['id']=='n13'
        def snap(rev,name):
            result=c.call('preview',action='snapshot',camera='n583',preset='studio',project='p1',
                          revision=rev,filename=name)
            assert result['camera']=='n583' and result['width']==960 and result['height']==540
            return (root/name).read_bytes()
        before=snap(1,'Before.png')
        c.call('export',project='p1',revision=1,filename='Baseline.glb')
        profile=c.call('inspect',ids=[f'n{i}' for i in range(59,70)])['nodes']
        ops=[]
        for node in profile:
            x,y,z=node['position_m']
            ops.append(dict(op='transform',id=node['id'],position_m=[x,y+.30,z]))
        assert len(ops)==11
        c.edit(1,ops,key='propose',dry_run=True)
        assert c.call('status')['revision']==1
        c.edit(1,ops,key='apply')
        assert c.edit(1,ops,key='apply')['revision']==2
        assert before!=snap(2,'After.png')
        c.call('history',action='undo',project='p1',expected_revision=2,request_id='back')
        assert before==snap(3,'Restored.png')
        project(c,'save_copy',3,'Restored.vela')
    with Client(tmp) as c:
        project(c,'open',0,'Restored.vela')
        c.call('export',project='p1',revision=3,filename='Restored.glb')
        def contents(filename,revision):
            data=(root/filename).read_bytes()
            end=20+struct.unpack_from('<I',data,12)[0]
            doc=json.loads(data[20:end])
            assert doc['asset']['extras'].pop('revision')==revision
            return doc,data[end:]
        assert contents('Restored.glb',3)==contents('Baseline.glb',1)
    print('PASS Cantilever, 30 cm setback, same-camera comparison, exact undo pixels, restart and identical GLB content except revision')
