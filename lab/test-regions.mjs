// From lab/: node bundle.mjs --air && node test-regions.mjs [--cpu]
// Exercise only the local Studio file in fresh, offline browser contexts.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {chromium} from 'playwright';
import atlas from './wind-averages.json' with {type:'json'};
import {makeEngine} from './engine.js';
import {airPatterns} from './catalog.js';

const build=makeEngine(readFileSync(new URL('../work/air-core.wasm',import.meta.url),'base64'));
const studio=new URL('../dist/WindCraft Studio.html',import.meta.url).href;
const country=code=>atlas.countries.find(c=>c.code===code);
const area=(code,name)=>country(code).regions.find(r=>r.name===name);
const ireland=country('IRL'),dublin=area('IRL','Dublin'),usa=country('USA'),texas=area('USA','Texas');
const months=['Annual','January','February','March','April','May','June','July','August',
  'September','October','November','December'];
const display=(ms,unit,places=1)=>Number((ms*(unit==='mph'?3600/1609.344:3.6)).toFixed(places))+' '+unit;
const errors=[];
const browser=await chromium.launch({channel:process.env.WINDCRAFT_BROWSER||'msedge',headless:true,
  args:['--disable-background-networking','--disable-sync',...(process.argv.includes('--cpu')?['--disable-webgl']:[])]});

async function open({mobile=false,clock=false}={}){
  const page=await browser.newPage({offline:true,serviceWorkers:'block',acceptDownloads:true,
    isMobile:mobile,hasTouch:mobile,reducedMotion:'reduce',
    viewport:mobile?{width:320,height:680}:{width:1440,height:910}});
  page.setDefaultTimeout(10000);
  page.on('pageerror',e=>errors.push(e.message));
  await page.route(/^https?:/,request=>{errors.push(request.request().url());return request.abort();});
  await page.addInitScript(()=>{
    window.locationRequests=0;
    for(const key of ['getCurrentPosition','watchPosition']){
      if(navigator.geolocation)navigator.geolocation[key]=()=>{window.locationRequests++;};
    }
  });
  if(clock){
    await page.clock.install({time:new Date('2026-01-01T00:00:00Z')});
    await page.clock.pauseAt(new Date('2026-01-01T00:00:10Z'));
  }
  await page.goto(studio);
  const $=q=>page.locator(q);
  const click=q=>mobile?$(q).tap():$(q).click();
  const recipe=()=>$('#recipe').inputValue();
  const frames=()=>clock?page.clock.runFor(34):
    page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>r(true)))));
  const ready=async()=>{
    if(clock)await page.clock.runFor(300);
    else await frames();
    await $('#compareBlades').waitFor();
    assert(!await $('#message').isVisible(),await $('#message').textContent());
  };
  const save=async()=>{
    const [download]=await Promise.all([page.waitForEvent('download'),click('#save')]);
    const data=JSON.parse(readFileSync(await download.path(),'utf8'));
    await download.delete();return data;
  };
  const choose=async query=>{
    await click('#chooseWind');await $('#windSearch').fill(query);await $('#windSearch').press('Enter');
    assert(!await $('#modal').isVisible(),'No matching place for '+query);
  };
  const finish=async()=>{
    assert.equal(await page.evaluate(()=>window.locationRequests),0,'The picker must work without the device location');
    assert.equal(page.url(),studio);
    assert.deepEqual(errors,[]);
    await page.close();
  };
  await $('#chooseWind').waitFor();await frames();
  assert(!await $('#windPlace').isVisible());
  return {page,$,click,recipe,frames,ready,save,choose,finish};
}

