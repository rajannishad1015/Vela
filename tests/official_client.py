import os,shutil
import asyncio, tempfile,sys,json
from pathlib import Path
from mcp import ClientSession,StdioServerParameters
from mcp.client.stdio import stdio_client
from jsonschema import Draft202012Validator
async def main():
    with tempfile.TemporaryDirectory() as root:
        server=StdioServerParameters(command=str(Path(sys.argv[1]).resolve()),args=['--root',root], env={'VELA_BLENDER':os.environ['VELA_BLENDER']} if 'VELA_BLENDER' in os.environ else None)
        async with stdio_client(server) as (reader,writer):
            async with ClientSession(reader,writer) as c:
                r=await c.initialize()
                print(r.protocolVersion,r.serverInfo.name,r.serverInfo.version)
                catalog=(await c.list_tools()).tools
                print([t.name for t in catalog])
                specs={t.name:t.inputSchema for t in catalog}
                for s in specs.values():Draft202012Validator.check_schema(s)
                batch=json.loads(Path('examples/pavilion.json').read_text())
                for name,args in [('vela_status',{}),('vela_preview',dict(action='status')),('vela_edit',batch),('vela_inspect',{'id':'n1'}),('vela_history',dict(project='p1',expected_revision=1,action='undo',request_id='undo')),('vela_history',dict(project='p1',expected_revision=2,action='redo',request_id='redo')),('vela_project',dict(action='save_copy',filename='test.vela',project='p1',expected_revision=3)),('vela_export',dict(project='p1',revision=3,filename='sample.glb'))]:
                    Draft202012Validator(specs[name]).validate(args)
                    result=await c.call_tool(name,args)
                    assert not result.isError,result
                    print(name,'OK')
                assert (Path(root)/'sample.glb').stat().st_size>1000
                if __import__('os').environ.get('VELA_TEST_PREVIEW'):
                    for extra,kind in [({'lighting':{}},'image/jpeg'),({'crop':[15,25,151,133]},'image/png')]:
                        args=dict(action='snapshot',project='p1',revision=3,camera='fit',preset='studio',**extra)
                        Draft202012Validator(specs['vela_preview']).validate(args)
                        result=await c.call_tool('vela_preview',args)
                        assert not result.isError and result.content[1].mimeType==kind
                        print('Inline',kind,'OK')
                if os.getenv('VELA_TEST_STUDIO'):
                    shutil.copy('examples/Aster.vela',root)
                    status=await c.call_tool('vela_project',dict(project='p1',expected_revision=3,action='open',filename='Aster.vela'))
                    assert not status.isError
                    for tool,fmt in [('vela_render','png'),('vela_export','blend')]:
                        args=dict(project='p1',revision=3,camera='n42',filename='sample.'+fmt,format=fmt,preset='product',width=128,height=96,samples=1,lighting=dict(strength=.85,bounces=3))
                        Draft202012Validator(specs[tool]).validate(args)
                        result=await c.call_tool(tool,args)
                        assert not result.isError,result
                        for i in range(300):
                            await asyncio.sleep(.1)
                            params=dict(action='status',job_id=result.structuredContent['job_id'])
                            Draft202012Validator(specs['vela_job']).validate(params)
                            state=await c.call_tool('vela_job',params)
                            assert not state.isError,state
                            if state.structuredContent['state']=='succeeded':break
                        assert Path(root,args['filename']).stat().st_size>100
                        print('Studio',fmt,'OK')
                fail=await c.call_tool('vela_inspect',dict(id='n997'))
                assert fail.isError
                print('Error reporting OK')
if __name__=='__main__':asyncio.run(main())
