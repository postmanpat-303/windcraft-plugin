// Group existing animated previews without resampling frames or changing speed.
// Workshop allows 20 files, including the plugin and the eight source cards.
const fs=require('node:fs');
const path=require('node:path');
const assert=require('node:assert/strict');
const gallery=path.resolve(__dirname,'../gallery');
const sets={
 'sun-and-loops':['sun-garden','loop-dance'],
 'tide-and-lace':['midnight-tide','frost-lace'],
 'rings-and-web':['tidal-rings','ember-web'],
 'fan-rose-hive':['fan-duet','double-rose','golden-hive']
};
function clip(name){
 const src=fs.readFileSync(path.join(gallery,name+'.webp'));
 assert.equal(src.toString('ascii',0,4),'RIFF');
 assert.equal(src.readUInt32LE(4),src.length-8);
 assert.equal(src.toString('ascii',8,12),'WEBP');
 const chunks=[];
 let offset=12;
 while(offset<src.length){
  const len=src.readUInt32LE(offset+4);
  const end=offset+8+len+(len%2);
  assert(end<=src.length);
  chunks.push(src.subarray(offset,end));
  offset=end;
 }
 const [extended,animation,...frames]=chunks;
 assert.equal(extended.toString('ascii',0,4),'VP8X');
 assert.equal(animation.toString('ascii',0,4),'ANIM');
 assert.equal(animation.readUInt16LE(12),0);
 assert(frames.length>0&&frames.every(f=>f.toString('ascii',0,4)==='ANMF'));
 // Each scene must begin with a full-canvas replacement frame.
 assert.equal(frames[0].readUIntLE(8,6),0);
 assert(frames[0].subarray(14,20).equals(extended.subarray(12,18)));
 assert(frames[0][23]&2);
 return {header:Buffer.concat([extended,animation]),frames};
}
for(const [id,names] of Object.entries(sets)){
 const clips=names.map(clip), header=clips[0].header;
 assert(clips.every(c=>c.header.equals(header)));
 const frames=clips.flatMap(c=>c.frames);
 const dest=Buffer.concat([Buffer.from('RIFF    WEBP'),header,...frames]);
 dest.writeUInt32LE(dest.length-8,4);
 assert(dest.length<10000000,id+' exceeds the picture limit');
 fs.writeFileSync(path.join(gallery,id+'.webp'),dest);
 console.log(id,frames.length,'frames',dest.length,'bytes');
}
