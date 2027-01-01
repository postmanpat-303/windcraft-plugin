// From the repository root, set NODE_PATH to lab/node_modules, then run node film/credit-cards.cjs.
// Builds the linked reference page, illustrated pairs and individual Workshop cards.
// Set CREDIT_PREVIEW to place the HTML and size checks in a separate review folder.
const fs=require('node:fs'),path=require('node:path');
const assert=require('node:assert/strict');
const {chromium}=require('playwright');
const art=require('./reference-art.cjs');
const gallery=path.resolve(__dirname,'../gallery');
const preview=process.env.CREDIT_PREVIEW;
const output=preview?path.resolve(preview):path.resolve(__dirname,'../dist');
const mw='https://makerworld.com/en/models/';
const makers=[
 ['BD','BamBam Design','Sunflower Windmill','Two rows of open petals','sunflower','#FFC85E','#382516',mw+'425419-sunflower-windmill-customizable-system'],
 ['HM','HenryTheMaker','9-blade fan blades','A fan for a miniature motor','fan','#FFAD8C','#452436',mw+'627135-9-blade-fan-blades'],
 ['L','LCC','Toroidal Garden Spinner','A spinner that can hang from a beam','suspended','#9DDFC3','#0E4740',mw+'531413-toroidal-garden-spinner-with-bearings-mountable'],
 ['BP','Brent Peterson','Toroidal Propeller Lab','Customisable rings in OpenSCAD','rings','#A5D8F3','#1C3851',mw+'1033053-toroidal-propeller-lab-customizable-rings']
];
const articles=[
 ['NASA Glenn','Tom Benson & team','Shape Effects on Drag','Equal frontal areas','shapes','#83E2CD','#103F40','https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/shape-effects-on-drag/'],
 ['NASA Lewis','James H. Dittmar','F7–A7 wind tunnel study','Two eight-blade propellers','rig','#A3C8FF','#173757','https://ntrs.nasa.gov/citations/19870018963'],
 ['MIT Lincoln Lab','Tom Sebastian & team','Toroidal Propeller','Loop rotors on a drone','drone','#FFD88A','#503724','https://www.ll.mit.edu/partner-us/available-technologies/toroidal-propeller-0'],
 ['Boston University','K. Brecher & Y.-B. Lin','Project LITE','Overlapping radial grids','radial','#FFB8BA','#522F4B','https://www.bu.edu/lite/lite1/moire/index.html']
];
const escape=s=>s.replaceAll('&','&amp;');
function card([tag,who,what,detail,img,accent,dark,href],lab){
 const heading='<h2>'+escape(who)+'</h2>';
 return '<a class="card" target="_blank" rel="noopener noreferrer" href="'+href+'"><div class="topline">'+
 (lab?'<small':'<b aria-hidden="true"')+' style="background:'+accent+';color:'+dark+'">'+tag+(lab?'</small>':'</b>'+heading)+
 '<span aria-hidden="true" class="arrow">↗</span></div><div class="visual">'+art[img]()+'<div>'+(lab?heading:'')+'<h3>'+what+'</h3><p>'+detail+'</p></div></div></a>';
}
// The illustrated page and the GitHub guide share the maker's words.
const guide=fs.readFileSync(path.resolve(__dirname,'../CREDITS.md'),'utf8').replace(/\r/g,'');
const credit=guide.match(/^## (A thank-you to Codex[^\n]+)\n\n\[!\[([^\]]+)\]\(gallery\/credit-codex\.png\)\]\(src\/\)\n\n([\s\S]+?)\n\n\*AI illustration/m);
assert(credit,'Missing illustrated Codex credit');
const safe=s=>escape(s).replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;');
const words=credit[3].split('\n\n').map(p=>'<p>'+safe(p).replace(/\*\*(.+?)\*\*/g,'<strong>$1</strong>').replace(/^\*(.+)\*$/,'<em>$1</em>')+'</p>').join('');
const origin=guide.match(/^## (BamBam Design: where WindCraft started)\n\n([\s\S]+?)\n\n\[\*\*Open all eight project cards/m);
assert(origin,'Missing BamBam acknowledgements');
const inline=s=>safe(s).replace(/\[([^\]]+)\]\((https:\/\/[^)\s]+)\)/g,'<a href="$2">$1</a>').replace(/\*\*(.+?)\*\*/g,'<strong>$1</strong>');
const originWords=origin[2].split('\n\n').map(block=>block.startsWith('- ')?'<ul class="origin-list">'+block.split('\n').map(line=>'<li>'+inline(line.slice(2))+'</li>').join('')+'</ul>':'<p>'+inline(block)+'</p>').join('');
const project='https://github.com/postmanpat-303/windcraft-plugin';
const intro='<section class="intro online" aria-labelledby="codex"><header><h1 id="codex">'+safe(credit[1])+'</h1></header>'+
 '<div class="note"><a class="comic" href="'+project+'/tree/main/src"><img src="credit-codex.png" width="1961" height="802" alt="'+safe(credit[2])+'"><span>See the WindCraft code ↗</span></a>'+
 '<div class="letter">'+words+'</div></div>'+
 '<header class="lab"><h1 id="bambam">'+safe(origin[1])+'</h1></header><div class="note maker-origin"><div class="letter">'+originWords+'</div></div></section>';
