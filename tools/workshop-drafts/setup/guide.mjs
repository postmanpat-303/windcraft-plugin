// From the repo root, after build.py --test, run
// node tools/workshop-drafts/setup/guide.mjs
import {createHash} from 'node:crypto';
import {readFileSync,writeFileSync,mkdirSync,copyFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import path from 'node:path';
import assert from 'node:assert/strict';
import {makeDraft,fromWorkshop} from '../draft.js';

const dir=path.dirname(fileURLToPath(import.meta.url)),repo=path.resolve(dir,'../../..');
const output=path.join(repo,'dist'),qa=path.join(output,'setup/qa/screens');
const html='WindCraft - Install Workshop drafts.html',exe='WindCraft-Workshop-Setup-1.1.0.exe';
const archive='WindCraft-Workshop-drafts-1.1.0.zip',composer='WindCraft - Share a tail vane.html';
const original=path.resolve(dir,'../out'),install=path.join(output,'setup',exe);
const sha=file=>createHash('sha256').update(readFileSync(file)).digest('hex');
const png=file=>'data:image/png;base64,'+readFileSync(file).toString('base64');
const read=n=>readFileSync(path.join(dir,n),'utf8').trim();
const zipHash=sha(path.join(original,archive));
assert.equal(zipHash,'4ac31c854f8b77155ba3faf8387e856d42002b764b06e570216e436f90c67ee6');
const digest=sha(install);
assert(readFileSync(path.join(output,'setup/SHA256SUMS.txt'),'utf8').startsWith(digest+'  '+exe));
const data={
  draft:makeDraft({code:fromWorkshop(readFileSync(path.join(repo,'examples/vanes/WV1-SMILEY/Workshop.txt'),'utf8')).code}),
  setup:Object.fromEntries(['Brave','Chrome','Edge'].map(browser=>[browser,
    [1,2,3,4].map(i=>png(path.join(qa,browser+'-'+i+'.png')))])),
  use:['1-open','2-review','3-filled'].map(n=>png(path.join(repo,'gallery/drafts/'+n+'.png')))
};
const js=read('guide.js').replace('/*PREVIEW*/',()=>JSON.stringify(data).replaceAll('<','\\u003c'));
assert(!/<\/script/i.test(js));
const base=read('guide.html').replace('/*STYLE*/',()=>read('guide.css')).replace('/*CODE*/',()=>js)
  .replace('@@TILE@@',()=>png(path.join(repo,'windcraft/tiles/vane-smiley.png')))
  .replace('@@HASH@@',digest).replace('@@ZIPHASH@@',zipHash)
  .replace('@@SIZE@@',String(Math.round(readFileSync(install).length/1024))).replaceAll('@@EXE@@',exe);
for(const local of [false,true]){
  const folder=path.join(output,'guide',local?'local':'web');
  mkdirSync(folder,{recursive:true});
  const name=local?html:'index.html';
  const page=base.replaceAll('@@DRAFT@@',local?encodeURI(composer):'../')
    .replaceAll('@@ARCHIVE@@',local?archive:'../'+archive);
  assert(!/@@[A-Z]+@@|\/Users\/|\/home\/|[A-Z]:[\\]|file:\/\//i.test(page));
  writeFileSync(path.join(folder,name),page+'\n');
  copyFileSync(install,path.join(folder,exe));
  if(local)for(const f of [archive,composer])copyFileSync(path.join(original,f),path.join(folder,f));
  const names=[name,exe,...(local?[archive,composer]:[])];
  writeFileSync(path.join(folder,local?'Workshop setup SHA256.txt':'SHA256SUMS.txt'),
    names.map(file=>sha(path.join(folder,file))+'  '+file+'\n').join(''));
  console.log(local?'Offline':'Website',name,sha(path.join(folder,name)));
}
console.log('Verified inline examples, archive and installer',digest);
