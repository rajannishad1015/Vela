"""Capture the complete application in a debug build. Linux offscreen SDL."""
import base64,os,tempfile,shutil
from pathlib import Path
from client import Client
from phase2 import project
os.environ.update(VELA_UI_TEST='1', SDL_VIDEODRIVER='offscreen')
with tempfile.TemporaryDirectory() as tmp,Client(tmp) as c:
    shutil.copy('examples/Solstice.vela',tmp)
    rev=project(c,'open',0,'Solstice.vela')['revision']
    r=c.call('preview',project='p1',revision=rev,camera='n583',action='open',preset='dusk',lighting=dict(rotation_deg=-147,strength=.86,softness=1.25))
    Path('evidence/Viewport.png').write_bytes(base64.b64decode(r.pop('test_ui')))
    print(r)
