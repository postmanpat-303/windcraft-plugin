const fs=require('node:fs'),path=require('node:path'),{pathToFileURL}=require('node:url');
const {chromium}=require('playwright');
const src=__dirname;
const args=['--disable-background-networking','--disable-sync','--enable-unsafe-swiftshader','--ignore-gpu-blocklist','--disable-gpu-sandbox'].filter(x=>x!=='--disable-gpu-sandbox');
(async()=>{
 const b=await chromium.launch({channel:'msedge',headless:true,args});
 try{
  const pg=await b.newPage({viewport:{width:1920,height:1080}});
  await pg.route('**/*',r=>/^(https?:|wss?:)/.test(r.request().url())?r.abort():r.continue());
  pg.on('pageerror',err=>console.log('Page',err.message.slice(0,2000)));
  pg.on('console',m=>{if(['warning','error'].includes(m.type()))console.log(m.type(),m.text().slice(0,780))});
  const name=process.argv[2]||'keyed';
  let url=pathToFileURL(path.resolve(src,'WindCraft Assembly.html')).href+'?capture#'+name;
  await pg.goto(url);
  await pg.waitForFunction(()=>window.wcReady,{},{timeout:19000});
  const {timeline,total}=await pg.evaluate(()=>wc.info());
  console.log(name,total,await pg.evaluate(()=>{const gl=wc.renderer.getContext(),e=gl.getExtension('WEBGL_debug_renderer_info');return [gl.getParameter(e.UNMASKED_RENDERER_WEBGL),typeof VideoEncoder]}));
  let st=Date.now();
  for(let {id,time,start} of timeline){
    let pos={hero:.63,test:.38,nose:.45,seat:.48,front:.66,middle:.73,rear:.62,back:.48,yoke:.34,washer:.6,nut:.8,key:.95,check:.5,spin:.89,pinch:.65,slot:.91,lead:.5,leaf:.55,lower:.5,upper:.94,spindle:.55,swivel:.55,pivot:.49,hole:.64,socket:.61,keeper:.59,finish:.53}[id]??.5;
    let b64=await pg.evaluate(([x,sc])=>{
        wc.draw(x);
        let c=document.createElement('canvas');c.width=1920*sc;c.height=1080*sc;
        c.getContext('2d').drawImage(wc.canvas,0,0,c.width,c.height);return c.toDataURL('image/png').split(',')[1];
    },[start+time*pos,process.argv[3]?1:.5]);
    fs.writeFileSync(path.join(src,name+'-'+id+'.png'),Buffer.from(b64,'base64'));
  }
  console.log('Captured',timeline.length,Date.now()-st,'ms');
 }finally{await b.close()}
})().catch(err=>{console.error(err);process.exitCode=1});
