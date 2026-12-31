// From lab/: node test-blade-advice.mjs. Uses the same local WASM as Studio.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {strFromU8,unzipSync} from 'fflate';
import {makeEngine} from './engine.js';
import {airPatterns} from './catalog.js';
import {compareBlades,rankBlades} from './blade-advice.js';

const build=makeEngine(readFileSync(new URL('../work/air-core.wasm',import.meta.url),'base64'));
const base=build({construction:'air'}).settings;
const rank=changes=>{
  const settings=Object.freeze({...base,...changes});
  const candidates=[...compareBlades(settings,build)];
  const ranked=rankBlades(candidates,settings);
  assert.equal(ranked.length,9);
  assert.deepEqual(candidates.map(x=>x.id),airPatterns.map(([id])=>id),'Keep the original order');
  for(const item of ranked){
    const {report:r}=item;
    assert.equal(r.wind_m_s,settings.wind);
    const rotors=settings.double?[r.front,r.rear]:[r.front];
    assert.equal(item.tip,Math.max(...rotors.map(x=>x.tip_mm)));
    const thresholds=rotors.map(x=>x.start_m_s);
    assert.equal(item.start,thresholds.includes(null)?null:Math.max(...thresholds));
    const gaps=[r.clearance_margin_mm,r.stock_mount_margin_mm].filter(Number.isFinite);
    assert.equal(item.margin,gaps.length?Math.min(...gaps):null);
    assert.equal(item.inflow,r.rear?.wind_factor??null);
    assert.equal(item.starts,rotors.every(x=>x.starts));
    assert.equal(item.sensitive,rotors.some(x=>x.start_high_drag_m_s==null||settings.wind<=x.start_high_drag_m_s)||
      !!(r.rear&&(!settings.counter||r.rear.phase_start_fraction<1||
        r.rear.start_deep_shadow_m_s==null||settings.wind<=r.rear.start_deep_shadow_m_s)));
    assert.notEqual(item.concern,'unavailable');
    assert.deepEqual(Object.keys(item.patch).sort(),settings.double?
      ['count','rear_count','rear_style','style','sweep']:['count','style','sweep']);
  }
  return ranked;
};

// Hand-edited geometry, rear pattern, vane, 608 axle and local print settings
// must survive comparison. One call to next() must cost just one kit build.
const original=build({construction:'air',wind:5.7,style:'web',count:10,rear_count:13,rear_style:'fan',
  counter:false,clockwise:true,tail:'custom',vane_shape:'round',vane_text:'WEST',leaf_veins:true,phase:67,
  gap:15,pitch:58,thickness:1.2,ratio:93,fit:.11,diameter:184,bed:245,margin:7,bearing:true,keyed:true,base:'pole',pole_mm:25.4});
const held=original.code,s=Object.freeze({...original.settings});
const calls=[];
const iterator=compareBlades(s,options=>{calls.push(options);return build(options);});
assert.equal(calls.length,0);
const samples=[];
for(const [id,name,count,sweep] of airPatterns){
  const {done,value}=iterator.next();
  assert(!done);
  samples.push(value);
  assert.equal(calls.length,samples.length);
  assert.equal(value.id,id);assert.equal(value.name,name);
  assert.deepEqual(value.patch,{style:id,count,sweep,rear_count:count+2,rear_style:'match'});
  assert.deepEqual(calls.at(-1),{...s,...value.patch});
  assert(!('parts' in value));
}
assert(iterator.next().done);
assert.equal(calls.length,9);
const choices=rankBlades(samples,s);
assert(choices.every(x=>x.sensitive),'Same direction is sensitive to swirl');
assert(choices.every(x=>x.concern===null),'Both rotors are intentionally clockwise');
assert.equal(build(s).code,held);

// Only an explicit patch changes the recipe. Check the real slicer project.
const choice=choices[0];
const applied=build({...s,...choice.patch});
assert.notEqual(applied.code,held);
assert.deepEqual(applied.settings,{...s,...choice.patch});
assert.equal(applied.vaneCode,original.vaneCode);
assert.deepEqual(applied.report,choice.report);
const reopened=build({mode:'code',code:applied.code,wind:s.wind,bed:s.bed,margin:s.margin});
assert.equal(reopened.code,applied.code);
assert.deepEqual(reopened.report,applied.report);
const u1=Object.freeze({brim:true,stabilize:false});
const project=unzipSync(build.saveU1(applied.settings,u1));
assert(strFromU8(project['3D/3dmodel.model']).includes(applied.code+'</metadata>'));
const profile=JSON.parse(strFromU8(project['Metadata/project_settings.config']));
assert.match(profile.printer_model,/Snapmaker U1/);
assert.equal(profile.brim_type,'outer_only');
assert.equal(profile.enable_support,'0');
assert.equal(build(s).code,held);

