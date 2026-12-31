// Keep native keyboard stepping, dragging, track clicks and scrolling intact.
export function bindSliderReset(el,reset){
  el.setAttribute('aria-keyshortcuts','Enter');
  el.addEventListener('keydown',e=>{
    if(e.key!=='Enter'||e.ctrlKey||e.altKey||e.metaKey||e.shiftKey)return;
    e.preventDefault();
    if(!e.repeat)reset();
  });
  let contact=null,previous=null;
  el.addEventListener('pointerdown',e=>{
    if(!e.isPrimary||e.button!==0){previous=contact=null;return;}
    // On touch, a previously edited number can otherwise keep focus while
    // its slider moves. Commit it before synchronising both controls.
    if(document.activeElement!==el)el.focus({preventScroll:true});
    contact={id:e.pointerId,x:e.clientX,y:e.clientY,time:e.timeStamp};
  });
  el.addEventListener('pointercancel',()=>{previous=contact=null;});
  el.addEventListener('pointermove',e=>{
    if(contact&&e.pointerId===contact.id&&Math.hypot(e.clientX-contact.x,e.clientY-contact.y)>8)
      previous=contact=null;
  });
  el.addEventListener('pointerup',e=>{
    const p=contact;contact=null;
    if(!p||e.pointerId!==p.id||e.pointerType==='mouse')return;
    if(e.timeStamp-p.time>400){previous=null;return;}
    // Some mobile browsers do not synthesise dblclick on native sliders.
    if(previous&&p.time-previous.time<400&&Math.hypot(p.x-previous.x,p.y-previous.y)<16){
      previous=null;reset();
    }else previous=p;
  });
  el.addEventListener('dblclick',e=>{
    if(e.button===0){e.preventDefault();reset();}
  });
}
