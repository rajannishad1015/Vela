"""Verify the exact documented JSON and the companion example."""
from modifiers import *
import re,shutil
requests=[json.loads(t) for t in re.findall(r'```json\n(.*?)\n```',Path('docs/MODIFIERS.md').read_text(),re.S)]
with TemporaryDirectory() as tmp,Client(tmp) as c:
    shutil.copy('examples/TwinBore.vela',tmp)
    for i,method in enumerate(['project','inspect','preview','edit','edit']):
        if method=='preview':continue
        result=c.call(method,**requests[i])
        if method=='inspect':assert result['nodes'][0]['stack'][0]['width_m']==.14
    assert c.call('inspect',id='n4',fields=['stack'])['nodes'][0]['stack'][0]['width_m']==.07
    assert c.call('status')['revision']==2
    c.call('history',action='undo',project='p1',expected_revision=2,request_id='undo')
    assert c.call('inspect',id='n4',fields=['stack'])['nodes'][0]['stack'][0]['width_m']==.14
with TemporaryDirectory() as tmp,Client(tmp) as c:
    c.call('edit',**requests[5])
    assert c.call('inspect',id='n1')['nodes'][0]['triangles']==1160
print('PASS exact documentation edits, sample, undo and creation from scratch')
