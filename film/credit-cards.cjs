// Render the two rows of original WindCraft examples and hand-drawn research diagrams.
// From the repository root, set NODE_PATH to lab/node_modules, then run node film/credit-cards.cjs.
const fs=require('node:fs'),path=require('node:path');
const {chromium}=require('playwright');
const gallery=path.resolve(__dirname,'../gallery');
const makers=[
 ['BD','BamBam Design','Sunflower windmills','Interchangeable rotors','sun-garden','#FFC85E','#382516'],
 ['HM','HenryTheMaker','Nine-blade fan','Blade count in Fan duet','fan-duet','#FFAD8C','#452436'],
 ['L','LCC','Garden spinner','Bearings and pole fit','sea-glass','#9DDFC3','#0E4740'],
 ['BP','Brent Peterson','Toroidal Propeller Lab','Ring shape and blade pitch','loop-dance','#A5D8F3','#1C3851']
];
const articles=[
 ['NASA Glenn','Tom Benson','Wind speed and drag','2× the speed, 4× the drag*','drag','#83E2CD','#103F40'],
 ['NASA Lewis','James H. Dittmar','Rotor spacing','How two propellers interact','gap','#A3C8FF','#173757'],
 ['MIT Lincoln Lab','Tom Sebastian & team','Toroidal propellers','How blades form closed loops','loop','#FFD88A','#503724'],
 ['Boston University','K. Brecher & Y.-B. Lin','Project LITE','Moving patterns in the gaps','moire','#FFB8BA','#522F4B']
];
function diagram(key,fg,bg){
 const arrow=(x,y,n)=>'<path d="M'+x+' '+y+'h'+n+'m-12 -10l12 10l-12 10" stroke="'+fg+'" stroke-width="6" fill="none" stroke-linecap="round" stroke-linejoin="round"/>';
 const pair=(x,r)=>'<g transform="translate('+x+' 107) rotate('+r+')"><ellipse rx="15" ry="80" fill="'+fg+'" opacity=".22"/><ellipse rx="15" ry="80" stroke="'+fg+'" stroke-width="4" fill="none"/><circle r="10" fill="#FFF6DD"/></g>';
 const rays=(n,angle,color)=>Array.from({length:n},(_,i)=>'<path d="M0 -16L-8 -82Q0 -88 8 -82Z" fill="'+color+'" transform="rotate('+(i*360/n+angle)+')"/>').join('');
 let fig='';
 if(key==='drag')fig=arrow(30,52,48)+arrow(30,119,96)+'<g fill="#FFDA81"><rect x="30" y="71" width="36" height="13" rx="6"/><rect x="30" y="138" width="144" height="13" rx="6"/></g><text x="145" y="63">1×</text><text x="148" y="126">2×</text>';
 if(key==='gap')fig='<path d="M34 107H178" stroke="#90ABCF" stroke-width="9"/>'+pair(60,12)+pair(148,12)+'<path d="M84 56H132M84 46V66M132 46V66" stroke="#FFDA81" stroke-width="6"/>'+arrow(78,168,39);
 if(key==='loop')fig='<g transform="translate(107,107)">'+Array.from({length:3},(_,i)=>'<path transform="rotate('+(i*120)+')" d="M-9 -6C-85 -50 12 -111 47 -64C65 -30 20 -14 9 0" fill="none" stroke="'+fg+'" stroke-width="13" stroke-linecap="round"/>').join('')+'<circle r="20" fill="#FFF6D6"/><circle r="8" fill="'+bg+'"/></g>';
 if(key==='moire')fig='<g transform="translate(107,107)">'+rays(14,15,fg)+'<g opacity=".84">'+rays(12,4,'#FFFFDD')+'</g><circle r="13" fill="#FFCC6C"/></g>';
 return '<svg viewBox="0 0 214 214" xmlns="http://www.w3.org/2000/svg" style="background:'+bg+'"><g fill="white" font-size="26" font-weight="600" font-family="Segoe UI">'+fig+'</g></svg>';
}
function maker([tag,who,what,detail,img,accent,dark]){
 const url="data:image/jpeg;base64,"+fs.readFileSync(path.join(gallery,img+'-card.jpg')).toString('base64');
 return '<section><div class="topline"><b style="background:'+accent+';color:'+dark+'">'+tag+'</b><h2>'+who+'</h2></div><div class="visual"><img src="'+url+'"><div><h3>'+what+'</h3><p>'+detail+'</p></div></div></section>';
}
function article([org,who,what,detail,key,accent,dark]){
 return '<section><div class="topline"><small style="color:'+dark+';background:'+accent+'">'+org+'</small></div><div class="visual">'+diagram(key,accent,dark)+'<div><h2>'+who+'</h2><h3>'+what+'</h3><p>'+detail+'</p></div></div></section>';
}
const html='<!doctype html><meta charset="UTF-8"><style>'+
'*{margin:0;box-sizing:border-box}body{background:#edf1eb;color:#113e39;font-family:"Segoe UI",sans-serif}main{width:1560px;padding:48px 46px 32px}header{display:flex;align-items:center;justify-content:space-between;margin-bottom:26px}header.lab{margin-top:50px}header h1{font-size:51px;line-height:1.13;font-weight:750;letter-spacing:-1.6px}header p{font-size:29px;font-weight:600;letter-spacing:0;color:#40615d} .grid{display:grid;grid-template-columns:repeat(2,1fr);gap:22px}section{border-radius:29px;background:#fffefa;border:2px solid #d6e0d9;padding:27px 30px 32px;min-width:0} .topline,.visual{display:flex;align-items:center;gap:24px}.visual{margin-top:22px;gap:27px}img,svg{border-radius:19px;width:232px;height:176px;object-fit:cover;flex-shrink:0}b{font:800 30px "Segoe UI";height:62px;width:62px;display:grid;place-items:center;border-radius:50%}h2{font-size:42px;font-weight:720;letter-spacing:-1px;line-height:1.12}h3{font-size:35px;font-weight:700;letter-spacing:-.7px;line-height:1.16}p{font-size:32px;color:#425a57;line-height:1.24}h3+p{margin-top:10px}small{padding:7px 20px;font-size:28px;line-height:1.22;border-radius:12px;font-weight:750}#science .visual{margin-top:18px}#science svg{width:182px;height:182px}#science h2{font-size:37px}#science h3{margin-top:8px;font-size:31px;color:#185751}#science p{margin-top:6px;font-size:30px}footer{margin-top:26px;color:#3a5953;font-size:28px;font-weight:500}</style>'+
'<main><header><h1>Thank you to the makers</h1><p>Thumbnails show our WindCraft builds</p></header><div class="grid">'+makers.map(maker).join('')+'</div>'+
'<header class="lab"><h1>The science behind the spin</h1><p>Wind, motion and optical illusions</p></header><div class="grid" id="science">'+articles.map(article).join('')+'</div><footer>* With the same air density, reference area and drag coefficient. Illustrations by WindCraft.</footer></main>';
(async()=>{
 const browser=await chromium.launch({channel:'msedge',headless:true,args:['--disable-background-networking','--disable-sync']});
 try{
 const pg=await browser.newPage({viewport:{width:1560,height:800}});
 await pg.route(/^https?:/,r=>r.abort());await pg.setContent(html);
 const info=await pg.evaluate(async()=>{await Promise.all([...document.images].map(img=>img.decode()));await document.fonts.ready;return {width:document.body.scrollWidth,height:document.body.scrollHeight,overflow:[...document.querySelectorAll('h2,h3,p,.topline,.visual')].filter(el=>el.clientWidth+1<el.scrollWidth).map(el=>el.innerText),cards:document.querySelectorAll('section').length}});
 console.log(info);if(info.width!==1560||info.cards!==8||info.overflow.length)throw Error('Credit layout overflow');
 await pg.locator('main').screenshot({path:path.join(gallery,'inspiration.png')});
 }finally{await browser.close()}
})().catch(err=>{console.error(err);process.exitCode=1});
