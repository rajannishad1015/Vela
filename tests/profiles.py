"""Exercise editable geometry, material state and incremental preview through MCP."""
from client import Client,cube
from pathlib import Path
from tempfile import TemporaryDirectory
from phase2 import project
from veranda import rect
from jsonschema import Draft202012Validator
import json, shutil

with TemporaryDirectory() as tmp:
    root=Path(tmp)
    with Client(tmp) as c:
        seed=[dict(op='material',name='Brass',color='#CA9943',metallic=.9),
              dict(op='profile',name='Rail',material='n1',outline_m=rect(.1,.2),height_m=2.,wall_m=.015,bevel_m=.003),
              dict(op='instance',source='n2',position_m=[.35,0,0]),
              dict(op='instance',source='n2',position_m=[.7,0,0]),cube]
        schema=Draft202012Validator(next(t['inputSchema'] for t in c.tools if t['name']=='vela_edit'))
        patch=[dict(op='set_profile',id='n2',height_m=2.4),dict(op='set_material',id='n1',roughness=.32)]
        for ops in [seed,patch]:
            schema.validate(dict(project='p1',expected_revision=0,request_id='validate',operations=ops))
        c.edit(0,seed)
        c.edit(1,[dict(op='make_unique',id='n4')])
        nodes=lambda:c.call('inspect')['nodes']
        before=nodes()
        assert c.edit(2,patch,key='dry',dry_run=True)['affected_count']==3 and nodes()==before
        for i,args in enumerate([dict(wall_m=.051),dict(bevel_m=.008),dict(count=9),
            dict(step_m=[1,1]),dict(mirror_axis='z'),dict(height_m=0),
            dict(outline_m=[[0,0],[1,1],[0,1],[1,0]]),dict(outline_m=rect(2,3)[::-1]),
            dict(outline_m=[[0,0],[1,0],[.2,.2],[0,1]])]):
            c.edit(2,[patch[1],dict(op='set_profile',id='n2',**args)],key='invalid'+str(i),expect='INVALID_PROFILE')
            assert nodes()==before
        c.edit(2,[patch[0],dict(op='set_material',id='n1',roughness=2)],key='range',expect='OUT_OF_RANGE')
        c.edit(2,[dict(op='set_profile',id='n2',count=512,step_m=[0,.3,0],mirror_axis='x')],key='limit',expect='PROFILE_LIMIT')
        assert nodes()==before
        c.edit(2,patch)
        after=nodes()
        assert after[1]['profile']==after[2]['profile']==before[1]['profile']|dict(height_m=2.4)
        assert after[1]['resource']==after[2]['resource']!=before[1]['resource']
        assert after[3]['profile']==before[3]['profile'] and after[4]==before[4]
        assert after[3]['roughness']==.32 and after[3]['material']=='n1'
        for rev,act,expected in [(3,'undo',before),(4,'redo',after)]:
            c.call('history',project='p1',expected_revision=rev,request_id=act,action=act)
            assert nodes()==expected
        checkpoint=project(c,'checkpoint',5)['recovery']['filename']
        doc=json.loads((root/checkpoint).read_bytes())
        assert doc['schema']==2
        profiles=[g for g in doc['geometry'].values() if 'profile' in g]
        assert len(profiles)==2 and all(not g['vertices'] and not g['indices'] for g in profiles)
        profiles[0]['vertices']=[[0,1,2]]
        (root/'Corrupt.vela').write_text(json.dumps(doc))
    with Client(tmp) as c:
        project(c,'open',0,'Corrupt.vela','INVALID_PROJECT')
        project(c,'open',0,checkpoint)
        assert nodes()==after
        c.edit(5,[dict(op='set_profile',id='n3',wall_m=.02)])
        assert nodes()[1]['profile']['wall_m']==.02
        print('PASS profile recipes, MCP schema, edits, linked and unique, rollback, checkpoints and post-restart edits')

with TemporaryDirectory() as tmp,Client(tmp) as c:
    root=Path(tmp)
    shutil.copy('examples/Veranda.vela',tmp)
    project(c,'open',0,'Veranda.vela')
    def snap(rev):
        filename=f'V{rev}.png'
        r=c.call('preview',project='p1',revision=rev,action='snapshot',camera='n583',preset='studio',filename=filename)
        return r,(root/filename).read_bytes()
    _,original=snap(3)
    c.edit(3,[dict(op='set_profile',id='n682',count=4)])
    r,modified=snap(4)
    assert original!=modified and r['sent_geometry']==1 and r['changed_nodes']==1
    c.edit(4,[dict(op='set_material',id='n680',color='#246D5E',metallic=.89,tags=['brushed'])])
    r,painted=snap(5)
    assert painted!=modified and r['sent_geometry']==0 and r['changed_nodes']==1
    for rev,expected in [(5,modified),(6,original)]:
        c.call('history',project='p1',expected_revision=rev,request_id=f'undo{rev}',action='undo')
        assert snap(rev+1)[1]==expected
    print('PASS Veranda, geometry uploads 1 then 0, material-only redraw and pixel-exact undo')
