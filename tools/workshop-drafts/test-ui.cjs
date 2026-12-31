// Static local page and a controlled offline mock reflecting the observed Workshop form.
// No live Workshop traffic, signed-in profile or upload.
const { chromium }=require('playwright'), fs=require('node:fs'),path=require('node:path');
const assert=require('node:assert/strict'),{pathToFileURL}=require('node:url');
const out=path.join(__dirname,'out'), mock=path.join(__dirname,'fixture.html');
const ext=path.join(out,'WindCraft Workshop drafts');
const repo=process.env.WINDCRAFT_ROOT||path.resolve(__dirname,'../..');
const at='https://workshop.solidcraft.io/publish', base=path.join(repo,'examples/vanes');
const fixture=fs.readFileSync(mock,'utf8');
const useExt=process.argv.includes('--extension');
const keyNames=['name','summary','description','tags'];
let calls=[],errs=[];
async function launch(){
  const args=['--disable-background-networking','--disable-sync'];
  if(useExt)args.push('--disable-extensions-except='+ext,'--load-extension='+ext);
  const channel=process.env.DRAFT_BROWSER||'msedge';
  const ctx=await chromium.launchPersistentContext('',{channel,headless:true,args,offline:true,serviceWorkers:useExt?'allow':'block'});
  await ctx.route('**/*',async route=>{
    const url=route.request().url();
    if(url.startsWith('file:')||url.startsWith('data:')||url.startsWith('chrome-extension:'))return route.continue();
    if([at,at+'?demo=1','https://workshop.solidcraft.io/plugins','https://example.invalid/publish'].includes(url)
       &&route.request().isNavigationRequest())return route.fulfill({status:200,body:fixture,contentType:'text/html; charset=utf-8'});
    calls.push(url);return route.abort();
  });
  return ctx;
}
async function test(){
 let ctx=await launch();
 try{
 for(const width of (useExt?[1360]:[1360,375,320])){
  const pg=await ctx.newPage();pg.setDefaultTimeout(5800);
  pg.on('pageerror',err=>errs.push(err.message));
  await pg.setViewportSize({width,height:width>600?977:830});
  const el=id=>pg.locator('#'+id);
  const upload=k=>el('file').setInputFiles(path.join(base,k,'Workshop.txt'));
  async function snapshot(id){
    await pg.evaluate(async()=>{for(const e of document.images)if(e.src)await e.decode()});
    const dim=await pg.evaluate(()=>[document.documentElement.scrollWidth,innerWidth]);
    assert(dim[0]<=dim[1]+1,id+' overflow '+dim);
    await pg.screenshot({path:path.join(__dirname,id+'-'+width+'.png'),fullPage:true});
  }
  if(!useExt){
    await pg.goto(pathToFileURL(path.join(out,'WindCraft - Share a tail vane.html')).href);
    assert(await el('open').isVisible());assert(!await el('fill').isVisible());
    await snapshot('empty');
    await el('example').click();
    assert.equal(await el('view-name').textContent(),'WindCraft · Fart Tail · Tail vane');
    assert((await el('view-description').textContent()).includes('WV1-FART'));
    assert.equal(await pg.locator('#view-description h4').count(),4);
    await el('format').click();assert((await el('view-description').textContent()).includes('## Fit and assembly'));
    await el('format').click();assert.equal(await pg.locator('#view-description a').count(),2);
    await pg.locator('.expand').click();assert((await pg.locator('.expand').textContent()).includes('less'));
    await pg.locator('.expand').click();await pg.mouse.move(2,2);
    await snapshot('draft');
    for(const k of fs.readdirSync(base).filter(x=>x.startsWith('WV1-'))){
      await upload(k);await el('view-description').filter({hasText:k}).waitFor();await el('fileNote').filter({hasText:'code loaded'}).waitFor();
      assert.equal(await el('state').textContent(),'Vane code');
    }
    await el('code').fill('WV1-FAKE');
    const {zipSync}=require('fflate');
    const bytes=fs.readFileSync(path.join(base,'WV1-FART','Workshop.txt'));
    for(const archive of [zipSync({'Workshop.txt':bytes}),zipSync({'WindCraft/Workshop.txt':bytes},{level:0})]){
      await el('file').setInputFiles({name:'Vane.zip',mimeType:'application/zip',buffer:Buffer.from(archive)});
      await el('view-description').filter({hasText:'WV1-FART'}).waitFor();
      await el('fileNote').filter({hasText:'code loaded'}).waitFor();
      await el('code').fill('WV1-FAKE');
    }
    for(const archive of [Buffer.from('bad'),zipSync({'x.txt':bytes}),zipSync({'Workshop.txt':bytes,'2/Workshop.txt':bytes}),zipSync({'../Workshop.txt':bytes}),zipSync({'Workshop.txt':new Uint8Array(33000)})]){
      await el('file').setInputFiles({name:'Broken.zip',mimeType:'application/zip',buffer:Buffer.from(archive)});
      await el('alert').filter({hasText:'Workshop.txt'}).waitFor();
      assert(!await el('draft').isVisible());
    }
    if(process.env.WINDCRAFT_DRAFT_PACK_TESTS){
      for(const [file,code] of [['WindCraft-WV1-SHIELD-CORAL-WIND.zip','WV1-SHIELD-CORAL-WIND'],['WindCraft-WV1-FART.zip','WV1-FART'],['../forms-checks/as_smiley_share.zip','WV1-SMILEY'],['../forms-checks/as_fart_share.zip','WV1-FART']]){
        await el('file').setInputFiles(path.resolve(process.env.WINDCRAFT_DRAFT_PACK_TESTS,file));
        await el('view-description').filter({hasText:code}).waitFor();
        await el('fileNote').filter({hasText:'code loaded'}).waitFor();
      }
      await el('code').fill('WV1-FAKE');
      console.log(width,'Studio and Save As ZIP imports pass');
    }
    assert(!await el('draft').isVisible());
    await el('file').setInputFiles({name:'Workshop.txt',mimeType:'text/plain',buffer:Buffer.from('<img src=x>')});
    await el('alert').filter({hasText:'Workshop.txt'}).waitFor();
    assert(!await el('draft').isVisible());
    await el('hand').click();await el('design').fill('Garden Whirl');await el('credit').fill('Aoife');
    assert(!await el('draft').isVisible());await el('mount').check();
    await el('notes').fill('Both keys fit my PETG print.');
    const text=await el('view-description').textContent();
    assert(text.includes('Aoife')&&text.includes('PETG print')&&!text.includes('WV1-'));
    const [download]=await Promise.all([pg.waitForEvent('download'),el('download').click()]);
    assert(fs.readFileSync(await download.path(),'utf8').includes('Garden Whirl'));
    await snapshot('hand');
    await el('copy-name').click();
    await pg.waitForFunction(()=>document.querySelector('#copy-name').textContent==='Copied'||document.querySelector('#alert').textContent.includes('selected'));
    console.log(width,'offline preview, 6 packs, code, hand mode, download, copy and responsive layout passed');
  }
  // Mock origin is intercepted above with all networking off. Verify real extension loading separately.
  async function goto(route){
    await pg.goto(route);
    if(!useExt)await pg.addScriptTag({path:path.join(ext,'windcraft.js')});
  }
  await goto('https://workshop.solidcraft.io/plugins');assert.equal(await pg.locator('[data-windcraft-share]').count(),0);
  await goto('https://example.invalid/publish');assert.equal(await pg.locator('[data-windcraft-share]').count(),0);
  await goto(at);
  const launch=pg.locator('.bar button');
  await launch.waitFor();
  assert.equal(await pg.locator('[data-windcraft-share]').count(),1);
  const untouched=()=>pg.evaluate(()=>window.other());
  const before=await untouched();
  await launch.click();await upload('WV1-FART');await el('view-description').filter({hasText:'WV1-FART'}).waitFor();
  assert(await el('fill').isVisible()&&!await el('open').isVisible());
  await el('credit').fill('Original artist');
  await snapshot('inpage');
  await el('fill').click();
  await pg.locator('dialog').waitFor({state:'hidden'});
  const data=await pg.evaluate(()=>window.values);
  assert(data.name.includes('Fart Tail')&&data.tags.startsWith('windcraft-vane,')&&data.summary.includes('yellow')&&data.description.includes('Original artist'));
  assert.equal(await pg.evaluate(()=>window.changes.length),4);
  assert.deepEqual(before,await untouched());
  await launch.click();await el('undo').click();
  await el('alert').filter({hasText:'restored'}).waitFor();
  for(const key of keyNames)assert.equal(await el('pub-'+key).inputValue(),'');
  await el('close').click();
  await el('pub-summary').fill('My own summary');
  await launch.click();await el('fill').click();
  await el('alert').filter({hasText:'Nothing was changed'}).waitFor();
  assert.equal(await el('pub-name').inputValue(),'');assert.equal(await el('pub-summary').inputValue(),'My own summary');
  await el('close').click();await el('pub-summary').fill('');
  await launch.click();await el('fill').click();await pg.locator('dialog').waitFor({state:'hidden'});
  await el('pub-description').fill('My edit after filling');
  await launch.click();await el('undo').click();
  await el('alert').filter({hasText:'Nothing was changed'}).waitFor();
  assert.equal(await el('pub-description').inputValue(),'My edit after filling');
  assert.deepEqual(before,await untouched());
  await el('close').click();await goto(at+'?demo=1');await launch.waitFor();
  await launch.click();await el('code').fill('WV1-PENNANT-INK-GO');
  await pg.evaluate(()=>document.getElementById('pub-summary').disabled=true);
  await el('fill').click();await el('alert').filter({hasText:'unavailable'}).waitFor();
  assert.equal(await el('pub-name').inputValue(),'');
  assert.deepEqual(before,await untouched());
  {
    const {zipSync}=require('fflate');
    const samples=[];
    for (const raised of [false,true]){
      const name='Cloud Nine';
      const buffer=Buffer.from(['WindCraft · '+name+' · Tail vane','DESCRIPTION FOR WORKSHOP','TAGS',
        'windcraft-vane, windcraft, tail-vane, windmill, garden, wind-spinner','BEFORE YOU SHARE',
        'CUSTOM TAIL VANE','Detail 1   #FFBB33','Detail 2   #FFBB33','Leaf veins    '+(raised?'On':'Off')].join('\r\n'));
      samples.push([{name:'Workshop.txt',mimeType:'text/plain',buffer},name,raised],
        [{name:'vane.zip',mimeType:'application/zip',buffer:Buffer.from(zipSync({'Workshop.txt':buffer}))},name,raised]);
    }
    if(process.env.WINDCRAFT_HAND_NAME)for (const p of [process.env.WINDCRAFT_HAND_PACK,process.env.WINDCRAFT_HAND_TEXT,process.env.WINDCRAFT_VEINS_PACK,process.env.WINDCRAFT_VEINS_TEXT].filter(Boolean)){
      samples.push([p,process.env.WINDCRAFT_HAND_NAME,[process.env.WINDCRAFT_VEINS_PACK,process.env.WINDCRAFT_VEINS_TEXT].includes(p)]);
    }
    for (const [p,name,raised] of samples){
      await goto(at);await launch.waitFor();await launch.click();
      await el('file').setInputFiles(p);
      await el('customFile').filter({hasText:'3 pieces'}).waitFor();
      assert.equal(await el('design').inputValue(),name);
      assert.equal(await el('veins').isChecked(),raised);
      assert(!await el('mount').isChecked()&&!await el('draft').isVisible());
      await el('mount').check();await el('fill').click();
      await pg.locator('dialog').waitFor({state:'hidden'});
      const current=await pg.evaluate(()=>window.values);
      assert(current.name.includes(name)&&current.tags.startsWith('windcraft-vane,'));
      assert(!current.description.includes('WV1-')&&current.description.includes('3 pieces'));
      assert.equal(current.description.includes('leaf veins facing up'),raised);
      assert.deepEqual(before,await untouched());
    }
    console.log('Custom draft from ZIP and Workshop.txt passed');
  }
  console.log(width,useExt?'unpacked MV3':'bundled script','PASS isolated form fill, undo, changed text, wrong host, missing fields, no uploads, no confirmation or submit');
  await pg.close();
 }
 assert.deepEqual(calls,[]);assert.deepEqual(errs,[]);
 console.log('PASS no requests outside the fixture and no page errors.');
 }finally{await ctx.close();}
}
test().catch(e=>{console.error(e);process.exitCode=1;});
