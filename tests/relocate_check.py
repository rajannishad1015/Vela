from pathlib import Path
import tempfile,shutil,subprocess,os
for name in ['SurfaceBoard','Solstice']:
    with tempfile.TemporaryDirectory(prefix='Vela relocated ') as tmp:
        dest=Path(tmp,'Moved scene.blend')
        shutil.copy(Path('studio-output',name+'.blend'),dest)
        subprocess.run([os.environ.get('VELA_BLENDER','blender'),'-b','--factory-startup','--disable-autoexec',str(dest),'--python-exit-code','23','-P','tests/relocated.py','--','examples/'+name+'.vela'],check=True)
