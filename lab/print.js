import {zipSync,strToU8} from 'fflate';
import {metric,imperial,shownWind} from './wind.js';

const enc = text => strToU8(text);
const xml = s => s.replaceAll('&','&amp;').replaceAll('"','&quot;').replaceAll('<','&lt;').replaceAll('>','&gt;');
const validName = n=> n.replace(/[^A-Za-z0-9._ -]/g,'-');
export function printAdvice(){
  return 'Keep supports off. Place the web flat against the bed and the raised features up. Use 100% scale with bridge detection on. Inspect thin ribs, bridges and clearances in your slicer.';
}
export function saveBlob(name,data,type='application/octet-stream') {
  const blob=new Blob([data],{type}),a=document.createElement('a');
  a.download=name; a.href=URL.createObjectURL(blob); document.body.append(a); a.click(); a.remove();
  setTimeout(()=>URL.revokeObjectURL(a.href),30000);
}
export function printParts(k){
  if(k.plan.oversize.length) throw Error(k.plan.oversize[0]);
  const fit=k.settings.layout==='fit';
  return k.plan.items.map(t=>{
    const p=k.parts.find(p=>p.name===t.name && !p.hardware);
    if(!p)throw Error('Missing part '+t.name);
    const pos=new Float32Array(p.pos.length);
    if(fit)pos.set(p.pos);
    else for(let j=0;j<pos.length;j+=3){
      const x=p.pos[j],y=p.pos[j+1],z=p.pos[j+2];
      for(let d=0;d<3;d++){
        const [a,b,c]=t.basis[d];
        const f=a*x+b*y+c*z+t.offset[d];
        pos[j+d]=Math.abs(f)<.00003?0:f;
      }
    }
    return {...p,pos,plate:t.plate};
  });
}
function stl(p){
  const buf=new ArrayBuffer(84+p.f*50),a=new DataView(buf);
  new Uint8Array(buf).set(enc('WindCraft mm | '+p.name).slice(0,79));
  a.setUint32(80,p.f,true);let offset=84;
  const f=n=>{a.setFloat32(offset,n,true);offset+=4;};
  for(let i=0;i<p.idx.length;i+=3){
    const u=p.idx[i]*3,v=p.idx[i+1]*3,w=p.idx[i+2]*3,r=p.pos;
    const ax=r[v]-r[u],ay=r[v+1]-r[u+1],az=r[v+2]-r[u+2];
    const bx=r[w]-r[u],by=r[w+1]-r[u+1],bz=r[w+2]-r[u+2];
    const nx=ay*bz-az*by,ny=az*bx-ax*bz,nz=ax*by-ay*bx,L=Math.hypot(nx,ny,nz);
    if(L<1e-12)throw Error('Degenerate face in '+p.name);
    f(nx/L);f(ny/L);f(nz/L);
    for(const j of [u,v,w]){f(r[j]);f(r[j+1]);f(r[j+2]);}
    offset+=2;
  }
  return new Uint8Array(buf);
}
const cp='<?xml version="1.0" encoding="UTF-8"?>';
function mf(parts,settings){
  if(settings.construction!=='air')throw Error('Choose a WindCraft design to prepare these plates.');
  const app='WindCraft';
  let lines=[cp,'<model unit="millimeter" xml:lang="en-US" xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02"><metadata name="Application">'+app+'</metadata><resources>'];
  // Keep the original material-free plates for the built-in palettes. Only
  // custom rotor objects receive a core 3MF base material, never the fit parts.
  const inks=settings.rotor_colours?[...new Set(parts.filter(p=>p.isRotor).map(p=>p.color))]:[];
  const materialId=parts.length+1;
  if(inks.length){
    lines.push('<basematerials id="'+materialId+'">');
    inks.forEach(c=>lines.push('<base name="Rotor '+xml(c)+'" displaycolor="'+xml(c)+'"/>'));
    lines.push('</basematerials>');
  }
  parts.forEach((p,i)=>{
    const material=inks.length&&p.isRotor?' pid="'+materialId+'" pindex="'+inks.indexOf(p.color)+'"':'';
    lines.push('<object id="'+(i+1)+'" type="model" name="'+xml(p.name)+'"'+material+'><mesh><vertices>');
    for(let j=0;j<p.pos.length;j+=3){
      lines.push('<vertex x="'+p.pos[j].toFixed(5)+'" y="'+p.pos[j+1].toFixed(5)+'" z="'+p.pos[j+2].toFixed(5)+'"/>');
    }
    lines.push('</vertices><triangles>');
    for(let j=0;j<p.idx.length;j+=3)lines.push('<triangle v1="'+p.idx[j]+'" v2="'+p.idx[j+1]+'" v3="'+p.idx[j+2]+'"/>');
    lines.push('</triangles></mesh></object>');
  });
  lines.push('</resources><build>');
  parts.forEach((_,i)=>lines.push('<item objectid="'+(i+1)+'"/>'));
  lines.push('</build></model>');
  return zipSync({
    '[Content_Types].xml':enc(cp+'<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="model" ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/></Types>'),
    '_rels/.rels':enc(cp+'<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Target="/3D/3dmodel.model" Id="rel0" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/></Relationships>'),
    '3D/3dmodel.model':enc(lines.join('\n'))
  },{level:6});
}
export function shoppingList(k){
  return k.shopping.length?k.shopping:[k.settings.base==='none'?'Supply your own shaft and mount.':'No additional hardware needed.'];
}
export function workshopNotes(k,{brim=false,stabilize=true}={}){
  const rotor=brim?'2 mm outer rotor brims on.':'Rotor brims off. If petal tips lift, try a 2 mm outer brim.';
  const fittings=k.settings.base==='none'?'':stabilize?' Tall fittings use 4–6 mm outer brims.':' Fitting brims off.';
  return [...k.workshop,'Snapmaker U1 project · Supports off. '+rotor+fittings];
}
function explain(k,parts,u1,unit) {
  const s=k.settings,r=k.report;
  const instructions=[
    'WindCraft   /   '+k.code,
    'Nominal skin '+s.thickness+' mm, fin angle '+s.pitch+'° from the bed.','',
    'WHAT YOU WILL NEED',...shoppingList(k),'','WORKSHOP NOTES',...workshopNotes(k,u1),'',
    'Use a separate 3MF for each suggested plate. Alternatively use the individual STL files.',
    'Dimensions are millimetres. Verify orientation, toolpaths, margins, supports and adhesion in your slicer.',
    'The plates are geometry only. They contain no printer settings or toolpaths.',
    'Start with the three coupons. One bump is −0.10 mm, two matches this design, three is +0.10 mm on the bore diameter.',
    'Adjustments are relative to the chosen correction. Keep the final correction within ±0.15 mm.',
    'The chosen bore correction is '+s.fit.toFixed(2)+' mm. '+(s.bearing?'Check for a snug bearing fit without binding. Keep the seals clear.':'Check that each rotor spins freely on the Ø8 mm shaft.'),
    printAdvice(s),
    'Test outdoors only after a controlled low-speed check. Stop if anything rubs, loosens, rocks or cracks.',
    'See the WindCraft assembly guide for the full assembly order and limitations.','',
    'PRINT'
  ];
  instructions.push('Start with dry PETG, a 0.4 mm nozzle and 0.20 mm layers. Inspect the web on the first layer.');
  if(['web','snowflake'].some(id=>s.style===id||(s.double&&s.rear_style===id))){
    instructions.push('On Spiderweb and Snowflake, check the raised fins along the spokes and the fine branches.');
  }
  if(s.base!=='none')instructions.push('Keep the supplied orientations. Inspect the short yoke bridges. The pointed hole roof is intentional. Remove loose strands and check all key slots.');
  for(let i=1;i<=k.plan.plates;i++){
    const label=k.plan.labels[i-1];
    instructions.push('','Plate '+i+'   '+label);
    if(label.includes('rotor'))instructions.push('Web down. Keep supports off. The raised side faces the wind.');
    if(label.startsWith('Frame'))instructions.push('Try 4–5 walls, 30–35% infill. Inspect yoke bridges, key slots and spacer ends.');
    if(label.startsWith('Mast'))instructions.push('Allow 136 mm height for the mast or 178 mm with the stake. Try 5 walls and 35% infill. Check adhesion and shoulder toolpaths.');
    if(label.startsWith('Keys'))instructions.push('Keep the supplied flat orientation. Use enough wall loops to fill the section. Print spare keys.');
    for(const p of parts)if(p.plate===i)instructions.push('   '+p.name+'   '+p.color);
  }
  if(r) {
    instructions.push('','WIND CHECK AT '+shownWind(s.wind,unit)+' '+unit+'   /   static estimates');
    for(const side of ['front','rear'])if(r[side]){
      const a=r[side];instructions.push(side+'   '+a.rotation+'   '+a.torque_nmm.toFixed(2)+' N·mm at rest, start '+(a.start_m_s==null?'unresolved':shownWind(a.start_m_s,unit,2)+' '+unit)+', tip flex '+a.tip_mm.toFixed(2)+' mm.');
    }
    if(r.clearance_margin_mm!=null)instructions.push('Estimated rotor clearance '+r.clearance_margin_mm.toFixed(2)+' mm.');
    if(r.stock_mount_margin_mm!=null)instructions.push('Estimated stock mount clearance '+r.stock_mount_margin_mm.toFixed(2)+' mm.');
    instructions.push('Check the thin web and raised features for distortion. Low mass alone does not ensure an easy start.');
    instructions.push(...r.warnings,'Material, friction, wind and support assumptions need physical verification. No safe wind rating is implied.');
  }
  return instructions.join('\r\n')+'\r\n';
}
// Older Studio versions validate every settings key. Store the RGB pair
// alongside preview preferences so they can still read the named palette.
export function designRecord(k,preview,u1){
  const {rotor_colours:colours,...settings}=k.settings;
  if(colours)preview={...preview,rotorColours:colours};
  return {version:1,code:k.code,settings,preview,u1};
}
export function bundleKit(k,fit,preview,u1){
  const data={},parts=printParts(k);
  data['Start here.txt']=enc(explain(k,parts,u1,preview?.windUnit===imperial?imperial:metric));
  data['WindCraft.json']=enc(JSON.stringify(designRecord(k,preview,u1),null,2));
  data['Wind estimates.json']=enc(JSON.stringify(k.report,null,2));
  for(let i=1;i<=k.plan.plates;i++){
    const plate=parts.filter(p=>p.plate===i);
    data['Plates/Plate '+i+'.3mf']=[mf(plate,k.settings),{level:0}];
  }
  for(const p of parts)data['Individual parts/'+validName(p.name)+'.stl']=stl(p);
  if(fit) data['Check fit first.3mf']=[fitFile(fit),{level:0}];
  return zipSync(data,{level:4});
}
export function fitFile(k){return mf(printParts(k),k.settings);}
