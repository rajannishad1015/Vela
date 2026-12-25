"""Phase 8. Verify each pass, cache behavior and immutable Studio handoff."""
from client import Client
from phase2 import project
from pathlib import Path
from jsonschema import Draft202012Validator
import tempfile,time,os,shutil,hashlib,json

with tempfile.TemporaryDirectory() as tmp, Client(tmp) as c:
    root=Path(tmp)
    shutil.copy('examples/Solstice.vela',root)
    project(c,'open',0,'Solstice.vela')
    schemas={t['name']:Draft202012Validator(t['inputSchema']) for t in c.tools}
    base=dict(action='snapshot',project='p1',revision=4,camera='n583',preset='dusk')
    sky=dict(rotation_deg=-147,strength=.86,softness=1.25)
    source=root/'Local.hdr'
    source.write_bytes(b'#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y 10000 +X 20000\n')
    for err,opts in [('INVALID_PATH',dict(hdri='../Local.hdr')),('INVALID_PATH',dict(hdri='sky.exr')),
                     ('OPEN_FAILED',dict(hdri='Missing.hdr')),('INVALID_HDR',dict(hdri='Local.hdr')),
                     ('INVALID_LIGHTING',dict(strength=-1)),('INVALID_LIGHTING',dict(ssr=2)),
                     ('INVALID_LIGHTING',dict(softness=4)),('INVALID_LIGHTING',dict(gi=3)),
                     ('INVALID_LIGHTING',dict(rotation_deg=370)),('UNKNOWN_FIELD',dict(bounces=2))]:
        c.call('preview',err,**base,lighting=opts)
    c.call('preview','INVALID_LIGHTING',**(base|dict(preset='wire',lighting={})))
    assert not c.call('preview',action='status')['running']
    print('PASS invalid inputs rejected before renderer startup')
    def snapshot(label,look=None,**kw):
        name=label+'.png'
        args=base|dict(filename=name)|kw
        if look is not None:args['lighting']=look
        schemas['vela_preview'].validate(args)
        r=c.call('preview',**args)
        path=root/name
        if os.getenv('VELA_CAPTURE_LIGHTING')=='1' and label in ['Solstice','Legacy','NoAO','NoSSR','NoBounce','Hard','SurfaceBoard']:
            shutil.copy(path,'evidence/'+name)
        return hashlib.sha256(path.read_bytes()).hexdigest(),r
    original,_=snapshot('Legacy')
    lit,first=snapshot('Solstice',sky)
    assert lit!=original and first['lighting']['hdr_uploaded'] and first['lighting']['hdr_width']==256
    print('Solstice',lit,first['lighting'])
    for label,opt in [('NoAO',dict(ao=0)),('NoSSR',dict(ssr=0)),('NoBounce',dict(gi=0)),
                      ('Hard',dict(softness=0)),('Rotate',dict(rotation_deg=45)),('Dark',dict(strength=.1))]:
        frame,d=snapshot(label,sky|opt)
        assert frame!=lit and not d['lighting']['hdr_uploaded']
        assert d['sent_hdr_bytes']==d['sent_maps']==d['texture_uploads']==d['sent_geometry']==0
        print('PASS',label,frame)
    assert snapshot('Restored',sky)[0]==lit
    assert snapshot('Reset')[0]==original
    shutil.copy('examples/Twilight.hdr',source)
    ext=sky|dict(hdri=source.name)
    for i in range(2):
        image,d=snapshot('Local'+str(i),ext)
        assert d['sent_hdr_bytes']==(source.stat().st_size if i==0 else 0)
        assert d['lighting']['hdr_uploaded']==(i==0) and image==lit
    raw=b'#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y 4 +X 8\n'+bytes([18,98,218,128])*32
    source.write_bytes(raw)
    image,d=snapshot('Replaced',ext)
    assert image!=lit and d['sent_hdr_bytes']==len(raw) and d['lighting']['hdr_width']==8
    assert snapshot('Builtin',sky)[0]==lit
    assert not c.call('status')['dirty']
    print('PASS exact restoration, external RGBE, replacement, cache and revision')
    if os.getenv('VELA_TEST_STUDIO'):
        args=dict(project='p1',revision=4,camera='n583',preset='blue_hour',filename='Light.png',height=96,width=160,samples=1)
        c.call('render','INVALID_LIGHTING',**args,lighting=dict(bounces=7))
        c.call('render','UNKNOWN_FIELD',**args,lighting=dict(ao=1))
        args['lighting']=ext|dict(bounces=2)
        schemas['vela_render'].validate(args)
        job=c.call('render',**args)
        source.unlink()
        while job['state']=='running':
            time.sleep(.04)
            job=c.call('job',job_id=job['job_id'],action='status')
        assert job['state']=='succeeded' and job['report']['lighting']==job['settings']['lighting'],job
        print('PASS immutable custom Studio sky after source removal')
    shutil.copy('examples/SurfaceBoard.vela',root)
    project(c,'open',4,'SurfaceBoard.vela')
    digest,d=snapshot('SurfaceBoard',dict(rotation_deg=25,softness=1.3),revision=2,camera='n38',preset='studio')
    assert d['texture_count']==14 and d['lighting']['hdr_width']==256
    print('PASS material board',digest)
    for rev,t in [(2,.7),(3,0),(4,.95)]:
        c.edit(rev,[dict(op='set_material',id='n4',transmission=t)])
        _,r=snapshot('glass'+str(rev),{},camera='n38',preset='studio',revision=rev+1)
        assert r['shadow_updates']==d['shadow_updates']+rev-2
    print('PASS shadow reuse and invalidation for opaque/transmissive transitions')
