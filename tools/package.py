"""Assemble and exercise the Vela 0.22.0 distribution. Run from the source root on Linux."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import shutil
import tempfile
import zipfile

if not __debug__:
    raise SystemExit('Verification requires Python assertions')
parser=argparse.ArgumentParser()
parser.add_argument('--out',type=Path,required=True)
parser.add_argument('--sdl',type=Path,required=True)
parser.add_argument('--studio',type=Path,help='Optional directory of finished B10 jobs')
args=parser.parse_args()
args.out.mkdir(parents=True,exist_ok=True)
core=Path('target/release/vela-mcp')
view=core.with_name('vela-view')
windows=Path('target/x86_64-pc-windows-gnu/release')
version='0.22.0'

def digest(data):
    return hashlib.sha256(data).hexdigest()

def check_inputs():
    sim=json.loads(Path('evidence/physics-Linux.json').read_bytes())
    assert sim['binary']==digest(core.read_bytes()) and sim['worker']==digest(view.read_bytes()) and sim['fixture']==digest(Path('examples/Cascade.vela').read_bytes())
    assert sim['solver']['n']==sim['geometry']['n']==sim['preview']['n']==100
    assert json.loads(Path('examples/Cascade.vela').read_bytes())['schema']==15
    assert json.loads(Path('evidence/Cascade-validator.json').read_bytes())['issues']['numErrors']==0
    duet=json.loads(Path('evidence/duet-Linux.json').read_bytes())
    assert duet['binary']==digest(core.read_bytes()) and duet['fixture']==digest(Path('examples/Duet.vela').read_bytes())
    assert duet['commit']['n']==duet['bake']['n']==100
    assert json.loads(Path('examples/Duet.vela').read_bytes())['schema']==14
    assert json.loads(Path('evidence/Duet-validator.json').read_bytes())['issues']['numErrors']==0
    relay=json.loads(Path('evidence/ensemble-Linux.json').read_bytes())
    assert relay['binary']==digest(core.read_bytes()) and relay['fixture']==digest(Path('examples/Relay.vela').read_bytes())
    assert relay['commit']['n']==relay['bake']['n']==100
    motion=json.loads(Path('evidence/animation-Linux.json').read_bytes())
    for k,p in [('binary',core),('worker',view),('fixture',Path('examples/Reach.vela'))]:
        assert motion[k]==digest(p.read_bytes()),k
    assert motion['preview']['n']==motion['commit']['n']==100
    assert json.loads(Path('examples/Relay.vela').read_bytes())['schema']==13
    assert json.loads(Path('evidence/Relay-validator.json').read_bytes())['issues']['numErrors']==0
    assert json.loads(Path('examples/Reach.vela').read_bytes())['schema']==12
    rig=json.loads(Path('evidence/rig-Linux.json').read_bytes())
    for k,p in [('binary',core),('worker',view),('fixture',Path('examples/Atlas.vela'))]:
        assert rig[k]==digest(p.read_bytes()),k
    assert rig['ik_image']['n']==rig['weights']['n']==100
    for model in ['Atlas','AtlasAuto']:
        assert Path('evidence/'+model+'-validator.json').exists()
        assert json.loads(Path('examples/'+model+'.vela').read_bytes())['schema']==11
    phase=json.loads(Path('evidence/retopo-Linux.json').read_bytes())
    for k,p in [('binary',core),('worker',view),('fixture',Path('examples/SolisHigh.vela'))]:
        assert phase[k]==digest(p.read_bytes()),k
    assert phase['combined']['n']==100 and phase['combined']['result_faces']==742
    assert json.loads(Path('examples/Solis.vela').read_bytes())['schema']==10
    for model in ['Solis','SolisHigh']:assert Path('evidence/'+model+'-validator.json').exists()
    data=json.loads(Path('evidence/detail-Linux.json').read_bytes())
    for k,p in [('binary',core),('worker',view),('fixture',Path('examples/Luma.vela'))]:
        assert data[k]==digest(p.read_bytes()),k
    assert data['faces']==69632 and data['draw_image']['n']==100
    for scene in ['Luma','Voxel','Reduced']:
        assert json.loads(Path('examples/'+scene+'.vela').read_bytes())['schema']==9
        assert Path('evidence/'+scene+'-validator.json').is_file()
    assert json.loads(Path('examples/Kiko.vela').read_bytes())['schema']==8
    sculpt=json.loads(Path('evidence/sculpt-Linux.json').read_bytes())
    for k,p in [('binary',core),('worker',view),('fixture',Path('examples/Kiko.vela'))]:
        assert sculpt[k]==digest(p.read_bytes()),k
    assert sculpt['dyne_image']['n']==100
    for file in ['benchmark-Linux','stress-Linux']:
        assert json.loads(Path(f'evidence/{file}.json').read_bytes())['binary_sha256']==digest(core.read_bytes())
    data=json.loads(Path('evidence/view-Linux.json').read_bytes())
    for k,p in [('binary',core),('worker',view),('fixture',Path('examples/Courtyard.vela')),('lock',Path('Cargo.lock'))]:
        assert data[k]==digest(p.read_bytes()),k
    surface=json.loads(Path('evidence/surface-Linux.json').read_bytes())
    for k,p in [('binary',core),('worker',view),('fixture',Path('examples/Solstice.vela')),('lock',Path('Cargo.lock'))]:
        assert surface[k]==digest(p.read_bytes()),k
    assert surface['warm']['sent_maps']==surface['warm']['texture_uploads']==0
    light=json.loads(Path('evidence/lighting-Linux.json').read_bytes())
    for key in ['binary','worker','fixture','lock']:assert light[key]==surface[key],key
    assert light['warm']['shadow_updates']==light['initial']['shadow_updates']
    assert not light['warm']['lighting']['hdr_uploaded'] and light['warm']['sent_hdr_bytes']==0
    assert json.loads(Path('evidence/modifiers-Linux.json').read_bytes())['binary']==digest(core.read_bytes())
    assert json.loads(Path('examples/Reef.vela').read_bytes())['schema']==7
    layer=json.loads(Path('evidence/layers-Linux.json').read_bytes())
    for k,p in [('binary',core),('worker',view),('fixture',Path('examples/Reef.vela'))]:
        assert layer[k]==digest(p.read_bytes()),k
    assert layer['last']['sent_maps']==1 and layer['last']['sent_geometry']==0
    assert json.loads(Path('examples/DuskKey.vela').read_bytes())['schema']==6
    assert json.loads(Path('evidence/paint-Linux.json').read_bytes())['binary']==digest(core.read_bytes())
    assert json.loads(Path('examples/CutBlock.vela').read_bytes())['schema']==5
    assert json.loads(Path('examples/TwinBore.vela').read_bytes())['schema']==4
    modeling=json.loads(Path('evidence/profile-Linux.json').read_bytes())
    assert modeling['binary']==digest(core.read_bytes())
    assert modeling['fixture']==digest(Path('examples/Veranda.vela').read_bytes())
    for f in Path('evidence').glob('*validator.json'):
        d=json.loads(f.read_bytes())
        assert d['issues']['numErrors']==d['issues']['numWarnings']==0
    assert subprocess.check_output([core,'--version'],text=True).strip()=='vela-mcp 0.21.0'
    assert subprocess.check_output([core.with_name('vela-render'),'--version'],text=True).strip()=='vela-render '+version
    assert 'PASS native render' in Path('evidence/phase22/acceptance.txt').read_text()

def inputs(edition):
    files={}
    def add(path,key=None):
        path=Path(path)
        assert not path.is_symlink(),path
        if path.is_dir():
            for child in sorted(path.iterdir()):
                if child.name not in ('__pycache__','.DS_Store','target'):
                    add(child)
            return
        data=path.read_bytes()
        if path.suffix=='.cmd':
            data=data.replace(b'\r\n',b'\n').replace(b'\n',b'\r\n')
        if edition=='Windows-x64' and str(path)=='windows/README.md':
            data=data.replace(b'](../docs/',b'](docs/').replace(b'](../evidence/',b'](docs/')
        name=key or path.as_posix()
        assert name not in files and not Path(name).is_absolute() and '..' not in Path(name).parts
        files[name]=data
    if edition=='Studio-Examples':
        for name in ['SurfaceBoard.blend','SurfaceBoard.png','Glass.png','Glass32.png','Solstice.blend','Solstice.png']:
            report=json.loads((args.studio/(name+'.json')).read_bytes())
            assert report['state']=='succeeded' and report['binary_sha256']==digest(core.read_bytes())
            assert report['source_sha256']==digest((Path('examples')/report['source']).read_bytes())
            assert report==json.loads((Path('evidence/studio')/(name+'.json')).read_bytes())
            assert report['report']['lighting']==report['settings']['lighting']
            assert report['bytes']==(args.studio/name).stat().st_size
            add(args.studio/name,name)
            add(args.studio/(name+'.json'),name+'.json')
        add('docs/STUDIO.md','README.md')
        add('examples/Twilight.hdr','Twilight.hdr')
        for name in ['Legacy','NoAO','NoBounce','NoSSR','Hard']:
            add('evidence/'+name+'.png','comparison/'+name+'.png')
        for label in ['Solstice','SurfaceBoard']:
            for ext in ['.vela','.glb']:
                add('examples/'+label+ext,label+ext)
            add('evidence/'+label+'.png',label+'-Preview.png')
        for f in sorted(Path('examples').glob('Ceramic*.png')):
            add(f,f.name)
    else:
        add('licenses')
        add('examples/Twilight.hdr','exports/Twilight.hdr')
        for f in sorted(Path('examples').glob('Ceramic*.png')):
            add(f,'exports/'+f.name)
        for f in sorted(Path('examples').glob('*.vela')):
            add(f,'exports/'+f.name)
        if edition=='Windows-x64':
            for doc in Path('docs').glob('*.md'):
                add(doc)
            for name in ['vela-mcp.exe','vela-render.exe','vela-view.exe']:
                add(windows/name,name)
            add(args.sdl,'SDL2.dll')
            add('evidence/Aurelia.png','docs/Aurelia.png')
            for f in Path('windows').iterdir():
                add(f,f.name)
            for label in ['Solstice','SurfaceBoard']:
                add('evidence/'+label+'.png','docs/'+label+'.png')
            add('evidence/Viewport.png','docs/Viewport.png')
            add('evidence/Editor.png','docs/Editor.png')
            add('examples/TwinBore.glb')
            add('examples/CutBlock.glb')
            add('examples/DuskKey.glb')
            for label in ['Luma','Voxel','Reduced']:
                add('examples/'+label+'.glb')
                add('evidence/'+label+'.png','docs/'+label+'.png')
            add('evidence/Multires.png','docs/Multires.png')
            for model in ['Atlas','AtlasAuto','Relay','Duet','Cascade']:add('examples/'+model+'.glb')
            for shot in ['Armature','Weights','Timeline','DopeSheet','Bezier','Duet','Cascade']:add('evidence/'+shot+'.png','docs/'+shot+'.png')
            add('examples/Solis.glb')
            add('examples/SolisHigh.glb')
            add('examples/Solis-Normal.png')
            add('evidence/Retopo.png','docs/Retopo.png')
            add('examples/Kiko.glb')
            add('evidence/Sculpt.png','docs/Sculpt.png')
            add('evidence/Kiko.png','docs/Kiko.png')
            add('examples/Reef.glb')
            add('examples/Reef-Base.png')
            for capture in ('Layers','Islands'):add('evidence/'+capture+'.png','docs/'+capture+'.png')
            add('examples/DuskKey-Base.png')
            add('evidence/Paint.png','docs/Paint.png')
            for capture in ('Knife','LoopCut'):add('evidence/'+capture+'.png','docs/'+capture+'.png')
            add('evidence/TwinBore.png','docs/TwinBore.png')
            add('examples/Orbit.glb')
            add('examples/Chairs.glb')
            add('examples/Veranda.glb')
            add('evidence/Veranda.png','docs/Veranda.png')
        else:
            for f in ('src','modules','bridges','Cargo.lock','Cargo.toml','docs','tests','README.md','AGENTS.md','windows','examples','evidence','tools'):
                add(f)
            add(core,'bin/vela-mcp')
            add(view,'bin/vela-view')
            add(core.with_name('vela-render'),'bin/vela-render')
    files['SHA256SUMS.txt']=''.join(f'{digest(data)}  {key}\n' for key,data in sorted(files.items())).encode()
    return files

def archive(dest,folder,files):
    with zipfile.ZipFile(dest,'x') as z:
        for name,data in sorted(files.items()):
            info=zipfile.ZipInfo(folder+'/'+name,(2026,12,25,0,0,0))
            info.create_system=3
            info.external_attr=(0o100755 if name.startswith('bin/') else 0o100644)<<16
            z.writestr(info,data,compress_type=zipfile.ZIP_DEFLATED,compresslevel=9)

def verify(root,edition):
    for line in (root/'SHA256SUMS.txt').read_text().splitlines():
        checksum,name=line.split('  ',1)
        assert digest((root/name).read_bytes())==checksum,name
    for md in root.rglob('*.md'):
        s=md.read_text()
        for url in re.findall(r'\]\(([^)]+)\)',s):
            assert url.startswith('https:') or (md.parent/url).is_file(),(md,url)
        for snippet in re.findall(r'```json\n(.*?)\n```',s,re.S):
            json.loads(snippet)
    if edition=='Windows-x64':
        for n in ['vela-mcp.exe','vela-render.exe','vela-view.exe','SDL2.dll']:
            assert (root/n).read_bytes()[:2]==b'MZ'
            assert 'pei-x86-64' in subprocess.check_output([shutil.which('x86_64-w64-mingw32-objdump') or 'objdump','-f',root/n],text=True)
        for name in ['Start-Viewport.cmd','Start-Studio.cmd']:
            launcher=(root/name).read_text()
            assert 'VELA_LIGHTING=1' in launcher
            if name=='Start-Viewport.cmd':assert '^VelaEdit-[0-9]+[.]vela$' in launcher and 'Workshop.vela' in launcher and '1234567890RSLVDTBAWMJNP' in launcher and 'if errorlevel 23 goto cascade' in launcher and 'Cascade.vela' in launcher and 'if errorlevel 22 goto duet' in launcher and 'Duet.vela' in launcher and 'if errorlevel 21 goto relay' in launcher and 'if errorlevel 20 goto motion' in launcher and 'Reach.vela' in launcher and 'if errorlevel 19 goto weights' in launcher and 'if errorlevel 18 goto armature' in launcher and 'if errorlevel 17 goto baked' in launcher and 'if errorlevel 16 goto originalhigh' in launcher and 'if errorlevel 13 goto luma' in launcher and 'if errorlevel 14 goto voxel' in launcher and 'if errorlevel 15 goto reduced' in launcher and 'if errorlevel 12 goto sculpt' in launcher and 'Kiko.vela' in launcher and 'Reef.vela' in launcher and 'if errorlevel 11 goto reef' in launcher and 'DuskKey.vela' in launcher and 'if errorlevel 10 goto paint' in launcher and 'CutBlock.vela' in launcher
            for scene in re.findall(r'([a-zA-Z]+\.vela)',launcher):
                assert (root/'exports'/scene).exists(),scene
        assert 'vela-render.exe' in (root/'Start-Render.cmd').read_text()
        assert (root/'exports/Aurelia.vela').is_file()
        for f in root.glob('*.cmd'):
            assert b'\r\n' in f.read_bytes()
    elif edition=='Source-Linux':
        exe=root/'bin/vela-mcp'
        exe.chmod(0o755)
        renderer=root/'bin/vela-render'
        renderer.chmod(0o755)
        subprocess.run([sys.executable,'tests/render.py',renderer],cwd=root,check=True)
        (root/'bin/vela-view').chmod(0o755)
        env={**os.environ,'VELA_TEST_PREVIEW':'1','VELA_TEST_STUDIO':'1'}
        for key in ['VELA_WRITE_CUT_SAMPLE','VELA_CAPTURE_LIGHTING','CHAIR_FIXTURE','PHASE2_FIXTURE','STRESS_GLB']:
            env.pop(key,None)
        for test in ['physics','cascade','sequencer','duet','ensemble','animation','rig','rig_dense','retopo','retopo_dense','detail','sculpt','redraw','layers','painting','cuts','editor','mesh_quickstart','modifiers','recovery','chair','profiles','surfaces','lighting','check','phase2','official_client','orbit_reload','view_check','release_demo','studio_check']:
            subprocess.run([sys.executable,'tests/'+test+'.py',exe],cwd=root,check=True,env=env)
        subprocess.run([exe,'--root',root/'exports','--demo'],cwd=root,check=True)
        assert (root/'exports/Vela-Pavilion.glb').read_bytes()==(root/'examples/Vela-Pavilion.glb').read_bytes()

check_inputs()
editions=['Windows-x64','Source-Linux']
if args.studio:
    editions.append('Studio-Examples')
with tempfile.TemporaryDirectory(prefix='Vela release ') as tmp:
    for edition in editions:
        folder=f'Vela-{version}-{edition}'
        dest=Path(tmp)/(folder+'.zip')
        archive(dest,folder,inputs(edition))
        repeated=dest.with_suffix('.repeat')
        archive(repeated,folder,inputs(edition))
        assert dest.read_bytes()==repeated.read_bytes()
        with zipfile.ZipFile(dest) as z:
            assert z.testzip() is None
            z.extractall(tmp)
        verify(Path(tmp)/folder,edition)
        print('VERIFIED',dest.name,dest.stat().st_size,digest(dest.read_bytes()),flush=True)
    for file in Path(tmp).glob('*.zip'):
        with (args.out/file.name).open('xb') as dest:
            dest.write(file.read_bytes())
