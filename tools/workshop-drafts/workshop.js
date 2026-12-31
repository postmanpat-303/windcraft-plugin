// Called only by an explicit fill or undo action. The four allowed text
// controls are the entire write surface, even if a draft has extra fields.
const keys=['name','summary','description','tags'];
export function isUpload(loc=location){
  return loc.origin==='https://workshop.solidcraft.io' && /^\/publish\/?$/.test(loc.pathname);
}
function controls(doc) {
  if(!isUpload(doc.location)||doc.defaultView.top!==doc.defaultView)throw Error('Open the Upload a model page on SolidCraft Workshop.');
  const fields={};
  for(const key of keys){
    const matches=doc.querySelectorAll('#pub-'+key);
    const el=matches[0];
    if(matches.length!==1||!el?.isConnected||el.disabled||el.readOnly||!el.getClientRects().length||
       !(key==='description'?el instanceof doc.defaultView.HTMLTextAreaElement:el instanceof doc.defaultView.HTMLInputElement && el.type==='text')){
      throw Error('Workshop’s upload form is unavailable. Select Upload a model or use the individual Copy buttons.');
    }
    fields[key]=el;
  }
  return fields;
}
function setValue(el,text) {
  const view=el.ownerDocument.defaultView;
  const proto=el.tagName==='TEXTAREA'?view.HTMLTextAreaElement.prototype:view.HTMLInputElement.prototype;
  Object.getOwnPropertyDescriptor(proto,'value').set.call(el,text);
  el.dispatchEvent(new view.Event('input',{bubbles:true}));
  el.dispatchEvent(new view.Event('change',{bubbles:true}));
}
const same=(a,b)=>a.replace(/\r\n/g,'\n')===b.replace(/\r\n/g,'\n');
export function writer(doc) {
  let last=null;
  async function apply(data,undo) {
    const els=controls(doc);
    if(undo&&!last)throw Error('There is no draft to undo.');
    const before={};
    for(const k of keys){
      const f=els[k];
      before[k]=f.value;
      if(undo? !same(f.value,last[k]) : f.value!=='' && !same(f.value,data[k])){
        throw Error('Your '+k+' contains edits. Nothing was changed. Use Copy for the fields you want.');
      }
      if(!undo&&(typeof data[k]!=='string'||!data[k]||f.maxLength>=0&&data[k].length>f.maxLength))throw Error('Check the length of the '+k+'. Nothing was changed.');
    }
    const after=undo?last.before:data;
    const updated=[];
    try {
      for(const k of keys){
        if(!same(els[k].value,before[k])||!els[k].isConnected)throw Error('The form changed. Review the fields before trying again.');
        if(same(after[k],before[k]))continue;
        updated.push(k);setValue(els[k],after[k]);
      }
      await new Promise(resolve=>doc.defaultView.requestAnimationFrame(()=>doc.defaultView.requestAnimationFrame(resolve)));
      const active=controls(doc);
      if(keys.some(k=>!same(active[k].value,after[k])))throw Error('Workshop did not retain the draft. Check the form and use Copy instead.');
      if(undo)last=null;
      else if(updated.length)last={...data,before};
      return !!last;
    } catch (e) {
      for(const k of updated.reverse()){
        if(els[k].isConnected&&same(els[k].value,after[k]))setValue(els[k],before[k]);
      }
      throw e;
    }
  }
  return {fill:d=>apply(d,false), undo:()=>apply(null,true)};
}
