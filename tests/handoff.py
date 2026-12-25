"""Produce exchange files through MCP. Run in a copy of the source tree."""
from client import Client
from pathlib import Path
import tempfile,shutil,json
dest=Path('studio-output')
dest.mkdir(exist_ok=True)
for scene in ['Terrace','Aster']:
    src=Path('examples',scene+'.vela')
    with tempfile.TemporaryDirectory() as tmp,Client(tmp) as c:
        shutil.copy(src,tmp)
        rev=c.call('project',action='open',project='p1',expected_revision=0,filename=src.name)['revision']
        r=c.call('export',project='p1',revision=rev,filename=scene+'.glb')
        print(scene,r)
        shutil.copy(Path(tmp,scene+'.glb'),dest)
        (dest/(scene+'.glb.json')).write_text(json.dumps(r,indent=2))
