// Test only the local Studio. Block external resources, including Workshop.
import {chromium} from 'playwright';
import fs from 'node:fs';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import assert from 'node:assert/strict';
import {unzipSync,strFromU8} from 'fflate';

function compareFinish(plain,raised){
  const asset=(files,ext)=>files[Object.keys(files).find(f=>f.endsWith(ext))];
  const features=files=>JSON.parse(strFromU8(unzipSync(asset(files,'.sc'))['document.json'])).features;
  const height=files=>{
    const xml=strFromU8(unzipSync(asset(files,'.3mf'))['3D/3dmodel.model']);
    const zs=[...xml.matchAll(/<vertex [^>]+ z="([^"]+)"/g)].map(m=>Number(m[1]));
    assert.equal(Math.min(...zs),0);
    return Math.max(...zs);
  };
  assert.equal(height(plain),2.8);
  assert.equal(height(raised),3.4);
  const relief=files=>features(files).find(f=>f.type==='extrude'&&/leaf veins/i.test(f.name));
  assert.equal(relief(plain),undefined);
  const joined=relief(raised);
  assert.equal(joined.operation,'join');
  assert.equal(+joined.extent.distance,0.6);
  assert.equal(joined.suppressed,false);
  assert.notEqual(Buffer.compare(asset(raised,'.png'),asset(plain,'.png')),0);
  assert.match(strFromU8(asset(plain,'Workshop.txt')),/^Leaf veins +Off$/m);
  assert.match(strFromU8(asset(raised,'Workshop.txt')),/^Leaf veins +On$/m);
}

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
    const getPack=async expected=>{
      const [download]=await Promise.all([page.waitForEvent('download'),$('#vanePack').click()]);
      assert.equal(download.suggestedFilename(),'WindCraft-'+expected+'.zip');
      const files=unzipSync(fs.readFileSync(await download.path()));
      assert.equal(Object.keys(files).length,4);
      return files;
    };
    const checkPack=async (expected,title,compare)=>{
      const files=await getPack(expected);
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
    const veins=page.getByRole('checkbox',{name:'Leaf veins',exact:true});
    const toggleVeins=async()=>{
      const prior=await code();
      await $('label[for=leafVeins]').click();
      await page.waitForFunction(c=>document.getElementById('recipe').value!==c,prior);
      assert(!await $('#message').isVisible());
      return code();
    };
    const load=async recipe=>{
      await $('#open').click();
      if(typeof recipe==='string')await $('#code').fill(recipe);
      else await $('#readFile').setInputFiles({name:'saved.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(recipe))});
      await $('#apply').click();
      await $('#modal').waitFor({state:'hidden'});
      assert.equal(await code(),recipe.code??recipe);
    };
    assert(await veins.isChecked());
    await val('tail').selectOption('arrow');
    await page.waitForFunction(()=>document.getElementById('recipe').value.split('/')[15]==='arrow');
    assert(await veins.isChecked());
    await val('tail').selectOption('community');
    await waitToken('WV1-SMILEY');
    assert(!await veins.isChecked());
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
    assert(!await veins.isVisible());
    await val('base').selectOption('pole');
    await $('#vaneTools').waitFor({state:'visible'});
    await waitToken('WV1-PENNANT-INK-GO8');
    await val('tail').selectOption('leaf');
    await $('#vaneTools').waitFor({state:'hidden'});
    assert.equal(await code(),before);
    await $('#undo').click();
    await $('#vaneTools').waitFor({state:'visible'});
    await waitToken('WV1-PENNANT-INK-GO8');
    assert(!await veins.isChecked());
    const outline='WV1-PENNANT-INK-GO8',plain=await code();
    const plainPack=await getPack(outline);
    const raised=await toggleVeins();
    assert(await veins.isChecked());
    assert(await $('#outlineHint').isVisible());
    assert.equal(await $('#vaneCode').inputValue(),outline);
    compareFinish(plainPack,await getPack(outline));
    const [download]=await Promise.all([page.waitForEvent('download'),$('#save').click()]);
    const saved=JSON.parse(fs.readFileSync(await download.path(),'utf8'));
    assert.equal(saved.settings.leaf_veins,true);
    assert.equal(saved.code,raised);
    await $('#undo').click();
    assert.equal(await code(),plain);
    assert(!await veins.isChecked());
    assert(!await $('#outlineHint').isVisible());
    await $('#redo').click();
    assert.equal(await code(),raised);
    assert(await veins.isChecked());
    await load(before);
    assert(await veins.isChecked());
    const flat=await toggleVeins();
    assert(!await veins.isChecked());
    assert.equal(await $('[data-view=assembly]').getAttribute('aria-pressed'),'true');
    await load(raised);
    assert(await veins.isChecked());
    assert(await $('#outlineHint').isVisible());
    await load(flat);
    assert(!await veins.isChecked());
    await load(plain);
    assert(!await veins.isChecked());
    assert(!await $('#outlineHint').isVisible());
    await load(saved);
    assert(await veins.isChecked());
    assert(await $('#outlineHint').isVisible());
    assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));
    assert.deepEqual(errors,[]);
    await page.close();
    console.log(name,'passed gallery, vane packs, template, code, bad input recovery, mount states, leaf veins, recipe loading and undo');
  }
}finally{await browser.close()}
