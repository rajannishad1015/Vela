"""Portable core-only drill, restart and bounded recovery tests."""
import json, os, shutil, subprocess, tempfile
from pathlib import Path
import client
from client import Client, cube
from phase2 import project

with tempfile.TemporaryDirectory(prefix='Vela RC clean ') as tmp:
    root = Path(tmp)
    client.BIN = Path(shutil.copy(client.BIN,root))
    os.environ['VELA_BLENDER'] = str(root/'absent'/'blender')
    def cli(*args):
        return subprocess.run([client.BIN,'--root',root,*args],capture_output=True)
    report = json.loads(cli('--doctor').stdout)
    assert report['writable_hardlinks'] and not report['preview']['installed']
    assert not report['studio']['installed'] and report['recover_every']==0
    for bad in ['-1','0','10001','2.5']:
        assert cli('--recover-every',bad).returncode==1
    assert not list(root.glob('*.tmp')) and not list(root.glob('*.part'))
    assert cli('--demo').returncode==0
    assert cli('--demo').returncode==1
    with Client(tmp) as c:
        c.edit(0,[cube])
        assert not list(root.glob('*.vela'))
        checkpoint=project(c,'checkpoint',1)
        assert checkpoint['dirty'] and checkpoint['recovery']['verified']
        project(c,'open',1,checkpoint['recovery']['filename'],'UNSAVED_CHANGES')
        project(c,'checkpoint',0,err='REVISION_CONFLICT')
    print('PASS isolated core, discovery, local publication, manual checkpoint, disabled default')
    c=Client(root,'--recover-every','2')
    assert c.call('status')['recover_every']==2
    c.edit(0,[cube],key='dry',dry_run=True)
    c.edit(0,[cube])
    c.edit(0,[cube])
    assert len(list(root.glob('*.vela')))==1
    move=dict(op='transform',id='n1',position_m=[0,.3,1])
    second=c.edit(1,[move])
    name=second['recovery']['filename']
    c.edit(1,[move])
    before=c.call('inspect')
    assert len(list(root.glob('*.vela')))==2
    c.edit(2,[cube])
    c.p.kill()
    c.p.wait(timeout=5)
    c.p.stdin.close()
    c.p.stdout.close()
    (root/'VelaRecovery-broken.vela').write_bytes(b'bad')
    (root/'.vela-unfinished.part').write_bytes(b'partial')
    with Client(root,'--recover-every','1') as c:
        copies=project(c,'list_recovery',0)['recovery']['generations']
        assert name in copies and len(copies)==3
        project(c,'open',0,'VelaRecovery-broken.vela','INVALID_PROJECT')
        assert project(c,'open',0,name)['revision']==2
        assert c.call('inspect')==before
        project(c,'save_copy',2,'Recovered.vela')
        c.edit(2,[cube])
        for i,act in enumerate(['undo','redo']):
            r=c.call('history',project='p1',expected_revision=3+i,request_id=act,action=act)
            assert r['recovery']['verified'] and r['revision']==4+i
        while len(list(root.glob('VelaRecovery-*.vela')))<32:
            project(c,'checkpoint',5)
        project(c,'checkpoint',5,err='RECOVERY_FULL')
        last=c.edit(5,[move])
        assert last['recovery_warning'].startswith('RECOVERY_FULL') and c.call('status')['revision']==6
        project(c,'save_copy',6,'Saved.vela')
        assert (root/'Recovered.vela').read_bytes()==(root/name).read_bytes()
    print('PASS forced shutdown, guarded restart, history, replay, quota and dirty state')
