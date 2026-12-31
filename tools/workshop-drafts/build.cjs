// No remote runtime dependencies. Use the existing locked WindCraft lab build.
const path = require('node:path');
const fs = require('node:fs');
const { buildSync } = require('esbuild');
const {zipSync} = require('fflate');
const root=__dirname, base=path.resolve(process.env.WINDCRAFT_ROOT||path.join(root,'../..'));
const out=path.join(root,'out'), dir=path.join(out,'WindCraft Workshop drafts');
fs.mkdirSync(dir,{recursive:true});
const images=Object.fromEntries(['round','pennant','shield','smiley','shamrock','fart'].map(n=>[
  n.toUpperCase(),'data:image/png;base64,'+fs.readFileSync(path.join(base,'windcraft','tiles','vane-'+n+'.png')).toString('base64')]));
fs.writeFileSync(path.join(root,'art.json'),JSON.stringify(images));
for(const ext of [true,false]){
  const result=buildSync({absWorkingDir:root,entryPoints:['panel.js'],bundle:true,format:'iife',target:'es2021',
    write:false,nodePaths:[path.join(base,'lab','node_modules')],define:{EXTENSION:JSON.stringify(ext)},loader:{'.html':'text','.css':'text'},charset:'utf8',legalComments:'none'});
  const licences=['LICENSE','lab/node_modules/fflate/LICENSE'].map(n=>fs.readFileSync(path.join(base,n),'utf8')).join('\nfflate 0.8.2\n');
  const js='/*!\n'+licences.replace(/\r\n/g,'\n')+'\n*/\n'+result.outputFiles[0].text.replace(/^  \/\/ .*?node_modules\/fflate\/esm\/browser.js$/gm,'  // fflate 0.8.2');
  if(ext){
    fs.writeFileSync(path.join(dir,'windcraft.js'),js);
    const files=['manifest.json','open.js','windcraft.js','LICENSE'];
    for(const file of files.filter(n=>n!=='windcraft.js'))fs.copyFileSync(file==='LICENSE'?path.join(base,file):path.join(root,file),path.join(dir,file));
    const data=Object.fromEntries(files.map(n=>[n,fs.readFileSync(path.join(dir,n))]));
    fs.writeFileSync(path.join(out,'WindCraft-Workshop-drafts-1.0.0.zip'),zipSync(data,{level:9,mtime:new Date(2026,0,1)}));
  } else {
    if(/<\/script/i.test(js))throw Error('Inline script must not close early');
    const page='<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><meta name="referrer" content="no-referrer"><meta http-equiv="Content-Security-Policy" content="default-src \'none\'; img-src data:; style-src \'unsafe-inline\'; script-src \'unsafe-inline\'; base-uri \'none\'; form-action \'none\'"><title>WindCraft · Share a tail vane</title></head><body><div id="helper"></div><noscript>Enable JavaScript to prepare a local WindCraft Workshop draft.</noscript><script>'+js+'</script></body></html>';
    fs.writeFileSync(path.join(out,'WindCraft - Share a tail vane.html'),page);
  }
}
console.log('Built offline composer and optional Workshop helper.');