async function checkPlace($,nation,place=nation,month=0,unit='km/h'){
  const speed=display(place.wind[month],unit);
  assert.equal(await $('#regionTitle').textContent(),place===nation?nation.name:place.name+', '+nation.name);
  assert((await $('#regionPrompt').textContent()).includes(months[month]+' · '+speed));
  assert.equal(await $('#previewWind').textContent(),speed);
  assert.equal(+await $('#num-wind').inputValue(),parseFloat(speed));
  assert.equal(await $('#useRegional').isVisible(),false);
  assert.equal(await $('#windRegion').isVisible(),nation.regions.length>0);
  assert.equal(+await $('#windRegion').inputValue(),nation.regions.indexOf(place)+1);
  assert.equal(await $('#windRegion option').count(),nation.regions.length+1);
  assert((await $('#windRegion option:checked').textContent()).includes(display(place.wind[0],unit)));
  assert.equal(+await $('#windMonth').inputValue(),month);
  const labels=place.wind.map((ms,i)=>months[i]+' · '+display(ms,unit));
  assert.deepEqual(await $('#windMonth option').allTextContents(),labels);
  const bars=await $('#monthBars button').evaluateAll(nodes=>nodes.map(b=>({
    label:b.getAttribute('aria-label'),pressed:b.getAttribute('aria-pressed'),
    height:b.querySelector('i').getBoundingClientRect().height
  })));
  assert.deepEqual(bars.map(b=>b.label),labels.slice(1));
  assert.deepEqual(bars.map(b=>b.pressed),months.slice(1).map((_,i)=>String(i+1===month)));
  const heights=bars.map(b=>b.height);
  assert(Math.min(...heights)>0);
  const max=Math.max(...place.wind.slice(1));
  assert.equal(heights[place.wind.slice(1).indexOf(max)],Math.max(...heights));
}

async function layout(page){
  const overflow=await page.evaluate(()=>{
    const elements=[document.documentElement,...document.querySelectorAll(
      '#regionalWind,#windPlace,#monthBars,#regionAdvice,#modal,#dialogBody,#placeMatches,#placeMatches button,#bladeList,#bladeList article')];
    return elements.filter(el=>el.clientWidth>0&&(el.scrollWidth>el.clientWidth+1||
      el.getBoundingClientRect().left< -1||el.getBoundingClientRect().right>innerWidth+1))
      .map(el=>el.id||el.tagName);
  });
  assert.deepEqual(overflow,[],'Horizontal overflow at '+page.viewportSize().width+'px: '+overflow.join(', '));
}

// Cross-check each rendered row against the engine, independently of the
// recommendation sorter. An unavailable layout must never have a Try button.
async function checkList($,settings,unit){
  const blocks=await $('#bladeList article').evaluateAll(rows=>rows.map(row=>({
    title:row.querySelector('h3').textContent,body:row.textContent,
    action:row.querySelector('button')?.getAttribute('aria-label')||null
  })));
  assert.equal(blocks.length,9);
  for(const [style,name,count,sweep] of airPatterns){
    const patch={style,count,sweep,...settings.double?{rear_count:count+2,rear_style:'match'}:{}};
    const row=blocks.find(x=>x.title.startsWith(name+' · '));
    assert(row,'Missing comparison row for '+name);
    const {report:r,plan}=build({...settings,...patch});
    const sides=[r.front,r.rear].filter(Boolean);
    const threshold=Math.max(...sides.map(x=>x.start_m_s));
    const flex=Number(Math.max(...sides.map(x=>x.tip_mm)).toFixed(2));
    assert(row.body.includes('Start '+display(threshold,unit,2)),row.body);
    assert(row.body.includes('Flex '+flex+' mm'),row.body);
    if(r.rear)assert(row.body.includes(Math.round(r.rear.wind_factor*100)+'%'));
    const matches=Object.entries(patch).every(([k,v])=>v===settings[k]);
    const eligible=!matches&&!plan.oversize.length&&sides.every(x=>x.starts)&&
      [r.clearance_margin_mm,r.stock_mount_margin_mm].every(x=>x==null||x>2)&&
      !r.warnings.some(w=>/stress|bending|deflection|lacks drive|torques do not oppose/i.test(w));
    assert.equal(row.action,eligible?'Try '+name:null,row.body);
  }
  return blocks;
}

