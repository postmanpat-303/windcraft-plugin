// From lab/: node bundle.mjs --air && node test-air.mjs [--cpu | --core-only]
// Downloads stay in the temporary browser context. Never touch the original release.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {chromium} from 'playwright';
import {unzipSync,strFromU8} from 'fflate';
import {makeEngine,convertRecipe} from './engine.js';
import {airPatterns} from './catalog.js';
import {bundleKit,printParts} from './print.js';
import {offset,visible} from './render.js';
import presets from '../presets.json' with {type:'json'};
import extraPairs from '../air-presets.json' with {type:'json'};

const core=file=>makeEngine(fs.readFileSync('../work/'+file+'-core.wasm','base64'));
const build=core('air');
const samples=JSON.parse(fs.readFileSync('../tests/air_wc1.json','utf8'));
const previous=fs.existsSync('../work/studio-core.wasm')?core('studio'):null;
function legacy(input){
  const saved=samples[input.preset??'default'];
  assert.ok(saved && saved.code.startsWith('WC1/'));
  if(!previous)return structuredClone(saved);
  const result=previous(input);
  assert.equal(result.code,saved.code);
  assert.deepEqual(result.settings,saved.settings);
  return result;
}
const air={construction:'air',pitch:52,thickness:1};
const retiredBrand=/WindCraft[\s_-]*Air\b|\bClassic\b/i;
const defaultKit=build(air),classic=legacy({});
assert.match(defaultKit.code,/^WC2\/sunflower\/match\/9\/180\/85\/12\/14\/52\/55\/1\/12\/12\//);
assert(defaultKit.plan.items.some(p=>p.name==='D8 printed axle'));
assert.doesNotMatch(defaultKit.shopping.join(' '),/M8|608/);
assert.match(classic.code,/^WC1\//);
assert.equal(presets.length,13);
const airRecipes=[...presets,...extraPairs];
assert.equal(airRecipes.length,15);
assert.equal(airPatterns.length,9);
const fromCode=code=>build({mode:'code',code});
for(const tail of ['leaf','arrow','community','custom']){
  const defaultOn=tail==='leaf'||tail==='arrow';
  const original=build({...air,tail});
  const changed=build({...air,tail,leaf_veins:!defaultOn});
  const restored=fromCode(changed.code);
  assert.equal(build({...air,tail,leaf_veins:null}).code,original.code);
  assert.notEqual(changed.code,original.code);
  assert.equal(restored.code,changed.code);
  assert.equal(restored.settings.leaf_veins,!defaultOn);
  assert.equal(changed.vaneCode,original.vaneCode);
  const volume=kit=>kit.parts.find(p=>p.name.endsWith(' tail')).volume;
  assert(defaultOn?volume(original)>volume(changed):volume(original)<volume(changed),tail);
  assert.equal(volume(restored),volume(changed));
}
const steelCode=convertRecipe(classic.code);
assert.equal(build({...air,bearing:true,gap:10}).code,steelCode);
const trial=build({...air,bearing:true,keyed:true,pole_mm:25.4});
assert.equal(+trial.code.split('/')[3],27);
assert.equal(fromCode(trial.code).settings.keyed,true);
assert(trial.plan.items.some(p=>p.name==='Axle key'));
const shaft=trial.parts.find(p=>p.name==='D7.9 printed axle');
assert(shaft&&!shaft.hardware&&visible(shaft,'rotors'));
assert.deepEqual(offset(shaft),[0,0,132]);
assert.match(trial.shopping.join(' '),/608/);
assert.doesNotMatch(trial.shopping.join(' '),/M8|washer|locknut/i);
for(const p of presets){
  const old=legacy({mode:'preset',preset:p.id});
  const fresh=fromCode(convertRecipe(old.code));
  assert(fresh.code.startsWith('WC2/'));
  assert.equal(fresh.settings.style,old.settings.style);
  assert.equal(fresh.settings.pitch,52);
  assert.equal(fresh.settings.thickness,1);
}
for(const p of airRecipes){
  const fresh=build({...air,mode:'preset',preset:p.id,pitch:57,thickness:1.2});
  assert.equal(fresh.settings.pitch,57);
  assert.equal(fresh.settings.thickness,1.2);
  assert.equal(fromCode(fresh.code).code,fresh.code);
}
assert.throws(()=>build({construction:'classic',style:'fan'}));
assert.throws(()=>build({...air,pitch:49}));
assert.throws(()=>build({...air,thickness:1.5}));
assert.throws(()=>build({construction:'classic',thickness:1}));

function inspectArchive(bytes,k){
  const files=unzipSync(bytes);
  const text=name=>strFromU8(files[name]);
  const saved=JSON.parse(text('WindCraft.json'));
  assert(k.code.startsWith('WC2/'));
  assert.equal(saved.code,k.code);
  assert.equal(saved.settings.keyed,k.settings.keyed);
  assert.equal(fromCode(saved.code).code,saved.code);
  assert.deepEqual(JSON.parse(text('Wind estimates.json')),k.report);
  const notes=text('Start here.txt');
  assert.match(notes,/^WindCraft +\/ +WC2\//);
  assert.match(notes,/^WHAT YOU WILL NEED$/m);
  assert.doesNotMatch(notes,retiredBrand);
  assert(notes.includes(k.code));
  assert.match(notes,/supports off/);
  assert.doesNotMatch(notes,/Support the pitched|Support pitched|WC1\//);
  if(k.settings.keyed){
    assert.match(notes,/trial/i);
    assert.doesNotMatch(notes,/M8\b|M8x/i);
  }
  if(!k.settings.bearing&&k.settings.base==='stake')assert.match(notes,/No additional hardware needed/);
  for(const entry of [...k.shopping,...k.workshop])assert(notes.includes(entry));
  const models=name=>strFromU8(unzipSync(files[name])['3D/3dmodel.model']);
  assert.equal(models('Check fit first.3mf').match(/<object /g).length,3);
  const stls=Object.keys(files).filter(name=>name.endsWith('.stl'));
  const plates=Object.keys(files).filter(name=>name.startsWith('Plates/'));
  assert.equal(plates.length,k.plan.plates);
  assert.equal(stls.length,k.plan.items.length);
  const parts=printParts(k);
  for(const name of plates){
    const number=Number(name.match(/Plate (\d+)/)[1]);
    const xml=models(name),assigned=parts.filter(p=>p.plate===number);
    assert.match(xml,/<metadata name="Application">WindCraft<\/metadata>/);
    assert.doesNotMatch(xml,retiredBrand);
    assert.match(xml,/unit="millimeter"/);
    assert.equal(xml.match(/<item /g).length,assigned.length);
    assert.equal(xml.match(/<triangle /g).length,assigned.reduce((n,p)=>n+p.f,0));
    for(const p of assigned){
      assert(!p.hardware&&xml.includes('name="'+p.name+'"'));
      const stl=files['Individual parts/'+p.name+'.stl'];
      assert.match(strFromU8(stl.subarray(0,80)),/^WindCraft mm \| /);
      const view=new DataView(stl.buffer,stl.byteOffset,stl.byteLength);
      assert.equal(view.getUint32(80,true),p.f);
      assert.equal(stl.length,84+50*p.f);
      let floor=Infinity;
      for(let j=0;j<p.f;j++)for(let v=0;v<3;v++){
        const z=view.getFloat32(104+50*j+12*v,true);
        assert(Number.isFinite(z)&&z>=-0.0001);
        floor=Math.min(floor,z);
      }
      assert(Math.abs(floor)<0.0001,p.name+' does not touch the bed');
    }
  }
}
for(const [style,,count,sweep] of airPatterns){
  const k=build({...air,style,count,rear_count:count+2,sweep,layout:'assembly'});
  const restored=fromCode(k.code);
  assert.deepEqual(k.report,restored.report);
  for(let i=0;i<2;i++)assert.deepEqual(k.parts[i].pos,restored.parts[i].pos);
  inspectArchive(bundleKit(k,build({...k.settings,layout:'fit'})),k);
}
function inspectProject(bytes,k,{brim=false,stabilize=true}={}){
  const files=unzipSync(bytes),text=name=>strFromU8(files[name]);
  const profile=JSON.parse(text('Metadata/project_settings.config'));
  assert.match(profile.printer_model,/Snapmaker U1/);
  assert.equal(profile.enable_support,'0');
  assert.equal(profile.brim_type,brim?'outer_only':'no_brim');
  assert.equal(+profile.brim_width,brim?2:0);
  assert.equal(+profile.prime_tower_brim_width,0);
  assert.deepEqual(profile.post_process,[]);
  const main=text('3D/3dmodel.model'),config=text('Metadata/model_settings.config');
  assert.doesNotMatch(main+config,retiredBrand);
  assert(main.includes(k.code+'</metadata>'));
  const objects=[...config.matchAll(/<object id="(\d+)">([\s\S]*?)<\/object>/g)];
  const rows=new Map();
  for(const [,id,xml] of objects){
    const attrs=Object.fromEntries([...xml.matchAll(/<metadata key="([^"]+)" value="([^"]*)"\/>/g)].map(m=>m.slice(1)));
    assert.equal(attrs.enable_support,'0',attrs.name);
    assert(!rows.has(attrs.name),attrs.name);
    rows.set(attrs.name,attrs);
    const part=xml.match(/<part id="(\d+)"/)[1];
    assert(main.includes('<item objectid="'+id+'" printable="1"'));
    assert(text('3D/Objects/part_'+part+'.model').includes('<triangle '));
  }
  for(const p of k.parts){
    if(p.hardware){assert(!rows.has(p.name));continue;}
    const row=rows.get(p.name);assert(row,p.name);
    const fitting=/^(Mast|Ground stake)/.test(p.name)?6:/^(Swivel yoke|Middle 608 support|Middle thrust sleeve)/.test(p.name)?4:0;
    const width=p.isRotor?(brim?2:0):stabilize?fitting:0;
    assert.equal(row.brim_type,width?'outer_only':'no_brim',p.name);
    assert.equal(+row.brim_width,width,p.name);
    if(p.name.endsWith(' key'))assert(rows.has('Spare / '+p.name));
  }
  assert.equal([...rows.keys()].filter(name=>/^(Front|Rear) \/ /.test(name)).length,k.settings.double?6:3);
  assert.equal(rows.size,k.plan.items.length+(k.settings.double?6:3)+k.plan.items.filter(p=>p.name.endsWith(' key')).length);
  assert(config.includes('fit samples'));
}
for(const pole_mm of [12,12.7,16,19.05,20,22,25,25.4,28,30,32]){
  const k=build({...air,pole_mm});
  assert.equal(fromCode(k.code).settings.pole_mm,pole_mm);
  assert.equal(k.code.split('/').length,pole_mm===20?17:18);
  assert(k.shopping.some(line=>line.includes(pole_mm+' mm outside diameter')));
  assert(k.workshop.some(line=>line.includes('socket bore')));
}
assert.throws(()=>build({...air,pole_mm:32.01}));
assert.throws(()=>build.saveU1({...air,pole_mm:11}));
assert.throws(()=>build.saveU1(classic.settings));
for(const options of [{...air,pole_mm:19.05},{...air,base:'clamp',tail:'arrow',bearing:true},trial.settings,
  {...air,bearing:false,base:'stake',gap:14},{...air,double:false,base:'none'}]){
  const k=build(options);
  inspectArchive(bundleKit(k,build({...k.settings,layout:'fit'})),k);
  inspectProject(build.saveU1(k.settings),k);
  if(['stake','pole'].includes(k.settings.base)){
    for(const choice of [{brim:true},{brim:true,stabilize:false},{stabilize:false}]){
      inspectProject(build.saveU1(k.settings,choice),k,choice);
    }
  }
}
console.log('Nine WindCraft styles, 15 presets, 13 older recipe conversions, 11 pole sizes, STL/3MF geometry, U1 projects and workshop notes passed');
if(process.argv.includes('--core-only'))process.exit(0);

const browser=await chromium.launch({channel:process.env.WINDCRAFT_BROWSER||'msedge',headless:true,
  args:['--disable-background-networking','--disable-sync',...(process.argv.includes('--cpu')?['--disable-webgl']:[])]});
try{
  const errors=[];
  const page=await browser.newPage({viewport:{width:1440,height:910},acceptDownloads:true});
  page.setDefaultTimeout(10000);
  page.on('pageerror',e=>{errors.push(e.message);console.error(e.message)});
  await page.route(/^https?:/,r=>{errors.push(r.request().url());r.abort()});
  const open=field=>page.goto(pathToFileURL(resolve('../dist/WindCraft Studio.html')).href+field);
  const $=q=>page.locator(q);
  const idle=()=>page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>r(true)))));
  const click=async q=>{await $(q).click();await idle();assert(!await $('#message').isVisible(),await $('#message').textContent());};
  const code=()=>$('#recipe').inputValue();
  const download=async q=>{
    const evt=page.waitForEvent('download',{timeout:30000});await click(q);
    const item=await evt;
    assert.match(item.suggestedFilename(),/^WindCraft-/);
    assert.doesNotMatch(item.suggestedFilename(),retiredBrand);
    return fs.readFileSync(await item.path());
  };
  const number=async(k,value)=>{
    const input=$('#num-'+k);await input.fill(String(value));await input.press('Enter');await idle();
  };
  const importCode=async data=>{
    await click('#open');
    if(typeof data==='string')await $('#code').fill(data);
    else await $('#readFile').setInputFiles({name:'design.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(data))});
    const before=await code();
    await click('#apply');
    if((typeof data==='string'?data:data.code).startsWith('WC1/')){
      assert.equal(await code(),before);
      assert.equal(await $('#apply').textContent(),'Convert design');
      await click('#apply');
    }
    assert(!await $('#modal').isVisible(),await $('#importError').textContent());
  };
  await open('');
  await $('#results table').first().waitFor();
  assert.equal(await page.title(),'WindCraft');
  assert.equal(await $('.brand').textContent(),'WindCraft');
  const support=page.getByRole('link',{name:/Buy me a coffee/i});
  assert.equal(await support.count(),1);
  assert.equal(await support.getAttribute('href'),'https://buymeacoffee.com/postmanpat');
  assert.equal(await support.getAttribute('target'),'_blank');
  assert.equal(await support.getAttribute('rel'),'noopener noreferrer');
  assert(await support.isVisible());
  assert.doesNotMatch(await $('body').innerText(),retiredBrand);
  await idle();
  const image=()=>page.evaluate(()=>{
    const source=document.querySelector('#viewport canvas'),sample=document.createElement('canvas');
    sample.width=sample.height=96;
    sample.getContext('2d').drawImage(source,0,0,96,96);
    return sample.toDataURL();
  });
  console.log('Renderer',await page.evaluate(()=>document.querySelector('#viewport canvas').getContext('webgl2')?'WebGL2':'Canvas'));
  const startImage=await image();
  assert(startImage.length>1500,'The initial view appears blank');
  assert.equal(await code(),defaultKit.code);
  assert.equal(await $('[data-style]:visible').count(),9);
  for(const [style] of airPatterns){
    await click('[data-style="'+style+'"]');
    assert((await code()).startsWith('WC2/'+style+'/'));
  }
  const fan=await code();
  assert(fan.includes('/9/11/52/40/1/'));
  const fanImage=await image();
  assert.notEqual(fanImage,startImage);
  await click('[data-view="assembly"]');await click('[data-view="exploded"]');
  await click('[data-view="plates"]');await click('#platebar button:last-child');await click('[data-view="rotors"]');
  await click('#play');await page.waitForFunction(()=>+document.getElementById('time').value>1);await click('#play');
  assert.notEqual(await image(),fanImage);
  await click('#export');
  assert.match(await $('#dialogBody').textContent(),/supports off/);
  inspectArchive(await download('#getZip'),fromCode(fan));
  const saved=JSON.parse(await download('#save'));
  assert.equal(await $('[data-build]').count(),0);
  assert.doesNotMatch(await page.locator('body').innerText(),/Classic|WC1/);
  await click('#undo');assert.notEqual(await code(),fan);
  await click('#redo');assert.equal(await code(),fan);
  await importCode(saved);assert.equal(await code(),fan);
  await importCode({version:1,code:classic.code,settings:classic.settings});
  assert.equal(await code(),steelCode);
  await importCode(fan);assert.equal(await code(),fan);
  await importCode(classic.code);assert.equal(await code(),steelCode);
  const older={...fromCode(steelCode).settings};
  delete older.keyed;
  await importCode({version:1,code:steelCode,settings:older});
  assert.equal(await code(),steelCode);
  await click('[data-panel="hardware"]');
  assert(await $('#axle608').isVisible()&&!await $('#keyed').isChecked());
  assert.match(await $('#shopping').textContent(),/M8/);
  await click('#poleSizes button[value="19.05"]');
  assert.equal(await $('#num-pole_mm').inputValue(),'19.05');
  assert((await code()).endsWith('/19.05'));
  await number('pole_mm',25.4);
  const poleCode=await code();
  assert(poleCode.endsWith('/25.4'));
  const pole=fromCode(poleCode);
  assert.deepEqual(await $('#shopping li').allTextContents(),pole.shopping);
  assert.equal(await $('#copyList').evaluate(button=>button.previousElementSibling.textContent),'What you will need');
  assert.deepEqual((await $('#workshop li').allTextContents()).slice(0,-1),pole.workshop);
  assert(!await $('#rotorBrim').isChecked());
  assert(await $('#stabilize').isChecked());
  await click('#workshopList');
  assert.equal(await $('#dialogBody h2').first().textContent(),'What you will need');
  const notes=(await download('#saveList')).toString('utf8');
  assert.match(notes,/^WHAT YOU WILL NEED$/m);
  assert.match(notes,/Rotor brims off.*Tall fittings use 4–6 mm/);
  assert.match(notes,/^WindCraft · WC2\//);
  assert.doesNotMatch(notes,retiredBrand);
  for(const line of [poleCode,...pole.shopping,...pole.workshop])assert(notes.includes(line));
  await click('#close');
  inspectProject(await download('#u1'),pole);
  await click('label[for="rotorBrim"]');
  await click('label[for="stabilize"]');
  const custom={brim:true,stabilize:false};
  assert.match(await $('#workshop').textContent(),/2 mm outer rotor brims on.*Fitting brims off/);
  inspectProject(await download('#u1'),pole,custom);
  const brimFile=JSON.parse(await download('#save'));
  assert.deepEqual(brimFile.u1,custom);
  await importCode(poleCode);
  assert(!await $('#rotorBrim').isChecked());
  assert(await $('#stabilize').isChecked());
  await importCode(brimFile);
  assert(await $('#rotorBrim').isChecked());
  assert(!await $('#stabilize').isChecked());
  await page.selectOption('[data-key="base"]','clamp');await idle();
  assert(!await $('#pole').isVisible());
  assert.equal((await code()).split('/').length,17);
  assert.match(await $('#shopping').textContent(),/M6/);
  await importCode(poleCode);
  assert.equal(await code(),poleCode);
  await click('label[for="keyed"]');
  const trialFile=JSON.parse(await download('#save'));
  assert.equal(trialFile.settings.keyed,true);
  assert.match(await $('#axleHint').textContent(),/Trial only.*7\.90 mm/);
  assert.doesNotMatch(await $('#shopping').textContent(),/M8/);
  inspectProject(await download('#u1'),fromCode(trialFile.code));
  await click('[data-axle="printed"]');
  assert(!await $('#axle608').isVisible());
  assert.equal(fromCode(await code()).settings.keyed,false);
  await importCode(trialFile.code);
  assert(await $('#keyed').isChecked());
  await page.selectOption('[data-key="base"]','none');await idle();
  assert(!await $('#axle608').isVisible());
  assert.equal(fromCode(await code()).settings.keyed,false);
  await importCode(trialFile);
  assert.equal(await code(),trialFile.code);
  assert(await $('#keyed').isChecked());
  await click('label[for="keyed"]');assert.equal(await code(),poleCode);
  await click('#reset');
  assert.equal(await code(),defaultKit.code);
  for(const [key,min,max] of [['pitch','50','62'],['thickness','0.8','1.4']]){
    for(const element of await $('[data-key="'+key+'"]').all()){
      assert.equal(await element.getAttribute('min'),min);
      assert.equal(await element.getAttribute('max'),max);
    }
  }
  await number('pitch',57);await number('thickness',1.2);
  assert.equal(await $('#presets button').count(),15);
  for(const [i,p] of airRecipes.entries()){
    if(i===8)await click('#morePairs');
    await click('#presets button:nth-child('+(i+1)+')');
    assert.equal(await code(),build({...air,mode:'preset',preset:p.id,pitch:57,thickness:1.2}).code);
  }
  await click('#motionOptions summary');
  for(let i=1;i<=6;i++){
    await click('#looks button:nth-child('+i+')');
    const fields=(await code()).split('/');
    assert.equal(fields[8],'57');assert.equal(fields[10],'1.2');
    await click('#patternCheck');assert(await $('#finding').textContent());await click('#close');
  }
  await click('#shuffle');assert((await code()).startsWith('WC2/'));
  await click('#reset');assert.equal(await code(),defaultKit.code);
  await number('diameter',240);await number('thickness',.8);await number('wind',72);
  assert.match(await $('#results .state').textContent(),/Review clearance|Review stiffness/);
  await click('#export');
  assert(await $('#dialogBody .state.bad').count()>0);
  await click('#close');await click('#reset');
  await click('[data-panel="hardware"]');await click('[data-axle="printed"]');
  await number('bed',120);await click('#export');
  assert.equal(await $('#getZip').textContent(),'Adjust bed or size');
  await click('#close');
  inspectProject(await download('#u1'),fromCode(await code()));
  await click('#reset');
  for(const [width,height] of [[1280,720],[1024,768],[861,900],[860,900],[820,900],[761,900],[760,900],[390,844],[350,680],[320,680]]){
    await page.setViewportSize({width,height});await idle();
    assert(await support.evaluate(a=>{
      const box=a.getBoundingClientRect(), rest=document.querySelector('#actions').getBoundingClientRect();
      return box.left>=0 && box.right<=rest.left && box.top>=0 && box.bottom<=document.querySelector('header').getBoundingClientRect().bottom
        && a.contains(document.elementFromPoint(box.x+box.width/2,box.y+box.height/2));
    }), 'Coffee link must be visible and separate from file controls at '+width+'px');
    assert(await page.evaluate(()=>document.body.scrollWidth<=innerWidth+1));
    assert(await page.evaluate(()=>[...document.querySelectorAll('#patterns button,#poleSizes button')].every(b=>b.scrollWidth<=b.clientWidth+1)));
  }
  for(const [hash,prefix] of [['pair=midnight-tide','WC2/optical/web/'],['pair=fan-duet','WC2/fan/match/'],['look=hover','WC2/optical/'],['kit=post-clamp','WC2/snowflake/match/9/180/96/6/8/']]){
    await page.goto('about:blank');await open('#'+hash);
    await $('#results table').first().waitFor();
    assert((await code()).startsWith(prefix));
  }
  assert.deepEqual(errors,[]);
  console.log('Offline Studio passed WindCraft branding, U1 download, pole controls, import, undo, playback, effects, print downloads and responsive layout');
}finally{await browser.close()}
