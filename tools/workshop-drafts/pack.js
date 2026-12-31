// Read only the small Workshop.txt entry, never extract or attach an archive.
import {unzipSync} from 'fflate';
import {fromWorkshop,readPack} from './draft.js';
export async function readChoice(file){
  if(!file || !/\.zip$/i.test(file.name))return readPack(file);
  const invalid=()=>{throw Error('Choose a single WindCraft vane pack ZIP or its Workshop.txt file.');};
  if(file.size<22||file.size>5242880)invalid();
  let text;
  try{
    const bytes=new Uint8Array(await file.arrayBuffer());
    const dir=new DataView(bytes.buffer);
    // Both Studio and Save As produce a small ordinary ZIP with no comment.
    const end=bytes.length-22;
    if(dir.getUint32(end,true)!==0x06054b50||dir.getUint16(end+20,true)!==0||
       dir.getUint32(end+4,true)!==0||dir.getUint16(end+8,true)!==dir.getUint16(end+10,true)||
       dir.getUint16(end+10,true)>12||dir.getUint32(end+16,true)+dir.getUint32(end+12,true)!==end)invalid();
    let seen=0,length=0;
    const entries=unzipSync(bytes,{filter:entry=>{
      const path=entry.name;
      if(!/(?:^|\/)Workshop\.txt$/i.test(path))return false;
      if(++seen>1||path.startsWith('/')||path.includes('\\')||path.includes(':')||path.includes('\0')||path.split('/').includes('..')||
         entry.size<1||entry.size>32768||entry.originalSize<1||entry.originalSize>32768||![0,8].includes(entry.compression))invalid();
      length=entry.originalSize;
      return true;
    }});
    const result=Object.values(entries);
    if(seen!==1||result.length!==1||result[0].length!==length)invalid();
    text=new TextDecoder('utf-8',{fatal:true}).decode(result[0]);
  }catch{invalid();}
  return fromWorkshop(text);
}
