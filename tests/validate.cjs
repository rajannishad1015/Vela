const fs=require('fs'),validator=require('gltf-validator')
;(async()=>{
 for (const name of process.argv.slice(2)){
 const r=await validator.validateBytes(new Uint8Array(fs.readFileSync(name)),{uri:name,writeTimestamp:false})
 console.log(JSON.stringify(r,null,2))
 if(r.issues.numErrors||r.issues.numWarnings) process.exitCode=1
 }
})().catch(e=>{console.error(e);process.exitCode=1})
