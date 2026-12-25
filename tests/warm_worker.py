"""Optional developer comparison. No dependence on Blender in the core."""
import sys, json, time,subprocess
if '--worker' in sys.argv:
    import bpy
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.mesh.primitive_cube_add(size=1)
    base=bpy.context.object
    group=bpy.context.scene.collection.objects
    copies=[]
    for raw in sys.stdin:
        req=json.loads(raw)
        if req=='stop':break
        if req=='clear':
            if copies:bpy.data.batch_remove(copies)
            copies=[]
        else:
            for op in req['operations']:
                if op['op']=='transform':
                    copies[int(op['id'][1:])-2].location=op['position_m']
                else:
                    obj=bpy.data.objects.new('Copy',base.data)
                    obj.location=op['position_m']
                    group.link(obj);copies.append(obj)
        print('RESULT '+json.dumps({'nodes':1+len(copies)}),flush=True)
else:
    from client import copies
    from bench import summary,measure
    from pathlib import Path
    p=subprocess.Popen(['blender','-b','-t','4','--python-exit-code','1','-P',__file__,'--','--worker'],stdin=subprocess.PIPE,stdout=subprocess.PIPE)
    def call(req):
        p.stdin.write(json.dumps(req,separators=(',',':')).encode()+b'\n');p.stdin.flush()
        while True:
            buf=p.stdout.readline()
            assert buf,'worker exited'
            if buf.startswith(b'RESULT '):return json.loads(buf[7:])['nodes']
    try:
        assert call(dict(operations=copies[:999]))==1000
        edits=[];batches=[]
        for i in range(105):
            t,n=measure(call,dict(operations=[dict(op='transform',id='n400',position_m=[10,1,.3*(i%2)])]))
            assert n==1000
            if i>=5:edits.append(t)
        for i in range(105):
            assert call('clear')==1
            t,n=measure(call,dict(operations=copies))
            assert n==1001
            if i>=5:batches.append(t)
        res=dict(edit=summary(edits),batch=summary(batches),method='Warm Blender data API over local JSON pipes, no undo, dependency graph evaluation or rendering. Independent diagnostic, not a performance ratio.')
        Path('evidence/blender-worker.json').write_text(json.dumps(res,indent=2))
        print('p95 ms',res['edit']['p95_ms'],res['batch']['p95_ms'])
    finally:
        p.stdin.close();p.wait(timeout=15)
