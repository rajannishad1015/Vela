"""Native seam hinges, UV controls and reversible layered painting via MCP."""
from modifiers import *
import struct, zlib
edges=[[i,i//4*4+(i+1)%4] for i in range(8)]+[[0,4]]
mark=dict(op='seams',edges=edges)
unfold=dict(op='unfold')
def layer(action,**kw):return dict(op='paint_layer',id='n1',action=action,**kw)
def stroke(color,**kw):return dict(op='paint_texture',id='n1',paths=[[[.5,.5]]],color=color,radius_px=10,hardness=1,**kw)
def center(path):
    # Independent PNG center sample, undoing row filters on RGBA8 images.
    raw=path.read_bytes()
    pos=8; compressed=b''
    while pos<len(raw):
        n,kind=struct.unpack('>I4s',raw[pos:pos+8])
        if kind==b'IDAT':compressed+=raw[pos+8:pos+8+n]
        pos+=12+n
    data=zlib.decompress(compressed); prev=[0]*512
    for y in range(65):
        i=y*513;kind=data[i];row=list(data[i+1:i+513])
        for j in range(512):
            a=row[j-4] if j>=4 else 0;b=prev[j];c=prev[j-4] if j>=4 else 0
            p=a+b-c
            row[j]=(row[j]+[0,a,b,(a+b)//2,min([a,b,c],key=lambda x:abs(x-p))][kind])%256
        prev=row
    return tuple(row[256:260])
with TemporaryDirectory() as tmp:
    root=Path(tmp)
    with Client(tmp) as c:
        schema=Draft202012Validator(next(t['inputSchema'] for t in c.tools if t['name']=='vela_edit'))
        schema.validate(dict(project='p1',expected_revision=0,request_id='init',operations=[cube,modify([mark,unfold,dict(op='uv_edit',faces=[0],degrees=90)]),layer('add',resolution=128),stroke('#E94421',erase=True)]))
        c.edit(0,[dict(cube,color='#204060')])
        c.edit(1,[modify([unfold])],key='closed',expect='UV_CONFLICT')
        c.edit(1,[modify([dict(mark,edges=[[0,6]])])],key='bad',expect='INVALID_MODIFIER')
        c.edit(1,[modify([mark,dict(op='seams',edges=[[0,4]],clear=True)])])
        assert cage(c)['seam_count']==8
        c.edit(2,[modify([dict(op='seams',edges=[[0,4]]),unfold])])
        m=cage(c)
        assert m['islands']==[0,1,2,2,2,2] and m['seam_count']==9
        def uv(**kw):return modify([dict(op='uv_edit',**kw)])
        c.edit(3,[uv(faces=[0],offset=[.5,0])],key='overlap',expect='UV_OVERLAP')
        c.edit(3,[uv(corners=[[4,10]])],key='invalid',expect='INVALID_MODIFIER')
        c.edit(3,[uv(faces=[0],offset=[-1,0])],key='outside',expect='INVALID_MODIFIER')
        assert cage(c)==m
        c.edit(3,[uv(faces=[0,1],scale_uv=[.8,.65],offset=[0,.01])])
        c.edit(4,[uv(faces=[0],degrees=90)])
        c.edit(5,[uv(corners=[[2,1]],offset=[.003,.005])])
        atlas=cage(c)
        assert atlas['free_uv'] and atlas['uv_faces'][2][1]==atlas['uv_faces'][3][0]!=m['uv_faces'][2][1]
        c.edit(6,[modify([dict(op='uv_pack',padding=.08)])])
        assert not cage(c)['free_uv'] and cage(c)['islands']==m['islands']
        c.edit(7,[layer('add',name='Ruby',resolution=128),stroke('#FF0000')])
        def sample(rev,name):
            c.call('export',format='texture',filename=name+'.png',ids=['n1'],project='p1',revision=rev)
            return center(root/(name+'.png'))
        assert sample(8,'Red')==(255,0,0,255)
        c.edit(8,[layer('add',name='Blue'),stroke('#0000FF')])
        assert sample(9,'Blue')==(0,0,255,255)
        c.edit(9,[layer('set',layer=2,opacity=.5)])
        assert sample(10,'Purple')==(127,0,128,255)
        c.edit(10,[layer('set',layer=2,blend='screen',opacity=1)])
        assert sample(11,'Screen')==(255,0,255,255)
        c.edit(11,[layer('set',layer=2,blend='multiply')])
        assert sample(12,'Multiply')==(0,0,0,255)
        c.edit(12,[layer('set',layer=2,visible=False)])
        assert sample(13,'Hidden')==(255,0,0,255)
        c.edit(13,[stroke('#002233')],key='hidden',expect='HIDDEN_LAYER')
        c.edit(13,[layer('set',layer=2,visible=True),stroke('#000000',erase=True)])
        assert sample(14,'Erase')==(255,0,0,255)
        c.edit(14,[layer('set',layer=2,blend='normal'),stroke('#0000FF'),layer('move',layer=2,to_index=1)])
        assert sample(15,'Swap')==(255,0,0,255)
        def stack(c):return c.call('inspect',id='n1')['nodes'][0]['surface']['layers']
        assert stack(c)['active']==1 and stack(c)['items'][0]['name']=='Blue'
        c.edit(15,[layer('select',layer=2),layer('set',layer=2,name='Rose',opacity=.5)])
        assert sample(16,'Rose')==(128,0,127,255)
        for i,(op,err) in enumerate([(layer('set',layer=2,blend='bad'),'INVALID_LAYER'),(layer('delete',layer=0),'INVALID_LAYER'),(layer('select',layer=3),'INVALID_LAYER'),(stroke('#AA0000',erase=True,layer=0),'INVALID_LAYER')]):
            c.edit(16,[op],key=f'invalid{i}',expect=err)
        c.edit(16,[layer('add')]*5,key='limit',expect='LAYER_LIMIT')
        c.edit(16,[layer('delete',layer=2)],key='dry',dry_run=True)
        assert stack(c)['items'][1]['name']=='Rose'
        project(c,'save_copy',16,'Work.vela')
        doc=json.loads((root/'Work.vela').read_bytes());assert doc['schema']==7
        doc['schema']=6;(root/'Old.vela').write_text(json.dumps(doc))
        doc['schema']=7
        surf=next(n['surface'] for n in doc['nodes'].values() if n.get('surface'))
        surf['layers']['items'][1]['visible']=False;(root/'Corrupt.vela').write_text(json.dumps(doc))
        c.call('export',project='p1',revision=16,filename='One.glb')
        c.edit(16,[layer('delete',layer=2)])
        assert sample(17,'Deleted')==(0,0,255,255)
        c.call('history',project='p1',expected_revision=17,action='undo',request_id='back')
        assert sample(18,'Undo')==(128,0,127,255)
        c.edit(18,[layer('flatten')])
        assert stack(c)==None and sample(19,'Flat')==(128,0,127,255)
    with Client(tmp) as c:
        for f in ('Old.vela','Corrupt.vela'):project(c,'open',0,f,'INVALID_PROJECT')
        project(c,'open',0,'Work.vela')
        assert stack(c)['active']==2 and cage(c)['seam_count']==9
        c.call('export',project='p1',revision=16,filename='Two.glb')
        assert (root/'One.glb').read_bytes()==(root/'Two.glb').read_bytes()
        assert (root/'Rose.png').read_bytes() in (root/'Two.glb').read_bytes()
        c.edit(16,[layer('set',layer=1,visible=False),layer('select',layer=2)])
        assert sample(17,'Reopened')==(144,32,48,255)
print('PASS seam hinges, UV transforms, welds, overlap and range guards, blend RGB, eraser, limits, rollback, schema 7, editable restart and GLB')
with TemporaryDirectory() as tmp,Client(tmp) as c:
    import re
    example,inspect=[json.loads(x) for x in re.findall(r'```json(.*?)```',Path('docs/LAYERS.md').read_text(),re.S)]
    c.call('edit',**example)
    result=c.call('inspect',**inspect)['nodes'][0]
    assert result['cage']['seam_count']==9 and result['surface']['layers']['active']==2
    c.edit(1,[dict(op='instance',source='n1',position_m=[2,0,0])])
    c.edit(2,[layer('set',layer=1,visible=False)])
    a,b=c.call('inspect',ids=['n1','n3'])['nodes']
    assert a['material']!=b['material'] and b['surface']['layers']['items'][0]['visible']
    cp=project(c,'checkpoint',3)['recovery']['filename']
    assert json.loads((Path(tmp)/cp).read_text())['schema']==7
print('PASS documentation, layer isolation on linked material and checkpoint')
