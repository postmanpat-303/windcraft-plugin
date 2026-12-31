import {makeEngine,convertRecipe} from './engine.js';
import {viewer,tile} from './render.js';
import {airPatterns,palettes,recipes,variants,optic,rotorTitle,findPattern,interference,looks} from './catalog.js';
import {bundleKit,shoppingList,workshopNotes,fitFile,saveBlob,printAdvice} from './print.js';
import {patternCard} from './shadow.js';
import extraPairs from '../air-presets.json' with {type:'json'};

const $=q=>document.querySelector(q), $$=q=>[...document.querySelectorAll(q)];
const byId=id=>document.getElementById(id);
const show=(q,v)=>{for(const t of $$(q))t.hidden=!v;};
const n=(x,d=1)=>x==null?'—':Number(x.toFixed(d)).toString();
const toggle=(el,active)=>{el.classList.toggle('on',active);el.setAttribute('aria-pressed',String(active));};
const paths={
 undo:'M9 5 3 11l6 6M3 11h11a6 6 0 0 1 6 6v2',
 redo:'M15 5l6 6-6 6m6-6H10a6 6 0 0 0-6 6v2',
 focus:'M9 4H4v5m11-5h5v5M4 15v5h5m6 0h5v-5',
 reset:'M3 11a9 9 0 1 1 2 7M3 4v7h7',open:'M3 18V5h7l3 3h7v3M3 19l3-8h16l-3 8z',
 save:'M5 3h11l5 5v13H3V3h2ZM8 3v6h8V3M7 21v-8h10v8',
 download:'M12 3v12m-5-5 5 5 5-5M4 16v5h16v-5',
 copy:'M9 8h12v13H9zM5 16H3V3h12v2',shuffle:'M3 5h3c6 0 6 14 12 14h3m-3-3 3 3-3 3M3 19h3c2 0 3-2 4-4m4-6c1-3 2-4 4-4h3m-3-3 3 3-3 3',
 breeze:'M3 8h10a3 3 0 1 0-3-3M2 12h17a3 3 0 1 0-3-3M5 16h9a3 3 0 1 1-3 3',
 plus:'M4 12h16M12 4v16',minus:'M4 12h16',frame:'M3 9V3h6m6 0h6v6M3 15v6h6m6 0h6v-6',
 info:'M12 11v6m0-10v.5M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0',
 play:'M7 4v16l13-8z',pause:'M8 5v14M16 5v14',close:'M5 5l14 14m0-14L5 19',
 check:'M4 12l5 5L20 6',layers:'M2 8l10-5 10 5-10 5zM2 12l10 5 10-5M2 16l10 5 10-5',
 eye:'M2 12Q12 -2 22 12Q12 26 2 12ZM15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0'
};
const icon=k=>'<svg aria-hidden="true" viewBox="0 0 24 24" fill="'+(k==='play'?'currentColor':'none')+'" stroke="currentColor" stroke-width="'+(k==='pause'?4:1.9)+'" stroke-linecap="round" stroke-linejoin="round"><path d="'+paths[k]+'"/></svg>';
$$('[data-icon]').forEach(i=>i.outerHTML=icon(i.dataset.icon));
$('#mark').innerHTML=Array.from({length:11},(_,i)=>'<path fill="'+(i%2?'#e79b1f':'#f6b92e')+'" transform="rotate('+i*360/11+')" d="M-2 -8C-1 -13 -14 -22 -5 -29C4 -34 9 -20 2 -8Z"/>').join('')+'<circle r="7" fill="#125b49"/>';
let toastTimer;
function notify(msg){
  $('#toast').textContent=msg;show('#toast',true);
  clearTimeout(toastTimer);toastTimer=setTimeout(()=>show('#toast',false),3100);
}
function fail(err){$('#message').textContent=err.message;show('#message',true);}
const sliders={
  diameter:['Largest rotor',120,240,1,'mm'],ratio:['Front scale',70,100,1,'%'],
  count:['Front blades',5,20,1,''],rear_count:['Rear blades',5,20,1,''],
  pitch:['Fin angle from bed',50,62,1,'°'],sweep:['Curve',0,100,1,'%'],thickness:['Petal skin',.8,1.4,.1,'mm'],
  pole_mm:['Pole outside diameter',12,32,.01,'mm'],
  gap:['Hub gap',8,18,.5,'mm'],phase:['Initial angle',0,360,1,'°'],
  wind:['Wind speed',0,20,.5,'m/s'],fit:['Bore correction',-.15,.15,.01,'mm'],
  bed:['Bed width',120,500,1,'mm'],margin:['Edge margin',0,15,.5,'mm']
};
function paintRange(el){el.style.setProperty('--value',100*(+el.value-Number(el.min))/(Number(el.max)-Number(el.min))+'%');}
for(const elem of $$('[data-slot]')){
  const k=elem.dataset.slot,[label,min,max,step,unit]=sliders[k];
  const attrs=' min="'+min+'" max="'+max+'" step="'+step+'" data-key="'+k+'"';
  elem.innerHTML='<div class="row"><label for="num-'+k+'">'+label+'</label><span class="num"><input id="num-'+k+'" type="number" '+attrs+'>'+unit+'</span></div><input type="range" aria-label="'+label+'" '+attrs+'>';
}
function modal(title,html){
  $('#modalTitle').textContent=title;$('#dialogBody').innerHTML=html;$('#modal').showModal();
}
const close=()=>$('#modal').close();
$('#close').onclick=close;
$('#modal').addEventListener('click',ev=>{
  if(ev.target!==$('#modal'))return;
  const box=ev.target.getBoundingClientRect();
  if(ev.clientX<box.left||ev.clientX>box.right||ev.clientY<box.top||ev.clientY>box.bottom)close();
});
const build=makeEngine(WINDCRAFT_BINARY);
const air={construction:'air',pitch:52,thickness:1,bearing:false,gap:12};
const base=build(air).settings;
let s={...base},kit,view='rotors',plate=1,playing=false,angle=0,chosen=0,need=false;
const airRecipes=[...recipes,...extraPairs.map(({title,params,id})=>[title,params,id])];
const filePrefix=()=>'WindCraft-';
let edits=[],cursor=-1,restoring=false,merge=null;
function remember(){
  const key=JSON.stringify(s),prior=edits[cursor],at=performance.now();
  if(!restoring&&key!==prior?.key){
    if(merge&&prior?.merge===merge&&at-prior.at<600&&cursor===edits.length-1)cursor--;
    edits.splice(cursor+1);
    edits.push({key,at,merge,chosen,rate:$('#rearSpeed').value});
    if(edits.length>80)edits.shift();
    cursor=edits.length-1;
  }
  merge=null;
  $('#undo').disabled=cursor<=0;$('#redo').disabled=cursor===edits.length-1;
}
function restore(step){
  if(need){need=false;update(s);}
  const item=edits[cursor+step];if(!item)return;
  cursor+=step;chosen=item.chosen;$('#rearSpeed').value=item.rate;
  if(chosen>=0)showPairs(chosen>=8);
  pause();motion(0);show('#toast',false);
  restoring=true;
  try{update(JSON.parse(item.key),true);}finally{restoring=false;}
}
$('#undo').onclick=()=>restore(-1);$('#redo').onclick=()=>restore(1);
document.addEventListener('keydown',e=>{
  if(!(e.ctrlKey||e.metaKey)||e.altKey||$('#modal').open||e.target.matches('input[type=number],input[type=text],#vaneImport,textarea'))return;
  const k=e.key.toLowerCase();
  if(k!=='z'&&k!=='y')return;
  e.preventDefault();restore(e.shiftKey||k==='y'?1:-1);
});
const canvas=viewer($('#viewport'),name=>{
  $('#stageName').textContent=name||title();
});
const title=()=>view==='plates'?kit.plan.labels[plate-1]:rotorTitle(s);
const fitKit=()=>build({...s,layout:'fit',bed:Math.max(s.bed,120),plate:0});
function setPanel(panel){
  $$('.tabs button').forEach(t=>toggle(t,t.dataset.panel===panel));
  ['rotor','hardware'].forEach(k=>show('#'+k,k===panel));
  $('#options').scrollTop=0;
}
$$('.tabs button').forEach(t=>t.onclick=()=>setPanel(t.dataset.panel));
function pause(){
  playing=false;$('#play').innerHTML=icon('play');$('#play').setAttribute('aria-label','Play optical preview');
}
function rearRate(){
  if(!s.double)return 0;
  const v=$('#rearSpeed').value;
  return v==='lock'?s.count/s.rear_count:Number(v);
}
function motion(a){
  // Keep the unwrapped angle so a slow rear rotor never jumps on a new lap.
  angle=a;
  $('#time').value=angle%360;paintRange($('#time'));canvas.spin(angle,rearRate());
}
function refreshEffect(){
  const lock=s.double&&!s.counter&&s.count!==s.rear_count;
  $('#lock').disabled=!lock;
  if(!lock&&$('#rearSpeed').value==='lock')$('#rearSpeed').value='1';
  const ratio=rearRate();
  const [effect,explain]=optic(s,ratio);
  $('#illusion').innerHTML='<h2>'+icon('eye')+effect+'</h2><p class="sub">'+explain+'</p>';
  $('#beat').textContent=interference(s,ratio);
  if(s.double && (s.style==='honeycomb'||s.rear_style==='honeycomb')){
    $('#beat').textContent+=' Fine ribs can reverse the main wave. Measure the pattern to check.';
  }
  motion(angle);
}
$('#rearSpeed').onchange=()=>{motion(0);refreshEffect();if(edits[cursor])edits[cursor].rate=$('#rearSpeed').value;};
$('#patternCheck').onclick=()=>{
  if(!s.double)return;
  pause();
  try{modal('Pattern study',patternCard(kit,rearRate()));}
  catch(e){fail(e);}
};
function focusView(on){
  document.body.classList.toggle('focus',on);
  const b=$('#enlarge');
  b.title=on?'Leave focus view (Esc)':'Focus view';
  b.setAttribute('aria-label',b.title);b.setAttribute('aria-pressed',String(on));
  b.innerHTML=icon(on?'close':'focus');
  for(const el of $$('header,#controls,#gallery,#inspector'))el.inert=on;
  b.focus({preventScroll:true});
}
$('#enlarge').onclick=()=>focusView(!document.body.classList.contains('focus'));
document.addEventListener('keydown',e=>{
  if(e.key==='Escape'&&document.body.classList.contains('focus'))focusView(false);
  if(e.code==='Space'&&document.activeElement===$('#viewport')&&!$('#playbar').hidden){e.preventDefault();$('#play').click();}
});
$('#play').onclick=()=>{
  if(playing)return pause();
  playing=true;$('#play').innerHTML=icon('pause');$('#play').setAttribute('aria-label','Pause optical preview');
};
$('#time').oninput=e=>{pause();motion(+e.target.value);};
$('#home').onclick=()=>canvas.frame();
$('#in').onclick=()=>canvas.zoom(1.2);$('#out').onclick=()=>canvas.zoom(1/1.2);
function setView(next,reset=true){
  if(next==='plates'&&kit.plan.oversize.length){notify('Adjust the printer size first.');setPanel('hardware');return;}
  if(next==='plates'||next==='exploded'){pause();motion(0);}
  view=next;
  $$('#modes button').forEach(b=>toggle(b,b.dataset.view===view));
  show('#playbar',view==='rotors'||view==='assembly');
  show('#platebar',view==='plates');
  plate=Math.min(kit.plan.plates,plate);
  if(view==='plates'){
    $('#platebar').innerHTML='';
    for(let i=1;i<=kit.plan.plates;i++){
      const b=document.createElement('button');b.textContent=i;
      b.title='Plate '+i+' · '+kit.plan.labels[i-1];b.setAttribute('aria-label',b.title);b.setAttribute('aria-pressed',String(i===plate));
      b.className=plate===i?'primary':'';b.onclick=()=>{plate=i;setView(view);};$('#platebar').append(b);
    }
  }
  $('#stageName').textContent=title();
  $('#stageSize').textContent=view==='plates'?'Plate '+plate+' of '+kit.plan.plates+' · '+n(s.bed)+' mm bed':
    view==='exploded'?'Spacing exaggerated · drag to inspect':
    s.double?'Ø'+n(kit.report.front_mm)+' / Ø'+n(s.diameter)+' mm · '+n(s.gap)+' mm gap':'Ø'+n(s.diameter)+' mm · single';
  canvas.set(kit,view,plate,reset);
}
$$('#modes button').forEach(t=>t.onclick=()=>setView(t.dataset.view));
function u1Options(){
  return {brim:$('#rotorBrim').checked,stabilize:$('#stabilize').checked};
}
function loadU1(options){
  $('#rotorBrim').checked=options?.brim===true;
  $('#stabilize').checked=options?.stabilize!==false;
}
function updateNotes(){
  for(const key of ['shopping','workshop']){
    const items=key==='workshop'?workshopNotes(kit,u1Options()):shoppingList(kit);
    byId(key).replaceChildren(...items.map(text=>{const el=document.createElement('li');el.textContent=text;return el;}));
  }
}
$('#rotorBrim').onchange=$('#stabilize').onchange=updateNotes;
function inspectors(){
  const r=kit.report,a=r.front,b=r.rear,values=s.double?[a,b]:[a];
  const stats=(t,fn)=>'<tr><td>'+t+'</td>'+values.map(o=>'<td>'+fn(o)+'</td>').join('')+'</tr>';
  const all=values.every(x=>x.starts), issues=kit.plan.oversize;
  const guard=(r.clearance_margin_mm!=null&&r.clearance_margin_mm<=2)||(s.base!=='none'&&r.stock_mount_margin_mm<=2);
  const strain=r.warnings.some(t=>/stress|bending|deflection/i.test(t));
  const sensitive=values.some(x=>x.start_high_drag_m_s==null||x.start_high_drag_m_s<=0||s.wind<=x.start_high_drag_m_s)
    ||(b&&(!s.counter||b.phase_start_fraction<1||b.start_deep_shadow_m_s==null||s.wind<=b.start_deep_shadow_m_s));
  const ok=!guard&&!strain&&all&&!sensitive;
  const title=guard?'Review clearance':strain?'Review stiffness':!all?'Possible stall':sensitive?'Sensitive start':b?'Both may start':'May start';
  const desc=guard?'Check the remaining space and blade stiffness.':strain?'Try a thicker section or a smaller rotor.':!all?'Check for rubbing and try less blockage.':sensitive?'Check friction and airflow on a prototype.':'Estimated drive exceeds drag.';
  const state='<div class="state '+(ok?'ok':'bad')+'">'+icon(ok?'check':'info')+'<div><b>'+title+'</b><span>'+desc+'</span></div></div>';
  const dot=color=>'<i class="dot" style="background:'+color+'"></i>';
  const warn=r.warnings.filter(msg=>(s.base!=='none'||!msg.toLowerCase().includes('stock mount'))&&!msg.includes('estimated inflow'));
  $('#results').innerHTML=state+'<table><thead><tr><th>At rest</th><th>'+dot(kit.parts[0].color)+'Front</th>'+(b?'<th>'+dot(kit.parts[1].color)+'Rear</th>':'')+'</tr></thead><tbody>'+
    stats('Direction',x=>x.rotation)+stats('Start · m/s',x=>n(x.start_m_s,2))+
    stats('Drive · N·mm',x=>n(Math.abs(x.torque_nmm),2))+stats('Drag · N·mm',x=>n(x.resistance_nmm,2))+
    stats('Tip flex · mm',x=>n(x.tip_mm,2))+stats('Solid mass · g',x=>n(x.mass_g))+stats('Blade on bed · cm²',x=>n(x.blade_foot_mm2/100))+stats('Min. slope · °',x=>n(x.minimum_fin_deg))+'</tbody></table>'+
    (b?'<div class="hint">Rear inflow <b>'+n(b.wind_factor*100,0)+'%</b> · free gap <b>'+n(r.clearance_margin_mm,2)+' mm</b>'+(b.wind_factor<.85?'<br>Reduce the front scale for more rear airflow.':'')+'</div>':'')+
    warn.map(t=>'<div class="hint">'+t+'</div>').join('')+
    '<details><summary>Stress &amp; sensitivity</summary><table><tbody>'+
    stats('Thrust · N',x=>n(x.thrust_n,2))+stats('Bending · MPa',x=>n(x.stress_mpa,2))+stats('Peak radius · mm',x=>n(x.weak_radius_mm))+
    stats('Bore play · mm',x=>n(x.play_mm,2))+
    stats('½ drag · m/s',x=>n(x.start_low_drag_m_s))+stats('2× drag · m/s',x=>n(x.start_high_drag_m_s))+
    '</tbody></table><p class="sub">Shaft '+n(r.shaft_stress_mpa,2)+' MPa · '+n(r.shaft_deflection_mm,3)+' mm sag.'+
    (s.base!=='none'?' Stock mount margin '+n(r.stock_mount_margin_mm,2)+' mm.':'')+
    (b?' Rear clears drag in '+Math.round(b.phase_start_fraction*128)+' of 128 positions. Its estimated start is '+n(b.start_clear_m_s,2)+' m/s in clear air and '+(b.start_deep_shadow_m_s==null?'unattainable in the deep wake model':n(b.start_deep_shadow_m_s,2)+' m/s in a deep wake')+'.':'')+'</p>'+
    '<table><thead><tr><th>Tip flex</th><th>Front</th>'+(b?'<th>Rear</th>':'')+'</tr></thead><tbody>'+
    a.sensitivity.map((q,i)=>stats(q.wind_m_s+' m/s',x=>n(x.sensitivity[i].tip_mm,2)+' mm')).join('')+
    '</tbody></table></details><div class="hint">Static PETG estimates. The flex check uses nominal skin thickness without extra stiffness from the raised edges. Verify on a print.</div>';
  refreshEffect();
  $('#readiness').innerHTML='<h2>Separate plate files</h2><div class="row"><b>'+kit.plan.items.length+' pieces · '+kit.plan.plates+' plates</b><span>'+n(s.bed)+' mm</span></div>'+
    (issues.length?'<div class="state bad">'+issues[0]+'</div>':'<div class="hint">Before brims and spares. Keep the web flat and supports off.</div>');
  $('#pieces').innerHTML=kit.plan.items.slice().sort((x,y)=>x.plate-y.plate).map(t=>'<div class="row">'+t.name+'<span>Plate '+t.plate+'</span></div>').join('');
  updateNotes();
  $('#recipe').value=kit.code;
  $('#bore').textContent=(s.bearing?'Bearing seat Ø':'Printed bore Ø')+n(r.bore_mm,3)+' mm';
  $('#mountcopy').textContent={pole:'The socket fits a '+n(s.pole_mm,2)+' mm pole. Supply the pole separately. See Workshop notes for fitting details.',stake:'Printed push-in stake for sheltered use. Check soil and retention before testing.',clamp:'Check the post size and required fasteners in the workshop notes.',none:'Supply an axle and mount to match the selected bore.'}[s.base];
}
let vaneUrl='';
// Leave omitted overrides out of older recipes so the default follows the tail.
const ribbedTail=()=>s.tail==='leaf'||s.tail==='arrow';
const veinsOn=()=>s.leaf_veins??ribbedTail();
function syncVane(){
  const active=!!kit.vaneCode;
  $('#veinHint').textContent=ribbedTail()?'Adds a raised centre rib. Switch off for a flat tail.':'Adds a raised vein pattern to the vane.';
  show('#outlineHint',active&&veinsOn());
  for(const el of $$('#vaneThumb,#vaneCode,#copyVane')){
    if(active&&veinsOn())el.setAttribute('aria-describedby','outlineHint');
    else el.removeAttribute('aria-describedby');
  }
  show('#vaneTools',active);
  show('#vaneGallery',active&&s.tail==='community');
  show('#vaneDesign',active&&s.tail==='custom');
  show('#vaneError',false);
  if(!active||$('#vaneCode').value===kit.vaneCode)return;
  const url=URL.createObjectURL(new Blob([build.vaneImage(kit.vaneCode)],{type:'image/png'}));
  if(vaneUrl)URL.revokeObjectURL(vaneUrl);
  vaneUrl=url;
  $('#vaneThumb').src=url;
  const design=s.tail==='community'&&$('[data-key="community_vane"] option:checked');
  $('#vaneThumb').alt=design?design.label+'. '+design.dataset.preview+'.':'WindCraft tail vane '+kit.vaneCode;
  $('#vaneCode').value=kit.vaneCode;
}
function sync(){
  const lace=['web','snowflake'].some(id=>s.style===id||(s.double&&s.rear_style===id));
  $('#buildHint').textContent=lace?'Angle is measured from the bed. Spiderweb and Snowflake carry fins along the spokes. Check the fine branches in your slicer.':'Angle is measured from the bed. The web prints flat and the fins rise toward the wind.';
  show('#pole',s.base==='pole');
  show('#axle608',s.bearing&&s.base!=='none');
  $('#axleHint').textContent=s.keyed?'Trial only. Test the Ø7.90 mm printed shaft in each 608 before assembly.':'Uses a steel M8 axle. Switch on to try a Ø7.90 mm printed shaft.';
  $$('#poleSizes button').forEach(button=>toggle(button,+button.value===s.pole_mm));
  $$('[data-key]').forEach(el=>{
    const v=el.dataset.key==='leaf_veins'?veinsOn():s[el.dataset.key];
    if(el.type==='checkbox')el.checked=v;
    else if(document.activeElement!==el||!['number','text'].includes(el.type))el.value=v;
    if(el.type==='range')paintRange(el);
  });
  show('.twin',s.double);show('.mount',s.base!=='none');
  syncVane();
  $('#description').textContent=s.style==='fan'?'Wide swept fins. Try different front and rear counts to vary the waves.':findPattern(s.style)[4];
  $('#palette-name').textContent=palettes.find(q=>q[0]===s.palette)[1];
  $$('[data-axle]').forEach(b=>toggle(b,(b.dataset.axle==='608')===s.bearing));
  $$('[data-style]').forEach(b=>toggle(b,b.dataset.style===s.style));
  $$('[data-palette]').forEach(b=>toggle(b,b.dataset.palette===s.palette));
  $$('#presets button').forEach((b,i)=>toggle(b,i===chosen));
}
function update(next,reset=false){
  try{
    const built=build({...next,construction:'air',layout:'assembly',plate:0,hardware:true});
    if(!built.code.startsWith('WC2/'))throw Error('Open a WindCraft recipe or convert an older recipe first.');
    kit=built;s=kit.settings;
    const wasOpen=$('#results details')?.open;
    sync();inspectors();if(wasOpen)$('#results details').open=true;
    if(kit.plan.oversize.length&&view==='plates')view='rotors';
    setView(view,reset);show('#message',false);remember();
    return true;
  }catch(e){fail(e);return false;}
}
function edit(patch){
  merge=Object.keys(patch).length===1&&typeof Object.values(patch)[0]==='number'?Object.keys(patch)[0]:null;
  if(!('wind'in patch||'bed'in patch||'margin'in patch))chosen=-1;
  s={...s,...patch};need=true;
}
for(const el of $$('[data-key]')){
  const k=el.dataset.key;
  if(el.type==='number'){
    el.addEventListener('change',()=>{
      if(el.value===''||!Number.isFinite(+el.value)){el.value=s[k];return;}
      let val=Math.min(+el.max,Math.max(+el.min,+el.value));
      if(k==='count'||k==='rear_count')val=Math.round(val);
      if(k==='pole_mm')val=Number(val.toFixed(2));
      el.value=val;edit({[k]:val});
    });
  }else el.addEventListener('input',()=>{
    if(k==='vane_text'){
      const clean=el.value.replace(/[^A-Za-z0-9 ]/g,'');
      if(clean!==el.value)notify('Use letters A–Z, digits or spaces.');
      el.value=clean.toUpperCase();
    }
    const v=el.type==='checkbox'?el.checked:el.type==='range'?+el.value:el.value;
    if((k==='tail'||k==='leaf_veins')&&view==='rotors')view='assembly';
    if(k==='rear_style'&&v!=='match')edit({rear_count:findPattern(v)[2]});
    edit({[k]:v});
  });
}
$$('[data-axle]').forEach(b=>b.onclick=()=>{
  const bearing=b.dataset.axle==='608';
  edit({bearing,fit:0,gap:bearing?s.gap:Math.max(s.gap,s.diameter>210?16:12)});
});
for(const size of [12.7,16,19.05,20,22,25,25.4,28,30,32]){
  const button=document.createElement('button');
  button.value=size;button.textContent=size;
  button.setAttribute('aria-label',size+' mm outside diameter');
  button.onclick=()=>edit({pole_mm:size});
  $('#poleSizes').append(button);
}
for(const input of $$('[data-key="pole_mm"]'))input.setAttribute('aria-describedby','poleHelp');
function makeTile(node,name,url,title){
  const b=document.createElement('button');b.title=title||name;
  const img=new Image();img.alt='';if(url)img.src=url;b.append(img,document.createTextNode(name));node.append(b);return b;
}
function showPairs(more){
  $('#shelfTitle').textContent=more?'More pairings':'Try a design';
  $('#morePairs').textContent=more?'← First 8 pairs':(airRecipes.length-8)+' more pairs →';
  $('#presets').classList.toggle('bonus',more);
  $$('#presets button').forEach((btn,i)=>btn.hidden=(i>=8)!==more);
}
$('#morePairs').onclick=()=>showPairs(!$('#presets').classList.contains('bonus'));
function populate(){
  const panel=$('#patterns');
  panel.classList.add('air');
  $('#rearStyle').replaceChildren(new Option('Same as front','match'));
  airPatterns.forEach(([id,name,count,sweep,desc])=>{
    const mesh=build({...air,layout:'rotors',style:id,double:false,count,sweep,palette:'lagoon'});
    const b=makeTile(panel,name,tile(mesh,152),desc);b.dataset.style=id;
    b.onclick=()=>edit({style:id,count,sweep,rear_count:s.rear_style==='match'?count+2:s.rear_count});
    $('#rearStyle').add(new Option(name,id));
  });
  const gallery=$('#presets');
  gallery.classList.add('air');
  airRecipes.forEach(([name,,id],i)=>{
    const preset=id||name.toLowerCase().replaceAll(' ','-');
    const mesh=build({...air,mode:'preset',preset,layout:'rotors'});
    const b=makeTile(gallery,name,tile(mesh,176));
    b.onclick=()=>{
      showPairs(i>=8);
      chosen=i;pause();motion(0);view='rotors';need=false;$('#rearSpeed').value='1';
      update({...s,mode:'preset',preset},true);
    };
  });
  showPairs(false);
  for(const [id,name,c,d] of palettes){
    const b=document.createElement('button');b.title=name;b.setAttribute('aria-label',name);
    b.style.background='linear-gradient(125deg,'+c+' 50%,'+d+' 50%)';b.dataset.palette=id;
    b.onclick=()=>edit({palette:id});$('#colours').append(b);
  }
  for(const [name,params,rate] of looks){
    const b=document.createElement('button');b.textContent=name;
    b.onclick=()=>{
      chosen=-1;pause();motion(0);view='rotors';need=false;
      $('#rearSpeed').value=rate;
      const gap=Math.max(s.gap,params.gap||8,s.bearing?8:s.diameter>210?16:12);
      update({...s,double:true,counter:true,rear_style:'match',...params,gap,thickness:s.thickness},true);
      if(window.innerWidth<=760)$('#view').scrollIntoView({block:'start'});
      notify('Press play to see '+name.toLowerCase());
    };
    $('#looks').append(b);
  }
}
$('#shuffle').onclick=()=>{
  const seed=1+Math.floor(Math.random()*999999);
  chosen=-1;need=false;update({...s,mode:'shuffle',seed});notify('Design #'+seed+' · keep editing or save this recipe');
};
$('#reset').onclick=()=>{loadU1();chosen=0;showPairs(false);pause();motion(0);view='rotors';plate=1;need=false;$('#rearSpeed').value='1';$('#speed').value='1';show('#toast',false);update(base,true);setPanel('rotor');};
function current(){
  if(need){need=false;if(!update(s))return false;}
  return kit?.settings===s;
}
function workshopText(){
  return ['WindCraft · '+kit.code,'','WHAT TO BUY',...shoppingList(kit),'','WORKSHOP NOTES',...workshopNotes(kit,u1Options())].join('\n');
}
$('#workshopList').onclick=()=>{
  if(!current())return;
  modal('Hardware & assembly','<button id="saveList" class="full primary">'+icon('download')+'Download notes · TXT</button><h2>What to buy</h2><ul class="supply"></ul><h2>Workshop notes</h2><ul class="supply"></ul>');
  const lists=$$('#dialogBody ul');
  for(const [i,id] of ['shopping','workshop'].entries()){
    lists[i].append(...[...byId(id).children].map(el=>el.cloneNode(true)));
  }
  $('#saveList').onclick=()=>saveBlob(filePrefix()+s.style+'-workshop.txt',workshopText(),'text/plain;charset=utf-8');
};
$('#copyList').onclick=async()=>{
  if(!current())return;
  const text=workshopText();
  try{await navigator.clipboard.writeText(text);notify('Workshop list copied');}
  catch{
    modal('Workshop list','<textarea id="manualList" rows="12" readonly aria-label="Purchases and workshop notes"></textarea><p>Press Ctrl+C or ⌘C to copy.</p>');
    $('#manualList').value=text;$('#manualList').select();
  }
};
$('#u1').onclick=()=>{
  if(!current())return;
  pause();
  const settings=kit.settings, options=u1Options(), button=$('#u1');
  button.disabled=true;button.setAttribute('aria-busy','true');
  notify('Preparing your Snapmaker U1 project…');
  setTimeout(()=>{
    try{
      const data=build.saveU1(settings,options);
      const pole=settings.base==='pole'?'-pole-'+settings.pole_mm+'mm':'';
      const name=filePrefix()+settings.style+'-'+settings.diameter+'mm'+pole+'-U1.3mf';
      saveBlob(name,data,'model/3mf');
      notify('U1 project ready. Open as a project and check the sliced layers.');
    }catch(error){show('#toast',false);fail(error);}
    finally{button.disabled=false;button.removeAttribute('aria-busy');}
  },30);
};
async function copyCode(){
  if(!current())return;
  try{await navigator.clipboard.writeText(kit.code);notify(kit.code.split('/')[0]+' code copied');}
  catch{byId('recipe').select();notify('Press Ctrl+C or ⌘C to copy');}
}
$('#copy').onclick=copyCode;
$('#vanePaste').onsubmit=event=>{
  event.preventDefault();
  if(!current())return;
  const code=$('#vaneImport').value.trim();
  try{
    const tested=build({...kit.settings,tail:'community',community_vane:'code',vane_code:code});
    if(view==='rotors')view='assembly';
    if(update(tested.settings)){
      $('#vaneImport').value='';
      notify('Vane applied. Rotors and mount unchanged.');
    }
  }catch(error){$('#vaneError').textContent=error.message;show('#vaneError',true);}
};
$('#vaneCode').onclick=e=>e.target.select();
$('#copyVane').onclick=async()=>{
  if(!current()||!kit.vaneCode)return;
  try{await navigator.clipboard.writeText(kit.vaneCode);notify(veinsOn()?'Outline copied. Copy the full recipe to keep the veins.':'Vane code copied');}
  catch{$('#vaneCode').select();notify('Press Ctrl+C or ⌘C to copy');}
};
$('#vanePack').onclick=()=>{
  if(!current()||!kit.vaneCode)return;
  try{
    saveBlob('WindCraft-'+kit.vaneCode+'.zip',build.vanePack(kit.settings),'application/zip');
    notify('Unzip the vane pack and open Workshop.txt. Nothing was uploaded.');
  }catch(e){fail(e);}
};
$('#recipe').onclick=ev=>ev.target.select();
const previewSettings=()=>({rearSpeed:$('#rearSpeed').value,speed:$('#speed').value});
$('#save').onclick=()=>{
  if(!current())return;
  saveBlob(filePrefix()+s.style+'.json',JSON.stringify({version:1,code:kit.code,settings:s,preview:previewSettings(),u1:u1Options()},null,2),'application/json');
  notify('Design downloaded');
};
$('#open').onclick=()=>{
  modal('Open a design','<p>Paste a recipe or choose a saved WindCraft JSON file. A pasted recipe keeps your printer settings.</p><textarea id="code" rows="3" placeholder="WC2/…" aria-label="Design code"></textarea><input type="file" id="readFile" accept=".json"><div id="importError" role="alert" class="status"></div><button id="apply" class="primary full">Load design</button>');
  let conversion=null;
  const clear=()=>{conversion=null;$('#apply').textContent='Load design';$('#importError').textContent='';};
  $('#code').oninput=()=>{$('#readFile').value='';clear();};
  $('#readFile').onchange=()=>{$('#code').value='';clear();};
  $('#apply').onclick=async()=>{
    try{
      const file=$('#readFile').files[0];
      if(file&&file.size>16384)throw Error('Choose a small WindCraft recipe file.');
      const saved=file?JSON.parse(await file.text()):null;
      if(file&&(!saved?.settings||saved.version!==1||typeof saved.code!=='string'))throw Error('Choose a saved WindCraft design.');
      let code=saved?saved.code:$('#code').value.trim();
      const previous=code.startsWith('WC1/');
      if(previous){
        const converted=convertRecipe(code);
        if(conversion!==code){
          conversion=code;
          $('#importError').textContent='This is an older design. Conversion keeps the pattern and replaces the blades with 1 mm skins and a 52° fin angle. Review the new mount and fit before printing.';
          $('#apply').textContent='Convert design';
          return;
        }
        code=converted;
      }
      if(!code.startsWith('WC2/'))throw Error('Paste a complete WindCraft recipe.');
      const local=saved?.settings||s;
      const input=saved&&!previous?
        {...local,construction:'air',mode:'design',code:''}:
        {...air,mode:'code',code,bed:local.bed,margin:local.margin,wind:local.wind};
      const check=build({...input,layout:'assembly',plate:0,hardware:true});
      if(file&&!previous&&code!==check.code)throw Error('The saved code does not match these settings.');
      chosen=-1;need=false;pause();motion(0);view='rotors';
      for(const field of ['rearSpeed','speed']){
        const el=byId(field),val=saved?.preview?.[field];
        el.value=[...el.options].some(o=>o.value===val)?val:'1';
      }
      loadU1(saved?.u1);
      if(update(check.settings,true))close();
    }catch(e){$('#importError').textContent=e.message;}
  };
};
$('#fit').onclick=()=>{if(current())try{saveBlob(filePrefix()+'fit.3mf',fitFile(fitKit()),'model/3mf');}catch(e){fail(e);}};
$('#export').onclick=()=>{
  if(!current())return;
  pause();
  const plan=kit.plan,problem=plan.oversize[0],r=kit.report;
  const warnings=r.warnings.filter(t=>!/estimated inflow/i.test(t));
  modal('Separate STLs & plates','<p><b>'+rotorTitle(s)+' · Ø'+n(s.diameter)+' mm</b><br>'+plan.items.length+' printable pieces on '+plan.plates+' suggested plates. '+kit.hardware.length+' reference parts excluded.</p>'+
    (problem?'<div class="state bad">'+problem+'</div>':'')+
    warnings.map(t=>'<div class="state bad">'+t+'</div>').join('')+
    '<p>The ZIP contains one 3MF per plate, individual STLs, fit samples, the recipe and a parts list. Slice with your own printer profile.</p><p>Start with the three fit rings. '+printAdvice(s)+'</p>'+
    '<button class="full primary" id="getZip">'+icon('download')+(problem?'Adjust bed or size':'Download ZIP')+'</button><button class="full" id="getSample">Only download the fit test</button>');
  $('#getZip').onclick=()=>{
    if(problem){close();setPanel('hardware');return;}
    const b=$('#getZip');b.disabled=true;b.textContent='Packing the plates…';
    setTimeout(()=>{try{saveBlob(filePrefix()+s.style+'-'+s.diameter+'mm.zip',bundleKit(kit,fitKit(),previewSettings(),u1Options()),'application/zip');close();notify('Print kit downloaded');}
      catch(e){b.disabled=false;b.textContent=e.message;}},30);
  };
  $('#getSample').onclick=()=>{close();$('#fit').click();};
};
$('#info').onclick=()=>modal('Reading the wind check','<p><b>What starts turning?</b> The model adds the pressure on each windward triangle and compares the twisting force at rest with assumed drag. The rear rotor receives less air. Its start estimate varies as the front moves past it.</p><p><b>What could touch?</b> A beam approximation estimates bending under wind and weight. The gap screen also allows for play in a printed bore. A real bearing, axle or pole can wobble more.</p><p><b>What is still unknown?</b> This is a static estimate for a solid PETG shape. It cannot certify speed, service life or an outdoor wind limit. Friction, infill, support scars and material direction matter. Check a printed prototype in light controlled airflow.</p><p>The animation is an optical demonstration. Its speed is independent of the wind setting.</p>');
let last=0;
function tick(now){
  const dt=Math.max(0,Math.min(.06,(now-last)/1000));last=now;
  if(need){need=false;update(s);}
  // Keep the sum of the two fundamental blade-passing rates at or below
  // two cycles per second even at the fastest available setting.
  if(playing)motion(angle+dt*Math.min(35,360/(s.count+s.rear_count*rearRate()))*Number($('#speed').value));
  canvas.draw();requestAnimationFrame(tick);
}
document.addEventListener('visibilitychange',()=>{last=0;if(document.hidden)pause();});
populate();update(s,true);motion(0);
// Local guide links select a built-in card. They cannot run commands, read
// files, load external URLs or initiate downloads.
const fragment=new URLSearchParams(location.hash.slice(1));
const route=(cards,field,selector)=>{
  const index=cards.findIndex(([title])=>title.toLowerCase().replaceAll(' ','-')===fragment.get(field));
  if(index<0)return false;
  $$(selector)[index].click();
  return true;
};
if(route(looks,'look','#looks button'))$('#motionOptions').open=true;
else if(!route(airRecipes,'pair','#presets button')){
  const variant=variants.find(([title])=>title.toLowerCase().replaceAll(' ','-')===fragment.get('kit'));
  if(variant){
    chosen=-1;view='assembly';need=false;update({...base,...variant[1]},true);setPanel('hardware');
  }
}
requestAnimationFrame(tick);
