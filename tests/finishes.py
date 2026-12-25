"""Generate original tile textures and two self-contained material examples."""
from client import Client
from pathlib import Path
import json, shutil, tempfile, math, struct, zlib

def png(width,height,pixels):
    def chunk(key,data):
        return struct.pack('>I',len(data))+key+data+struct.pack('>I',zlib.crc32(key+data))
    scan=b''.join(b'\0'+pixels[i:i+width*3] for i in range(0,len(pixels),width*3))
    return (b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',width,height,8,2,0,0,0))+
            chunk(b'IDAT',zlib.compress(scan,9))+chunk(b'IEND',b''))

def ceramic(root):
    n=256
    rgb=bytearray()
    normals=bytearray()
    palette=[(31,101,109),(39,128,137),(28,83,100),(52,142,143)]
    for y in range(n):
        for x in range(n):
            u,v=x%64,y%64
            dx,dy=min(u,63-u),min(v,63-v)
            c=palette[(x//64+3*(y//64))%4]
            grain=math.sin(.123*x+.133*y)*3+math.sin(.303*x-.117*y)*4
            rgb.extend((211,201,179) if min(dx,dy)<1 else tuple(round(i+grain) for i in c))
            a,b=(1 if u>=32 else -1)*max(0,(4-dx)*.23),(1 if v<32 else -1)*max(0,(4-dy)*.23)
            normals.extend(round(127.5+127.5*i/math.sqrt(a*a+b*b+1)) for i in [a,b,1])
    for name,data in [('Ceramic',rgb),('CeramicNormal',normals)]:
        with (root/(name+'.png')).open('xb') as f:f.write(png(n,n,data))

def finish(id,**args):return dict(op='set_material',id='n'+str(id),**args)
glass=finish(4,color='#F2FAFF',metallic=0,roughness=.042,transmission=.985,ior=1.48)
tiles=dict(base_map='Ceramic.png',normal_map='CeramicNormal.png',normal_strength=.82,color='#FFFFFF',roughness=.17,uv_scale=[2.,1.])
board=[finish(1,pattern='marble',color='#FFFDFA',uv_scale=[2,1],normal_strength=.25),
       finish(2,**tiles),finish(3,roughness=.17,metallic=.93),glass,
       finish(5,pattern='linen',normal_strength=.62,uv_scale=[3,2]),
       finish(6,pattern='wood',color='#DC9D62',uv_scale=[2,1]),
       finish(7,pattern='checker',uv_scale=[2,1],color='#F18864',normal_strength=.31),
       finish(8,transmission=.95,ior=1.33,color='#84D7D8',roughness=.13,metallic=0),
       finish(10,pattern='stone',uv_scale=[3,2],normal_strength=.6),
       finish(11,pattern='marble',color='#DCAA77',uv_scale=[2,1])]
# Pull the test spheres clear of the backplate. Contrasting bands reveal refraction.
board.extend(dict(op='transform',id='n'+str(15+2*i),position_m=[(i%4-1.5)*1.52,-.53,(1-i//4)*1.45]) for i in range(12))
board.extend([dict(op='material',ref='pearl',name='Chalk',tags=['emissive'],color='#908272',roughness=.46),
              dict(op='material',ref='slate',name='Ink',color='#2F4C61',roughness=.42)])
for row in range(2):
    for j in range(12):
        board.append(dict(op='box',name='Refraction target',size_m=[.1185,.012,1.35],
                          position_m=[2.28+(j-5.5)*.1185,.08,1.45*(1-row)],material='$pearl' if j%2 else '$slate'))
board.extend([dict(op='light',name='Large key',position_m=[-3,-4,4.7],intensity=1200,color='#FFF4E1'),
              dict(op='light',name='Cool fill',position_m=[4,-3,1.8],intensity=740,color='#D1E4FF')])
villa=[glass,finish(1,color='#FBF8F4',pattern='stone',uv_scale=[6,3],normal_strength=.075),
       finish(5,pattern='linen',uv_scale=[1,6],normal_strength=.19,color='#E1D2BA'),
       finish(6,pattern='wood',normal_strength=.24,color='#CC8654'),
       finish(10,pattern='marble',uv_scale=[.55,.55],normal_strength=.17,color='#E8E5DC'),
       finish(680,pattern='wood',uv_scale=[1.3,.48],normal_strength=.38,color='#DA935D'),
       finish(7,pattern='linen',uv_scale=[2,1],color='#AB514B',normal_strength=.25)]

def scene(source,title,cam,ops,preset):
    with tempfile.TemporaryDirectory() as tmp,Client(tmp) as c:
        root=Path(tmp)
        shutil.copy('examples/'+source+'.vela',root)
        if title=='SurfaceBoard':ceramic(root)
        rev=c.call('project',action='open',project='p1',expected_revision=0,filename=source+'.vela')['revision']
        c.edit(rev,ops,key='propose',dry_run=True)
        c.edit(rev,ops)
        rev+=1
        c.call('project',project='p1',expected_revision=rev,action='save_copy',filename=title+'.vela')
        for tex in root.glob('*.png'):
            with Path('examples',tex.name).open('xb') as f:f.write(tex.read_bytes())
            tex.unlink()
        c.call('project',project='p1',expected_revision=rev,action='open',filename=title+'.vela')
        print(title,c.call('export',project='p1',revision=rev,filename=title+'.glb'))
        print(c.call('preview',action='snapshot',project='p1',revision=rev,camera=cam,preset=preset,filename=title+'.png'))
        for ext in ['.glb','.vela','.png']:
            with Path('evidence' if ext=='.png' else 'examples',title+ext).open('xb') as f:f.write((root/(title+ext)).read_bytes())
if __name__=='__main__':
    scene('Swatches','SurfaceBoard','n38',board,'studio')
    scene('Veranda','Solstice','n583',villa,'dusk')