const calm=rank({wind:0});
assert(calm.every(x=>!x.starts));
assert.equal(calm[0].start,Math.min(...calm.map(x=>x.start)));
const light=rank({wind:2.55});
assert(light[0].starts&&light[0].sensitive);
assert(light.some(x=>!x.starts));
assert.equal(light[0].id,'sunflower');
const normal=rank({wind:4});
assert.equal(normal[0].id,'toroidal');
assert(normal[0].starts&&!normal[0].sensitive&&!normal[0].concern);
assert(normal[0].tip<light[0].report.rear.sensitivity.find(x=>x.wind_m_s===4).tip_mm);
assert(normal[0].inflow>light[0].inflow);
const steel=rank({wind:4,bearing:true});
assert(steel[0].starts&&!steel[0].sensitive);
assert.notEqual(steel[0].id,normal[0].id);
assert(rank({wind:8,bearing:true,thickness:1.4}).every(x=>x.starts&&!x.concern));
assert(rank({wind:12}).every(x=>x.concern==='clearance'&&x.margin<0));
assert(rank({wind:4,bed:120}).every(x=>x.concern==='bed'&&x.oversize.length>0));
assert(rank({wind:4,diameter:120}).some(x=>x.report.rear.start_high_drag_m_s===null&&x.sensitive));

const solo=rank({double:false,base:'none',rear_count:20,rear_style:'web'});
assert(solo.every(x=>x.inflow===null&&x.margin===null&&x.concern===null));
assert(rank({double:false,base:'pole'}).every(x=>x.margin===x.report.stock_mount_margin_mm));
assert(rank({base:'none'}).every(x=>x.margin===x.report.clearance_margin_mm));
assert(rank({wind:20,diameter:240,thickness:.8,base:'none',double:false})
  .every(x=>x.margin===null&&x.concern==='stiffness'));

// Isolate boundaries that can coincide in real reports. The clean reference
// must stay first, and the original report must stay unchanged.
const reference=normal[0];
function changed(edit){
  const copy=structuredClone(reference);
  edit(copy.report,copy);
  const [first,other]=rankBlades([copy,reference],base);
  assert.equal(first.report,reference.report);
  return other;
}
for(const gap of [-.01,0,2]){
  const x=changed(r=>r.clearance_margin_mm=gap);
  assert.equal(x.concern,'clearance');assert.equal(x.margin,gap);
}
assert.equal(changed(r=>r.stock_mount_margin_mm=-1).concern,'clearance');
assert.equal(changed(r=>r.front.stress_mpa=5.1).concern,'stiffness');
assert.equal(changed(r=>r.shaft_stress_mpa=5.1).concern,'stiffness');
assert.equal(changed(r=>r.rear.tip_mm=7.21).concern,'stiffness');
assert.equal(changed(r=>r.warnings.push('Printed axle stress exceeds the review threshold.')).concern,'stiffness');
assert.equal(changed(r=>r.rear.rotation=r.front.rotation).concern,'drive');
const impossible=changed(r=>r.front.start_m_s=null);
assert.equal(impossible.start,null);assert.equal(impossible.concern,'drive');assert(!impossible.starts);
for(const edit of [r=>r.front.start_high_drag_m_s=null,r=>r.rear.start_high_drag_m_s=4,
  r=>r.rear.phase_start_fraction=127/128,r=>r.rear.start_deep_shadow_m_s=4]){
  const x=changed(edit);assert(x.starts&&x.sensitive&&!x.concern);
}
for(const edit of [r=>delete r.rear,r=>r.wind_m_s=3,r=>r.front.tip_mm=NaN,
  r=>r.stock_mount_margin_mm=null,r=>r.clearance_margin_mm=Infinity,
  r=>delete r.front.start_high_drag_m_s,r=>r.rear.phase_start_fraction=2,
  r=>r.front.start_m_s=-1,r=>delete r.shaft_stress_mpa,
  r=>r.rear.wind_factor=1.1,r=>r.rear.stress_mpa=-1,(_,c)=>delete c.oversize]){
  assert.equal(changed(edit).concern,'unavailable');
}
assert.equal(rankBlades([{report:null,oversize:[]}],base)[0].concern,'unavailable');
assert.equal(rankBlades([undefined],base)[0].concern,'unavailable');
assert.deepEqual(rankBlades([],base),[]);
console.log('Nine blade styles passed wind, startup, wake, flex, clearance, bed, axle, editable recipe and U1 checks.');
