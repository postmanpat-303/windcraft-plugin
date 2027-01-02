// From the repo root, set NODE_PATH to lab/node_modules and run
// node film/spin-cards.cjs. Use --stills to review the four diagrams.
// Playwright and FFmpeg with libwebp_anim are required for the full build.
'use strict';
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict');
const {chromium}=require('playwright'),{spawn}=require('node:child_process'),{once}=require('node:events');
const target=path.resolve(process.env.SPIN_OUTPUT||path.join(__dirname,'../gallery'));
const preview=path.resolve(process.env.SPIN_REVIEW||path.join(__dirname,'../work/spin'));
const studies=['drag','wake','loop','moire'];
const fps='50/3',frames=100; // 60 ms per frame, six seconds total
const launch={headless:true,args:['--disable-background-networking','--disable-sync']};
if(process.env.WINDCRAFT_BROWSER)launch.executablePath=process.env.WINDCRAFT_BROWSER;
const stills=process.argv.includes('--stills');
async function render(browser,id) {
 const p=await browser.newPage({offline:true,serviceWorkers:'block',viewport:{width:800,height:720}});
 try {
  await p.setContent('<!doctype html><meta charset="utf-8"><style>body{margin:0}</style><canvas width="800" height="720"></canvas>');
  await p.addScriptTag({path:path.join(__dirname,'spin-art.js')});
  async function frame(index) {
   const url=await p.evaluate(([key,phase])=>{
    window.drawStudy(key,phase);
    return document.querySelector('canvas').toDataURL('image/png').split(',')[1];
   },[id,index/frames]);
   return Buffer.from(url,'base64');
  }
  const header=await frame(0);
  fs.writeFileSync(path.join(preview,id+'.png'),header);
  for(const sample of [15,43,78])fs.writeFileSync(path.join(preview,id+'-'+sample+'.png'),await frame(sample));
  // The final drawing uses equivalent angles and can differ by subpixel
  // rasterisation. Check the actual pixel error rather than compression.
  const error=await p.evaluate(key=>{
   const context=document.querySelector('canvas').getContext('2d',{willReadFrequently:true});
   const read=t=>{window.drawStudy(key,t);return context.getImageData(0,0,800,720).data};
   const a=read(0),b=read(1);let sum=0;
   for(let i=0;i<a.length;i++)sum+=Math.abs(a[i]-b[i]);
   return sum/a.length;
  },id);
  console.log(id,'loop mean absolute pixel error',error.toFixed(5),'/255');
  assert(error<0.25);
  if(stills)return;
  // Stream to a temporary output. Never replace a complete file following a failed encode.
  const out=path.join(target,'spin-'+id+'.webp'),temp=path.join(preview,'spin-'+id+'.tmp.webp');
  const enc=spawn(process.env.FFMPEG||'ffmpeg',[
   '-hide_banner','-loglevel','error','-y','-f','image2pipe','-framerate',fps,
   '-c:v','png','-i','pipe:0','-an','-vf','scale=720:648:flags=lanczos',
   '-c:v','libwebp_anim','-quality','80','-compression_level','5',
   '-loop','0','-pix_fmt','yuv420p',temp
  ],{windowsHide:true,stdio:['pipe','ignore','inherit']});
  const done=once(enc,'close');
  try{
   for(let j=0;j<frames;j++)if(!enc.stdin.write(j?await frame(j):header))await once(enc.stdin,'drain');
  }finally{enc.stdin.end()}
  assert.equal((await done)[0],0);
  const bytes=fs.readFileSync(temp);
  assert.equal(bytes.toString('ascii',8,12),'WEBP');assert.equal(bytes.readUInt32LE(4)+8,bytes.length);
  assert.equal(bytes.readUIntLE(24,3)+1,720);assert.equal(bytes.readUIntLE(27,3)+1,648);
  let count=0,time=0;
  for(let i=12;i<bytes.length;){
   const type=bytes.toString('ascii',i,i+4),size=bytes.readUInt32LE(i+4);
   if(type==='ANIM')assert.equal(bytes.readUInt16LE(i+12),0);
   if(type==='ANMF'){time+=bytes.readUIntLE(i+20,3);count++}
   i+=8+size+size%2;
  }
  assert.equal(time,6000);assert.equal(count,frames);assert(bytes.length<10000000);
  fs.copyFileSync(temp,out);console.log(id,bytes.length,'bytes',time,'ms',count,'frames');
 }finally{await p.close()}
}
(async()=>{
 fs.mkdirSync(preview,{recursive:true});fs.mkdirSync(target,{recursive:true});
 const browser=await chromium.launch(launch);
 try{for(let i=0;i<studies.length;i+=2)await Promise.all(studies.slice(i,i+2).map(key=>render(browser,key)))}
 finally{await browser.close()}
})().catch(err=>{console.error(err);process.exitCode=1});
