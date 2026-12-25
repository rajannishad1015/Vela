"""One-shot B10 records. Run in a copy with the official Blender and psutil."""
from client import Client,BIN
import psutil, json, time, os, tempfile, shutil, hashlib
from pathlib import Path
def generate(scene,cam,preset,width,height,samples,name,crop=None,black=False,lighting=None):
    blend=name.endswith('.blend')
    with tempfile.TemporaryDirectory() as tmp,Client(tmp) as c:
        src=Path('examples',scene+'.vela')
        shutil.copy(src,tmp)
        rev=c.call('project',action='open',filename=src.name,project='p1',expected_revision=0)['revision']
        if black:
            c.edit(rev,[dict(op='material',ref='black',name='Black titanium',color='#25262C',roughness=.29,metallic=.86,tags=['brushed'])]+[dict(op='bind_material',id='n'+k,material='$black') for k,n in json.loads(src.read_text())['nodes'].items() if n['mat']==2])
            rev+=1
        args=dict(project='p1',revision=rev,camera=cam,backend='blender',filename=name,preset=preset,width=width,height=height,samples=samples,denoise=True)
        if lighting is not None:args["lighting"]=lighting
        if crop: args['crop']=crop
        if blend:args['format']='blend'
        started=time.perf_counter()
        j=c.call('export' if blend else 'render',**args)
        process=psutil.Process(c.p.pid)
        peak=0
        first=None
        while j['state']=='running':
            for child in process.children():
                try:
                    peak=max(peak,child.memory_info().rss)
                    if first is None:first=(time.perf_counter()-started)*1000
                except psutil.Error:pass
            time.sleep(.04)
            j=c.call('job',action='status',job_id=j['job_id'])
        j['client_ms']=round((time.perf_counter()-started)*1000,2)
        assert j['state']=='succeeded' and j['revision']==rev,j
        j.update(first_process_seen_ms=first,peak_worker_rss_bytes=peak,backend='Cycles CPU',vram=None,source=src.name,source_sha256=hashlib.sha256(src.read_bytes()).hexdigest(),binary_sha256=hashlib.sha256(BIN.read_bytes()).hexdigest())
        target=Path('studio-output')
        target.mkdir(exist_ok=True)
        shutil.copy(Path(tmp,name),target/name)
        (target/(name+'.json')).write_text(json.dumps(j,indent=2))
        print(name,j['client_ms'],peak,j['bytes'],flush=True)
if __name__=='__main__':
    villa=('Terrace','n583','blue_hour',2400,1260,24)
    lamp=('Aster','n42','product',2400,1620,24)
    generate(*villa,'Terrace.blend')
    generate(*lamp,'Aster.blend')
    generate(*villa,'Glass.png',crop=[1300,255,496,336])
    generate(*lamp,'Lacquer.png',crop=[620,290,496,336])
    generate(*villa,'Terrace.png')
    generate(*lamp,'Aster.png')
    generate('Aster','n43','product',1000,700,12,'Side.png')
    generate('Aster','n44','product',1000,700,12,'Switch.png')
    generate('Aster','n42','product',1000,675,12,'Black.png',black=True)
    generate('Aster','n42','product',1000,675,12,'Brass.png')
    generate('Swatches','n38','daylight',960,540,12,'Swatches.png')
