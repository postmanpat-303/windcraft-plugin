import {decode,makeDraft,windcraft,browse,publish} from './draft.js';
import {readChoice} from './pack.js';
import {writer,isUpload} from './workshop.js';
import template from './panel.html';
import style from './style.css';
import pictures from './art.json';

const labels={name:'Name',summary:'Summary',description:'Description',tags:'Tags'};
// Format the markup that we produce, with links restricted to fixed destinations.
// No file or maker text is interpreted as HTML.
function showDescription(container,text){
  container.replaceChildren();
  for(const line of text.split('\n').filter(Boolean)){
    const heading=line.startsWith('## ');
    const p=document.createElement(heading?'h4':'p');
    let rest=heading?line.slice(3):line;
    for(const part of rest.split(/(\*\*[^*]+\*\*|\[WindCraft garden windmill\]\([^)]+\)|\[More WindCraft tail vanes\]\([^)]+\))/g)){
      if(part.startsWith('**')&&part.endsWith('**')){
        const bold=document.createElement('b');bold.textContent=part.slice(2,-2);p.append(bold);
      }else if(part==='[WindCraft garden windmill]('+windcraft+')'||part==='[More WindCraft tail vanes]('+browse+')'){
        const a=document.createElement('a');a.textContent=part.slice(1,part.indexOf(']'));
        a.href=part.endsWith('('+windcraft+')')?windcraft:browse;
        a.target='_blank';a.rel='noopener noreferrer';p.append(a);
      }else p.append(part.replace(/\\([\\*_~|\[\]#\x60])/g,'$1'));
    }
    container.append(p);
  }
}
function showPanel(root,host=null) {
  const local=!host;
  const target=local?root:host;
  const sheet=document.createElement('template');
  // template and style are static assets bundled at build time.
  sheet.innerHTML=template;
  target.appendChild(sheet.content.cloneNode(true));
  const get=id=>root.querySelector('#'+id);
  const controls=local?null:writer(document);
  let mode='pack',current=null,example=false,reading=0,issue='',touched=false;
  let customFile=null;
  const fileHelp=get('fileNote').textContent;
  get('browse').href=browse;
  get('mainlink').href=windcraft;
  get('open').href=publish;
  get('instructions').href='https://github.com/postmanpat-303/windcraft-plugin/blob/main/docs/SHARING.md#optional-browser-helper';
  [...get('lineup').children].forEach((el,i)=>el.src=pictures[['SMILEY','SHAMROCK','FART'][i]]);
  for(const id of ['fill','close'])get(id).hidden=local;
  for(const id of ['open','localTip','download'])get(id).hidden=!local;
  const status=(text,error=false)=>{
    get('alert').classList.toggle('error',error);
    get('alert').textContent=text;
  };
  if(!local){
    get('close').onclick=()=>host.close();
    get('lead').textContent='Prepare the four text fields here. You choose the files and licence, review the result and publish it yourself.';
  }
  let raw=false;
  const setRaw=(next)=>{
    raw=next;
    const el=get('view-description');
    if(current){
      if(raw)el.textContent=current.description;
      else showDescription(el,current.description);
    }
    get('format').textContent=raw?'Preview':'Markdown';
  };
  for(const [k,v] of Object.entries(labels)){
    const row=document.createElement('div'), label=document.createElement('span');
    row.className='fieldTitle';label.textContent=v;
    const value=document.createElement('div');
    value.id='view-'+k;value.className='copy';value.tabIndex=0;
    const copy=document.createElement('button');
    copy.type='button';copy.id='copy-'+k;copy.textContent='Copy';
    copy.setAttribute('aria-label','Copy '+k);
    copy.onclick=async()=>{
      if(!current)return;
      const text=current[k];
      try{
        await navigator.clipboard.writeText(text);
        copy.textContent='Copied';
        setTimeout(()=>copy.textContent='Copy',1400);
      }catch{
        if(k==='description')setRaw(true);
        const r=document.createRange();r.selectNodeContents(value);
        const sel=document.getSelection();sel.removeAllRanges();sel.addRange(r);
        status('Text selected. Press Ctrl+C or Command+C to copy.');
      }
    };
    row.append(label);
    if(k==='description'){
      const format=document.createElement('button');format.type='button';format.id='format';
      format.onclick=()=>setRaw(!raw);row.append(format);
    }
    row.append(copy);get('outputs').append(row,value);
    if(k==='description'){
      const expand=document.createElement('button');expand.className='expand';
      expand.type='button';expand.textContent='Show full description';
      expand.setAttribute('aria-controls',value.id);expand.setAttribute('aria-expanded','false');
      expand.onclick=()=>{
        const isFull=value.classList.toggle('full');
        expand.setAttribute('aria-expanded',String(isFull));
        expand.textContent=isFull?'Show less':'Show full description';
      };
      get('outputs').append(expand);
    }
  }
  function refresh(force=false){
    current=null;
    get('draft').hidden=true;get('identity').hidden=true;
    get('fill').disabled=true;get('download').disabled=true;
    get('empty').hidden=false;get('state').textContent='Preview';
    status(issue,!!issue);
    const code=get('code').value.trim(),manual=mode==='hand';
    get('design').placeholder='Garden Breeze';
    if(issue||(!manual&&!code))return;
    if(manual&&(!get('design').value.trim()||!get('mount').checked)){
      if(force||touched)status('Add a name and confirm the two-key fitting to prepare this draft.');
      return;
    }
    try{
      const data=manual?null:decode(code);
      if(data){
        get('identity').hidden=false;
        get('model').textContent=data.name;
        get('meta').textContent='WindCraft '+(get('veins').checked?'2.6.0':data.version)+' or later';
        get('tile').src=pictures[data.art];
        get('tile').alt=data.original?data.name:data.art.toLowerCase()+' template';
        get('design').placeholder=data.name;
      }
      current=makeDraft({mode,code,name:get('design').value,about:get('about').value,credit:get('credit').value,notes:get('notes').value,mount:get('mount').checked,pieces:customFile?.pieces,veins:get('veins').checked});
    }catch(e){if(force||manual||code.length>3)status(e.message,true);return;}
    get('draft').hidden=false;get('empty').hidden=true;
    get('state').textContent=example?'Example':manual?'Custom sketch':'Vane code';
    get('fill').disabled=false;get('download').disabled=false;
    for(const k of Object.keys(labels))get('view-'+k).textContent=current[k];
    setRaw(raw);
    if(example)status('Example only. Before sharing, use your own design or a permitted remix.');
  }
  function choose(next){
    reading++;
    if(customFile){
      if(get('design').value===customFile.name)get('design').value='';
      customFile=null;
      get('customFile').hidden=true;
    }
    issue='';touched=false;
    mode=next;
    get('veins').checked=false;
    for(const id of ['pack','hand'])get(id).setAttribute('aria-pressed',String(id===mode));
    get('drawn').hidden=mode!=='hand';
    get('coded').hidden=mode!=='pack';
    if(mode==='hand'){example=false;get('mount').checked=false;}
    refresh();
  }
  get('pack').onclick=()=>choose('pack');get('hand').onclick=()=>choose('hand');
  for(const id of ['code','design','about','credit','notes','mount','veins']){
    get(id).addEventListener('input',()=>{
      if(id==='code'){reading++;issue='';example=false;get('fileNote').textContent=fileHelp;}
      touched=true;refresh();
    });
  }
  get('code').addEventListener('change',()=>refresh(true));
  get('example').onclick=()=>{
    reading++;issue='';example=true;get('veins').checked=false;get('fileNote').textContent=fileHelp;get('code').value='WV1-FART';refresh();
    if(window.innerWidth<=860)get('state').scrollIntoView({block:'center'});
  };
  async function load(files){
    const stamp=++reading;
    get('code').value='';get('veins').checked=false;issue='';example=false;refresh();
    try{
      const f=Array.from(files).filter(f=>/\.(?:txt|zip)$/i.test(f.name));
      if(f.length!==1)throw Error('Choose one vane pack ZIP or one Workshop.txt.');
      const data=await readChoice(f[0]);
      if(stamp!==reading)return;
      if(data.hand){
        choose('hand');
        get('veins').checked=!!data.veins;
        customFile=data;
        if(!get('design').value.trim())get('design').value=data.name;
        const info=get('customFile');
        info.hidden=false;
        info.textContent=data.name+' · '+data.pieces+(data.pieces===1?' piece':' pieces')+'. Check the mount below. Review the name and any notes you previously entered.';
        refresh(true);
        return;
      }
      get('veins').checked=!!data.veins;
      get('code').value=data.code;
    }catch(e){
      if(stamp!==reading)return;
      issue=e.message||'Could not read the file. Enter the vane code instead.';
    }
    refresh(true);
    if(issue)get('fileNote').textContent=issue;
    else get('fileNote').textContent='Vane code loaded. Check the name and add your own print notes.';
  }
  get('file').onchange=e=>{const files=Array.from(e.target.files);e.target.value='';if(files.length)load(files);};
  get('drop').onclick=()=>get('file').click();
  get('drop').ondragover=e=>{e.preventDefault();get('drop').classList.add('over');};
  get('drop').ondragleave=()=>get('drop').classList.remove('over');
  get('drop').ondrop=e=>{e.preventDefault();get('drop').classList.remove('over');load(e.dataTransfer.files);};
  get('download').onclick=()=>{
    if(!current||!local)return;
    const body=Object.keys(labels).map(k=>labels[k].toUpperCase()+'\n'+current[k]).join('\n\n');
    const url=URL.createObjectURL(new Blob([body+'\n'],{type:'text/plain;charset=utf-8'}));
    const a=document.createElement('a');a.href=url;a.download='WindCraft - Workshop draft.txt';a.click();
    setTimeout(()=>URL.revokeObjectURL(url),1200);
  };
  if(!local){
    get('fill').onclick=async ev=>{
      if(!ev.isTrusted||!current||!isUpload())return;
      get('fill').disabled=true;
      try{
        const undoable=await controls.fill(current);
        get('undo').hidden=!undoable;
        host.close();
        const summary=root.querySelector('.bar span');
        summary.textContent='Draft filled. Check the four fields and attach your files. Nothing was published.';
        root.querySelector('.bar button').textContent='Review WindCraft draft';
        root.querySelector('.bar').scrollIntoView({block:'center'});
      }catch(e){status(e.message,true);get('alert').scrollIntoView({block:'center'});}
      finally{get('fill').disabled=!current;}
    };
    get('undo').onclick=async ev=>{
      if(!ev.isTrusted)return;
      try{await controls.undo();get('undo').hidden=true;status('The original form text was restored.');
        root.querySelector('.bar button').textContent='Share a WindCraft vane';
        root.querySelector('.bar span').textContent='Original form restored.';
      }catch(e){status(e.message,true);}
      get('alert').scrollIntoView({block:'center'});
    };
  }
  refresh();
}
function addStyles(root){
  const css=document.createElement('style');css.textContent=style;root.appendChild(css);
}
function attach(){
  if(!isUpload()||window.top!==window)return;
  const name=document.querySelector('#pub-name');
  if(!name||!document.querySelector('#pub-tags')||!name.getClientRects().length)return;
  if(document.querySelector('[data-windcraft-share]'))return;
  const label=document.querySelector('label[for="pub-name"]');
  const wrap=document.createElement('div');wrap.setAttribute('data-windcraft-share','');
  const root=wrap.attachShadow({mode:'open'});addStyles(root);
  const bar=document.createElement('div');bar.className='bar';
  const launch=document.createElement('button');launch.type='button';launch.textContent='Share a WindCraft vane';
  const feedback=document.createElement('span');feedback.setAttribute('role','status');
  bar.append(launch,feedback);
  const dialog=document.createElement('dialog');dialog.setAttribute('aria-label','WindCraft · Share a tail vane');
  root.append(bar,dialog);
  (label||name.closest('label')||name).before(wrap);
  let built=false;
  launch.onclick=ev=>{
    if(!ev.isTrusted||!isUpload())return;
    if(!built){showPanel(root,dialog);built=true;}
    dialog.showModal();
  };
}
if (EXTENSION) {
  if(isUpload()&&window===window.top){
    const observer=new MutationObserver(()=>{
      if(!isUpload()){
        document.querySelector('[data-windcraft-share]')?.remove();
        return;
      }
      attach();
    });
    observer.observe(document.documentElement,{childList:true,subtree:true});
    attach();
  }
} else {
  addStyles(document.head);showPanel(document.getElementById('helper'));
}