const ending=guide.trim().match(/With a nod to \*The Matrix\* \(1999\)\n\n\*\*([^*]+)\*\*$/);
assert(ending,'Credit page needs the closing line from the guide');
const closing='<div class="lastword online"><p>With a nod to <cite>The Matrix</cite> (1999)</p><strong>'+safe(ending[1])+'</strong></div>';
const css=[
 '.lastword{margin:32px auto 10px;padding:27px 12px 0;border-top:1px solid #c5d5cd;text-align:center}.lastword strong{display:block;font-size:clamp(21px,2.4vw,27px);line-height:1.35;font-weight:650;text-wrap:balance;letter-spacing:-.02em;color:#113e39}.lastword p{font-size:16px;line-height:1.5;margin-bottom:8px;color:#425a57}',
 '.intro{margin-bottom:34px}.note{display:grid;grid-template-columns:1.35fr 1fr;align-items:center;gap:26px;padding:22px;border-radius:22px;background:#fffefa;border:1px solid #d6e0d9}.intro a{color:#145c50;font-weight:650;text-underline-offset:3px}.comic{display:block;min-width:0;border-radius:14px}.comic img{display:block;width:100%;height:auto;border-radius:14px}.comic span{display:inline-block;margin-top:12px;text-decoration:underline}.intro a:focus-visible{outline:3px solid #39796f;outline-offset:3px}.intro a:hover{color:#944616}.intro p{font-size:clamp(16px,1.45vw,18px);line-height:1.48;color:#254d47}.letter p+p{margin-top:12px}.letter strong{color:#123d38}.recognition{margin:18px 4px 0}.maker-origin{display:block}.origin-list{padding-left:1.35em;margin:15px 0;color:#254d47;font-size:clamp(16px,1.45vw,18px);line-height:1.48}.origin-list li+li{margin-top:7px}.maker-origin .letter>p:last-child{margin-top:16px}.board .intro{display:none}@media(max-width:1020px){.note{grid-template-columns:1fr;gap:15px}}@media(max-width:500px){.note{padding:14px;border-radius:17px}.intro .comic img{border-radius:10px}.intro{margin-bottom:24px}}',
 '*{margin:0;box-sizing:border-box}body{background:#edf1eb;color:#113e39;font-family:"Segoe UI",sans-serif}main{max-width:1180px;padding:34px 32px 28px;margin:auto}header{display:flex;align-items:center;justify-content:space-between;margin-bottom:18px;gap:12px}header.lab{margin-top:36px}header h1{font-size:clamp(28px,3vw,38px);line-height:1.13;font-weight:750;letter-spacing:-.9px}header p{font-size:19px;font-weight:600;letter-spacing:0;color:#40615d}',
 '.grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:16px}.card{border-radius:22px;background:#fffefa;border:1px solid #d6e0d9;padding:20px;min-width:0;color:inherit;text-decoration:none}.card:hover,.card:focus-visible{outline:3px solid #39796f;outline-offset:1px}.card:hover h3{text-decoration:underline;text-underline-offset:4px}.arrow{margin-left:auto;font-size:23px;color:#367263}.topline,.visual{display:flex;align-items:center;gap:15px}.visual{margin-top:15px;gap:18px}.art{display:block;width:40%;height:auto;border-radius:14px;flex-shrink:0}b{font:800 19px "Segoe UI",sans-serif;height:42px;width:42px;display:grid;place-items:center;border-radius:50%;flex:none}',
 'h2{font-size:26px;font-weight:720;letter-spacing:-.65px;line-height:1.12}h3{font-size:22px;font-weight:700;letter-spacing:-.4px;line-height:1.16}p{font-size:19px;color:#425a57;line-height:1.26}h3+p{margin-top:7px}small{padding:5px 13px;font-size:18px;line-height:1.22;border-radius:9px;font-weight:750}#science .art{width:32%}#science h2{font-size:24px}#science h3{margin-top:6px;font-size:20px;color:#185751}#science p{margin-top:5px;font-size:18px}footer{margin-top:20px;font-size:16px;color:#425a57;line-height:1.4}footer a{color:#145c50;font-weight:600}.only-board{display:none}',
 '@media(max-width:900px){main{padding:24px 20px;max-width:675px}.grid{grid-template-columns:1fr}header{display:block}header p{margin-top:9px}.art{max-width:220px}#science .art{max-width:145px}}',
 '@media(max-width:500px){main{padding:20px 12px}.card{padding:15px;border-radius:17px}.grid{gap:12px}.topline,.visual{gap:10px}.art{border-radius:9px}h2{font-size:20px}h3{font-size:17px;overflow-wrap:anywhere}p,header p{font-size:15px}#science h2{font-size:17px}#science h3{font-size:16px}#science p{font-size:15px}b{font-size:16px;width:36px;height:36px}small{font-size:15px}.arrow{font-size:19px}footer{font-size:14px}}',
 '.board main{width:1560px;max-width:none;padding:48px 46px 32px}.board header{margin-bottom:26px}.board header.lab{margin-top:50px}.board header h1{font-size:51px;letter-spacing:-1.6px}.board header p{font-size:29px;font-weight:600}.board .grid{gap:22px}.board .card{border-radius:29px;border:2px solid #d6e0d9;padding:27px 30px 32px}.board .topline{gap:24px}.board .visual{margin-top:22px;gap:25px}.board .art{border-radius:19px;width:240px}.board b{font-size:30px;width:62px;height:62px}.board h2{font-size:42px;letter-spacing:-1px}.board h3{font-size:34px;letter-spacing:-.8px}.board .card p{font-size:30px}.board h3+p{margin-top:10px}.board small{padding:7px 20px;font-size:28px;border-radius:12px}.board #science .visual{margin-top:18px}.board #science .art{width:182px}.board #science h2{font-size:36px}.board #science h3{margin-top:8px;font-size:31px;color:#185751}.board #science p{margin-top:6px;font-size:29px}.board footer{margin-top:26px;font-size:27px}.board .arrow,.board .online{display:none}.board .only-board{display:block}'
].join('\n');
const html='<!doctype html><html lang="en"><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width, initial-scale=1"><meta name="referrer" content="no-referrer"><meta http-equiv="Content-Security-Policy" content="default-src \'none\'; img-src \'self\'; style-src \'unsafe-inline\'; base-uri \'none\'"><title>WindCraft · Inspiration and credits</title><style>'+css+'</style></head>'+
 '<body><main>'+intro+'<header><h1>Thank you to the makers</h1><p class="only-board">Original projects on MakerWorld</p><p class="online">Select a card to see the original work.</p></header>'+
 '<div class="grid" id="makers">'+makers.map(x=>card(x,false)).join('')+'</div>'+
 '<header class="lab"><h1>The science behind the spin</h1><p>Wind, motion and optical illusions</p></header>'+
 '<div class="grid" id="science">'+articles.map(x=>card(x,true)).join('')+'</div>'+
 '<footer>The eight WindCraft cards illustrate the original projects and experiments.<span class="online"> The Codex comic is an AI illustration. See the <a href="https://github.com/postmanpat-303/windcraft-plugin/blob/main/CREDITS.md">full credits and research notes</a>.</span></footer>'+closing+'</main></body></html>';
