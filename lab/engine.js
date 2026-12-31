// The studio and the SolidCraft component use the same Rust engine.
export function makeEngine(base64) {
  const wasm = new WebAssembly.Instance(new WebAssembly.Module(
    Uint8Array.from(atob(base64), c => c.charCodeAt(0)))).exports;
  const encoder = new TextEncoder(), decoder = new TextDecoder();
  function invoke(input, method) {
    const bytes=encoder.encode(JSON.stringify(input));
    const offset=wasm.prepare(bytes.length);
    if(!offset) throw Error('This recipe is too large.');
    new Uint8Array(wasm.memory.buffer,offset,bytes.length).set(bytes);
    const ptr=method(), size=wasm.length();
    return wasm.memory.buffer.slice(ptr,ptr+size);
  }
  function build(input){
    const arr=invoke(input,wasm.generate), size=arr.byteLength;
    const len=new DataView(arr).getUint32(0,true);
    const kit=JSON.parse(decoder.decode(new Uint8Array(arr,4,len)));
    if(kit.error)throw Error(kit.error);
    let at=(len+7)&~3;
    for(const p of kit.parts){
      p.pos=new Float32Array(arr,at,p.v*3);at+=p.v*12;
      p.idx=new Uint32Array(arr,at,p.f*3);at+=p.f*12;
      p.isRotor=/ (CCW|CW)$/.test(p.name);
    }
    if(at!==size)throw Error('Incomplete rotor data.');
    return kit;
  }
  build.saveU1=(settings,{brim=false,stabilize=true}={})=>{
    if(settings.construction!=='air')throw Error('Open a WindCraft design before saving a project.');
    const bytes=new Uint8Array(invoke({settings,options:{scope:'all',fits:true,spares:true,brim:brim===true,stabilize:stabilize!==false}},wasm.save_u1));
    if(bytes[0]!==80||bytes[1]!==75){
      throw Error(JSON.parse(decoder.decode(bytes)).error||'Could not create the U1 project.');
    }
    return bytes;
  };
  build.vaneImage=code=>{
    const bytes=new Uint8Array(invoke(code,wasm.vane_preview));
    if(bytes[0]!==137)throw Error(JSON.parse(decoder.decode(bytes)).error||'Could not preview the vane.');
    return bytes;
  };
  build.vanePack=settings=>{
    const bytes=new Uint8Array(invoke(settings,wasm.save_vane));
    if(bytes[0]!==80||bytes[1]!==75)throw Error(JSON.parse(decoder.decode(bytes)).error||'Could not create the Workshop vane pack.');
    return bytes;
  };
  return build;
}

// Convert only the construction-specific fields. The engine validates all remaining values.
export function convertRecipe(code){
  const fields=code.trim().split('/');
  if(fields[0]!=='WC1'||fields.length!==17||!(+fields[8]>=10&&+fields[8]<=35)||
     !(+fields[10]>=1.6&&+fields[10]<=3.2))throw Error('Choose a complete older WindCraft recipe.');
  fields[0]='WC2';fields[8]='52';fields[10]='1';
  return fields.join('/');
}
