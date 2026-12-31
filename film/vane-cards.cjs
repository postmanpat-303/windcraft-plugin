// Render a three-card plate from the original preview files exported by WindCraft.
const fs=require('node:fs'),path=require('node:path');
const {chromium}=require('playwright');
const root=path.resolve(__dirname,'..');
const picks=[['Acid Smiley','WV1-SMILEY','mrgreen','#FFE400'],['Shamrock','WV1-SHAMROCK','mrgreen','#6BDB9F'],['Shield WIND','WV1-SHIELD-CORAL-WIND','Create your own','#FFA992']];
const cards=picks.map(([name,code,maker,accent])=>{
 const photo=path.join(root,'examples','vanes',code,'WindCraft - '+name+'.png');
 const img=fs.readFileSync(photo).toString('base64');
 return '<section><img alt="'+name+'" src="data:image/png;base64,'+img+'"><div><h2>'+name+'</h2><p style="color:'+accent+'">'+maker+'</p><code>'+code+'</code></div></section>';
}).join('');
const html='<!doctype html><meta charset="UTF-8"><style>'+
'*{margin:0;box-sizing:border-box}main{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:22px;width:1536px;padding:24px;background:#E6EEE9;font-family:"Segoe UI",sans-serif}section{border-radius:24px;overflow:hidden;background:#0E3336;color:#fff}img{width:100%;display:block;aspect-ratio:1.16;object-fit:cover}section>div{padding:21px 26px 26px}h2{font-size:48px;line-height:1.15;letter-spacing:-.7px}p{font-size:32px;font-weight:600;line-height:1.4;margin-bottom:16px}code{display:block;color:#E4F6F4;font:600 30px Consolas,monospace;letter-spacing:.1px;border-top:2px solid #386063;padding-top:16px;white-space:nowrap}'+
'</style><main>'+cards+'</main>';
(async()=>{
 const browser=await chromium.launch({channel:'msedge',headless:true,args:['--disable-background-networking','--disable-sync']});
 try{
  const pg=await browser.newPage({viewport:{width:1536,height:800}});
  await pg.route(/^https?:/,r=>r.abort());await pg.setContent(html);
  const info=await pg.evaluate(async()=>{await Promise.all([...document.images].map(img=>img.decode()));await document.fonts.ready;return {width:document.body.scrollWidth,height:document.querySelector('main').offsetHeight,overflow:[...document.querySelectorAll('h2,p,code')].filter(el=>el.clientWidth+1<el.scrollWidth).map(el=>el.innerText)}});
  console.log(info);if(info.width!==1536||info.overflow.length)throw Error('Vane caption overflow');
  await pg.locator('main').screenshot({path:path.join(root,'gallery','community-vanes.png')});
 }finally{await browser.close()}
})().catch(err=>{console.error(err);process.exitCode=1});
