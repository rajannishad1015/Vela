"""Produce independently testable remesh and decimation examples from Luma."""
from detail import *
with TemporaryDirectory() as tmp,Client(tmp) as c:
    root=Path(tmp)
    shutil.copy('examples/Luma.vela',root)
    rev=project(c,'open',0,'Luma.vela')['revision']
    for i,(label,step) in enumerate([('Voxel',voxel(.05)),('Reduced',reduce_mesh(.6))]):
        c.edit(rev,[modify([apply,mask('clear'),step])]);rev+=1
        m=cage(c)
        print(label,m['vertices'],m['faces'],flush=True)
        save(c,rev,label)
        c.call('preview',project='p1',revision=rev,action='snapshot',camera='n13',preset='studio',filename=label+'.png')
        for f in root.glob(label+'.*'):shutil.copy(f,'evidence' if f.suffix=='.png' else 'examples')
        c.call('history',project='p1',expected_revision=rev,request_id='undo'+str(i),action='undo');rev+=1
