// Use only disposable offline profiles and an in-memory copy of the public URL layout.
import {createRequire} from 'node:module';
import {createServer} from 'node:http';
import fs from 'node:fs';
import {dirname,resolve} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import assert from 'node:assert/strict';
import {makeDraft} from '../../draft.js';

const root=resolve(dirname(fileURLToPath(import.meta.url)),'../../../..'),dist=resolve(root,'dist');
const {chromium}=createRequire(resolve(root,'lab/package.json'))('playwright');
const files=resolve(dist,'guide/web'),local=resolve(dist,'guide/local');
const archive='WindCraft-Workshop-drafts-1.1.0.zip',exe='WindCraft-Workshop-Setup-1.1.0.exe';
const opts={headless:true,args:['--disable-background-networking','--disable-sync']};
if(process.env.WC_TEST_BRAVE)opts.executablePath=process.env.WC_TEST_BRAVE;else opts.channel='msedge';
const browser=await chromium.launch(opts);
const captures=resolve(dist,'guide/qa');fs.mkdirSync(captures,{recursive:true});
// Browser-managed downloads are cancelled by an offline mocked response.
// Serve the three test resources on a private loopback port instead.
const table=new Map([['/windcraft-plugin/share/setup/',resolve(files,'index.html')],
  ['/windcraft-plugin/share/setup/'+exe,resolve(files,exe)],['/windcraft-plugin/share/'+archive,resolve(local,archive)]]);
const server=createServer((req,res)=>{
  const file=table.get(req.url);
  if(!file||req.method!=='GET'){res.writeHead(404);res.end();return;}
  const bytes=fs.readFileSync(file);
  res.writeHead(200,{'Content-Type':file.endsWith('.html')?'text/html':file.endsWith('.zip')?'application/zip':'application/octet-stream',
    'Content-Length':bytes.length});res.end(bytes);
});
try{
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
 const urls='http://127.0.0.1:'+server.address().port+'/windcraft-plugin/share/',setup=urls+'setup/';
 for(const installed of [false,true]){
  const context=await browser.newContext({offline:installed,serviceWorkers:'block',acceptDownloads:true});
  const page=await context.newPage(),errors=[];
  page.on('pageerror',e=>errors.push(String(e)));
  const $=s=>page.locator(s);
  page.on('request',r=>{
    const url=r.url();
    if(url.startsWith('file:')||url.startsWith('data:')||url.startsWith(urls))return;
    errors.push('Unexpected request '+url);
  });
  const doc=installed?pathToFileURL(resolve(local,'WindCraft - Install Workshop drafts.html')).href:setup;
  page.setDefaultTimeout(7500);
  await page.goto(doc);
  await $('#installImage').evaluate(i=>i.decode());
  const draft=makeDraft({code:'WV1-SMILEY'});
  for(const w of [1420,1024,861,760,390,320]){
    await page.setViewportSize({width:w,height:w>780?925:860});
    await page.evaluate(()=>window.scrollTo(0,0));
    const fit=async()=>assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1),'width '+w);
    if(!installed&&[1420,390,320].includes(w))await page.screenshot({path:resolve(captures,'guide-'+w+'.png')});
    await fit();await $('#sample').press('Enter');
    for(const [k,v] of Object.entries(draft))assert.equal(await $('#sample-'+k).textContent(),v);
    await fit();await $('#sample').click();
    assert.equal(await $('#sample-name').textContent(),'');
    for(const name of ['Brave','Chrome','Edge']){
      await page.getByRole('button',{name,exact:true}).click();
      assert.equal(await $('.copyline .address').textContent(),name.toLowerCase()+'://extensions/');
      await $('#installSteps button').nth(2).click();
      assert((await $('#install .pager span').textContent()).startsWith(name+' · 3'));
      await $('#installImage').evaluate(i=>i.decode());await fit();
    }
    await $('#useSteps button').nth(1).click();await $('#useImage').evaluate(i=>i.decode());
    await $('#use .screen').click();assert(await $('#zoom').isVisible());
    await page.keyboard.press('Escape');assert(!await $('#zoom').isVisible());
    await $('#use .pager button').last().click();assert.match(await $('#use .pager span').textContent(),/3 of 3/);
    await $('#use .pager button').last().click();assert.match(await $('#use .pager span').textContent(),/1 of 3/);
    await $('#installSteps button').first().click();await $('#browsers button').first().click();
    await $('#help details').evaluateAll(nodes=>{for(const n of nodes)n.open=true;});await fit();
    await $('#help details').evaluateAll(nodes=>{for(const n of nodes)n.open=false;});
  }
  await page.setViewportSize({width:1420,height:940});
  for(const part of ['install','use']){
    const count=await $('#'+part+'Steps button').count();
    const images=new Set();
    for(let i=0;i<count;i++){
      await $('#'+part+'Steps button').nth(i).click();
      const image=$('#'+part+'Image');await image.evaluate(el=>el.decode());images.add(await image.getAttribute('src'));
      if(!installed&&i===1)await $('#'+part).screenshot({path:resolve(captures,part+'.png')});
    }
    assert.equal(images.size,count);
  }
  await $('#manual summary').click();
  for(const [sel,name] of [['#download',exe],['#manual a[download]',archive]]){
    const [download]=await Promise.all([page.waitForEvent('download'),$(sel).click()]);
    assert.equal(download.suggestedFilename(),name);
    console.log(installed?'Local':'Web',name,(await download.failure())||'no error');
    assert(fs.readFileSync(await download.path()).equals(fs.readFileSync(resolve(local,name))));
  }
  assert.equal(await $('.noinstall a').evaluate(e=>e.href),installed?pathToFileURL(resolve(local,'WindCraft - Share a tail vane.html')).href:urls);
  assert.deepEqual(errors,[]);
  console.log(installed?'Local':'Web layout','sample draft and Undo, 3 browser choices, Windows setup and ZIP bytes, 6 widths, zoom, links, no external traffic.');
  await context.close();
 }
}finally{server.close();await browser.close()}
