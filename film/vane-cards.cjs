// Build the 2 × 2 community board from the actual Workshop preview files.
const fs=require('node:fs'),path=require('node:path');
const {chromium}=require('playwright');
const root=path.resolve(__dirname,'..');
const viewport={width:1536,height:1280};
// Keep the two yellow vanes on opposite corners of the board.
const picks=[
  ['Acid Smiley','WV1-SMILEY','by mrgreen','#FFDF00'],
  ['Shamrock','WV1-SHAMROCK','by mrgreen','#159657'],
  ['Shield WIND','WV1-SHIELD-CORAL-WIND','Create your own','#EF5849'],
  ['Fart Tail','WV1-FART','by mrgreen','#FFDF00']
];
const cards=picks.map(([name,code,maker,accent])=>{
  const photo=path.join(root,'examples','vanes',code,'WindCraft - '+name+'.png');
  const img=fs.readFileSync(photo).toString('base64');
  return `<section style="--accent:${accent}">
    <img hidden alt="${name}" src="data:image/png;base64,${img}">
    <canvas role="img" aria-label="${name}"></canvas>
    <div><header><h2>${name}</h2><p>${maker}</p></header><code>${code}</code></div>
  </section>`;
}).join('');
const html=`<!doctype html><meta charset="UTF-8"><style>
  *{margin:0;box-sizing:border-box}
  main{display:grid;grid-template:repeat(2,minmax(0,1fr))/repeat(2,minmax(0,1fr));gap:24px;
       width:${viewport.width}px;height:${viewport.height}px;padding:32px;
       background:#E6EEE9;color:#103936;font-family:"Segoe UI",sans-serif}
  section{display:grid;grid-template-rows:minmax(0,1fr) 160px;overflow:hidden;border-radius:26px;
          background:#FFFEFA;box-shadow:0 2px 6px #113F3814}
  canvas{display:block;width:100%;height:100%;min-width:0;min-height:0}
  section>div{padding:12px 30px}
  header{display:flex;align-items:baseline;justify-content:space-between;gap:12px;
         white-space:nowrap;border-bottom:2px solid #DCE7E1;padding-bottom:12px}
  h2{font-size:50px;line-height:64px;letter-spacing:-1px;padding-right:6px}
  p{color:#40615D;font-size:30px;font-weight:600}
  code{display:flex;align-items:center;gap:16px;margin-top:12px;white-space:nowrap;
       font:600 36px/42px Consolas,monospace;color:#1B5049}
  code::before{content:"";flex:none;width:24px;height:24px;background:var(--accent);
               border-radius:50%;box-shadow:inset 0 0 0 2px #112F3024}
</style><main>${cards}</main>`;

async function renderBoard(){
  await document.fonts.ready;
  for(const img of document.images){
    await img.decode();
    const canvas=img.nextElementSibling;
    const w=canvas.width=canvas.clientWidth,h=canvas.height=canvas.clientHeight;
    const ctx=canvas.getContext('2d');
    ctx.imageSmoothingQuality='high';
    // The exported previews have a vertical gradient. Extend the empty edge
    // across the stage, keeping the artwork square and its shadow intact.
    function draw(size){
      const y=Math.round((h-size)/2);
      ctx.drawImage(img,0,0,1,img.naturalHeight,0,y,w,size);
      ctx.drawImage(img,Math.round((w-size)/2),y,size,size);
    }
    draw(Math.round(h*1.16));
    // Fit taller profiles in full if either edge would lose its breathing room.
    const emptyRow=y=>{
      const row=new Uint32Array(ctx.getImageData(0,y,w,1).data.buffer);
      return row.every(pixel=>pixel===row[0]);
    };
    if(!emptyRow(20)||!emptyRow(h-21))draw(h);
  }
  const overflow=[...document.querySelectorAll('section,header,h2,p,code')]
    .filter(el=>el.clientWidth+1<el.scrollWidth||el.clientHeight+1<el.scrollHeight)
    .map(el=>[el.innerText,el.clientWidth,el.scrollWidth,el.clientHeight,el.scrollHeight]);
  return {width:document.body.scrollWidth,height:document.body.scrollHeight,overflow};
}
(async()=>{
  const browser=await chromium.launch({channel:'msedge',headless:true,args:['--disable-background-networking','--disable-sync']});
  try{
    const pg=await browser.newPage({viewport});
    await pg.route(/^https?:/,r=>r.abort());
    await pg.setContent(html);
    const info=await pg.evaluate(renderBoard);
    console.log(info);
    if(info.width!==viewport.width||info.height!==viewport.height||info.overflow.length)
      throw Error('Unexpected vane board dimensions or caption overflow');
    await pg.locator('main').screenshot({path:path.join(root,'gallery','community-vanes.png')});
  }finally{await browser.close()}
})().catch(err=>{console.error(err);process.exitCode=1});
