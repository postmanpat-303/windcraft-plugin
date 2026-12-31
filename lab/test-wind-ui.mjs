// From lab/: node bundle.mjs --air && node test-wind-ui.mjs [--cpu]
// Real bundled Studio, isolated temporary browser profiles, no network or user files.
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {chromium} from 'playwright';
import {unzipSync,strFromU8} from 'fflate';

const studio=new URL('../dist/WindCraft Studio.html',import.meta.url).href;
const slider='input[type="range"][data-key="wind"]';
const near=(actual,expected,tolerance,label)=>{
  assert(Number.isFinite(actual)&&Math.abs(actual-expected)<=tolerance,
    label+' expected '+expected+' ± '+tolerance+', got '+actual);
};
const factor=unit=>unit==='mph'?1/.44704:3.6;
const wrap=(angle,period)=>angle-Math.round(angle/period)*period;

// Drive Studio's real frame callbacks in equal 50 ms steps, below the long-frame cap.
function installFrames(){
  let now=0,id=0;
  const queue=new Map();
  window.requestAnimationFrame=callback=>{queue.set(++id,callback);return id;};
  window.cancelAnimationFrame=key=>queue.delete(key);
  window.stepFrames=(count=1)=>{
    for(let i=0;i<count;i++){
      now+=50;
      const frame=[...queue.values()];queue.clear();
      for(const draw of frame)draw(now);
    }
    return Number(document.querySelector('#time').value);
  };
}

// Measure blade angles directly in the rendered default sunflower. The yellow
// front and unobstructed outer rim of the red rear have 12 and 14 repeats.
// The phase at each repetition frequency tracks rotation modulo one blade.
function phases(){
  const source=document.querySelector('#viewport canvas'),{width:w,height:h}=source;
  const c=document.createElement('canvas');c.width=w;c.height=h;
  const ctx=c.getContext('2d');ctx.drawImage(source,0,0);
  const bytes=ctx.getImageData(0,0,w,h).data;
  let left=w,right=0,top=h,bottom=0;
  for(let i=0;i<w*h;i++)if(bytes[4*i+3]>127){
    const x=i%w,y=Math.floor(i/w);
    left=Math.min(left,x);right=Math.max(right,x);top=Math.min(top,y);bottom=Math.max(bottom,y);
  }
  const cx=(left+right)/2,cy=(top+bottom)/2,r=Math.max(right-left,bottom-top)/2;
  const moments=[[0,0],[0,0]];
  for(let i=0;i<w*h;i++){
    if(bytes[4*i+3]<128)continue;
    const x=i%w-cx,y=cy-Math.floor(i/w),radius=Math.hypot(x,y)/r;
    const rear=radius>.87;
    if(!rear&&(radius<.38||bytes[4*i+1]<.59*bytes[4*i]))continue;
    const angle=Math.atan2(y,x)*(rear?14:12),sum=moments[+rear];
    sum[0]+=Math.cos(angle);sum[1]+=Math.sin(angle);
  }
  return moments.map(([x,y],i)=>{
    if(Math.hypot(x,y)<100)throw Error('Missing rotor '+i+' in canvas');
    return Math.atan2(y,x)*180/Math.PI/(i?14:12);
  });
}

// Compare the displayed estimates to the SI report from the actual print ZIP.
// Include the expanded drag and wake details, plus every tip-flex case.
function checkEstimates({rows,body,wake},report,unit){
  const converted=v=>v*factor(unit);
  assert.doesNotMatch(body,unit==='mph'?/\bm\/s\b|\bkm\/h\b/:/\bm\/s\b|\bmph\b/);
  for(const [label,key] of [['Start','start_m_s'],['½ drag','start_low_drag_m_s'],['2× drag','start_high_drag_m_s']]){
    const row=rows.find(([title])=>title.startsWith(label));
    assert(row?.[0].includes(unit),label+' should use '+unit);
    for(const [i,rotor] of [report.front,report.rear].entries()){
      near(parseFloat(row[i+1]),converted(rotor[key]),.051,label+' '+unit);
    }
  }
  const limits=[...wake.matchAll(/([\d.]+)\s*(km\/h|mph)/g)];
  const rear=report.rear;
  for(const [i,value] of [rear.start_clear_m_s,rear.start_deep_shadow_m_s].entries()){
    assert.equal(limits[i]?.[2],unit,wake);
    near(+limits[i][1],converted(value),.051,'Wake start '+unit);
  }
  const cases=rows.filter(([title])=>/^\d/.test(title)&&title.includes(unit)&&!title.includes('drag'));
  assert.equal(cases.length,report.front.sensitivity.length);
  cases.forEach(([title],i)=>near(parseFloat(title),converted(report.front.sensitivity[i].wind_m_s),.051,'Flex '+unit));
}

