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
  await page.locator('summary').click();assert.ok(await get('recipe').isVisible());
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1),true);
  assert.deepEqual(network,[]);assert.deepEqual(errors,[]);
  console.log(name,'passed');await page.close();
 }
}finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
