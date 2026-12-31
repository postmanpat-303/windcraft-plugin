// From lab, run after node bundle.mjs --air. Add --core-only to skip browser checks.
import {chromium} from 'playwright';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {unzipSync,strFromU8} from 'fflate';
import {makeEngine,convertRecipe,restoreDesign} from './engine.js';
import {bundleKit,designRecord} from './print.js';
import {parseHex} from './colours.js';

const build=makeEngine(readFileSync(new URL('../work/air-core.wasm',import.meta.url),'base64'));
const basic=build({construction:'air',bearing:false,gap:12,pitch:52,thickness:1,palette:'eclipse'});
const inks=['#FF0000','#0000FF'];
const custom=build({...basic.settings,rotor_colours:inks});
const files=unzipSync(build.saveU1(custom.settings)),prev=unzipSync(build.saveU1(basic.settings));
const read=(files,name)=>strFromU8(files[name]);
const profile=files=>JSON.parse(read(files,'Metadata/project_settings.config'));
const fields=['filament_colour','default_filament_colour','extruder_colour','filament_multi_colors'];
function verifyProfile(files,inks){
  const cfg=profile(files);
  for(const field of fields)assert.deepEqual(cfg[field].slice(0,2),inks);
  assert.equal(cfg.enable_support,'0');
  return cfg;
}
const old=profile(prev),cfg=verifyProfile(files,inks);
for(const field of fields){
  assert.deepEqual(cfg[field].slice(2),old[field].slice(2));
  cfg[field]=old[field];
}
assert.deepEqual(cfg,old);
for(const name of Object.keys(prev)){
  if(name==='3D/3dmodel.model'){
    const model=read(files,name);
    assert(model.includes(custom.code));
    assert.equal(model.replace(custom.code,basic.code),read(prev,name));
  }else if(name.endsWith('.model')||name.includes('pick_')||name.includes('model_settings')){
    assert.deepEqual(files[name],prev[name],name);
  }
}
assert(basic.code.endsWith('/eclipse'));
assert.equal(custom.code,basic.code+'~FF0000~0000FF');
assert.deepEqual(custom.parts.slice(0,2).map(p=>p.color),inks);
assert.deepEqual(custom.report,basic.report);
assert.deepEqual(custom.plan,basic.plan);
assert.deepEqual(custom.parts.slice(2),basic.parts.slice(2));
const fromCode=code=>build({construction:'air',mode:'code',code});
const restored=fromCode(custom.code);
assert.deepEqual(restored.settings,custom.settings);
assert.equal(restored.code,custom.code);
assert.deepEqual(restored.parts.slice(0,2).map(p=>p.color),inks);
assert.equal(fromCode(basic.code+'~ff0000~0000ff').code,custom.code);
assert.equal(fromCode(basic.code).settings.rotor_colours,undefined);
for(const suffix of ['~FF0000','~FF0000~','~fff~0000FF','~#FF0000~#0000FF','~FF0000~0000FF~000000','~FF0000~zzzzzz']){
  assert.throws(()=>fromCode(basic.code+suffix));
}
assert.throws(()=>convertRecipe(build({}).code+'~FF0000~0000FF'));
assert.equal(parseHex('  #abc '),'#AABBCC');
assert.equal(parseHex('000000'),'#000000');
for(const bad of ['#abcdef00','<b>bad!','1234','#12xxab','0','##fff','#🤍00']){
  assert.equal(parseHex(bad),null);
  assert.throws(()=>build({...basic.settings,rotor_colours:[bad,inks[1]]}));
  assert.throws(()=>build.saveU1({...basic.settings,rotor_colours:[inks[0],bad]}));
}
const split=unzipSync(bundleKit(custom,build({...custom.settings,layout:'fit'})));
const saved=JSON.parse(read(split,'WindCraft.json'));
assert.equal(saved.code,custom.code);
assert.deepEqual(saved.settings,custom.settings);
assert.deepEqual(restoreDesign(build,saved),custom.settings);
assert.equal(designRecord(custom,{},undefined).preview.rotorColours,undefined);
const originalFile=designRecord(basic,{windUnit:'mph'},{brim:true});
const legacy={...originalFile,preview:{...originalFile.preview,rotorColours:['#ff0000','#0000ff']}};
assert.deepEqual(restoreDesign(build,originalFile),basic.settings);
assert.deepEqual(restoreDesign(build,legacy),custom.settings);
assert.deepEqual(restoreDesign(build,{...saved,preview:legacy.preview}),custom.settings);
const mismatch={...basic.settings,diameter:192};
for(const bad of [{...legacy,settings:mismatch},{...saved,code:basic.code},
                  {...saved,settings:basic.settings},{...saved,code:custom.code.replace('FF0000','123456')}]){
  assert.throws(()=>restoreDesign(build,bad),/does not match/);
}
assert.throws(()=>restoreDesign(build,{...saved,preview:{rotorColours:[...inks].reverse()}}),/disagree/);
for(const bad of [null,{},'red',[],[inks[0]],[...inks,'#123456'],['#abc',inks[1]],[inks[0],null]]){
  assert.throws(()=>restoreDesign(build,{...legacy,preview:{rotorColours:bad}}),/rotor colours/);
  assert.throws(()=>restoreDesign(build,{...saved,settings:{...saved.settings,rotor_colours:bad}}),/rotor colours/);
}
for(const colour of inks){
  assert(read(split,'Start here.txt').includes(colour));
  const models=Object.keys(split).filter(k=>k.startsWith('Plates/')).map(k=>read(unzipSync(split[k]),'3D/3dmodel.model'));
  const model=models.find(xml=>xml.includes('displaycolor="'+colour+'"'));
  assert(model&&model.includes('pindex="0"'));
  const id=model.match(/basematerials id="(\d+)"/)[1];
  assert(model.includes(' pid="'+id+'"'));
}
const rgb=['#000000','#FFFFFF'];
for(const p of [{double:false},{bearing:true,keyed:true},{tail:'community',community_vane:'smiley',leaf_veins:true}]){
  const design=build({...basic.settings,...p,rotor_colours:rgb});
  const s=fromCode(design.code).settings;
  assert.deepEqual(s.rotor_colours,rgb);
  assert.equal(build(s).code,design.code);
  verifyProfile(unzipSync(build.saveU1(s)),rgb);
}
console.log('Verified WC2 colours, 2.6 migration, malformed and conflicting files, U1 colours, unchanged geometry, all four profile arrays, separate 3MF materials and fit samples.');
if(process.argv.includes('--core-only'))process.exit(0);
const browser=await chromium.launch({...(process.env.WC_TEST_BRAVE?{executablePath:process.env.WC_TEST_BRAVE}:{channel:'msedge'}),
  headless:true,args:['--disable-background-networking','--disable-sync',process.argv.includes('--cpu')?'--disable-webgl':'--enable-unsafe-swiftshader']});
