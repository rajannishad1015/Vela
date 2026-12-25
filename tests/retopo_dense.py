"""Check high-poly transfer budgets and map persistence on supplied projects."""
from retopo import *
for name,settings in [('Luma',[(4000,256),(10000,256),(14000,512)]),('SolisHigh',[(768,1024)])]:
 for count,res in settings:
    with TemporaryDirectory() as tmp:
        root=Path(tmp);shutil.copy(Path('examples',name+'.vela'),tmp)
        with Client(tmp) as c:
            r=project(c,'open',0,name+'.vela')['revision']
            steps=([apply,mask('clear')] if name=='Luma' else [])+[dict(auto,target_faces=count),opt,uv]
            c.edit(r,[modify(steps),dict(bake,resolution=res)])
            f=cage(c)['faces']
            assert abs(f-count)/count<.1
            save(c,r+1,'Transfer')
            export(c,r+1,'Map')
        with Client(tmp) as c:
            project(c,'open',0,'Transfer.vela')
            c.call('export',project='p1',revision=r+1,filename='Copy.glb')
            assert (root/'Transfer.glb').read_bytes()==(root/'Copy.glb').read_bytes()
            print('PASS',name,count,f,res,(root/'Map.png').stat().st_size,flush=True)
