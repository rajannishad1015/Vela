"""Original analytic equirectangular sky. Radiance scanline RLE, linear RGBE."""
from math import exp,frexp,atan2,cos,sin,pi
from pathlib import Path

def runs(row):
    # New-style Radiance RLE, separate channel streams.
    while row:
        end=1
        while end<min(127,len(row)) and row[end]==row[0]:end+=1
        if end>=4:
            yield bytes([128+end,row[0]])
        else:
            while end<min(128,len(row)) and row[end:end+4]!=row[end:end+1]*4:end+=1
            yield bytes([end])+row[:end]
        row=row[end:]

def sky(w=256):
    h=w//2
    yield f'#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y {h} +X {w}\n'.encode()
    for i in range(h):
        t=(.5-(i+.5)/h)*pi
        z=sin(t)
        line=bytearray()
        for j in range(w):
            a=(.5-(j+.5)/w)*2*pi
            x,y=cos(a)*cos(t),sin(a)*cos(t)
            q=max(0,z)**.66
            horizon=exp(-abs(z)*6)
            sun=exp(350*(.772*x-.60*y+.21*z-1))
            glow=exp(4*(.772*x-.60*y+.21*z-1))
            cloud=max(0,sin(4*a+27*z+.7*sin(13*a))+sin(10*a-55*z)*.38+.22*sin(28*a+67*z)-.44)*exp(-((z-.24)/.18)**2)
            ground=max(.08,min(1,1+z*3.5))
            c=[((1-q)*v+q*f+glow*g+sun*r+cloud*.095)*ground for v,f,g,r in zip([.57,.58,.92],[.08,.18,.47],[.85,.43,.19],[24,14,7])]
            m,e=frexp(max(c))
            line.extend([int(b*2**(8-e)) for b in c]+[128+e])
        yield bytes([2,2,w>>8,w&255])
        for k in range(4):yield from runs(line[k::4])
if __name__=='__main__':
    with Path('examples/Twilight.hdr').open('xb') as f:f.write(b''.join(sky()))
