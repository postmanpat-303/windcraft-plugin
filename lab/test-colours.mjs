// From lab, run after node bundle.mjs --air. Test the actual Studio WASM, JSON, 3MF and browser interface.
import {chromium} from 'playwright';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {unzipSync,strFromU8} from 'fflate';
import {makeEngine} from './engine.js';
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
  if(name.endsWith('.model')||name.includes('pick_')||name.includes('model_settings'))assert.deepEqual(files[name],prev[name],name);
}
assert.equal(custom.code,basic.code);
assert.deepEqual(custom.parts.slice(0,2).map(p=>p.color),inks);
assert.deepEqual(custom.report,basic.report);
assert.deepEqual(custom.plan,basic.plan);
assert.deepEqual(custom.parts.slice(2),basic.parts.slice(2));
assert.deepEqual(build({mode:'code',code:custom.code}).settings.palette,'eclipse');
assert.equal(parseHex('  #abc '),'#AABBCC');
assert.equal(parseHex('000000'),'#000000');
for(const bad of ['#abcdef00','<b>bad!','1234','#12xxab','0','##fff','#🤍00']){
  assert.equal(parseHex(bad),null);
  assert.throws(()=>build({...basic.settings,rotor_colours:[bad,inks[1]]}));
  assert.throws(()=>build.saveU1({...basic.settings,rotor_colours:[inks[0],bad]}));
}
const split=unzipSync(bundleKit(custom,build({...custom.settings,layout:'fit'})));
const saved=JSON.parse(read(split,'WindCraft.json'));
assert.deepEqual(saved.preview.rotorColours,inks);
assert.deepEqual(saved.settings,basic.settings);
assert.deepEqual(designRecord(custom,{},undefined).preview,saved.preview);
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
  const s=build({...basic.settings,...p,rotor_colours:rgb}).settings;
  verifyProfile(unzipSync(build.saveU1(s)),rgb);
}
console.log('Verified exact U1 colours, unchanged geometry, all four profile arrays, separate 3MF materials, fit samples and legacy settings.');
const browser=await chromium.launch({...(process.env.WC_TEST_BRAVE?{executablePath:process.env.WC_TEST_BRAVE}:{channel:'msedge'}),
  headless:true,args:['--disable-background-networking','--disable-sync',process.argv.includes('--cpu')?'--disable-webgl':'--enable-unsafe-swiftshader']});
const errors=[];
try{
  const page=await browser.newPage({offline:true,serviceWorkers:'block',reducedMotion:'reduce',acceptDownloads:true,
    viewport:{width:1420,height:940}});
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
  const load=async file=>{
    await click('#open');
    await $('#readFile').setInputFiles({name:'test.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(file))});
    await click('#apply');
  };
  const hex=async(side,v)=>{await $('#'+side+'Hex').fill(v);await $('#'+side+'Hex').press('Enter');await frames();};
  const displayed=async()=>Promise.all(['front','rear'].map(side=>$('#'+side+'Hex').inputValue()));
  const sample=async()=>page.evaluate(()=>document.querySelector('#viewport canvas').toDataURL());
  await page.goto(new URL('../dist/WindCraft Studio.html',import.meta.url).href);
  await $('#patterns img').first().waitFor();await frames();
  await click('[data-palette="eclipse"]');
  const original=await save(),namedPicture=await sample();
  await click('#customColours summary');
  assert.deepEqual(await displayed(),['#F2EDDA','#273146']);
  await $('#frontColour').fill('#ff0000');await frames();
  await hex('rear','00f');
  assert.deepEqual(await displayed(),inks);
  assert.notEqual(await sample(),namedPicture);
  assert.equal(await $('#palette-name').innerText(),'Custom');
  assert.equal(await $('#colours button.on').count(),0);
  assert.match(await $('#colourRecipe').innerText(),/Eclipse/);
  const customFile=await save();
  assert.deepEqual(customFile.preview.rotorColours,inks);
  assert.deepEqual(customFile.settings,original.settings);
  assert.equal(customFile.code,original.code);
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
  const bad={...customFile,preview:{...customFile.preview,rotorColours:['#010203','invalid']}};
  await load(bad);assert.match(await $('#importError').innerText(),/rotor colours/);await click('#close');
  assert.deepEqual(await save(),customFile);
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
  console.log('Both rotor thumbnail colours, download, preview, ZIP, Undo/Redo, swap and JSON round trip passed.');
  for(const width of [1440,1024,768,390,320]){
    await page.setViewportSize({width,height:900});await frames();
    await $('#customColours').scrollIntoViewIfNeeded();
    assert(await $('#customColours').evaluate(el=>el.scrollWidth<=el.clientWidth+1),'width '+width);
    assert(await $('.colourWell').first().evaluate(el=>el.scrollWidth<=el.clientWidth+1),'well width '+width);
    assert(await $('#frontHex').evaluate(el=>el.scrollWidth<=el.clientWidth+1),'hex width '+width);
  }
  await click('label:has([data-key="double"])');assert(!await $('#rearColour').isVisible());assert(!await $('#swapColours').isVisible());
  await hex('front','112233');
  await click('label:has([data-key="double"])');assert.deepEqual(await displayed(),['#112233','#0000FF']);
  await click('[data-palette="berry"]');assert(!await $('#colourRecipe').isVisible());
  assert.equal((await save()).preview.rotorColours,undefined);
  await load(original);assert.deepEqual(await save(),original);
  assert.deepEqual(errors,[]);
  console.log('Named palette recovery, single rotor and narrow colour controls passed.');
}finally{await browser.close();}
