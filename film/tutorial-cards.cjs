// Render Workshop motion cards directly from the four 3D assembly timelines.
// From the repo root, set NODE_PATH to lab/node_modules and FFMPEG to ffmpeg.
const fs=require('node:fs'),path=require('node:path');
const {spawn}=require('node:child_process'),{once}=require('node:events');
const {pathToFileURL}=require('node:url');
const {chromium}=require('playwright');
const out=path.resolve(__dirname,'../gallery'),stage=path.resolve(__dirname,'../work/guide-cards');
fs.mkdirSync(stage,{recursive:true});
const cards={
  plain:{letter:'A',bg:'#0C413B',accent:'#FFD574',title:'All printed',line:'8 mm printed axle',
    features:['Plain hubs and a short key','No bearings or bolt'],shots:['middle','back','key','check']},
  keyed:{letter:'B',bg:'#133852',accent:'#90E5E3',title:'Printed shaft',line:'2 × 608 bearings',
    features:['7.90 mm shaft and key','No bolt  ·  Trial fit'],shots:['seat','middle','key','check']},
  steel:{letter:'C',bg:'#552C35',accent:'#FFCA96',title:'Steel bolt',line:'M8 × 100 mm',
    features:['2 × 608 bearings','M8 washer and locknut'],shots:['back','washer','nut','check']},
  mount:{letter:'D',bg:'#34462A',accent:'#DAE99A',title:'Tail & pole',line:'Fits all three builds',
    features:['Tail keys and swivel yoke','24.3 mm example pole'],shots:['leaf','upper','swivel','socket']},
};
const fps=15,frames=42;
const still=process.argv.includes('--still');
async function render(pg,mode,card){
  const filename=path.join(out,'guide-'+mode+'.webp');
  const {timeline,total}=await pg.evaluate(mode=>{wc.setMode(mode);return wc.info()},mode);
  const title=String(Math.floor(total/60))+':'+String(Math.floor(total%60)).padStart(2,'0');
  await pg.evaluate(({card,timeline,title})=>{
    const canvas=document.createElement('canvas'),W=1536,H=456,X=560,Y=388;
    canvas.width=W;canvas.height=H;
    const c=canvas.getContext('2d',{alpha:false});
    c.imageSmoothingEnabled=true;c.imageSmoothingQuality='high';
    c.textBaseline='middle';
    function text(t,x,y,size,weight,ink,width=485,font='"Segoe UI",Arial,sans-serif'){
      c.fillStyle=ink;c.font=weight+' '+size+'px '+font;
      while(c.measureText(t).width>width&&size>17)c.font=weight+' '+(--size)+'px '+font;
      c.fillText(t,x,y);
    }
    const mono='Consolas,ui-monospace,monospace';
    c.fillStyle=card.bg;c.fillRect(0,0,X,H);
    c.fillStyle=card.accent;c.beginPath();c.roundRect(41,36,64,62,14);c.fill();
    text(card.letter,61,68,39,800,card.bg,44,mono);
    text('DOUBLE SUNFLOWER',127,68,28,680,card.accent,380);
    text(card.title,40,154,65,750,'#FFFFFF');
    text(card.line,43,222,44,660,card.accent);
    text(card.features[0],43,289,34,490,'#FAF8EF');
    text(card.features[1],43,333,34,490,'#FAF8EF');
    c.fillStyle='#FFFFFF42';c.fillRect(42,371,X-84,2);
    text(timeline.length+' STEPS',43,413,28,700,'#F9FCF6',265,mono);
    text(title,432,413,31,680,card.accent,92,mono);
    c.fillStyle='#fffef9';c.fillRect(X,Y,W-X,H-Y);
    window.shot=(step,fraction)=>{
      const s=timeline[step];
      wc.draw(s.start+s.time*fraction);
      c.drawImage(wc.canvas,0,112,1920,762,X,0,W-X,Y);
      c.fillStyle='#fffefa';c.fillRect(X,Y,W-X,H-Y);
      c.fillStyle='#dae5e0';c.fillRect(X,Y,W-X,2);
      text('STEP '+String(step+1).padStart(2,'0'),X+28,422,24,700,card.bg,114,mono);
      c.fillStyle='#cbdcd7';c.fillRect(X+157,407,2,31);
      text(s.heading,X+184,422,33,680,'#152F31',W-X-211);
      return canvas.toDataURL('image/png').split(',')[1];
    };
  },{card,timeline,title});
  const proc=still?null:spawn(process.env.FFMPEG||'ffmpeg',['-hide_banner','-v','error','-y','-threads','3',
    '-f','image2pipe','-framerate',String(fps),'-c:v','png','-i','pipe:0','-an','-vcodec','libwebp_anim',
    '-pix_fmt','yuv420p','-quality','88','-compression_level','4','-loop','0',filename],
    {stdio:['pipe','ignore','pipe'],windowsHide:true});
  let error='';if(proc)proc.stderr.on('data',d=>error+=d);
  for(const [j,id] of card.shots.entries()){
    const step=timeline.findIndex(s=>s.id===id);
    if(step<0)throw Error('Missing tutorial step '+id);
    for(let i=0;i<(still?1:frames);i++){
      const t=still?.55:.10+.825*Math.min(1,i/(frames-5));
      const data=await pg.evaluate(([a,b])=>window.shot(a,b),[step,t]);
      const buf=Buffer.from(data,'base64');
      if(still||i===20)fs.writeFileSync(path.join(stage,mode+'-'+id+'.png'),buf);
      if(proc&&!proc.stdin.write(buf))await once(proc.stdin,'drain');
    }
    console.log(mode,id,step+1,title);
  }
  if(proc){
    const done=once(proc,'exit');proc.stdin.end();const [result]=await done;
    if(result!==0)throw Error('FFmpeg '+result+' '+error);
    const file=fs.readFileSync(filename);
    if(file.length>10000000||!file.includes('ANIM')||!file.includes('ANMF'))throw Error('Card check failed');
    console.log(filename,file.length);
  }
}
(async()=>{
  const browser=await chromium.launch({channel:'msedge',headless:true,args:['--disable-background-networking','--disable-sync','--enable-unsafe-swiftshader']});
  try{
    const pg=await browser.newPage({viewport:{width:1920,height:1080}});
    await pg.route(/^https?:/,r=>r.abort());
    pg.on('pageerror',e=>console.error(e.message));
    await pg.goto(pathToFileURL(path.resolve(__dirname,'WindCraft Assembly.html')).href+'?capture');
    await pg.waitForFunction(()=>window.wcReady===true);
    for(const [mode,card] of Object.entries(cards))await render(pg,mode,card);
  }finally{await browser.close()}
})().catch(err=>{console.error(err);process.exitCode=1});
