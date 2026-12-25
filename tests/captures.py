from client import Client
from pathlib import Path
import os,tempfile,shutil,base64
for name,cam,modes in [('Courtyard','n583',['studio','dusk','clay']),('Swatches','n38',['studio']),('OrbitStudio','n42',['studio'])]:
    with tempfile.TemporaryDirectory() as tmp,Client(tmp) as c:
        shutil.copy('examples/'+name+'.vela',tmp)
        rev=c.call('project',action='open',filename=name+'.vela',project='p1',expected_revision=0)['revision']
        if os.getenv('VELA_UI_TEST'):
            if name=='Courtyard':
                r=c.call('preview',project='p1',revision=rev,camera=cam,action='open',preset='dusk')
                Path('evidence/Viewport.png').write_bytes(base64.b64decode(r.pop('test_ui')))
                print(r)
            continue
        for preset in modes:
            file=name+'-'+preset+'.png'
            print(c.call('preview',project='p1',revision=rev,camera=cam,action='snapshot',preset=preset,filename=file))
            shutil.copy(Path(tmp,file),'evidence')