async function desktop(){
  const {page,$,click,recipe,ready,save,choose,finish}=await open();
  const original=await save();
  await $('#chooseWind').press('Enter');
  assert(await $('#windSearch').evaluate(e=>e===document.activeElement));
  assert.equal(await $('#windSearch').getAttribute('autocomplete'),'off');
  assert.deepEqual((await $('#windCountry option').allTextContents()).slice(1),
    atlas.countries.map(c=>c.name+' · '+display(c.wind[0],'km/h')));
  await $('#windSearch').fill('zzzznomatches');await $('#windSearch').press('Enter');
  assert.match(await $('#placeCount').innerText(),/No matches/);
  assert.equal(await $('#placeMatches button').count(),0);
  for(const [query,result] of [['US',usa],['UK',country('GBR')],['Texas',texas],
    ['SAO PAULO',area('BRA','São Paulo')],['São Paulo',area('BRA','São Paulo')],
    ['Sor Trondelag',area('NOR','Sør-Trøndelag')],['Éire',ireland],['Ireland',ireland]]){
    await $('#windSearch').fill(query);
    assert.equal(await $('#placeMatches button:first-child span').evaluate(e=>e.firstChild.textContent),result.name,query);
    assert.equal(await $('#placeMatches button:first-child b').innerText(),display(result.wind[0],'km/h'));
  }
  await $('#windSearch').press('ArrowDown');
  assert(await $('#placeMatches button:first-child').evaluate(e=>e===document.activeElement));
  await page.keyboard.press('Enter');
  assert(await $('#windRegion').evaluate(e=>e===document.activeElement));
  await checkPlace($,ireland);await ready();
  assert.equal((await save()).settings.wind,ireland.wind[0]);
  await $('#windRegion').selectOption({index:ireland.regions.indexOf(dublin)+1});
  await checkPlace($,ireland,dublin);await ready();
  const advice=await $('#regionAdvice').innerText();
  assert.match(advice,/Suggested · Toroidal/);
  assert.match(advice,/Tip bend could fall from 1.76 mm to 1.53 mm/);
  assert.match(advice,/87% of the wind reaches the rear rotor/);
  assert.match(advice,/gap would rise from 1.93 mm to 2.16 mm/);
  assert.equal(await recipe(),original.code);
  await $('#monthBars button').nth(6).press('Space');
  await checkPlace($,ireland,dublin,7);
  await $('#windMonth').selectOption('4');await checkPlace($,ireland,dublin,4);
  await click('#windUnits');await checkPlace($,ireland,dublin,4,'mph');await ready();
  const monthly=await save();
  assert.deepEqual(monthly.settings,{...original.settings,wind:dublin.wind[4]});
  assert.equal(monthly.code,original.code);
  assert.doesNotMatch(JSON.stringify(monthly),/Dublin|Ireland/);
  await click('#compareBlades');
  assert((await $('#chosenWind').innerText()).includes('Dublin, Ireland · April average · '+display(dublin.wind[4],'mph')));
  await checkList($,monthly.settings,'mph');await page.keyboard.press('Escape');
  await $('#num-wind').fill('10');await $('#num-wind').press('Enter');await ready();
  assert.match(await $('#regionAdvice').innerText(),/Manual wind · 10 mph/);
  assert((await $('#useRegional').innerText()).includes(display(dublin.wind[4],'mph')));
  await click('#useRegional');await ready();await checkPlace($,ireland,dublin,4,'mph');
  assert.equal((await save()).settings.wind,dublin.wind[4]);
  await $('#windRegion').selectOption('0');await checkPlace($,ireland,ireland,4,'mph');
  await $('#windMonth').selectOption('0');await checkPlace($,ireland,ireland,0,'mph');
  await click('#windUnits');await checkPlace($,ireland);
  assert.equal(await recipe(),original.code);

  await click('#windSource');
  const source=await $('#dialogBody').innerText();
  for(const phrase of [atlas.period,'NASA POWER','MERRA-2','10 m','Natural Earth','CC BY 4.0','gust']){
    assert(source.includes(phrase),'Missing source information: '+phrase);
  }
  assert.match(source,/location is never requested/i);
  const links=await $('#dialogBody a').evaluateAll(nodes=>nodes.map(a=>[a.hostname,a.target,a.rel]));
  assert.deepEqual(links,['power.larc.nasa.gov','creativecommons.org','www.naturalearthdata.com']
    .map(host=>[host,'_blank','noopener noreferrer']));
  await click('#close');await click('#clearWind');
  assert(await $('#chooseWind').evaluate(e=>e===document.activeElement));
  assert(!await $('#windPlace').isVisible());
  assert.equal((await save()).settings.wind,ireland.wind[0],'Clearing the place should keep the selected wind');

  for(const [code,name,notice] of [['COL','Guainía',/Light wind/i],['HMD',null,/clearance/i]]){
    const c=country(code),place=name?area(code,name):c;
    if(name)await choose('Guainia');
    else{await click('#chooseWind');await $('#windCountry').selectOption(code);}
    await ready();await checkPlace($,c,place);
    assert.match(await $('#regionAdvice').innerText(),notice);
    assert(!await $('#tryBlades').isVisible());
    await click('#compareBlades');
    assert.equal(await $('#bladeList article').count(),9);
    assert.equal(await $('#bladeList button').count(),0);
    await click('#close');assert.equal(await recipe(),original.code);
  }

  // Open a real editable design with a custom tail, keyed bearings and a 1-inch pole.
  const custom=build({construction:'air',wind:5.7,style:'web',count:10,rear_count:13,rear_style:'fan',
  counter:false,clockwise:true,tail:'custom',vane_shape:'round',vane_text:'WEST',leaf_veins:true,phase:67,
  gap:15,pitch:58,thickness:1.2,ratio:93,fit:.11,diameter:184,bed:245,margin:7,bearing:true,keyed:true,base:'pole',pole_mm:25.4});
  const file={version:1,settings:custom.settings,code:custom.code,
    preview:{windUnit:'km/h',speed:'0.5',rearSpeed:'0.65'},u1:{brim:true,stabilize:false}};
  await click('#reset');await click('#open');
  await $('#readFile').setInputFiles({name:'design.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(file))});
  await click('#apply');await $('#modal').waitFor({state:'hidden'});
  await click('#chooseWind');await $('#windCountry').selectOption('USA');await checkPlace($,usa);
  await $('#windRegion').selectOption({index:usa.regions.indexOf(texas)+1});
  await ready();await checkPlace($,usa,texas);
  const held=await save();
  assert.deepEqual(held,{...file,settings:{...file.settings,wind:texas.wind[0]}});
  await click('#compareBlades');
  const list=await checkList($,held.settings,'km/h');
  assert.equal(await recipe(),custom.code);
  await click('#close');await click('#tryBlades');await ready();
  const selected=await save();
  const [style,,count,sweep]=airPatterns.find(([,name])=>list[0].action==='Try '+name);
  assert.deepEqual(selected.settings,{...held.settings,style,count,sweep,rear_count:count+2,rear_style:'match'});
  assert.equal(selected.code,build(selected.settings).code);
  assert.deepEqual(selected.preview,held.preview);assert.deepEqual(selected.u1,held.u1);
  assert(!await $('#tryBlades').isVisible());
  await click('#undo');await ready();assert.deepEqual(await save(),held);
  await click('#redo');await ready();assert.deepEqual(await save(),selected);
  await click('#compareBlades');
  const another=$('#bladeList button').first();
  const otherName=(await another.getAttribute('aria-label')).slice(4);
  await another.click();await ready();
  assert(!await $('#modal').isVisible());
  assert.equal((await save()).settings.style,airPatterns.find(([,name])=>name===otherName)[0]);
  await click('#undo');await ready();
  assert.deepEqual(await save(),selected);
  await click('[data-panel="hardware"]');
  await $('#num-bed').fill('120');await $('#num-bed').press('Enter');await ready();
  assert.match(await $('#regionAdvice').innerText(),/bed/i);
  assert(!await $('#tryBlades').isVisible());
  await click('#compareBlades');assert.equal(await $('#bladeList button').count(),0);
  assert.equal(await recipe(),selected.code);
  await click('#close');await click('#reset');assert(!await $('#windPlace').isVisible());
  await finish();
  console.log('Regional search, keyboard, annual and monthly means, unit changes, privacy, comparison, Try and history passed.');
}

async function interrupted(){
  // Halt the frame loop so that a click and an input blur can land in the same frame.
  const {page,$,click,recipe,ready,choose,finish}=await open({clock:true});
  const initial=await recipe();
  await choose('Texas');await ready();assert(await $('#tryBlades').isVisible());
  for(const action of ['#tryBlades','#compareBlades']){
    await $('#num-wind').fill('72');
    await click(action);
    assert(!await $('#modal').isVisible(),'Do not open an outdated comparison');
    await ready();
    assert.equal(await recipe(),initial,'Do not install an outdated pattern when a number field loses focus');
    assert.match(await $('#regionAdvice').innerText(),/72 km\/h/);
    assert(!await $('#tryBlades').isVisible());
    await click('#useRegional');await ready();
  }

  // Interrupt a partially completed comparison and several pending ones.
  await $('#windMonth').selectOption('1');await page.clock.runFor(103);
  assert(!await $('#compareBlades').isVisible());
  for(const month of ['7','8','12','2']){
    await $('#windMonth').selectOption(month);
    await page.clock.runFor(20);
    assert(!await $('#tryBlades').isVisible());
  }
  await click('#windUnits');await ready();
  await checkPlace($,usa,texas,2,'mph');
  assert((await $('#regionAdvice').innerText()).includes(display(texas.wind[2],'mph')));
  await click('#compareBlades');
  await checkList($,build({construction:'air',wind:texas.wind[2]}).settings,'mph');
  await click('#close');
  await $('#windMonth').selectOption('6');await page.clock.runFor(103);
  await click('#clearWind');await page.clock.runFor(500);
  assert(!await $('#windPlace').isVisible());
  assert.equal(await recipe(),initial);
  await finish();
  console.log('Pending edits, interrupted comparisons, rapid month selection and cancellation passed.');
}

async function mobile(){
  const {page,$,click,ready,finish}=await open({mobile:true});
  await click('#chooseWind');await layout(page);
  const c=country('SGP'),long=c.regions.reduce((a,b)=>a.name.length>b.name.length?a:b);
  await $('#windSearch').fill(long.name);await layout(page);
  await click('#placeMatches button:first-child');await ready();
  await checkPlace($,c,long);await layout(page);
  await click('#monthBars button:first-child');await ready();
  await checkPlace($,c,long,1);
  await click('#windUnits');await checkPlace($,c,long,1,'mph');
  await click('#compareBlades');await layout(page);
  assert.equal(await $('#bladeList article').count(),9);
  await click('#close');await click('#windSource');await layout(page);await click('#close');
  for(const width of [390,760,761,1024,320]){
    await page.setViewportSize({width,height:720});
    await $((width<=760?'#mobileWind':'#inspector')+' #regionalWind').waitFor();
    await layout(page);await checkPlace($,c,long,1,'mph');
  }
  await click('#clearWind');assert(!await $('#windPlace').isVisible());
  await finish();
  console.log('Touch selection and regional layouts passed from 320 to 1024 px.');
}

try{
  await desktop();
  await interrupted();
  await mobile();
}finally{await browser.close();}
