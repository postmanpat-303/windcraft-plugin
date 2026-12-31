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

function savedColours(value){
  if(value===undefined)return;
  if(!Array.isArray(value)||value.length!==2||value.some(v=>typeof v!=='string'||!/^#[0-9a-f]{6}$/i.test(v))){
    throw Error('Choose a design with two rotor colours in #RRGGBB format.');
  }
  return value.map(v=>v.toUpperCase());
}

// Studio 2.6 stored custom colours in preview, with a named recipe. Only
// migrate that pair after verifying the original code against its settings.
export function restoreDesign(build,saved){
  const pair=savedColours(saved.settings.rotor_colours);
  const legacy=savedColours(saved.preview?.rotorColours);
  if(pair&&legacy&&pair.some((v,i)=>v!==legacy[i])){
    throw Error('The saved rotor colours disagree with the preview.');
  }
  const check=build({...saved.settings,construction:'air',mode:'design',code:'',
    layout:'assembly',plate:0,hardware:true,rotor_colours:pair});
  if(check.code!==saved.code)throw Error('The saved code does not match these settings.');
  return legacy&&!pair?{...check.settings,rotor_colours:legacy}:check.settings;
}

// Convert only the construction-specific fields. The engine validates all remaining values.
export function convertRecipe(code){
  const fields=code.trim().split('/');
  if(fields[0]!=='WC1'||fields.length!==17||fields[16].includes('~')||!(+fields[8]>=10&&+fields[8]<=35)||
     !(+fields[10]>=1.6&&+fields[10]<=3.2))throw Error('Choose a complete older WindCraft recipe.');
  fields[0]='WC2';fields[8]='52';fields[10]='1';
  return fields.join('/');
}
