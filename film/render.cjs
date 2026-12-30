// Local, deterministic, one frame per tick. No screen recording or playback jitter.
const fs=require('node:fs'),path=require('node:path'),{pathToFileURL}=require('node:url');
const {chromium}=require('playwright');
const {spawn}=require('node:child_process'),{once}=require('node:events');
const {strict:assert}=require('node:assert');
const src=__dirname, rate=30;
const ff=process.env.FFMPEG;
assert(fs.statSync(ff).isFile());
const args=['--disable-background-networking','--disable-sync','--enable-unsafe-swiftshader','--ignore-gpu-blocklist'];
const capture=async (pg,kind)=>{
    const dest=path.join(src,kind+'.mp4'),temp=path.join(src,kind+'-in-progress.mp4');
    const {timeline,total}=await pg.evaluate(m=>{wc.setMode(m);return wc.info()},kind);
    const n=Math.round(total*rate);
    const title={plain:'A • Printed axle',keyed:'B • Printed shaft with 608 bearings',steel:'C • Steel bolt with 608 bearings',mount:'D • Tail, swivel and pole'}[kind];
    const chapters=path.join(src,kind+'-chapters.txt');
    fs.writeFileSync(chapters,';FFMETADATA1\ntitle=WindCraft • '+title+'\nartist=WindCraft\n'+timeline.map((item,k)=>['[CHAPTER]','TIMEBASE=1/1000','START='+Math.round(item.start*1000),'END='+Math.round((item.start+item.time)*1000),'title='+(k+1)+'. '+item.heading].join('\n')).join('\n')+'\n');
    fs.writeFileSync(path.join(src,kind+'-shots.json'),JSON.stringify({timeline,total,n,rate},null,2));
    const param=['-v','error','-y','-framerate',String(rate),'-f','image2pipe','-c:v','png','-i','pipe:0','-f','ffmetadata','-i',chapters,'-an','-map','0:v:0','-map_chapters','1','-map_metadata','1','-vf','scale=out_color_matrix=bt709,format=yuv420p','-c:v','libx264','-preset','medium','-tune','animation','-crf','15','-threads','6','-pix_fmt','yuv420p','-color_primaries','bt709','-color_trc','bt709','-colorspace','bt709','-g','60','-movflags','+faststart',temp];
    const proc=spawn(ff,param,{stdio:['pipe','ignore','pipe'],windowsHide:true});
    let err='';proc.stderr.on('data',d=>err+=d);
    const ended=once(proc,'exit');
    let t0=Date.now();
    console.log(new Date().toISOString(),kind,'Rendering',n,'frames');
    try{
       for(let i=0;i<n;++i){
          const png=await pg.evaluate(t=>{wc.draw(t);return wc.canvas.toDataURL('image/png').slice(22)},(i+.5)/rate);
          const data=Buffer.from(png,'base64');
          assert(data.length>=18000&&data.readUInt32BE(0)===0x89504e47,'Blank image at '+i);
          if(i%180===0||i===n-1)console.log(kind,i+1,'/',n,'at',((Date.now()-t0)/1000).toFixed(1)+'s',data.length);
          if(proc.exitCode!==null)throw Error('Encoder ended '+err);
          if(!proc.stdin.write(data))await once(proc.stdin,'drain');
       }
    }finally{proc.stdin.end()}
    const [exit]=await ended;
    if(exit!==0)throw Error(err);
    assert(fs.statSync(temp).size>=500000);
    fs.copyFileSync(temp,dest);
    console.log('Complete',kind,fs.statSync(dest).size,'bytes');
};
(async()=>{
 const b=await chromium.launch({channel:'msedge',headless:true,args});
 try{
  const pg=await b.newPage({viewport:{width:1920,height:1080}});
  await pg.route('**/*',r=>/^(https?:|wss?:)/.test(r.request().url())?r.abort():r.continue());
  let error=[];
  pg.on('pageerror',err=>error.push(err.message));
  pg.on('console',m=>{if(m.type()==='error')error.push(m.text().slice(0,320))});
  let url=pathToFileURL(path.resolve(src,'WindCraft Assembly.html')).href+'?capture';
  await pg.goto(url);
  await pg.waitForFunction(()=>window.wcReady,{},{timeout:19000});
  for(const kind of process.argv.slice(2)){await capture(pg,kind); assert.deepEqual(error,[])}
 }finally{await b.close()}
})().catch(err=>{console.error(err);process.exitCode=1});