// Keep paired illustrations for existing guides. Workshop needs one file
// per target so either picture in a row can be selected independently.
const creditNames={
 sunflower:'bambam',fan:'henry',suspended:'lcc',rings:'peterson',
 shapes:'nasa-glenn',rig:'nasa-lewis',drone:'mit',radial:'lite'
};
const pairs=[
 ['makers',makers.slice(0,2)],['loops',makers.slice(2)],
 ['wind',articles.slice(0,2)],['optics',articles.slice(2)]
];
const spread={width:980,height:490};
function panel(entry){
 const [tag,who,what,,img,accent,dark]=entry;
 const lab=articles.includes(entry);
 return `<figure>
  ${lab?`<header style="background:${accent};color:${dark}">${tag}</header>`:''}
  ${art[img]()}
  <figcaption><strong>${escape(who)}</strong><span>${escape(what)}</span></figcaption>
 </figure>`;
}
const pairStyle=`
 *{margin:0;box-sizing:border-box}
 main{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));padding:16px;gap:18px;
      font:600 40px/46px "Segoe UI",sans-serif;letter-spacing:-1px;text-align:center;
      background:#e6eee9;color:#103936}
 figure{border-radius:18px;overflow:hidden;background:#fffefa;box-shadow:0 2px 6px #113f3814}
 svg{width:100%;display:block}
 header+svg{height:286px}
 header{font-size:41px;font-weight:700;line-height:59px}
 figcaption{height:113px;display:grid;align-content:center;row-gap:2px;white-space:nowrap;padding:0 11px 5px}
 strong{font-size:52px;font-weight:700;line-height:56px;letter-spacing:-1.35px}
 header~figcaption strong{font-size:43px;letter-spacing:-1px}
 span{color:#285653}`;
