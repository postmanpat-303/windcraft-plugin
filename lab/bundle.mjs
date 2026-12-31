import fs from 'node:fs';
import {build} from 'esbuild';
import {makeEngine} from './engine.js';
const read=p=>fs.readFileSync(p,'utf8');
if(!process.argv.includes('--air'))throw Error('Run node bundle.mjs --air. The archived Studio is separate.');
const bin=fs.readFileSync('../work/air-core.wasm','base64');
const module=new WebAssembly.Module(Buffer.from(bin,'base64'));
if(WebAssembly.Module.imports(module).length)throw Error('Use the Studio core without the plugin feature');
if(!WebAssembly.Module.exports(module).some(e=>e.name==='save_u1'))throw Error('Build the WindCraft engine with U1 export support');
const engine=makeEngine(bin);
const check=engine({construction:'air',style:'fan',count:9,rear_count:11,sweep:40,pole_mm:25.4,palette:'eclipse'});
if(!check.code.startsWith('WC2/fan/')||!check.code.endsWith('/eclipse/25.4')||!check.shopping||!check.workshop)throw Error('Expected the WindCraft engine with workshop and pole settings');
const inks=['#39DAD3','#7322B6'];
const rgb=engine({...check.settings,rotor_colours:inks});
const restored=engine({mode:'code',code:rgb.code});
if(rgb.code!==check.code.replace('/eclipse/','/eclipse~39DAD3~7322B6/')||restored.code!==rgb.code||
   [rgb,restored].some(k=>inks.some((v,i)=>k.parts[i].color!==v||k.settings.rotor_colours?.[i]!==v))){
  throw Error('Rebuild the Studio core with WC2 custom rotor colours.');
}
const bundle=await build({entryPoints:['main.js'],bundle:true,format:'iife',minify:true,write:false,
  legalComments:'inline',target:'es2022',define:{WINDCRAFT_BINARY:JSON.stringify(bin)}});
const js=bundle.outputFiles[0].text.replaceAll('</script','<\\/script');
const html=read('studio.html').replace('/*STYLES*/',()=>read('studio.css')).replace('/*APP*/',()=>js);
const license=['three','fflate'].map(k=>read('node_modules/'+k+'/LICENSE')).join('\n').replaceAll('--','–');
fs.mkdirSync('../dist',{recursive:true});
const out='../dist/WindCraft Studio.html';
fs.writeFileSync(out,html+'\n<!--\n'+license+'\n-->\n');
console.log(out,'bundle size',html.length);
