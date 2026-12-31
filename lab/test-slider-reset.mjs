// From lab, run after node bundle.mjs --air. No live browser profile.
import {chromium} from 'playwright';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';

const browser=await chromium.launch({...(process.env.WC_TEST_BRAVE?{executablePath:process.env.WC_TEST_BRAVE}:{channel:'msedge'}),
  headless:true,args:['--disable-background-networking','--disable-sync','--disable-webgl']});
const errors=[];
async function run(mobile){
  const page=await browser.newPage({offline:true,serviceWorkers:'block',reducedMotion:'reduce',acceptDownloads:true,
    hasTouch:mobile,isMobile:mobile,viewport:mobile?{width:390,height:850}:{width:1400,height:910}});
  page.setDefaultTimeout(7500);
  page.on('pageerror',e=>errors.push(String(e)));
  const $=q=>page.locator(q);
  const frames=()=>page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>r(true)))));
  const click=async q=>{await $(q).click();await frames();};
  const range=k=>$('input[type=range][data-key="'+k+'"]');
  const val=async k=>Number(await $('#num-'+k).inputValue());
  const set=async(k,v)=>{
    const text=$('#num-'+k);
    await text.fill(String(v));await text.press('Enter');await frames();
    assert.equal(+await range(k).inputValue(),v,k+' input');
  };
  const save=async()=>{
    const [download]=await Promise.all([page.waitForEvent('download'),click('#save')]);
    return JSON.parse(readFileSync(await download.path(),'utf8'));
  };
  async function handle(k){
    const r=range(k);
    await r.evaluate(el=>el.scrollIntoView({block:'center',behavior:'instant'}));await frames();
    const [x,y]=await r.evaluate(el=>{
      const b=el.getBoundingClientRect(),width=14;
      return [b.x+width/2+(b.width-width)*(+el.value-Number(el.min))/(+el.max-Number(el.min)),b.y+b.height/2];
    });
    if(mobile){await page.touchscreen.tap(x,y);await page.touchscreen.tap(x,y);}
    else await page.mouse.dblclick(x,y,{delay:36});
    await frames();
  }
  await page.goto(new URL('../dist/WindCraft Studio.html',import.meta.url).href);
  await $('#patterns img').first().waitFor();
  await frames();
  const baseline=await save();
  const initial=baseline.settings;
  const cases={diameter:240,ratio:100,count:18,rear_count:16,pitch:50,sweep:45,thickness:1.3,gap:16,phase:250,
    fit:-.08,pole_mm:25.4,bed:300,margin:7,wind:28.2};
  assert.equal(await $('input[type=range][data-key]').count(),Object.keys(cases).length);
  for(const [k,v] of Object.entries(cases)){
    if(k==='fit')await click('[data-panel="hardware"]');
    const d=k==='wind'?14.4:initial[k];
    await set(k,v);await handle(k);
    assert.equal(await val(k),d,'Reset '+k);
    assert.deepEqual((await save()).settings,initial,'Only '+k+' should change');
    await click('#undo');assert.equal(await val(k),v,'Undo '+k);
    await click('#redo');assert.equal(await val(k),d,'Redo '+k);
  }
  await click('[data-panel="rotor"]');
  await set('diameter',120);await handle('diameter');assert.equal(await val('diameter'),180);
  if(mobile){await page.close();console.log('All 14 touch double-taps and Undo passed.');return;}
  await $('#time').press('ArrowRight');assert.notEqual(await $('#time').inputValue(),'0');
  await $('#time').press('Enter');assert.equal(await $('#time').inputValue(),'0');
  await click('[data-style="toroidal"]');
  await set('diameter',240);await set('count',18);await set('rear_count',16);
  await set('pitch',50);await set('ratio',100);
  const before=await save();
  await handle('count');
  assert.deepEqual((await save()).settings,{...before.settings,count:10});
  await handle('rear_count');assert.equal(await val('rear_count'),12);
  await $('#rearStyle').selectOption('snowflake');await frames();
  await set('rear_count',12);
  await handle('rear_count');assert.equal(await val('rear_count'),6);
  await set('gap',9);await handle('gap');assert.equal(await val('gap'),16);
  await range('diameter').focus();await range('diameter').press('Enter');await frames();
  assert.equal(await val('diameter'),180);
  await click('#windUnits');await set('wind',16.2);await handle('wind');
  assert.equal(await val('wind'),8.9);assert.equal((await save()).settings.wind,4);
  await click('#presets button:nth-child(2)');
  const preset=await save();
  await set('sweep',12);await handle('sweep');
  assert.deepEqual(await save(),preset,'Use the preset curve');
  await click('#reset');await handle('diameter');
  assert.deepEqual((await save()).settings,initial);
  assert(!await $('#message').isVisible());
  console.log('All 14 sliders, independent resets, undo/redo, Enter, presets, pattern defaults, large printed shafts and mph passed.');
  await page.close();
}
try{await run(false);await run(true);assert.deepEqual(errors,[]);}finally{await browser.close();}