const errors=[];
try{
  const page=await browser.newPage({offline:true,serviceWorkers:'block',reducedMotion:'reduce',acceptDownloads:true,
    viewport:{width:1420,height:940}});
  // Capture exactly what Copy code writes without touching the system clipboard.
  await page.addInitScript(()=>Object.defineProperty(navigator,'clipboard',{value:{
    writeText:async text=>{
      if(window.denyCopy)throw Error('Clipboard unavailable');
      window.copiedCode=text;
    }
  }}));
  page.setDefaultTimeout(11000);
  page.on('pageerror',e=>errors.push(String(e)));
  const $=q=>page.locator(q);
  const frames=()=>page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>r(true)))));
  const click=async q=>{await $(q).click();await frames();assert(!await $('#message').isVisible(),await $('#message').innerText());};
  const dump=async q=>{
    const [download]=await Promise.all([page.waitForEvent('download',{timeout:30000}),click(q)]);
    return readFileSync(await download.path());
  };
  const save=async()=>JSON.parse(await dump('#save'));
  const copy=async()=>{
    await page.evaluate(()=>{window.copiedCode=null;});
    await click('#copy');
    return page.evaluate(()=>window.copiedCode);
  };
  const load=async file=>{
    await click('#open');
    if(typeof file==='string')await $('#code').fill(file);
    else await $('#readFile').setInputFiles({name:'test.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(file))});
    await click('#apply');
  };
  const hex=async(side,v)=>{await $('#'+side+'Hex').fill(v);await $('#'+side+'Hex').press('Enter');await frames();};
  const displayed=async()=>Promise.all(['front','rear'].map(side=>$('#'+side+'Hex').inputValue()));
  const sample=async()=>page.evaluate(()=>document.querySelector('#viewport canvas').toDataURL());
  await page.goto(new URL('../dist/WindCraft Studio.html',import.meta.url).href);
  await $('#patterns img').first().waitFor();await frames();
  await click('[data-palette="eclipse"]');
  const original=await save(),namedPicture=await sample();
  assert.equal(await copy(),basic.code);
  await click('#customColours summary');
  assert.deepEqual(await displayed(),['#F2EDDA','#273146']);
  await $('#frontColour').fill('#ff0000');await frames();
  await hex('rear','00f');
  assert.deepEqual(await displayed(),inks);
  assert.notEqual(await sample(),namedPicture);
  assert.equal(await $('#palette-name').innerText(),'Custom');
  assert.equal(await $('#colours button.on').count(),0);
  assert.match(await $('#colourRecipe').innerText(),/custom rotor colours.*WindCraft 2\.7\.0\+/);
  assert.match(await $('#colourHelp').innerText(),/Copy code/);
  const customFile=await save();
  assert.equal(customFile.preview.rotorColours,undefined);
  assert.deepEqual(customFile.settings,{...original.settings,rotor_colours:inks});
  assert.equal(customFile.code,custom.code);
  const copied=await copy();
  assert.equal(copied,custom.code);
  assert.equal(copied,await $('#recipe').inputValue());
  assert.match(await $('#toast').innerText(),/copied with custom rotor colours/);
  await page.evaluate(()=>{window.denyCopy=true;});
  assert.equal(await copy(),null);
  assert.equal(await $('#recipe').evaluate(el=>el.value.slice(el.selectionStart,el.selectionEnd)),copied);
  await page.evaluate(()=>{window.denyCopy=false;});
  await load(original.code);assert.deepEqual(await save(),original);
  await load(copied);assert.deepEqual(await displayed(),inks);
  assert.match(await $('#toast').innerText(),/Custom rotor colours loaded/);
  assert.deepEqual(await save(),customFile);
  await click('#swapColours');assert.deepEqual(await displayed(),[...inks].reverse());
  await click('#undo');assert.deepEqual(await displayed(),inks);
  await click('#redo');assert.deepEqual(await displayed(),[...inks].reverse());
  await click('#swapColours');assert.deepEqual(await displayed(),inks);
  await hex('front','<bad>');assert(await $('#colourError').isVisible());assert.deepEqual(await displayed(),inks);
  await hex('front','ff0000');assert(!await $('#colourError').isVisible());
  await click('[data-style="toroidal"]');assert.deepEqual(await displayed(),inks);
  await click('#reset');assert(!await $('#colourRecipe').isVisible());
  await load(customFile);
  assert(!await $('#modal').isVisible(),await $('#importError').textContent());
  assert.deepEqual(await save(),customFile);
  // The last edit commits on blur when the user immediately clicks Copy code.
  const local={bed:245,margin:7,wind:5.7};
  await load({...original,settings:{...original.settings,...local}});
  await hex('front','#39dad3');
  await $('#rearHex').fill('7322b6');
  const example=await copy();
  assert.equal(example,original.code+'~39DAD3~7322B6');
  await load(example+'/25.4');
  const transfer=await copy();
  assert.equal(transfer,example+'/25.4');
  if(process.argv.includes('--show-code'))console.log(transfer);
  assert.deepEqual((await save()).settings,{...original.settings,...local,pole_mm:25.4,rotor_colours:['#39DAD3','#7322B6']});
  await load({...original,preview:{...original.preview,rotorColours:legacy.preview.rotorColours}});
  assert.deepEqual(await displayed(),inks);
  assert.deepEqual(await save(),customFile);
  assert.equal(await copy(),copied);
  for(const [bad,message] of [
    [{...customFile,preview:{rotorColours:['#010203','invalid']}},/rotor colours/],
    [{...customFile,preview:{rotorColours:[...inks].reverse()}},/disagree/],
    [{...customFile,code:original.code},/does not match/],
    [original.code+'~FF0000',/rotor colours/]
  ]){
    await load(bad);assert.match(await $('#importError').innerText(),message);await click('#close');
    assert.deepEqual(await save(),customFile);
  }
  await click('#export');
  const pack=unzipSync(await dump('#getZip'));
  assert.deepEqual(JSON.parse(read(pack,'WindCraft.json')),customFile);
  const project=unzipSync(await dump('#u1'));
  verifyProfile(project,inks);
  // Inspect the rendered plate art as well as the profile. The U1 project
  // places fit parts first, then the front and rear rotors.
  for(const [plate,channel] of [[2,0],[3,2]]){
    const graphic=Buffer.from(project['Metadata/plate_'+plate+'.png']).toString('base64');
    const hits=await page.evaluate(async({graphic,channel})=>{
      const img=new Image();img.src='data:image/png;base64,'+graphic;await img.decode();
      const c=document.createElement('canvas');c.width=img.width;c.height=img.height;
      const ctx=c.getContext('2d');ctx.drawImage(img,0,0);
      const px=ctx.getImageData(0,0,c.width,c.height).data;
      let total=0;
      for(let i=0;i<px.length;i+=4)if(px[i+3]&&px[i+channel]>px[i+1]+45&&px[i+channel]>px[i+2-channel]+45)total++;
      return total;
    },{graphic,channel});
    assert(hits>500,'No custom rotor colour in U1 preview '+plate);
  }
  console.log('Clipboard, manual copy, WC2 paste, 2.6 import, conflicting file recovery, thumbnails, ZIP, Undo/Redo, swap and JSON round trip passed.');
  for(const width of [1440,1024,768,390,320]){
    await page.setViewportSize({width,height:900});await frames();
    await $('#customColours').scrollIntoViewIfNeeded();
    assert(await $('#customColours').evaluate(el=>el.scrollWidth<=el.clientWidth+1),'width '+width);
    assert(await $('.colourWell').first().evaluate(el=>el.scrollWidth<=el.clientWidth+1),'well width '+width);
    assert(await $('#frontHex').evaluate(el=>el.scrollWidth<=el.clientWidth+1),'hex width '+width);
  }
  await click('label:has([data-key="double"])');assert(!await $('#rearColour').isVisible());assert(!await $('#swapColours').isVisible());
  await hex('front','112233');
  const single=await copy();
  assert(single.endsWith('/eclipse~112233~0000FF'));
  await load(original.code);await load(single);assert(!await $('#rearColour').isVisible());
  await click('label:has([data-key="double"])');assert.deepEqual(await displayed(),['#112233','#0000FF']);
  await click('[data-palette="berry"]');assert(!await $('#colourRecipe').isVisible());
  assert.equal((await save()).settings.rotor_colours,undefined);
  assert.equal((await copy()).includes('~'),false);
  await load(original);assert.deepEqual(await save(),original);
  assert.deepEqual(errors,[]);
  console.log('Named palette recovery, single rotor and narrow colour controls passed.');
}finally{await browser.close();}
