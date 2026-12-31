'use strict';
// Compiled offline. All example fields and pictures are local. Only the
// explicitly selected links and Copy address button leave this page.
const content=/*PREVIEW*/;
const $=id=>document.getElementById(id);
const buttons=id=>[...$(id).querySelectorAll('button')];
const change=(group,index)=>group.forEach((b,i)=>b.setAttribute('aria-pressed',String(i===index)));
let browser='Brave';
const managers={Brave:'brave://extensions/',Chrome:'chrome://extensions/',Edge:'edge://extensions/'};
const sample=$('sample');
sample.onclick=()=>{
  const fill=sample.getAttribute('aria-pressed')!=='true';
  for(const name of ['name','summary','description','tags']){
    const el=$('sample-'+name);
    el.textContent=fill?content.draft[name]:'';
    el.scrollTop=0;
  }
  sample.setAttribute('aria-pressed',String(fill));
  sample.closest('.example').classList.toggle('filled',fill);
  sample.textContent=fill?'Undo example':'Fill the example';
  $('sample-status').textContent=fill?'All four fields filled. No upload or publication.':'Try the button here. Nothing is sent to Workshop.';
};
const zoom=$('zoom');
function walkthrough(id,images,descriptions){
  const steps=buttons(id+'Steps'),photo=$(id+'Image'),fig=photo.closest('figure');
  const pages=fig.querySelectorAll('.pager button'),note=fig.querySelector('.pager span');
  let active=0;
  function show(next){
    active=(next+steps.length)%steps.length;
    photo.src=images()[active];photo.alt=descriptions[active];
    change(steps,active);
    note.textContent=(id==='install'?browser:'Example')+' · '+(active+1)+' of '+steps.length;
  }
  steps.forEach((button,i)=>button.onclick=()=>{
    show(i);
    if(matchMedia('(max-width:860px)').matches)fig.scrollIntoView({block:'nearest'});
  });
  pages[0].onclick=()=>show(active-1);pages[1].onclick=()=>show(active+1);
  photo.parentElement.onclick=()=>{
    const large=zoom.querySelector('img');large.src=photo.src;large.alt=photo.alt;
    zoom.showModal();zoom.scrollTop=0;zoom.scrollLeft=0;
  };
  show(0);
  return ()=>show(active);
}
$('dismiss').onclick=()=>zoom.close();
zoom.addEventListener('click',ev=>{if(ev.target===zoom)zoom.close();});
const refresh=walkthrough('install',()=>content.setup[browser],[
  'Select your browser in the first window and choose Prepare folder.',
  'Copy the address and turn on Developer mode in the browser.',
  'Copy the real path from Setup and select the 1.1.0 folder. The illustrated path is an example.',
  'In Upload a model look for Share a WindCraft vane above Name.'
]);
walkthrough('use',()=>content.use,[
  'Example Upload a model screen with Share a WindCraft vane above the empty fields.',
  'Acid Smiley draft and the Fill Workshop draft button in the browser extension.',
  'Example Workshop form with four fields filled, no attachments and the rights box clear.'
]);
buttons('browsers').forEach((b,i)=>b.onclick=()=>{
  browser=b.textContent;
  change(buttons('browsers'),i);
  document.querySelectorAll('.browser').forEach(e=>e.textContent=browser);
  document.querySelectorAll('.address').forEach(e=>e.textContent=managers[browser]);
  $('copyStatus').textContent='';
  refresh();
});
$('copy').onclick=async()=>{
  const selected=browser;
  try{
    await navigator.clipboard.writeText(managers[selected]);
    if(browser===selected)$('copyStatus').textContent='Address copied. Paste it into '+browser+' and press Enter.';
  }catch{
    const code=document.querySelector('.copyline code'),sel=getSelection(),area=document.createRange();
    area.selectNodeContents(code);sel.removeAllRanges();sel.addRange(area);
    $('copyStatus').textContent='Address selected. Use Ctrl+C or ⌘C, then paste it in the address bar.';
  }
};
if(location.hash==='#manual')$('manual').open=true;
