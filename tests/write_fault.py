"""Linux-only fault injection within a disposable, size-limited child process."""
import os,sys,signal,resource,tempfile
from pathlib import Path
from client import Client,cube
with tempfile.TemporaryDirectory() as d:
    root=Path(d)
    with Client(root) as c:
        c.edit(0,[cube])
        c.call('project',action='save_copy',project='p1',expected_revision=1,filename='good.vela')
    saved=(root/'good.vela').read_bytes()
    signal.signal(signal.SIGXFSZ,signal.SIG_IGN)
    resource.setrlimit(resource.RLIMIT_FSIZE,(128,128))
    import client
    import subprocess
    launch=subprocess.Popen
    client.subprocess.Popen=lambda *a,**k:launch(*a,**k,restore_signals=False)
    with Client(root) as c:
        c.call('project',action='open',project='p1',expected_revision=0,filename='good.vela')
        c.edit(1,[cube])
        c.call('project','IO_ERROR',action='save_copy',project='p1',expected_revision=2,filename='full.vela')
        assert c.call('status')['dirty']
        assert not (root/'full.vela').exists() and not list(root.glob('*.part'))
        assert (root/'good.vela').read_bytes()==saved
        assert c.call('project',action='open',project='p1',expected_revision=2,discard=True,filename='good.vela')['node_count']==1
        print('PASS OS file-size limit forced a partial write. No output published. Previous generation reopened.')