async function renderPairs(browser,errors){
 const page=await browser.newPage({viewport:spread,deviceScaleFactor:2,offline:true});
 page.on('pageerror',e=>errors.push(String(e)));
 await page.route(/^https?:/,r=>r.abort());
 const files=[];
 for(const [id,entries] of pairs){
  await page.setContent('<!doctype html><meta charset="UTF-8"><style>'+pairStyle+'</style><main>'+entries.map(panel).join('')+'</main>');
  const info=await page.evaluate(async()=>{
   await document.fonts.ready;
   // Extend just the backdrop of each square research diagram to the edges
   // of the frame. The shapes and their dimensions stay unchanged.
   for(const svg of document.querySelectorAll('header+svg')){
    const box=svg.viewBox.baseVal;
    const width=box.height*svg.clientWidth/svg.clientHeight;
    box.x=(box.width-width)/2;box.width=width;
    const bg=svg.querySelector(':scope > rect');
    bg.setAttribute('x',box.x);bg.setAttribute('width',width);
   }
   const overflow=[...document.querySelectorAll('figure,header,figcaption,strong,span')]
    .filter(el=>el.clientWidth<el.scrollWidth||(el.matches('figure,header,figcaption')&&el.clientHeight<el.scrollHeight))
    .map(el=>[el.innerText,el.clientWidth,el.scrollWidth,el.clientHeight,el.scrollHeight]);
   const {width,height}=document.querySelector('main').getBoundingClientRect();
   return {width,height,overflow,
    art:[...document.querySelectorAll('svg[aria-label]')].map(el=>el.getBoundingClientRect().height)};
  });
  assert.deepEqual(info.overflow,[]);assert.equal(info.width,spread.width);assert.equal(info.height,spread.height);
  assert.equal(info.art.length,2);assert(info.art.every(h=>h>=285));
  const filename=path.join(gallery,'credits-'+id+'.png');
  files.push(await page.screenshot({path:filename}));
  // The arrow is part of the small individual cards only. Render the
  // original vector artwork and text at double resolution for sharp type.
  await page.addStyleTag({content:`
    figure{position:relative}
    figure::after{content:"↗";position:absolute;top:12px;right:12px;
      width:42px;height:42px;font:700 29px/41px "Segoe UI Symbol",sans-serif;
      text-align:center;letter-spacing:0;border-radius:50%;background:#fffefa;
      border:1px solid #153f3920;color:#145c50;box-shadow:0 2px 6px #143f391a}
    figure:has(header)::after{top:72px}
  `});
  for(const [i,entry] of entries.entries()){
   const key=creditNames[entry[4]];
   assert(key);
   const file=path.join(gallery,'credit-'+key+'.png');
   await page.locator('figure').nth(i).screenshot({path:file});
  }
  console.log(filename,info.art,'CSS px of artwork at 980 px wide.');
 }
 await page.close();
 if(!preview)return;
 // Review the actual raster files downscaled by the browser, including on mobile.
 const review=await browser.newPage({offline:true});
 review.on('pageerror',e=>errors.push(String(e)));
 await review.setContent('<!doctype html><style>*{margin:0}img{display:block;width:100%;max-height:512px;object-fit:contain}</style>'+
  files.map(png=>'<img src="data:image/png;base64,'+png.toString('base64')+'">').join(''));
 await review.evaluate(()=>Promise.all([...document.images].map(img=>img.decode())));
 for(const width of [980,748,350]){
  await review.setViewportSize({width,height:width/2});
  const sizes=await review.evaluate(()=>[...document.images].map(img=>[img.width,img.height]));
  assert.deepEqual(sizes,files.map(()=>[width,width/2]));
  await review.screenshot({path:path.join(output,'pairs-'+width+'.png'),fullPage:true});
 }
 await review.close();
}
(async()=>{
 const browser=await chromium.launch({channel:'msedge',headless:true,args:['--disable-background-networking','--disable-sync']});
 try{
  fs.mkdirSync(output,{recursive:true});
  const pg=await browser.newPage({viewport:{width:1560,height:940},offline:true});
  const errors=[];pg.on('pageerror',e=>errors.push(String(e)));
  fs.copyFileSync(path.join(gallery,'credit-codex.png'),path.join(output,'credit-codex.png'));
  const file=path.join(output,'WindCraft Credits.html');
  fs.writeFileSync(file,html);
  await pg.route(/^https?:/,r=>r.abort());
  await pg.goto(require('node:url').pathToFileURL(file).href);
  await pg.locator('.comic img').evaluateAll(images=>Promise.all(images.map(img=>img.decode())));
  assert.equal(await pg.locator('h1').first().textContent(),credit[1]);
  assert.equal(await pg.locator('main > :last-child strong').textContent(),ending[1]);
  assert.deepEqual(await pg.locator('.comic').evaluateAll(links=>links.map(a=>a.href)),[project+'/tree/main/src']);
  assert.equal(await pg.locator('#bambam').textContent(),origin[1]);
  assert.equal(await pg.locator('.origin-list li').count(),4);
  assert.equal(await pg.locator('img[src*="shoulders-of-giants"]').count(),0);
  assert(await pg.locator('.maker-origin a').evaluateAll(links=>links.some(a=>a.href===makers[0].at(-1))));
  const links=await pg.locator('.card').evaluateAll(cards=>cards.map(c=>c.href));
  const sources=guide;
  assert.equal(links.length,8);assert.equal(new Set(links).size,8);
  assert(links.every(link=>sources.includes(link)));
  for(const w of [1560,1200,901,740,390,320]){
   await pg.setViewportSize({width:w,height:985});
   await pg.evaluate(isBoard=>{document.body.classList.toggle('board',isBoard)},w===1560);
   const info=await pg.evaluate(async()=>{
    await document.fonts.ready;
    return {width:document.body.scrollWidth,height:document.body.scrollHeight,overflow:[...document.querySelectorAll('h2,h3,p,.topline,.visual')].filter(el=>el.clientWidth+1<el.scrollWidth).map(el=>el.innerText),figures:document.querySelectorAll('a.card svg[aria-label]').length};
   });
   assert.equal(info.width,w);assert.equal(info.figures,8);assert.deepEqual(info.overflow,[]);
   if(preview&&[1200,390].includes(w))await pg.screenshot({path:path.join(output,'credits-'+w+'.png'),fullPage:true});
   console.log(w,info.height,'All eight original project links and captions fit.');
  }
  await pg.close();
  await renderPairs(browser,errors);
  assert.deepEqual(errors,[]);
 }finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
