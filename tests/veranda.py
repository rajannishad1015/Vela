"""Add two mirrored cedar screens and hollow bronze trims to a copy of Terrace."""
from client import Client
from pathlib import Path
from tempfile import TemporaryDirectory
import json, shutil, sys

def rect(w,h):
    return [[-w/2,-h/2],[w/2,-h/2],[w/2,h/2],[-w/2,h/2]]

def design():
    return [
      dict(op='material',name='Cedar',ref='cedar',color='#B46B39',roughness=.36,tags=['wood']),
      dict(op='material',name='Champagne bronze',ref='trim',color='#BA8B5C',metallic=.78,roughness=.29,tags=['brushed']),
      dict(op='profile',ref='shade',name='Cedar screen',parent='n13',material='$cedar',
           outline_m=[[3.23,-.177],[3.324,-.177],[3.39,.046],[3.296,.046]],
           height_m=2.94,position_m=[0,0,3.552],count=8,step_m=[.222,0,0],mirror_axis='x',bevel_m=.009),
      dict(op='profile',name='Gallery surround',ref='rim',parent='n13',material='$trim',
           outline_m=rect(10.21,3.02),height_m=.24,wall_m=.055,bevel_m=.009,
           rotation_deg=[90,0,0],position_m=[0,.07,5.02]),
      dict(op='profile',name='Lantern reveal',parent='n255',material='$trim',
           outline_m=rect(.934,2.88),height_m=.205,wall_m=.052,bevel_m=.009,
           rotation_deg=[90,0,0],position_m=[-.32,-.668,4.72]),
      dict(op='profile',name='Lantern louvers',parent='n255',material='$cedar',
           outline_m=rect(.039,.112),height_m=2.769,bevel_m=.006,count=5,step_m=[.16,0,0],
           position_m=[-.64,-.77,3.335]),
      dict(op='set_material',id='n2',color='#332F29',metallic=.58,roughness=.33),
    ]

if __name__=='__main__':
    with TemporaryDirectory() as tmp, Client(tmp) as c:
        root=Path(tmp)
        shutil.copy('examples/Terrace.vela',root)
        c.call('project',project='p1',expected_revision=0,action='open',filename='Terrace.vela')
        proposal=c.edit(2,design(),key='preview',dry_run=True)
        actual=c.edit(2,design())
        assert proposal['affected']==actual['affected']
        print(actual['refs'])
        c.call('project',action='save_copy',filename='Veranda.vela',project='p1',expected_revision=3)
        c.call('project',action='open',filename='Veranda.vela',project='p1',expected_revision=3)
        result=c.call('export',project='p1',revision=3,filename='Veranda.glb')
        assert len(result['baked_profiles'])==4
        print(result)
        c.call('preview',project='p1',revision=3,camera='n583',action='snapshot',preset='dusk',filename='Veranda.png')
        for file,folder in [('Veranda.vela','examples'),('Veranda.glb','examples'),('Veranda.png','evidence')]:
            dest=Path(folder,file)
            with dest.open('xb') as out:
                out.write((root/file).read_bytes())
