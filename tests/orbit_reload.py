import tempfile,shutil
from pathlib import Path
from client import Client
with tempfile.TemporaryDirectory() as root:
    shutil.copy('examples/Orbit.vela',root)
    with Client(root) as c:
        state=c.call('project',action='open',project='p1',expected_revision=0,filename='Orbit.vela')
        assert state['revision']==1
        c.call('export',project='p1',revision=1,filename='Orbit.glb')
        assert Path(root,'Orbit.glb').read_bytes()==Path('examples/Orbit.glb').read_bytes()
        print('PASS Orbit reopened and exported byte-identically.')
