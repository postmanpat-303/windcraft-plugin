import * as T from 'three';
import {OrbitControls} from 'three/addons/controls/OrbitControls.js';
import {toCreasedNormals} from 'three/addons/utils/BufferGeometryUtils.js';
import {printParts} from './print.js';

const V=(x=0,y=0,z=0)=>new T.Vector3(x,y,z);
const angles={rotors:[0,0,1],assembly:[.67,.33,1],exploded:[1.6,.6,.87],plates:[0,0,1]};
export function mesh(p,smooth=true){
  let g=new T.BufferGeometry();
  g.setAttribute('position',new T.BufferAttribute(p.pos,3));
  g.setIndex(new T.BufferAttribute(p.idx,1));
  if(smooth&&p.isRotor){
    // Share normals only over small changes in slope. Keep the hub rims crisp.
    const soft=toCreasedNormals(g,Math.PI*.20);g.dispose();g=soft;
  }else if(smooth){
    const facet=g.toNonIndexed();g.dispose();g=facet;g.computeVertexNormals();
  }
  const m=new T.Mesh(g,new T.MeshStandardMaterial({color:p.color,roughness:p.hardware?.36:.52,metalness:p.hardware?.30:.04}));
  m.name=p.name;m.castShadow=true;m.receiveShadow=true;m.userData={p};return m;
}
export function offset(p){
  const n=p.name;
  if(n.startsWith('M8x')||n.endsWith(' printed axle'))return [0,0,132];
  if(n.includes('nose cap'))return [0,0,112];
  if(n.startsWith('Front W'))return [0,0,93];
  if(n.startsWith('Front '))return [0,0,75];
  if(n.startsWith('Middle'))return [0,0,60];
  if(n.startsWith('Rear W'))return [0,0,47];
  if(p.isRotor)return [0,0,32];
  if(n.startsWith('Rear '))return [0,0,14];
  if(n.includes('tail key'))return [34,0,0];
  if(n.includes('tail'))return [0,0,-38];
  if(n.includes('M8 locknut'))return [0,0,-28];
  if(n.includes('M8 washer'))return [0,0,-13];
  if(n.includes('Axle key'))return [-24,0,0];
  if(n.includes('Swivel key'))return [24,-18,0];
  if(n.includes('Socket key'))return [-30,-25,0];
  if(n.includes('Mast'))return [0,-24,0];
  if(/pole|stake|Clamp|M6/.test(n))return [0,-80,0];
  return [0,0,0];
}
export function visible(p,view){
  if(view!=='rotors')return true;
  return p.isRotor||/nose cap|M8x| printed axle$|Front W/.test(p.name);
}
// A deterministic depth buffer for thumbnails and machines without WebGL2.
// Triangle positions come from the same generator as the downloadable meshes.
function software(canvas,children,camera){
  const w=canvas.width,h=canvas.height,ctx=canvas.getContext('2d');
  const bytes=ctx.createImageData(w,h),pixels=bytes.data,depth=new Float32Array(w*h).fill(Infinity);
  camera.updateMatrixWorld(true);
  for(const node of children){
    const p=node.userData.p;
    if(!p)continue;
    const pos=p.pos,idx=p.idx;
    node.updateWorldMatrix(true,false);
    const m=new T.Matrix4().multiplyMatrices(camera.projectionMatrix,camera.matrixWorldInverse).multiply(node.matrixWorld).elements;
    const v=new Float32Array(pos.length);
    for(let i=0;i<pos.length;i+=3){
      const x=pos[i],y=pos[i+1],z=pos[i+2];
      v[i]=(m[0]*x+m[4]*y+m[8]*z+m[12]+1)*w/2;
      v[i+1]=(1-m[1]*x-m[5]*y-m[9]*z-m[13])*h/2;
      v[i+2]=m[2]*x+m[6]*y+m[10]*z+m[14];
    }
    const rgb=parseInt(p.color.slice(1),16),r=rgb>>16,g=(rgb>>8)&255,b=rgb&255;
    const scale=-(camera.far-camera.near)/2*w/(camera.right-camera.left)*camera.zoom;
    for(let i=0;i<idx.length;i+=3){
      const a=idx[i]*3,u=idx[i+1]*3,q=idx[i+2]*3, x=v[a],y=v[a+1],z=v[a+2];
      const dx=v[u]-x,dy=v[u+1]-y,dz=v[u+2]-z,ex=v[q]-x,ey=v[q+1]-y,ez=v[q+2]-z;
      const den=dx*ey-dy*ex;
      if(den>=-1.e-10)continue;
      const x0=Math.max(0,Math.floor(Math.min(x,v[u],v[q]))),x1=Math.min(w-1,Math.ceil(Math.max(x,v[u],v[q])));
      const y0=Math.max(0,Math.floor(Math.min(y,v[u+1],v[q+1]))),y1=Math.min(h-1,Math.ceil(Math.max(y,v[u+1],v[q+1])));
      const nx=(dz*ey-dy*ez)*scale,ny=(dx*ez-dz*ex)*scale,nz=-den;
      const light=.56+.57*Math.max(0,(-.45*nx-.5*ny+.72*nz)/Math.hypot(nx,ny,nz));
      for(let j=y0;j<=y1;j++)for(let k=x0;k<=x1;k++){
        const s=((k+.5-x)*ey-(j+.5-y)*ex)/den,t=((j+.5-y)*dx-(k+.5-x)*dy)/den;
        if(s<0||t<0||s+t>1)continue;
        const f=j*w+k,d=z+dz*s+ez*t;
        if(depth[f]<=d)continue;
        depth[f]=d;
        pixels[f*4]=r*light;pixels[f*4+1]=g*light;pixels[f*4+2]=b*light;pixels[f*4+3]=255;
      }
    }
  }
  ctx.putImageData(bytes,0,0);
}
export function tile(kit,size=180){
  const canvas=document.createElement('canvas'),out=document.createElement('canvas');
  canvas.width=canvas.height=size*2;out.width=out.height=size;
  const r=kit.settings.diameter*.53,cam=new T.OrthographicCamera(-r,r,r,-r,1,1000);
  cam.position.set(0,0,450);cam.lookAt(0,0,0);
  const items=kit.parts.filter(p=>p.isRotor).map(p=>mesh(p,false));
  software(canvas,items,cam);
  items.forEach(o=>{o.material.dispose();o.geometry.dispose();});
  const ctx=out.getContext('2d');ctx.imageSmoothingQuality='high';ctx.drawImage(canvas,0,0,size,size);
  return out.toDataURL('image/png');
}
export function viewer(box,onPart){
  const canvas=document.createElement('canvas');box.append(canvas);
  let gpu;
  const context=canvas.getContext('webgl2',{alpha:true,antialias:true,preserveDrawingBuffer:true});
  if(context){
    gpu=new T.WebGLRenderer({canvas,context,alpha:true,antialias:true,preserveDrawingBuffer:true});
    gpu.setPixelRatio(Math.min(2,window.devicePixelRatio||1));
    gpu.shadowMap.enabled=true;gpu.shadowMap.type=T.PCFSoftShadowMap;
    gpu.setClearColor(0,0);
  }
  const scene=new T.Scene(),group=new T.Group();
  scene.add(group);
  const camera=new T.OrthographicCamera(-100,100,100,-100,.5,3500);
  camera.position.set(0,0,900);
  const controls=new OrbitControls(camera,canvas);
  controls.enablePan=false;controls.enableDamping=false;controls.minZoom=.42;controls.maxZoom=6;
  controls.addEventListener('change',()=>{changed=true;});
  let changed=true;
  const hemi=new T.HemisphereLight(0xfffdf1,0xdee8eb,1.03);scene.add(hemi);
  const key=new T.DirectionalLight(0xfff5dd,2.50);
  key.position.set(-320,380,388);key.target.position.set(0,-40,-20);scene.add(key,key.target);
  key.castShadow=true;key.shadow.mapSize.set(1536,1536);
  Object.assign(key.shadow.camera,{left:-220,right:220,bottom:-250,top:250,near:1,far:1350});
  key.shadow.normalBias=.25;key.shadow.bias=-.0002;key.shadow.radius=3;
  const fill=new T.DirectionalLight(0xe4f6ff,.58);fill.position.set(300,-120,310);scene.add(fill);
  const rim=new T.DirectionalLight(0xffecd4,1.9);rim.position.set(100,75,-210);scene.add(rim);
  let kit,mode='rotors',plate=1,angle=0,backAngle=0,width=1,height=1;
  let center=V(),radius=100;
  const dispose=()=>{for(const o of group.children){o.material.dispose();o.geometry.dispose();}group.clear();};
  function resize(){
    width=Math.max(10,box.clientWidth);height=Math.max(10,box.clientHeight);
    if(gpu)gpu.setSize(width,height,false);
    else{canvas.width=width;canvas.height=height;}
    const aspect=width/height;
    // Keep top captions and the motion controls clear of the rotor even on mobile.
    const head=width<500?92:height<540?69:86,foot=width<500?76:89;
    const usable=Math.max(100,height-head-foot);
    const scale=Math.min(usable/(radius*2),(width-55)/(radius*2));
    const offset=(head-foot)*.5/scale;
    const hh=height/(scale*2);
    Object.assign(camera,{left:-hh*aspect,right:hh*aspect,top:hh+offset,bottom:-hh+offset});
    camera.updateProjectionMatrix();changed=true;
  }
  function frame(){
    controls.target.copy(center);
    camera.position.copy(center).add(V(...angles[mode]).normalize().multiplyScalar(900));
    camera.zoom=1;camera.lookAt(center);controls.update();resize();
  }
  function spin(value,rear=backAngle){
    angle=value;backAngle=rear;
    for(const o of group.children)if(o.userData.p?.isRotor && mode!=='plates'){
      const degrees=o.name.startsWith('Rear ')?backAngle:angle;
      o.rotation.z=degrees*Math.PI/180*(o.name.endsWith('CCW')?1:-1);
    }
    changed=true;
  }
  function set(data,view='rotors',which=1,reset=false){
    const old=mode;
    mode=view;kit=data;plate=which;dispose();
    if(mode==='plates'){
      const bed=kit.plan.bed;
      const list=printParts(kit).filter(p=>p.plate===plate);
      for(const p of list){const o=mesh(p,!!gpu);o.position.set(-bed/2,-bed/2,0);group.add(o);}
      if(gpu){
        const base=new T.Mesh(new T.BoxGeometry(bed,bed,.6),new T.MeshStandardMaterial({color:0xd9e3da,roughness:.9}));
        base.position.z=-.42;base.receiveShadow=true;group.add(base);
      }
    }else{
      for(const p of kit.parts.filter(p=>visible(p,mode))){
        const o=mesh(p,!!gpu);if(mode==='exploded')o.position.set(...offset(p));group.add(o);
      }
    }
    if(mode==='rotors'){center=V(0,0,10);radius=.515*kit.settings.diameter;}
    else if(mode==='plates'){center=V();radius=kit.plan.bed*.55;}
    else{
      const bbox=new T.Box3().setFromObject(group);
      center=bbox.getCenter(V());
      const axis=V(...angles[mode]).normalize(),side=V().crossVectors(V(0,1,0),axis).normalize(),up=V().crossVectors(axis,side);
      let r=0;
      const delta=V();
      for(const o of group.children){
        const pos=o.userData.p.pos;
        for(let i=0;i<pos.length;i+=3){
          delta.fromArray(pos,i).add(o.position).sub(center);
          r=Math.max(r,Math.abs(delta.dot(up)),Math.abs(delta.dot(side)));
        }
      }
      radius=r*1.07;
    }
    if(mode==='exploded'){key.castShadow=false;}else key.castShadow=true;
    spin(angle);
    if(reset||old!==mode)frame();
    else{
      const delta=center.clone().sub(controls.target);
      camera.position.add(delta);controls.target.copy(center);controls.update();resize();
    }
  }
  function draw(){
    if(!changed||!kit)return;
    if(gpu)gpu.render(scene,camera);else software(canvas,group.children,camera);
    changed=false;
  }
  const ray=new T.Raycaster(),ndc=new T.Vector2();
  canvas.addEventListener('pointermove',ev=>{
    if(ev.buttons||mode==='rotors')return;
    const b=canvas.getBoundingClientRect();
    ndc.set(2*(ev.clientX-b.left)/b.width-1,1-2*(ev.clientY-b.top)/b.height);
    ray.setFromCamera(ndc,camera);
    const hit=ray.intersectObjects(group.children,false).find(x=>x.object.name);
    onPart(hit?.object.name||'');
  });
  canvas.addEventListener('pointerleave',()=>onPart(''));
  const zoom=f=>{camera.zoom=Math.max(.42,Math.min(6,camera.zoom*f));camera.updateProjectionMatrix();changed=true;};
  new ResizeObserver(resize).observe(box);
  return {set,draw,frame,spin,zoom,gpu:!!gpu};
}
