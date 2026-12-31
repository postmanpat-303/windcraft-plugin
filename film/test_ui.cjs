const {chromium}=require('playwright'),fs=require('fs'),p=require('path'),assert=require('assert/strict'),{pathToFileURL}=require('url');
const url=pathToFileURL(process.argv[2]||p.join(__dirname,'WindCraft Assembly.html')).href;
(async()=>{
const browser=await chromium.launch({channel:'msedge',headless:true,args:['--disable-background-networking','--disable-sync','--enable-unsafe-swiftshader']});
try {
 for(const [name,width,height] of [['pc',1360,860],['phone',375,812]]) {
  const page=await browser.newPage({viewport:{width,height},isMobile:name==='phone',hasTouch:name==='phone'});
  const errors=[],network=[];
  page.on('pageerror',e=>{errors.push(e.message);console.error(e.message)});
  await page.route('**/*',r=>{if(/^(https?:|wss?:)/.test(r.request().url())){network.push(r.request().url());return r.abort()}return r.continue()});
  page.setDefaultTimeout(13000);
  await page.goto(url+(name==='pc'?'':'#keyed'));
  await page.waitForFunction(()=>window.wcReady===true);
  assert.equal(await page.locator('[aria-pressed=true]').getAttribute('data-mode'),name==='pc'?'plain':'keyed');
  const get=id=>page.locator('#'+id),val=id=>get(id).inputValue();
  const recipes=[];
  for(const [mode,count] of [['plain',13],['keyed',14],['steel',13],['mount',11]]){
   await page.click('[data-mode='+mode+']');
   assert.equal(await page.locator('[aria-pressed=true]').getAttribute('data-mode'),mode);
   assert.equal(await page.locator('#step option').count(),count);
   const caption=await get('hardware').textContent();
   assert.match(caption,({plain:/8 mm axle.*No bolts or bearings/,keyed:/7.90 mm shaft, two 608 bearings/,steel:/M8 × 100 mm steel bolt, two 608 bearings/,mount:/all three|24.3 mm round pole/})[mode]);
   assert.match(await page.title(),({plain:/All printed/,keyed:/Printed shaft/,steel:/M8 × 100 mm/,mount:/All three/})[mode]);
   assert.ok((await get('download').getAttribute('href')).endsWith(({plain:'printed-axle',keyed:'printed-608-shaft',steel:'steel-bolt',mount:'tail-and-pole'})[mode]+'.mp4'));
   const recipe=await get('recipe').textContent();recipes.push(recipe);
   console.log(name,mode,recipe,await val('step'));
   assert.ok(recipe.startsWith('WC2'));
   assert.equal(await val('step'),'0');
   await get('next').click();assert.equal(await val('step'),'1');
   await get('prev').click();assert.equal(await val('step'),'0');
   await get('step').selectOption('5');assert.equal(await val('step'),'5');
   await get('view').selectOption('full');await get('view').selectOption('cut');
   await get('rate').selectOption('.25');
   const start=+await val('seek');
   await get('play').click();
   await page.waitForFunction(s=>+document.getElementById('seek').value>s+.05,start);
   await get('play').click();assert.equal(await get('play').textContent(),'Play');
   if(mode==='keyed'){
    await get('step').selectOption('10');
    await page.waitForTimeout(300);
    await page.screenshot({path:p.join(__dirname,'ui-'+name+'.png'),fullPage:true});
   }
   await get('home').click();assert.equal(await val('view'),'auto');
   await get('seek').evaluate(e=>{e.value=33.5;e.dispatchEvent(new Event('input',{bubbles:true}))});
   assert.ok(Math.abs(+await val('seek')-33.5)<.05);
   const bounds=await get('movie').boundingBox();
   await page.mouse.move(bounds.x+.5*bounds.width,bounds.y+.5*bounds.height);await page.mouse.down();
   await page.mouse.move(bounds.x+.6*bounds.width,bounds.y+.57*bounds.height);await page.mouse.up();
   await page.mouse.wheel(0,-130);await get('home').click();
   await get('step').selectOption(String(count-1));assert.equal(await val('step'),String(count-1));
  }
  assert.equal(new Set(recipes).size,3);
  await page.goto(url+'#keyed/6/study');
  await page.waitForFunction(()=>document.querySelector('#step').value==='5'&&document.querySelector('#study').checked);
  assert.match(await get('readout').textContent(),/middle support/i);
  await get('rate').selectOption('1.5');
  const startStep=+await val('seek');
  await get('next').click();
  const nextStep=+await val('seek');
  await get('prev').click();
  await get('seek').evaluate((e,t)=>{e.value=t;e.dispatchEvent(new Event('input',{bubbles:true}))},nextStep-.25);
  await get('play').click();
  await page.waitForFunction(()=>document.getElementById('studyStatus').textContent.includes('6 complete'));
  const hold=+await val('seek');
  assert.equal(await val('step'),'5');
  assert.equal(await get('play').textContent(),'Play');
  await page.waitForTimeout(300);
  assert.equal(+await val('seek'),hold);
  await page.screenshot({path:p.join(__dirname,'study-'+name+'.png'),fullPage:true});
  await get('play').click();
  await page.waitForFunction(()=>document.getElementById('step').value==='6');
  await get('play').click();
  await get('prev').click();
  await get('study').uncheck();
  await get('repeat').click();
  assert.ok(+await val('seek')>=startStep-.02);
  await page.waitForFunction(()=>document.getElementById('studyStatus').textContent.includes('6 complete'),null,{timeout:35000});
  assert.equal(await val('step'),'5');
  await get('play').click();
  await page.waitForFunction(()=>document.getElementById('step').value==='6');
  await get('play').click();
  await get('seek').evaluate(e=>{e.value=e.max;e.dispatchEvent(new Event('input',{bubbles:true}))});
  assert.equal(await get('play').textContent(),'Replay');
  await get('play').click();await get('play').click();
  assert.equal(await val('step'),'0');
  await page.locator('summary').click();assert.ok(await get('recipe').isVisible());
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1),true);
  assert.deepEqual(network,[]);assert.deepEqual(errors,[]);
  console.log(name,'passed');await page.close();
 }
 const fallback=await browser.newPage({viewport:{width:375,height:720}});
 const issues=[];
 fallback.on('pageerror',e=>issues.push(e.message));
 await fallback.addInitScript(()=>{
  const context=HTMLCanvasElement.prototype.getContext;
  HTMLCanvasElement.prototype.getContext=function(type,...params){return type==='webgl2'?null:context.call(this,type,...params)};
 });
 await fallback.goto(url+'#keyed');
 await fallback.locator('#error').waitFor({state:'visible'});
 assert.equal(await fallback.locator('#downloads a:visible').count(),4);
 assert.deepEqual(issues,[]);
 await fallback.close();
}finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
