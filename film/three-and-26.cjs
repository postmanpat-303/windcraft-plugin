/* Build from the repository root with Node, Playwright and FFmpeg.
   blender --background --factory-startup --python-exit-code 1 --python film/three-and-26.py -- --output work/compare --frames 0:240 --width 2880 --samples 32
   node film/three-and-26.cjs work/compare [--review]
   node film/three-and-26.cjs work/compare --combined-reel

   For Workshop, use the resulting comparison as gallery/three-and-26.webp
   and the six-rotor reel as gallery/six-rotors.webp. Keep the two original
   three-design reels and the individual animations intact. */
'use strict';
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict');
const {chromium}=require('playwright'),{execFileSync}=require('node:child_process');
const root=path.resolve(process.argv[2]||'work/compare'),file=s=>path.join(root,s);
const ff=(args)=>execFileSync(process.env.FFMPEG||'ffmpeg',['-hide_banner','-loglevel','error','-y',...args],{windowsHide:true,stdio:'inherit'});
const hd='1920:1080',fps=30,frames=240;
// A lower resolution copy for Workshop. Retain all the moving frames
// in the MP4. WebP stores frame durations only in whole milliseconds.
function webp(pathToVideo,output,width,quality,rate){
 ff(['-i',pathToVideo,'-an','-vf','fps='+rate+',scale='+width+':'+(width*9/16)+':flags=lanczos',
  '-c:v','libwebp_anim','-compression_level','5','-quality',String(quality),'-pix_fmt','yuv420p','-loop','0',output]);
 const bytes=fs.readFileSync(output);
 assert.equal(bytes.toString('ascii',8,12),'WEBP');assert.equal(bytes.readUInt32LE(4)+8,bytes.length);
 let count=0,time=0;
 for(let i=12;i<bytes.length;){
  const kind=bytes.toString('ascii',i,i+4),size=bytes.readUInt32LE(i+4);
  if(kind==='ANIM')assert.equal(bytes.readUInt16LE(i+12),0);
  if(kind==='ANMF'){time+=bytes.readUIntLE(i+20,3);count++}
  i+=8+size+size%2;
 }
 console.log(output,width,quality,bytes.length,'bytes',time,'ms',count,'frames');
 assert.equal(count,rate*8);assert(Math.abs(time-8000)<=1);
}
const launch={headless:true,args:['--disable-sync','--disable-background-networking']};
if(process.env.WINDCRAFT_BROWSER)launch.executablePath=process.env.WINDCRAFT_BROWSER;
async function art(){
 const browser=await chromium.launch(launch);
 try{
  const p=await browser.newPage({offline:true,serviceWorkers:'block',viewport:{width:1920,height:1080}});
  const errors=[];p.on('pageerror',e=>{errors.push(e.message)});
  await p.setContent('<!doctype html><meta charset="utf-8"><canvas width="1920" height="1080"></canvas>');
  await p.addScriptTag({path:path.join(__dirname,'three-and-26-scene.js')});
  assert.deepEqual(errors,[]);
  for(const key of ['sky','captions']){
   const b=await p.evaluate(k=>window.landscapeLayer(k).toDataURL('image/png').split(',')[1],key);
   fs.writeFileSync(file(key+'.png'),Buffer.from(b,'base64'));
  }
 }finally{await browser.close()}
}
const frame=i=>file('rotors-'+String(i).padStart(4,'0')+'.png');
function composite(id){
 const preview=Number.isInteger(id),b=fs.readFileSync(frame(preview?id:0));
 const [w,h]=[b.readUInt32BE(16),b.readUInt32BE(20)];
 const f='[0]scale='+w+':'+h+':flags=bicubic,setsar=1,format=rgba[bg];'+
         '[bg][1]overlay=0:0:format=rgb,scale='+hd+':flags=lanczos[scene];'+
         '[scene][2]overlay=0:0:format=rgb,setsar=1';
 const args=['-loop','1','-framerate',String(fps),'-i',file('sky.png'),'-framerate',String(fps),'-i',preview?frame(id):file('rotors-%04d.png'),
  '-framerate',String(fps),'-i',file('captions.png'),'-filter_complex',f,'-an'];
 if(preview){
  ff([...args,'-frames:v','1',file('poster-'+id+'.png')]);
  ff(['-i',file('poster-'+id+'.png'),'-vf','scale=1088:612:flags=lanczos','-frames:v','1',file('proof-'+id+'.png')]);
 }else{
  ff([...args,'-frames:v',String(frames),'-c:v','libx264','-preset','medium','-crf','15','-threads','8','-pix_fmt','yuv420p','-g','60','-movflags','+faststart',file('three-and-26.mp4')]);
 }
}
(async()=>{
 if(process.argv.includes('--combined-reel')){
  fs.mkdirSync(root,{recursive:true});
  const gallery=path.join(__dirname,'..','gallery');
  // Keep the 80 frames and five seconds per design. Workshop has space
  // for 20 files, including the plugin. FFmpeg needs the webp_anim decoder.
  ff(['-i',path.join(gallery,'rings-loops-hive.webp'),'-i',path.join(gallery,'web-lace-fan.webp'),
    '-filter_complex','[0][1]concat=n=2:v=1:a=0,fps=16,scale=832:624:flags=lanczos,format=yuv420p',
    '-threads','4','-frames:v','480','-an','-c:v','libwebp_anim','-compression_level','5','-quality','70','-loop','0',file('six-rotors.webp')]);
  assert(fs.statSync(file('six-rotors.webp')).size<10000000);
  return;
 }
 if(!process.argv.includes('--webp-only')){
  await art();
  for(const id of [0,46,158])if(fs.existsSync(frame(id)))composite(id);
  if(process.argv.includes('--review'))return;
  for(let i=0;i<frames;i++)assert(fs.existsSync(frame(i)),frame(i));
  composite();
 }
 console.log('MP4',fs.statSync(file('three-and-26.mp4')).size);
 if(!process.argv.includes('--mp4-only')){
  const width=Number(process.env.WEB_WIDTH||1152),q=Number(process.env.WEB_QUALITY||79),rate=Number(process.env.WEB_FPS||30);
  webp(file('three-and-26.mp4'),file('comparison-'+width+'-'+q+'-'+rate+'.webp'),width,q,rate);
 }
})().catch(err=>{console.error(err);process.exitCode=1});
