"""Client-side, adjustable slatted chair. No Python interpreter is loaded by the engine."""
from client import Client
from pathlib import Path
from tempfile import TemporaryDirectory
import os

def chair(slats=5, thickness=.042, bevel=.009):
    """Mirror the uprights, repeat back slats and extrude chamfered XY profiles."""
    if not 2<=slats<=10 or not .02<=thickness<=.08 or not 0<bevel<.012:
        raise ValueError('chair dimensions out of range')
    vertices, indices = [], []
    def solid(x,y,base,width,depth,height):
        a,b=width/2,depth/2
        c=bevel
        outline=[(-a+c,-b),(a-c,-b),(a,-b+c),(a,b-c),(a-c,b),(-a+c,b),(-a,b-c),(-a,-b+c)]
        def face(*points):
            # Separate vertices per planar face keep automatic normals sharp.
            start=len(vertices)
            vertices.extend(points)
            for i in range(1,len(points)-1):
                indices.extend([start,start+i,start+i+1])
        bottom=[(x+u,y+v,base) for u,v in outline]
        top=[(x+u,y+v,base+height) for u,v in outline]
        face(*bottom[::-1])
        face(*top)
        for i in range(len(outline)):
            face(bottom[i-1],bottom[i],top[i],top[i-1])
    solid(0,0,.43,.5,.46,thickness)
    for side in (-1,1):
        for y in (-.193,.193):
            solid(side*.212,y,0,.045,.045,.43)
        solid(side*.212,.193,.43+thickness,.045,.045,.43-thickness)
    for i in range(slats):
        solid(.35*((i+.5)/slats-.5),.193,.43+thickness,.028,.029,.43-thickness)
    solid(0,.193,.86,.475,.055,.055)
    return dict(op='mesh',name='Chair detail',vertices_m=vertices,indices=indices)

def test(root):
    with Client(root) as c:
        c.edit(0,[dict(op='box',name='Chair',size_m=[.5,.46,.915],pivot_m=[0,0,.1],
                     scale=[1.2,1,1],color='#B58547'),
                  dict(op='instance',name='Companion',source='n1',position_m=[.83,0,0]),
                  dict(op='plane',name='Floor',size_m=[4,4,1])])
        nodes=lambda:c.call('inspect')['nodes']
        before=nodes()
        c.edit(1,[dict(op='replace_linked',id='n1',source='n2')],key='bad',expect='INVALID_SOURCE')
        for rev,count in enumerate([4,7],1):
            ops=[chair(count)|dict(ref='asset'),dict(op='replace_linked',id='n1',source='$asset'),
                 dict(op='remove',id='$asset')]
            c.edit(rev,ops,key='preview'+str(rev),dry_run=True)
            prior=nodes()
            c.edit(rev,ops)
            after=nodes()
            assert after[0]['resource']==after[1]['resource']!=prior[0]['resource']
            assert after[2]==before[2] and len(after)==3
            for i in (0,1):
                for k in ['id','name','world_m','pivot_m','scale','color']:
                    assert before[i][k]==after[i][k],k
        c.call('history',project='p1',expected_revision=3,action='undo',request_id='undo')
        assert nodes()==prior
        c.call('history',project='p1',expected_revision=4,action='redo',request_id='redo')
        assert nodes()==after
        c.call('project',project='p1',expected_revision=5,action='save_copy',filename='Chairs.vela')
    with Client(root) as c:
        c.call('project',project='p1',expected_revision=0,action='open',filename='Chairs.vela')
        assert nodes()==after
        c.call('export',project='p1',revision=5,filename='Chairs.glb')
        if os.getenv('CHAIR_FIXTURE'):
            for suffix in ['glb','vela']:
                f=Path('Chairs.'+suffix)
                dest=Path(os.environ['CHAIR_FIXTURE'])/f
                with dest.open('xb') as output:
                    output.write((root/f).read_bytes())
    print('PASS linked proxy replacement, four to seven slats, stable floor, pivots, history and reload')
if __name__=='__main__':
    with TemporaryDirectory() as tmp:test(Path(tmp))
