"""Tiny synchronous stdio driver for release tests, Python 3.10+."""
from pathlib import Path
import json, subprocess, sys
BIN = Path(sys.argv[1] if len(sys.argv)>1 else 'target/release/vela-mcp').resolve()
class Client:
    def __init__(self, root,*args):
        self.p = subprocess.Popen([str(BIN),'--root',str(root),*args],stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        self.seq = 0
        r=self.rpc('initialize',dict(protocolVersion='2025-11-25',capabilities={},clientInfo=dict(name='vela-bench',version='1')))
        assert r['protocolVersion']=='2025-11-25'
        self.send(dict(jsonrpc="2.0",method="notifications/initialized"))
        self.tools = self.rpc('tools/list',{})['tools']
        assert len(self.tools)==9
        assert self.call('status')['revision']==0
    def send(self,d):
        self.p.stdin.write(json.dumps(d,separators=(',',':')).encode()+b'\n')
        self.p.stdin.flush()
    def rpc(self,m,params):
        self.seq+=1
        self.send(dict(jsonrpc="2.0",id=self.seq,method=m,params=params))
        line=self.p.stdout.readline()
        assert line, self.p.poll()
        r=json.loads(line)
        assert r['id']==self.seq and 'result' in r, r
        return r['result']
    def call(self,tool_name,expect=None,**args):
        r=self.rpc('tools/call',dict(name='vela_'+tool_name,arguments=args))
        v=r['structuredContent']
        assert r['isError']==(expect is not None),v
        if expect: assert v['code']==expect,v
        return v
    def edit(self,rev,ops,key=None,expect=None,**kw):
        return self.call('edit',expect,project='p1',expected_revision=rev,request_id=key or 'req'+str(rev),operations=ops,**kw)
    def __enter__(self):return self
    def __exit__(self,*a):
        self.p.stdin.close()
        assert self.p.wait(timeout=5)==0
        self.p.stdout.close()
cube=dict(op='box',name='Unit',size_m=[1,1,1])
copies=[dict(op='instance',source='n1',position_m=[i%50*2+2,i//50*2,0]) for i in range(1000)]
