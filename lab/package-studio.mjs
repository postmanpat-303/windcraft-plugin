// Run node bundle.mjs --air first. Both editions must contain the same HTML.
import {createHash} from 'node:crypto';
import {readFileSync,writeFileSync,mkdirSync} from 'node:fs';
import {zipSync,unzipSync} from 'fflate';
import assert from 'node:assert/strict';

const name='WindCraft Studio.html',archive='WindCraft-Studio.zip';
const dist=new URL('../dist/',import.meta.url),out=new URL('studio/',dist);
const html=readFileSync(new URL(name,dist));
const source=html.toString('utf8');
for(const check of ['id="windPanel"','id="chooseWind"','id="windUnits"','NASA POWER','Wind by region',
                    'id="customColours"','id="colourRecipe"','WindCraft 2.7.0+']){
  assert(source.includes(check),'Missing Studio feature '+check);
}
assert(!/\b[a-z]:[\\/](?:Users|Documents)\b|<script\b[^>]*\bsrc\s*=/i.test(source));
const zip=zipSync({[name]:html},{level:9,mtime:new Date(2026,11,31,0,0,0)});
const checked=unzipSync(zip);
assert.deepEqual(Object.keys(checked),[name]);
assert(html.equals(checked[name]));
mkdirSync(out,{recursive:true});
const entries=[['index.html',html],[archive,zip]];
const checks=[];
for(const [file,data] of entries){
  writeFileSync(new URL(file,out),data);
  checks.push(createHash('sha256').update(data).digest('hex')+'  '+file);
}
writeFileSync(new URL('SHA256SUMS.txt',out),checks.join('\n')+'\n');
console.log(checks.join('\n'));
