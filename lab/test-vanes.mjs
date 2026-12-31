// Test only the local Studio. Block external resources, including Workshop.
import {chromium} from 'playwright';
import fs from 'node:fs';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import assert from 'node:assert/strict';
import {unzipSync,strFromU8} from 'fflate';

const cpu=process.argv.includes('--cpu');
const browser=await chromium.launch({channel:process.env.WINDCRAFT_BROWSER||'msedge',headless:true,
  args:['--disable-background-networking','--disable-sync',cpu?'--disable-webgl':'--enable-unsafe-swiftshader']});
const src=pathToFileURL(resolve('../dist/WindCraft Studio.html')).href;
try{
  for(const [name,width,height] of [['desktop',1420,930],['phone',390,830]]){
    const page=await browser.newPage({viewport:{width,height},acceptDownloads:true,isMobile:name==='phone',hasTouch:name==='phone'});
    page.setDefaultTimeout(16000);
    const errors=[];
    page.on('pageerror',e=>errors.push(e.message));
    await page.route(/^https?:/,r=>{errors.push(r.request().url());r.abort()});
    const $=q=>page.locator(q), val=k=>$('[data-key="'+k+'"]');
    await page.goto(src);
    await page.waitForFunction(()=>document.querySelector('#recipe').value.startsWith('WC2/'));
    const code=()=>$('#recipe').inputValue();
    const before=await code();
    const waitToken=async expected=>{
      await page.waitForFunction(c=>document.getElementById('vaneCode').value===c&&document.getElementById('vaneThumb').naturalWidth===320,expected);
      assert.equal((await code()).split('/')[15],expected);
      assert.equal((await code()).replace(expected,'leaf'),before);
      assert.ok(!await $('#message').isVisible());
    };
    const checkPack=async (expected,title,compare)=>{
      const [download]=await Promise.all([page.waitForEvent('download'),$('#vanePack').click()]);
      assert.equal(download.suggestedFilename(),'WindCraft-'+expected+'.zip');
      const files=unzipSync(fs.readFileSync(await download.path()));
      assert.equal(Object.keys(files).length,4);
      for(const ext of ['.sc','.3mf','.png','.txt']) {
        const file=Object.keys(files).find(f=>f.endsWith(ext));
        assert.ok(file&&files[file].length);
        const filename=file.split('/').pop();
        assert.equal(filename,ext==='.txt'?'Workshop.txt':'WindCraft - '+title+ext);
        if(ext==='.txt'){
          const listing=strFromU8(files[file]);
          assert.ok(listing.includes(expected)&&listing.includes(title)&&listing.includes('mrgreen'));
        }
        if(compare)assert.equal(Buffer.compare(files[file],fs.readFileSync(resolve(compare,filename))),0);
      }
    };
    await $('[data-panel=hardware]').click();
    assert.equal(await val('tail').inputValue(),'leaf');
    await val('tail').selectOption('community');
    await waitToken('WV1-SMILEY');
    assert(await $('#vaneGallery').isVisible());
    assert(!await $('#vaneDesign').isVisible());
    await val('community_vane').selectOption({label:'Fart Tail'});
    await waitToken('WV1-FART');
    assert.equal(await val('community_vane').inputValue(),'fart');
    assert.match(await $('#vaneThumb').getAttribute('alt'),/Fart Tail.*yellow puff/);
    await val('community_vane').selectOption('shamrock');
    await waitToken('WV1-SHAMROCK');
    const card=await $('#vaneThumb').getAttribute('src');
    await $('#vaneImport').fill('bad code');
    await $('#vanePaste button').click();
    await $('#vaneError').waitFor({state:'visible'});
    assert.equal(await $('#vaneThumb').getAttribute('src'),card);
    await $('#vaneImport').fill('  wv1-fart ');
    await $('#vanePaste button').click();
    await waitToken('WV1-FART');
    assert.equal(await val('community_vane').inputValue(),'fart');
    assert.equal(await $('#vaneImport').inputValue(),'');
    assert(!await $('#vaneError').isVisible());
    await checkPack('WV1-FART','Fart Tail',process.env.WINDCRAFT_FART_PACK);
    await $('#vaneImport').fill('  wv1-shield-coral-wind ');
    await $('#vanePaste button').click();
    await waitToken('WV1-SHIELD-CORAL-WIND');
    await $('#vaneTools').scrollIntoViewIfNeeded();
    assert.equal(await val('vane_text').inputValue(),'WIND');
    assert.equal(await val('tail').inputValue(),'custom');
    await page.screenshot({path:resolve('../work/vanes-'+name+(cpu?'-cpu':'')+'.png')});
    await checkPack('WV1-SHIELD-CORAL-WIND','Shield WIND',process.env.WINDCRAFT_VANE_PACK);
    await val('vane_text').fill('');
    await waitToken('WV1-SHIELD-CORAL');
    await val('vane_shape').selectOption('pennant');
    await val('vane_text').fill('Go8');
    await val('vane_colour').selectOption('ink');
    await waitToken('WV1-PENNANT-INK-GO8');
    await val('base').selectOption('none');
    await $('#vaneTools').waitFor({state:'hidden'});
    await val('base').selectOption('pole');
    await $('#vaneTools').waitFor({state:'visible'});
    await waitToken('WV1-PENNANT-INK-GO8');
    await val('tail').selectOption('leaf');
    await $('#vaneTools').waitFor({state:'hidden'});
    assert.equal(await code(),before);
    await $('#undo').click();
    await $('#vaneTools').waitFor({state:'visible'});
    await waitToken('WV1-PENNANT-INK-GO8');
    assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));
    assert.deepEqual(errors,[]);
    await page.close();
    console.log(name,'passed gallery, Fart Tail and Shield WIND packs, template, code, bad input recovery, both mount states and undo');
  }
}finally{await browser.close()}
