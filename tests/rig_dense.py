"""Exercise a rig over the masked 69,632-triangle Phase 15 modifier stack."""
from rig import *
with TemporaryDirectory() as tmp:
    root=Path(tmp)
    shutil.copy('examples/Luma.vela',tmp)
    with Client(tmp) as c:
        r=project(c,'open',0,'Luma.vela')['revision']
        chain=[bone('Level'+str(i),i-1 if i else None,.17+i*.575,.17+(i+1)*.575) for i in range(4)]
        c.edit(r,[dict(bind,bones=chain,smooth=1),rotate(1,9)])
        info=inspect(c)
        assert info['vertices']==34818 and cage(c)['faces']==69632
        save(c,r+1,'DensePose')
        c.edit(r+1,[action('unbind')])
        assert cage(c)['highest']==2 and cage(c)['faces']==69632
    with Client(tmp) as c:
        project(c,'open',0,'DensePose.vela')
        assert inspect(c)==info
        c.call('export',project='p1',revision=r+1,filename='DenseCopy.glb')
        assert (root/'DensePose.glb').read_bytes()==(root/'DenseCopy.glb').read_bytes()
        print('PASS skin, unbind, multires restore and exact GLB after reload on 69632 triangles')