async function run(mobile){
  const cpu=mobile||process.argv.includes('--cpu');
  const browser=await chromium.launch({channel:process.env.WINDCRAFT_BROWSER||'msedge',headless:true,
    args:['--disable-background-networking','--disable-sync',...(cpu?['--disable-webgl']:[])]});
  try{
    const page=await browser.newPage({offline:true,serviceWorkers:'block',acceptDownloads:true,
      isMobile:mobile,hasTouch:mobile,reducedMotion:mobile?'reduce':'no-preference',
      viewport:mobile?{width:320,height:680}:{width:1440,height:910}});
    const errors=[];
    page.setDefaultTimeout(10000);
    page.on('pageerror',err=>errors.push(err.message));
    await page.route(/^https?:/,request=>{errors.push(request.request().url());return request.abort();});
    await page.addInitScript(installFrames);
    const $=q=>page.locator(q);
    const frames=(n=1)=>page.evaluate(count=>window.stepFrames(count),n);
    const click=async q=>{await $(q).click();await frames();};
    const number=async value=>{
      const el=$('#num-wind');await el.fill(String(value));await el.press('Enter');await frames();
    };
    const download=async q=>{
      const [file]=await Promise.all([page.waitForEvent('download',{timeout:30000}),$(q).click()]);
      const data=await readFile(await file.path());await file.delete();return data;
    };
    const save=async()=>JSON.parse(await download('#save'));
    const snapshot=async()=>$('#results').evaluate(el=>({
      rows:[...el.querySelectorAll('tbody tr')].map(tr=>[...tr.cells].map(c=>c.textContent.trim())),
      body:el.textContent,wake:el.querySelector('details p').textContent
    }));
    const checkUnits=async(unit,value)=>{
      assert.equal(await $('#windUnits').getAttribute('aria-checked'),String(unit==='mph'));
      assert((await $('[data-slot=wind] .num').innerText()).includes(unit));
      const readout=value+' '+unit;
      assert.equal(await $(slider).getAttribute('aria-valuetext'),readout);
      assert.equal(await $('#previewWind').textContent(),readout);
      for(const field of ['#num-wind',slider]){
        const el=$(field);
        assert.match(await el.getAttribute('aria-label'),unit==='mph'?/miles per hour/i:/kilometres per hour/i);
        assert.equal(await el.getAttribute('min'),'0');
        near(+await el.getAttribute('max'),20*factor(unit),.051,'Upper limit '+unit);
        near(+await el.inputValue(),value,.051,field+' in '+unit);
      }
    };
    const layout=async()=>{
      const issues=await page.evaluate(()=>{
        const nodes=[document.documentElement,...document.querySelectorAll(
          '#windPanel,#windPanel .row,#windUnits,#num-wind,#windAction,#results,#results table,#playbar')];
        return nodes.filter(el=>el.clientWidth>0&&(el.scrollWidth>el.clientWidth+1||
          el.getBoundingClientRect().left< -1||el.getBoundingClientRect().right>innerWidth+1))
          .map(el=>el.id||el.className||el.tagName);
      });
      assert.deepEqual(issues,[],'Horizontal overflow at '+page.viewportSize().width+'px: '+issues.join(', '));
    };
    const motion=async(count,ratio=1,still=false)=>{
      const start=+await $('#time').inputValue(),before=await page.evaluate(phases);
      const end=await frames(count),after=await page.evaluate(phases);
      const degrees=(end-start+360)%360;
      if(still)assert.equal(degrees,0,'Scrubber moved while still');
      else assert(degrees>.15&&degrees<180,'Expected visible forward motion, measured '+degrees+'°');
      const expected=[degrees,-degrees*ratio];
      for(const i of [0,1]){
        const delta=wrap(after[i]-before[i]-expected[i],360/(i?14:12));
        near(delta,0,.25,(i?'Rear':'Front')+' rendered rotation, expected '+expected[i]+'°');
      }
      return degrees;
    };
    await page.goto(studio);
    await $('#results table').first().waitFor();
    await frames(2);
    const gpu=await $('#viewport canvas').evaluate(c=>!!c.getContext('webgl2'));
    if(cpu)assert(!gpu,'Canvas fallback required for this pass');
    assert.equal(await page.getByRole('switch',{name:/miles|mph/i}).count(),1);
    await checkUnits('km/h',14.4);
    await layout();
    if(mobile){
      assert.equal(await $('#mobileWind #windPanel').count(),1);
      await $('#windUnits').tap();await frames();await checkUnits('mph',8.9);
      await $(slider).tap();await frames();
      assert(+await $('#num-wind').inputValue()>15,'A tap on the real track must set wind');
      await motion(10,1,true); // Reduced motion suppresses automatic playback.
      await $('#windAction').tap();await frames();await motion(10);
      await $('#play').tap();await motion(8,1,true);
      await click('#results details summary');await layout();
      await $('#windJump').tap();
      assert(await $(slider).evaluate(el=>document.activeElement===el&&el.getBoundingClientRect().bottom<=innerHeight));
      await $('#windUnits').tap();await frames();
      const value=+await $('#num-wind').inputValue();
      for(const width of [390,760,761,320]){
        await page.setViewportSize({width,height:720});
        const host=width<=760?'#mobileWind':'#inspector';
        await $(host+' #windPanel').waitFor();
        await frames();await layout();await checkUnits('km/h',value);
      }
    }else{
      const initial=await save();
      assert.equal(initial.settings.wind,4);
      await click('[data-panel="hardware"]');await click('#results details summary');
      const metric=await snapshot();
      await $('#windUnits').press('Space');await frames();
      await checkUnits('mph',8.9);
      const imperial=await snapshot();
      for(let i=0;i<6;i++)await page.keyboard.press('Space');
      assert(await $('#windUnits').evaluate(el=>el===document.activeElement));
      assert(await $('#results details').evaluate(el=>el.open));
      assert(await $('#hardware').isVisible());
      assert(await $('#undo').isDisabled(),'A display preference should not edit the design');
      assert.deepEqual((await save()).settings,initial.settings);
      await checkUnits('mph',8.9);
      await click('#windUnits');await checkUnits('km/h',14.4);
      await motion(5,1,true);

      // Real range interactions must affect the visible model, including during
      // playback. Changing units alone must leave both timing and wind intact.
      const key=async name=>{await $(slider).press(name);await frames();};
      await key('ArrowRight');
      assert(await $(slider).evaluate(el=>el===document.activeElement));
      await checkUnits('km/h',14.5);
      const slow=await motion(12);
      await click('#windUnits');
      near(await motion(12),slow,.2,'Timing after a unit change');
      near((await save()).settings.wind,14.5/3.6,1e-9,'No rounding drift');
      await key('End');await checkUnits('mph',44.7);
      assert.equal((await save()).settings.wind,20);
      const fast=await motion(12);
      assert(fast>1.5*slow,'High wind should be visibly faster than low wind');
      await click('#windUnits');await checkUnits('km/h',72);
      console.log('Over 600 ms the front moved '+slow.toFixed(1)+'° at 14.5 km/h and '+fast.toFixed(1)+'° at 72 km/h');

      // Check live dragging before mouseup, so a change-only handler cannot pass.
      await $(slider).scrollIntoViewIfNeeded();
      const track=await $(slider).boundingBox();
      const move=fraction=>page.mouse.move(track.x+track.width*fraction,track.y+track.height/2);
      await move(.25);await page.mouse.down();await frames();
      const low=await motion(10);
      await move(.75);await frames();
      const high=await motion(10);
      await page.mouse.up();
      assert(high>1.3*low,'Rotor speed should follow a drag before release');

      await key('Home');await checkUnits('km/h',0);await motion(10,1,true);
      await click('#windAction');
      assert(await $(slider).evaluate(el=>el===document.activeElement),'Calm guides the user to the wind slider');
      await number(8);await motion(10,1,true);
      await number(9);
      assert.match(await $('#windStatus').innerText(),/front/i);
      const front=await motion(12,0); // Default starts at 8.73 / 9.13 km/h.
      await click('[data-panel="rotor"]');
      await $('#num-ratio').fill('70');await $('#num-ratio').press('Enter');await frames();
      assert.match(await $('#windStatus').innerText(),/rear/i);
      const before=await page.evaluate(phases);
      await frames(12);
      const after=await page.evaluate(phases);
      near(wrap(after[0]-before[0],30),0,.25,'Stalled front');
      near(wrap(after[1]-before[1]+front,360/14),0,.25,'Rear alone at 9 km/h');
      await $('#num-ratio').fill('85');await $('#num-ratio').press('Enter');await frames();
      await key('End');await checkUnits('km/h',72);
      for(const speed of ['0.25','0.5','2','1']){
        await $('#speed').selectOption(speed);
        near(await motion(12),fast*Number(speed),.25,'Preview multiplier '+speed);
      }
      await click('#motionOptions summary');
      for(const rear of ['0.65','0','1']){
        await $('#rearSpeed').selectOption(rear);await frames();
        await motion(8,Number(rear));
      }

      await click('#play');
      await key('ArrowLeft');await click('#windUnits');
      await number(-1);await checkUnits('mph',0);
      await number(60);await checkUnits('mph',44.7);
      await number('');await checkUnits('mph',44.7);
      await number(10);
      await motion(10,1,true);
      const typed=await save();
      near(typed.settings.wind,4.4704,1e-9,'10 mph in SI');
      assert.equal(typed.code,initial.code);
      await click('#windUnits');await checkUnits('km/h',16.1);
      assert.equal((await save()).settings.wind,typed.settings.wind);
      await click('#play');await motion(10);
      await click('[data-view="assembly"]');
      const start=+await $('#time').inputValue();
      await key('End');
      assert(await frames(10)!==start,'Assembly view must rotate too');
      await click('[data-view="exploded"]');await key('ArrowLeft');
      assert.equal(await frames(10),0,'Exploded parts must not spin');
      await click('#windAction');await motion(8);

      // Reopen the original SI design and read its report from the normal ZIP.
      await click('#open');
      await $('#readFile').setInputFiles({name:'design.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(initial))});
      await click('#apply');await $('#modal').waitFor({state:'hidden'});
      await checkUnits('km/h',14.4);
      await click('#export');
      const zip=unzipSync(await download('#getZip'),{filter:f=>f.name==='Wind estimates.json'});
      const report=JSON.parse(strFromU8(zip['Wind estimates.json']));
      assert.equal(report.wind_m_s,4);
      checkEstimates(metric,report,'km/h');checkEstimates(imperial,report,'mph');
      await click('#info');
      assert.doesNotMatch(await $('#dialogBody').innerText(),/independent of the wind/i);
      await click('#close');
      for(const width of [1251,1024]){
        await page.setViewportSize({width,height:768});await frames();await layout();
      }
    }
    assert(!await $('#message').isVisible(),await $('#message').textContent());
    assert.deepEqual(errors,[]);
    console.log((mobile?'Touch, reduced motion, narrow layouts':'Wind conversions, sensitivity and rotor motion')+
      ' passed in '+(gpu?'WebGL2':'Canvas'));
  }finally{await browser.close();}
}
await run(false);
await run(true);
