import * as T from 'three';
import {RoomEnvironment} from 'three/addons/environments/RoomEnvironment.js';
import {toCreasedNormals} from 'three/addons/utils/BufferGeometryUtils.js';
import {unzlibSync,strFromU8} from 'fflate';
const $=q=>document.querySelector(q);
const enc=atob(BINARY);
const M=JSON.parse(strFromU8(unzlibSync(Uint8Array.from(enc,ch=>ch.charCodeAt(0)))));
M.options.mount=M.options.plain;
const canvas=$('#movie'), ctx=canvas.getContext('2d',{alpha:false});
const rec=new URLSearchParams(location.search).has('capture');
if(rec)document.body.classList.add('record');
const W=1920,H=1080,top=112,bot=874,vh=bot-top;
const clamp=(x,a=0,b=1)=>Math.min(b,Math.max(a,x));
const V=(x=0,y=0,z=0)=>new T.Vector3(x,y,z);
const lerp=(a,b,t)=>a+(b-a)*t;
const eu=(t,a=0,b=1)=>{let x=clamp((t-a)/(b-a));return x*x*(3-2*x)};
const mix=(a,b,t)=>a.map((x,i)=>lerp(x,b[i],t));
const DEG=Math.PI/180;
const palette={front:0xffb521,rear:0xe75a27,nose:0xf9aa1f,axle:0x17665f,yoke:0x155d58,back:0x60b897,middle:0x64b89a,mast:0x13645b,tail:0x6ab9a0,key:0xffae19,tail1:0xffae19,tail2:0xffae19,swivel:0xffae19,socket:0xffae19,pole:0xaab5b9};
const bg='#f6f7f1',ink='#102f2d',sub='#425d58',pine='#126357',ochre='#d38118',light='#e7eee7';
let render;
try{render=new T.WebGLRenderer({antialias:true,alpha:true,preserveDrawingBuffer:false,powerPreference:'high-performance'})}
catch(e){if(rec)throw e;document.body.classList.add('fallback');$('#error').hidden=false}
if(render){
render.setSize(W,vh,false);
render.shadowMap.enabled=true;
render.shadowMap.type=T.PCFSoftShadowMap;
render.outputColorSpace=T.SRGBColorSpace;
render.toneMapping=T.ACESFilmicToneMapping;
render.toneMappingExposure=1.045;
render.setClearColor(0x000000,0);
const scene=new T.Scene(),camera=new T.OrthographicCamera(-1,1,1,-1,.1,4800);
const pm=new T.PMREMGenerator(render);
const studio=new RoomEnvironment();
scene.environment=pm.fromScene(studio,.030).texture;
studio.dispose();pm.dispose();
scene.environmentIntensity=.52;
const light0=new T.DirectionalLight(0xfff5e5,2.23);
light0.castShadow=true;
light0.shadow.mapSize.set(2048,2048);
light0.shadow.camera.near=.1;light0.shadow.camera.far=1200;
light0.shadow.normalBias=.028; light0.shadow.bias=-.000065;
scene.add(light0,light0.target,new T.HemisphereLight(0xfafdfb,0xdae8e4,.47));
const rim=new T.DirectionalLight(0xc9f6ff,1.35);rim.position.set(-80,65,-36);scene.add(rim);
const fill=new T.DirectionalLight(0xffefd9,.54);fill.position.set(-10,30,90);scene.add(fill);
function surface(color,metal=0,rough=.44,axis=null,tint=false){
    const material=new T.MeshStandardMaterial({color,roughness:rough,metalness:metal,envMapIntensity:metal>.3?1.35:.82});
    if(axis){
        material.customProgramCacheKey=()=>tint?'section-layer':'filament-texture';
        material.onBeforeCompile=shader=>{
            shader.uniforms.dir={value:V(...axis)};
            shader.vertexShader='varying vec3 rawMM;\n'+shader.vertexShader.replace('#include <begin_vertex>','#include <begin_vertex>\nrawMM=position;');
            shader.fragmentShader='varying vec3 rawMM;uniform vec3 dir;\n'+shader.fragmentShader.replace('#include <color_fragment>',`
                #include <color_fragment>
                float layer=dot(dir,rawMM)*5.;
                float noMoire=1.-smoothstep(.17,.48,fwidth(layer));
                diffuseColor.rgb*=1.+.037*cos(6.283185*layer)*noMoire;
                float lightGrain=fract(sin(dot(floor(rawMM*32.),vec3(17.2,81.97,16.33)))*4167.128)-.5;
                diffuseColor.rgb*=1.+.026*lightGrain;
            `);
        };
    }
    return material;
}
const alloy=surface(0xb9c6cd,.85,.23),steel=surface(0xcbd4da,.78,.28),rubber=surface(0x273b42,.12,.43),nylon=surface(0x35687c,.15,.39);
const models={},cache=new Map();
function makeMesh(item,sliced){
    const tag=item.tag,isRace=tag.startsWith('race'),isBolt=item.name.includes('bolt'),metal=isBolt||tag==='washer'||tag==='nut'||tag==='pole';
    const raw=sliced?item[sliced]:item.full;
    const [sectionAxis,sectionAt]=raw.section||[0,0];
    const g0=new T.BufferGeometry();
    g0.setAttribute('position',new T.Float32BufferAttribute(raw.p.flat(),3));g0.setIndex(raw.f);
    let g=toCreasedNormals(g0,.52);g0.dispose();
    const base=metal?steel:isRace?alloy:surface(palette[tag]||parseInt(item.color.slice(1),16),.045,.43,item.normal);
    const sectionColor=new T.Color(palette[tag]||parseInt(item.color.slice(1),16)).lerp(new T.Color(0xfffcf4),.09);
    const secMat=isRace||metal?surface(0xe4e9e9,.22,.52):surface(sectionColor,.035,.58);
    if(sliced){
        // Hatch only exposed faces. Separate the two ring contact bands from
        // the recessed seal using the actual radii of the 608 mesh.
        secMat.customProgramCacheKey=()=>isRace?'ringSection':'partSection';
        secMat.onBeforeCompile=shader=>{
            shader.vertexShader='varying vec3 station;\n'+shader.vertexShader.replace('#include <begin_vertex>','#include <begin_vertex>\nstation=position;');
            shader.fragmentShader='varying vec3 station;\n'+shader.fragmentShader.replace('#include <color_fragment>','#include <color_fragment>\n'+(isRace?
            'float r=abs(station.y);float seal=smoothstep(5.18,5.32,r)*(1.-smoothstep(9.445,9.585,r));diffuseColor.rgb=mix(vec3(.48,.60,.67),vec3(.047,.088,.10),seal);'
            :'float n=.62*(station.z+station.y);float stripe=(1.-smoothstep(.06,.12,abs(fract(n)-.5)))*(1.-smoothstep(.15,.43,fwidth(n)));diffuseColor.rgb*=1.-.315*stripe;'));
        };
    }
    const mats=[base,secMat,rubber,nylon];
    const pos=g.attributes.position;
    if(sliced||isRace||tag==='nut'){
        const groups=[[],[],[],[]];
        for(let i=0;i<pos.count;i+=3){
            let onPlane=sliced,rad=0,z=0;
            for(let j=0;j<3;j++){
                let x=pos.getX(i+j),y=pos.getY(i+j);
                if(Math.abs(pos.array[3*(i+j)+sectionAxis]-sectionAt)>.0001)onPlane=false;
                rad+=Math.hypot(x,y)/3;z+=pos.getZ(i+j)/3;
            }
            const m=onPlane?1:isRace&&rad>5.28&&rad<9.5?2:tag==='nut'&&z< -44&&rad<5.55?3:0;
            groups[m].push(i,i+1,i+2);
        }
        let indices=[];g.clearGroups();
        for(let i=0;i<4;i++){if(groups[i].length){g.addGroup(indices.length,groups[i].length,i);indices=indices.concat(groups[i]);}}
        g.setIndex(indices);
    }
    const mesh=new T.Mesh(g,sliced||isRace||tag==='nut'?mats:base);
    mesh.castShadow=true;mesh.receiveShadow=true;mesh.name=item.name;
    if(['key','tail1','tail2','swivel','socket'].includes(tag)){
        const [h,axis,mid]={key:[4,1,0],tail1:[10.5,1,-47],tail2:[10.5,1,-30],swivel:[5.8,2,-22],socket:[16.85,2,-22]}[tag];
        const bend=Math.min(h-.25,10-h),len=h+.25+bend;
        const data=pos.array.slice();
        let prior=0;
        mesh.userData.deform=load=>{
            if(load===prior)return;
            prior=load;
            for(let i=0;i<pos.count;i++){
                let x=data[i*3],y=data[i*3+axis];
                let u=Math.max(0,(bend-x)/len);
                let squeeze=.625*(u>1?1+1.5*(u-1):.5*u*u*(3-u));
                pos.array[i*3+axis]=y-load*squeeze*Math.sign(y-mid)
            }
            pos.needsUpdate=true;
        };
    }
    if(isBolt){
        // Illustrative 1.25 mm lead. The nominal assembly reference is smooth.
        const pts=[];
        for(let j=0;j<=16*24;j++){
            let a=2*Math.PI*j/24;
            pts.push(V(3.936*Math.cos(a),3.936*Math.sin(a),-47.35+1.25*j/24));
        }
        const curve=new T.CatmullRomCurve3(pts),thread=new T.Mesh(new T.TubeGeometry(curve,512,.092,6,false),surface(0x65727a,.76,.38));
        mesh.add(thread);
    }
    return mesh;
}
for(const [key,item] of Object.entries(M.shapes)){
    let pair=[makeMesh(item,false),...['cut','tailSection','swingSection','socketSection'].map(k=>item[k]?makeMesh(item,k):null)];
    for(let o of pair)if(o){o.visible=false;scene.add(o)}
    cache.set(key,pair);
}
function getScene(kind){
    if(models[kind])return models[kind];
    const obj={};
    for(let [tag,key] of Object.entries(M.options[kind].links))obj[tag]=cache.get(key);
    return models[kind]=obj;
}
const fwd=[1,.14,-.38];
let mode='plain',timeline=[],total=0,tempo=1,now=0,playing=false,previous=0;
let held=-1,oneStep=-1;
let yaw=0,pitch=0,zoom=1,view='auto',drag=null,stale=true,last=-1,poster=false;
const flatFrame=()=>{yaw=0;pitch=0;zoom=1;stale=true};
const hardware={
    plain:['All printed · No bearings','Printed 8 mm axle, plain hubs, thrust sleeves and a short key.','No bolts or bearings. Supply your own pole.'],
    keyed:['Printed shaft + 2 × 608 bearings','Printed 7.90 mm shaft, two 608 bearings and a short key.','No bolt. Trial fit for gentle airflow.'],
    steel:['M8 × 100 mm steel bolt + 2 × 608','Partly threaded M8 × 100 mm steel bolt, two 608 bearings, M8 flat washer and nylon locknut.',''],
    mount:['Tail & pole · All three builds','Tail vane, two tail keys, swivel yoke, mast and pole socket.','This example fits a 24.3 mm round pole.']
};
const byMode={
    mount:{letter:'D',name:'Tail, swivel and pole',tag:'MOUNT',size:'Ø24.3 mm',desc:'All three examples use the same tail and pole fittings. Use two 26.6 mm tail keys, a 17.2 mm swivel key and the 39.3 mm socket key. The 110 mm pole stub represents your own round pole. Change the measured pole diameter in WindCraft to generate a matching socket and key.'},
    plain:{letter:'A',name:'Printed axle',tag:'PLAIN HUBS',size:'Ø8 mm',desc:'Use matching plain hubs, thrust sleeves and cap. The printed axle and 13.6 mm key replace the purchased drive hardware. A double sunflower at this 12 mm gap uses a 93.6 mm axle.'},
    keyed:{letter:'B',name:'608 + printed shaft',tag:'TRIAL FIT',size:'Ø7.90 mm',desc:'Keep your two 608 bearings, 608 hubs, supports and nose cap. Use the printed 7.90 mm shaft and 13.6 mm key. Omit the steel bolt, washer and locknut. The key captures the stack without bolt preload. Test each real 608 on the entire shaft by hand. Use only in light, supervised airflow.'},
    steel:{letter:'C',name:'608 + steel bolt',tag:'STEEL AXLE',size:'M8 × 100 mm',desc:'Use two 608 bearings, a partly threaded M8 × 1.25 × 100 mm bolt, an M8 washer and an M8 nylon locknut. Check that the smooth shank slides freely through both 608s.'}
};
function steps(m){
    const steel=m==='steel',bare=m==='plain',size=byMode[m].size,about=byMode[m].name;
    let a=[],t=0;
    function add(id,time,heading,tip,note,callout=''){
        a.push({id,start:t,time,heading,tip,note,callout}); t+=time;
    }
    if(m==='mount'){
        add('lead',3.6,'From the yoke to the pole','The same tail, yoke and mast fit all three sunflower examples. Set the rotor stack aside for a clear view.','Shared mount','24.3 mm pole');
        add('leaf',5.3,'Slide in the leaf tail','Feed the narrow tongue into the back of the yoke. Line up both rectangular openings.','Tail tongue','Two openings');
        add('lower',4.6,'Fit the lower tail key','Use one of the two equal keys. Pinch the tips together and feed the split end through the yoke and leaf.','Lower key','26.6 mm');
        add('upper',4.7,'Fit the upper tail key','Fit the second matching key. Both pairs of tips must open beyond the far side.','Upper key','26.6 mm');
        add('spindle',5.5,'Seat the mast spindle','Slide the spindle into the underside of the yoke. Its cross slot sits in the open window.','Swivel spindle','From below');
        add('swivel',5.4,'Lock the spindle','Pass the 17.2 mm key through the spindle slot. Its split tips should open inside the window.','Swivel key','17.2 mm');
        add('pivot',4.2,'Check the swivel','Hold the mast and turn the head by hand. The swivel key stays with the mast as the yoke turns.','Swivel joint','Free rotation');
        add('hole',6,'Match the pole to the socket','Measure the pole first. Confirm the socket alignment before making the cross-hole. Remove burrs.','Pole top','Ø6 mm hole');
        add('socket',5.6,'Slide the pole into the mast','Insert the pole 41 mm until the hole lines up with both socket slots.','Pole top','41 mm deep');
        add('keeper',5.7,'Use the longest key','Pinch the split tips. Slide the key through both socket walls and the pole. Let both catches spring open.','Socket key','39.3 mm');
        add('finish',6.9,'Check the assembled head','Inspect every key. Turn both rotors and the head by hand. Stop for rocking, rubbing or loose parts.','Double sunflower','Hand check');
        return [a,t];
    }
    add('hero',3.6,'Double sunflower',bare?'Plain hubs, a printed shaft and a short key. No bearings needed.':steel?'Two 608 bearings on a partly threaded steel bolt.':'A printed replacement for the bolt, washer and nut. Check real fit first.',about,'180 mm');
    add('test',5.8,'Test the fit first',bare?'Try the two-bump sample in each rotor colour. Check for a full turn without binding.':steel?'Check that both bearings slide smoothly along the unthreaded part of the bolt.':'Slide each real 608 on by hand. Stop for rocking or binding. The slot must pass through both bearings.',bare?'Plain bore sample':'Test each 608',bare?'Ø8.50 mm bore':size);
    add('nose',5.3,'Start at the nose','Remove the test pieces. Slide the cap onto the shaft with its broad face against the head.',bare?'Plain nose cap':'608 nose cap',size);
    if(!bare)add('seat',5.9,'Seat one bearing in each hub','With the rotor off the shaft, press only the outer ring into the wide pocket. Seat it flush.','2 × 608 bearings','8 × 22 × 7 mm');
    add('front',5.0,'Slide on the front rotor',bare?'Face the raised fins toward the nose. Leave the hub free to turn.':'The bearing pocket faces the nose. The narrow end of the cap meets the inner ring.','12 petals','Ø153 mm');
    add('middle',4.6,bare?'Add the middle sleeve':'Add the middle support',bare?'Slide the longer plain sleeve up to the front hub. A little end play is intentional.':'Point the long neck into the back of the front hub. Only the inner ring should touch.','Between the rotors',bare?'11.6 mm':'17 mm');
    add('rear',5,'Slide on the rear rotor',bare?'Keep the raised fins facing the nose. Check that the two hubs turn independently.':'Keep the bearing pocket facing the nose. Slide the inner ring up to the support.','14 petals','Ø180 mm');
    add('back',4.4,bare?'Add the rear sleeve':'Add the rear support',bare?'The shorter sleeve separates the rear hub from the yoke.':'Slide the narrow end into the rear hub. Leave the broad foot facing the yoke.','Behind the rear rotor',bare?'7.8 mm':'15 mm');
    add('yoke',5,'Seat the yoke',steel?'Keep the mast socket underneath. Push the yoke forward until the threads are visible.':'Keep the mast socket underneath. Leave the whole cross slot clear behind the yoke.','Swivel yoke','Socket down');
    if(steel){
        add('washer',3.8,'Slide on the flat washer','Seat the washer against the back of the yoke.','M8 washer','1.6 mm');
        add('nut',6.9,'Fit the locknut','Start with the flat face toward the washer. Turn clockwise from the rear until the thread clears the nylon insert.','M8 nylon locknut','1.25 mm pitch');
    }else{
        add('slot',3.4,'Locate the cross slot','Look just behind the yoke. The rectangular opening must be clear all the way through.','Retaining slot','4.9 × 2.9 mm');
        add('pinch',3.8,'Pick the shortest key','Pinch both tips evenly. Keep the wide faces toward the nose and tail.','Axle key','13.6 mm');
        add('key',6.2,'Push the split end through','Slide the key across the shaft. Release the tips only when both catches have cleared the far side.','View from behind','Two open tips');
    }
    add('check',4.5,'Check the full stack',bare?'Turn each rotor by hand. Both should move freely without the petals touching.':steel?'Check that the spacers sit on the inner rings and the seals turn freely.':'The key holds the parts together without bolt preload. Stop for rocking, rubbing or a loose inner ring.','Longitudinal section',bare?'12 mm gap':'10 mm gap');
    add('spin',6.8,'Check both directions','Viewed from the nose, the front turns anticlockwise and the rear turns clockwise. Test by hand first.','Front and rear','12 + 14 petals');
    return [a,t];
}
function frame(m,s,t){
    const table=getScene(m);
    for(let pair of cache.values())for(let o of pair)if(o)o.visible=false;
    const steel=m==='steel',bare=m==='plain';
    const end=steel?-48:-43,head=bare?46.6:52,face=bare?40:38;
    let focus=[0,0,0,212,...fwd],id=s.id,marker='',cut=false,labelAt=null;
    const move=eu(t,.12,.79);
    const approach=eu(t,.4,1);
    const add=(name,offset=0,section=false,angle=0,keyX=0,squeeze=0)=>{
        const pair=table[name]; if(!pair)return;
        const obj=(section?pair[+section]:null)||pair[0];
        obj.visible=true;
        obj.position.set(keyX,0,offset);
        obj.rotation.set(0,0,angle);
        if(obj.userData.deform)obj.userData.deform(squeeze);
    };
    const modeCut=defaultValue=>view==='cut'||(view==='auto'&&defaultValue);
    const order=['axle','nose','front','middle','rear','back','yoke','washer','nut'];
    // Stack positions are the assembled CAD coordinates. Only move the added part.
    const build=(count,open=true)=>{
        cut=modeCut(open);
        for(let i=0;i<count;i++){
            const item=order[i];add(item,0,cut);
            if(item==='front')add('race1',0,cut);
            if(item==='rear')add('race2',0,cut);
        }
    };
    switch(id){
    case 'lead':case 'leaf':case 'lower':case 'upper':case 'spindle':case 'swivel':
    case 'pivot':case 'hole':case 'socket':case 'keeper':case 'finish':{
        // All translations are in millimetres. Rotate the whole head about
        // the spindle at x=0, z=-22. The pole, mast and swivel key stay fixed.
        const yawAngle=id==='pivot'?-.74*Math.sin(t*2*Math.PI):id==='finish'?.47*Math.sin(t*2*Math.PI):0;
        const turn=n=>{
            const obj=table[n].find(q=>q?.visible);
            if(!obj||!yawAngle)return;
            obj.rotateOnWorldAxis(V(0,1,0),yawAngle);
            obj.position.add(V(0,0,22)).applyAxisAngle(V(0,1,0),yawAngle).sub(V(0,0,22));
        };
        const put=(n,dx=0,dy=0,dz=0,cut=false,squeeze=0,angle=0)=>{
            add(n,dz,cut,angle,dx,squeeze);
            const obj=table[n].find(q=>q?.visible);
            obj.position.y=dy;
            if(!['mast','pole','swivel','socket'].includes(n))turn(n);
        };
        const keyPress=(n,start)=>{
            const dx=start*(1-eu(t,.16,.71)),squeeze=eu(t,.01,.14)-eu(t,.74,.87);
            put(n,dx,0,0,false,squeeze);
        };
        const full=()=>{
            for(const n of ['axle','nose','middle','back','key','tail','tail1','tail2','yoke','mast','swivel','socket','pole'])put(n,0,0,0,cut);
            const spin=id==='lead'?0:eu(t,.13,.95);
            put('front',0,0,0,cut,0,cut?0:spin*4.8);put('rear',0,0,0,cut,0,cut?0:-spin*3.86);
        };
        if(id==='lead'){
            cut=modeCut(false);full();
            focus=mix([-18,-41,-28,716,1,.1,.76],[0,-25,-76,423,1,.08,.08],eu(t));
            marker='SIDE VIEW';
        }else if(id==='leaf'){
            cut=modeCut(true);
            const shift=-33*(1-move);
            put('yoke',0,0,0,cut);put('tail',0,0,shift);
            focus=mix([0,-31,-71,211,1,.15,-.28],[0,-37,-43,111,1,.06,-.12],eu(t,.23,.96));
            labelAt=[0,-23,-43+shift];marker='SIDE VIEW';
        }else if(id==='lower'||id==='upper'){
            const hi=id==='upper',level=hi?-30:-47;
            cut=modeCut(!hi);put('yoke',0,0,0,cut?2:0);put('tail',0,0,0,cut?2:0);
            if(hi)put('tail1');
            keyPress(hi?'tail2':'tail1',27);
            focus=mix([13,level,-46,76,.44,.28,-1],[0,level,-46,57,-.39,.26,-1],eu(t,.17,.96));
            marker='REAR VIEW';
        }else if(id==='spindle'){
            const y0=-53*(1-move);cut=modeCut(true);
            put('yoke',0,0,0,cut);put('tail');put('tail1');put('tail2');put('mast',0,y0);
            focus=mix([0,-49,-26,214,1,.17,-.16],[0,-24,-23,109,1,.08,-.06],eu(t,.10,.95));
            marker='SIDE VIEW';labelAt=[0,-9+y0,-22];
        }else if(id==='swivel'){
            cut=modeCut(true);
            put('yoke',0,0,0,cut?3:0);put('mast',0,0,0,cut?3:0);keyPress('swivel',19);
            focus=cut?mix([9,-18.6,-22,58,.03,1,.29],[0,-18.6,-22,39,-.02,1,.19],eu(t,.19,.95)):
                mix([8,-18.6,-22,57,1,0,.7],[0,-18.6,-22,46,1,.14,.05],eu(t,.19,.95));
            marker=cut?'TOP VIEW':'SIDE VIEW';
        }else if(id==='pivot'){
            cut=modeCut(false);
            for(const n of ['mast','swivel','yoke','tail','tail1','tail2'])put(n,0,0,0,cut);
            focus=[0,-19,-47,264,1,.29,.26];marker='SWIVEL TEST';
        }else if(id==='hole'){
            put('pole');marker='POLE DETAIL';
            focus=[0,-152,-22,148,1,0,0];
        }else if(id==='socket'){
            const y0=-49*(1-move);
            cut=modeCut(true);put('mast',0,0,0,cut);put('pole',0,y0);
            focus=mix([0,-166,-22,199,1,.085,.11],[0,-152,-22,152,1,.04,.05],eu(t,.2,.91));
            labelAt=[0,-132+y0,-22];marker='SOCKET FIT';
        }else if(id==='keeper'){
            cut=modeCut(true);put('mast',0,0,0,cut?4:0);put('pole',0,0,0,cut?4:0);keyPress('socket',41);
            focus=cut?mix([20,-158,-22,121,.025,1,.23],[0,-158,-22,83,-.008,1,.19],eu(t,.22,.93)):
                mix([20,-158,-22,122,.35,.27,1],[0,-158,-22,81,-.56,.36,1],eu(t,.22,.93));marker=cut?'TOP VIEW':'FRONT VIEW';
        }else{
            cut=modeCut(false);full();
            focus=mix([0,-32,-53,707,1,.12,-.11],[0,-57,-19,804,.48,.12,1],eu(t,.02,.99));
            marker='FINAL CHECK';
        }
        break;
    }
    case 'hero':
    case 'spin': {
        const finish=id==='spin';
        const k=finish?eu(t,.01,.49):eu(t,.02,.95);
        cut=modeCut(false);
        for(let n in table)if(n!=='front'&&n!=='rear'&&n!=='key'&&n!=='gauge')add(n,0,cut);
        add('key');
        // Inner races and shaft stay in place. Outer races are axially symmetric.
        let a=finish?(Math.max(0,t-.11)*3.25):t*1.12;
        let b=finish?(Math.max(0,t-.26)*2.65):t*.91;
        add('front',0,cut,cut?0:a);add('rear',0,cut,cut?0:-b);
        focus=finish?mix([0,-6,-34,501,.98,.18,.99],[0,0,12,499,.055,.05,1],k):
            mix([-43,-7,7,511,.43,.21,1],[-32,-6,-16,502,.91,.16,1],k);
        marker=finish?'NOSE VIEW':'ASSEMBLY GUIDE';
        break;
    }
    case 'test': {
        let z=lerp(end-14,18,eu(t,.08,.54)-eu(t,.71,.99));
        add('axle');cut=modeCut(false);
        if(bare)add('gauge',z,cut,2.82+eu(t,.42,.84)*Math.PI*2);
        else add('race1',z-34.5,cut);
        focus=[0,0,-6,183,1,.20,-.56];
        marker='FIT CHECK';labelAt=[0,bare?14.5:11,z];
        break;
    }
    case 'nose': {
        const shift=(end-head-6)*(1-move);
        build(1,false);
        cut=modeCut(false);
        add('nose',shift,cut);
        focus=mix([0,0,-8,194,1,.23,-.53],[0,0,head-12,112,1,.16,-.37],eu(t,.34,.97));
        labelAt=[0,13,(face+head)/2+shift];
        marker='NOSE TO TAIL';
        break;
    }
    case 'seat': {
        cut=modeCut(true);
        // Off the shaft. Insertion proceeds from the wide face towards the shoulder.
        const insert=16*(1-eu(t,.17,.76));
        add('front',0,cut);
        add('race1',insert,cut);
        focus=mix([0,0,face+2,130,1,.16,.9],[0,0,face-5.3,103,1,.10,.14],eu(t,.02,.9));
        marker='OFF THE SHAFT';
        labelAt=[0,11,face-3.5+insert];
        break;
    }
    case 'front':
    case 'middle':
    case 'rear':
    case 'back':
    case 'yoke':
    case 'washer': {
        const i=order.indexOf(id);
        const [lead,mid,w0,w1,ry,shiftY]={
            front:[face,face-7,222,140,17,0],
            middle:[bare?25.8:31,bare?20:22.5,199,124,bare?6.5:11.2,0],
            rear:[14,7,192,140,17,0],
            back:[bare?-.2:7,bare?-4.1:-.5,165,113,bare?6.5:11.2,0],
            yoke:[-8,-22,174,128,10.5,-7],
            washer:[-36,-36.8,102,79,8,0]
        }[id];
        const dz=(end-6-lead)*(1-move);
        const from=mid+(end-6-lead);
        build(i,true);
        const showCut=modeCut(id!=='yoke'&&id!=='washer');
        add(id,dz,showCut);
        if(id==='front')add('race1',dz,showCut);
        if(id==='rear')add('race2',dz,showCut);
        // A camera drift follows the sliding part, keeping its contact face in view.
        const z=lerp(from+w0*.25,mid+4,eu(t,.08,.86));
        focus=[0,shiftY,z,lerp(w0,w1,approach),1,lerp(.20,.08,approach),lerp(-.34,-.13,approach)];
        if(id==='yoke')focus=[0,shiftY,z,lerp(w0,w1,approach),1,.21,lerp(-.31,-.57,approach)];
        if(id==='washer')focus=[0,0,z,lerp(w0,w1,approach),1,.20,-.61];
        marker='NOSE TO TAIL'; labelAt=[0,ry,mid+dz];
        break;
    }
    case 'slot': {
        build(7,false);
        focus=mix([0,-2,-30,73,1,.16,-.32],[0,0,-37.4,34,1,0,0],eu(t,.02,.78));
        labelAt=[3.5,1.9,-37.5];marker='SIDE VIEW';break;
    }
    case 'pinch': {
        const d=eu(t,.24,.71);
        add('key',0,false,0,0,d);
        focus=[0,0,-37.5,32,lerp(.22,0,t),.11,-1];
        marker='REAR VIEW';break;
    }
    case 'key': {
        const from=13*(1-eu(t,.14,.698));
        const compress=1-eu(t,.72,.86);
        build(7,false);add('key',0,false,0,from,compress);
        focus=mix([6,0,-37.5,47,.1,.2,-1],[0,0,-37.5,39,.32,.6,-1],eu(t,.25,.96));
        marker='REAR VIEW';break;
    }
    case 'nut': {
        build(8,false);
        // M8x1.25. Translate to the thread first, then advance by one pitch per turn.
        const gap=17.8-7.4*eu(t,.04,.19)-10.4*eu(t,.19,.91);
        const a=-2*Math.PI*Math.min(gap,10.4)/1.25;
        add('nut',-gap,false,a);
        focus=mix([0,0,-46,92,.88,.22,-.83],[0,0,-40,69,.9,.20,-.46],eu(t,.32,.95));
        marker='REAR DETAIL';break;
    }
    case 'check':{
        build(steel?9:7,true);add('key');
        focus=[0,0,3,lerp(151,133,eu(t)),1,.045,lerp(-.16,.09,eu(t))];
        marker='HAND CHECK';break;
    }
    }
    const [x,y,z,w,vx,vy,vz]=focus,at=V(x,y,z);
    let dir=V(vx,vy,vz).normalize();
    const sph=new T.Spherical().setFromVector3(dir);
    sph.theta+=yaw;sph.phi=clamp(sph.phi+pitch,.045,Math.PI-.045);dir.setFromSpherical(sph);
    const width=w/zoom,height=width*vh/W;
    camera.left=-width/2;camera.right=width/2;camera.top=height/2;camera.bottom=-height/2;
    camera.position.copy(at).addScaledVector(dir,700);camera.lookAt(at);camera.updateProjectionMatrix();camera.updateMatrixWorld();
    let shadow=Math.min(206,Math.max(44,width*.58));
    Object.assign(light0.shadow.camera,{top:shadow,bottom:-shadow,left:-shadow,right:shadow});
    light0.shadow.camera.updateProjectionMatrix();light0.target.position.copy(at);
    light0.position.copy(at).add(V(.78,1.3,.57).normalize().multiplyScalar(448));
    render.render(scene,camera);
    return {cut,marker,labelAt,manual:Math.abs(yaw)+Math.abs(pitch)>.01||Math.abs(zoom-1)>.01};
}
// High-contrast workshop overlays. Guide lines are projected from actual part positions.
function rect(x,y,w,h,r,c){ctx.beginPath();ctx.roundRect(x,y,w,h,r);ctx.fillStyle=c;ctx.fill()}
function line(x1,y1,x2,y2,c,lw=2){ctx.strokeStyle=c;ctx.lineWidth=lw;ctx.beginPath();ctx.moveTo(x1,y1);ctx.lineTo(x2,y2);ctx.stroke()}
function circ(x,y,r,c){ctx.beginPath();ctx.arc(x,y,r,0,Math.PI*2);ctx.fillStyle=c;ctx.fill()}
function text(str,x,y,size,weight=500,color=ink,align='left',type='"Segoe UI",Arial,sans-serif',limit=1800){
    ctx.textAlign=align;ctx.textBaseline='middle';ctx.fillStyle=color;
    ctx.font=weight+' '+size+'px '+type;
    while(size>18&&ctx.measureText(str).width>limit)ctx.font=weight+' '+(--size)+'px '+type;
    ctx.fillText(str,x,y)
}
const mono='"Cascadia Mono",Consolas,monospace';
function project(p){const a=V(...p).project(camera);return [(a.x+1)*W/2,top+(1-a.y)*vh/2]}
function arrow(x,y,x2,y2,color=ochre,lw=5,sz=13){
    ctx.lineCap='round';line(x,y,x2,y2,color,lw);const a=Math.atan2(y2-y,x2-x);
    for(const f of [-1,1])line(x2,y2,x2-sz*Math.cos(a+.63*f),y2-sz*Math.sin(a+.63*f),color,lw);
    ctx.lineCap='butt';
}
function dot(x,y,c=ochre){circ(x,y,10,'#fffefa');circ(x,y,6,c)}
const bkg=document.createElement('canvas');bkg.width=W;bkg.height=H;
const bctx=bkg.getContext('2d');
const gradient=bctx.createRadialGradient(W*.5,H*.33,60,W*.5,H*.5,1220);
gradient.addColorStop(0,'#fffff9');gradient.addColorStop(1,'#e1e9e3');bctx.fillStyle=gradient;bctx.fillRect(0,0,W,H);
bctx.fillStyle='rgba(20,77,70,.105)';
for(let j=151;j<bot;j+=38)for(let i=12;i<W;i+=38){bctx.beginPath();bctx.arc(i,j,1.35,0,6.284);bctx.fill()}
function logo(x,y){
    ctx.save();ctx.translate(x,y);
    for(let i=0;i<9;i++){ctx.rotate(Math.PI*2/9);ctx.fillStyle=i%3===0?'#ed9f22':'#f6c458';
       ctx.beginPath();ctx.ellipse(0,-21,5.6,13,.4,0,6.285);ctx.fill()}
    circ(0,0,8,'#e2762d');ctx.restore()
}
function badge(x,y,w,msg,c=ink,bg='#ffffffed'){
    rect(x,y,w,54,10,bg);text(msg,x+w/2,y+26,23,700,c,'center',mono,w-25)
}
function advise(step,t,entry){
    const {marker,cut,labelAt,manual}=entry;
    ctx.save();ctx.beginPath();ctx.rect(0,top,W,vh);ctx.clip();
    if(!manual&&labelAt){
        let [x,y]=project(labelAt);
        if(x>230&&x<W-255&&y>top+98){
            const h=Math.min(y-53,Math.max(top+76,y-132));
            line(x,h+16,x,y,'#ffffffed',6);
            line(x,h+16,x,y,pine,2.4);dot(x,y,pine);
            let name=step.note;
            if(step.id==='front') name='Front · 12 petals';
            if(step.id==='rear') name='Rear · 14 petals';
            if(step.id==='middle') name=mode==='plain'?'Long sleeve':'Middle support';
            if(step.id==='back') name=mode==='plain'?'Short sleeve':'Rear support';
            if(step.id==='seat') name='608 · outer ring';
            badge(x-154,h-35,308,name,'#f8fffb','#0a534df5');
        }
    }
    if(!manual&&step.id==='hole'){
        const [cx,cy]=project([0,-158,-22]),[right,y0]=project([0,-132,-34.15]),[left]=project([0,-132,-9.85]);
        const x=right+127;
        line(right+18,y0,x+28,y0,pine,3);line(cx+44,cy,x+28,cy,pine,3);
        arrow(x,(y0+cy)*.5,x,y0,pine,4,14);arrow(x,(y0+cy)*.5,x,cy,pine,4,14);
        badge(x+27,(y0+cy)*.5-32,172,'26 mm',ink,'#ffffffed');
        const by=cy+109;
        line(left-13,by-58,left-13,by+36,pine,3);line(right+13,by-58,right+13,by+36,pine,3);
        arrow(left-150,by,left-14,by,pine,4);arrow(right+150,by,right+14,by,pine,4);
        badge(cx-147,by-33,294,'Ø24.3 mm pole','#fff',pine);
        line(cx-45,cy,cx-248,cy,pine,3);dot(cx-42,cy,pine);badge(cx-496,cy-33,252,'Ø6 mm hole',ink);
    }
    if(!manual&&step.id==='pinch'){
        let x=project([-5,0,-37.5])[0];
        let y=project([-5,2.9,-37.5])[1]+eu(t,.2,.77)*36;
        arrow(x,y-82,x,y-22,pine,7,18);arrow(x,top+bot-y+82,x,top+bot-y+22,pine,7,18);
        text('SQUEEZE',x+42,y-64,23,700,pine,'left',mono)
    }
    if(!manual&&step.id==='key'&&t>.84){
        const p=project([-5.3,1.95,-37.5]);
        line(p[0],p[1],p[0]+87,p[1]-160,'#ffffff',7);line(p[0],p[1],p[0]+87,p[1]-160,pine,3);dot(...p,pine);
        badge(p[0]+54,p[1]-203,237,'Tips released','#fff','#0a534dfa')
    }
    if(!manual&&step.id==='spin'&&t>.52&&view!=='cut'){
        let y=top+vh*.46;
        for(let [x,c,num,k,d] of [[288,'#bf7410','12 PETALS','FRONT',-1],[W-288,'#c75028','14 PETALS','REAR',1]]){
            ctx.beginPath();ctx.strokeStyle=c;ctx.lineWidth=9;
            ctx.arc(x,y,75,-Math.PI*.75,-Math.PI*.75+Math.PI*1.52*d,d<0);ctx.stroke();
            const theta=-Math.PI*.75+Math.PI*1.52*d;
            let tx=x+75*Math.cos(theta),ty=y+75*Math.sin(theta);
            arrow(tx+Math.sin(theta)*d*10,ty-Math.cos(theta)*d*10,tx,ty,c,9,23);
            text(k,x,y,23,800,ink,'center',mono);
            text(num,x,y+121,23,650,c,'center',mono);
            text(d<0?'Anticlockwise':'Clockwise',x,y+166,32,650,ink,'center');
        }
    }
    if(step.id!=='hero'&&step.id!=='spin'){
        badge(52,top+34,250,manual?'ORBIT VIEW':marker,pine,'#ffffffee');
        if(cut)badge(W-286,top+34,234,'CUTAWAY',pine,'#ffffffee')
    }
    if(!manual&&step.id==='check'){
        const f=mode==='plain'?33:31;
        for(const [z,name,w] of [[f,'Front hub',208],[7,'Rear hub',196],[-22,'Yoke',145]]){
            let p=project([0,z<0?7.4:13.9,z]);const bx=p[0],by=top+79;
            line(bx,by,bx,p[1],'white',6);line(bx,by,bx,p[1],pine,2);dot(...p,pine);badge(bx-w/2,by-45,w,name,'white',pine);
        }
    }
    if(step.id==='hero'&&!manual){
        text('NOSE  →  BACK',76,350,28,750,pine,'left',mono);
        text('Assembly',73,417,68,700,ink);
        text('close-up',73,493,68,700,ink);
        rect(75,561,318,2,1,'#1c5d5144');
        text('180 mm  /  2 rotors',77,603,26,550,sub,'left',mono);
        if(mode==='keyed'){badge(74,649,249,'FIT TEST ONLY','#813907','#fee1a4')}
    }
    ctx.restore();
}
function draw(time){
    now=clamp(time,0,total);
    const i=Math.max(0,timeline.findLastIndex(e=>now>=e.start)),s=timeline[i];
    let t=clamp((now-s.start)/s.time),entry=frame(mode,s,t);
    ctx.drawImage(bkg,0,0);
    if(!entry.manual&&(s.id==='hero'||s.id==='spin')){
        const shade=ctx.createRadialGradient(960,835,0,960,835,330);
        shade.addColorStop(0,'#16433625');shade.addColorStop(1,'#10312500');
        ctx.save();ctx.translate(0,835*.92);ctx.scale(1,.08);ctx.fillStyle=shade;ctx.fillRect(460,465,1080,745);ctx.restore()
    }
    ctx.drawImage(render.domElement,0,top,W,vh);
    advise(s,t,entry);
    rect(0,0,W,top,0,'#0c3534');logo(80,56);text('WindCraft',137,53,43,700,'#fffef3');
    line(399,30,399,82,'#a4c6be50',2);text('Double sunflower',438,56,31,500,'#d7e8e1');
    const info=byMode[mode];
    text(hardware[mode][0],W-139,55,33,600,'#fff8e6','right','"Segoe UI",Arial,sans-serif',965);
    rect(W-106,26,57,58,14,'#ffc554');text(info.letter,W-78,55,30,800,'#103635','center',mono);
    rect(0,bot,W,H-bot,0,'#fffefa');
    const pad=52,track=(W-pad*2+9)/timeline.length;
    for(let j=0;j<timeline.length;j++){
        rect(pad+j*track,bot+1,track-9,8,4,j<i?pine:'#d7e2dc');
        if(j===i)rect(pad+j*track,bot+1,Math.max(6,t*(track-9)),8,4,ochre)
    }
    text('STEP',57,934,23,800,pine,'left',mono);
    text(String(i+1).padStart(2,'0'),52,993,62,750,ink,'left',mono);
    text('/ '+timeline.length,137,1004,26,600,sub,'left',mono);
    line(233,926,233,1036,'#d2dfd8');
    text(s.heading,275,944,46,730,ink,'left','"Segoe UI",Arial,sans-serif',1130);
    text(s.tip,277,1016,32,460,sub,'left','"Segoe UI",Arial,sans-serif',W-338);
    const chip=s.callout;
    const chW=clamp(chip.length*18+51,153,392);
    rect(W-52-chW,918,chW,56,14,'#ebf2ed');
    text(chip,W-52-chW/2,946,26,720,pine,'center',mono,chW-32);
    if(!rec){
        if(i!==last){
            $('#step').value=i;
            $('#readout b').textContent=s.heading;
            $('#readout span').textContent=s.tip;
        }
        $('#clock').textContent=fmt(now);$('#seek').value=now;
    }
    last=i;stale=false;
}
const fmt=t=>Math.floor(t/60)+':'+String(Math.floor(t%60)).padStart(2,'0');
function setMode(m){
    if(!Object.hasOwn(byMode,m))m='plain';
    held=oneStep=-1;
    mode=m;
    [timeline,total]=steps(mode);
    const [title,list,note]=hardware[m];
    document.title='WindCraft · '+title;
    const label=document.createElement('b'),extra=document.createElement('em');
    label.textContent='Parts for '+byMode[m].letter+'  ·  ';
    extra.textContent=note;
    $('#hardware').replaceChildren(label,list+' ',extra);
    const film=document.querySelectorAll('#downloads a')[byMode[m].letter.charCodeAt(0)-65];
    $('#download').href=film.href;
    $('#download').textContent='Download MP4 · '+title;
    $('#fit').textContent=byMode[m].desc;
    $('#recipe').textContent=M.options[mode].code;
    $('#seek').max=total;$('#end').textContent=fmt(total);
    $('#step').replaceChildren(...timeline.map((s,i)=>new Option(String(i+1).padStart(2,'0')+'  '+s.heading,i)));
    document.querySelectorAll('[data-mode]').forEach(x=>x.setAttribute('aria-pressed',String(x.dataset.mode===mode)));
    last=-1;flatFrame();view='auto';$('#view').value='auto';now=0;draw(now);
    if(!rec)pause();
}
function playbackStatus(){
    const b=$('#play');
    b.textContent=playing?'Pause':now>=total?'Replay':'Play';
    b.dataset.playing=String(playing);
    b.title=playing?'Pause (Space)':held>=0?'Play the next step (Space)':'Play (Space)';
    $('#studyStatus').textContent=now>=total?'Guide complete · Replay to start again':
        held>=0?'Step '+(held+1)+' complete · Play to continue':
        oneStep>=0?'This step will pause at the end':
        $('#study').checked?'Study mode · Play one step at a time':
        'Space to play or pause · Arrows to change step';
}
function pause(){
    playing=false;playbackStatus();
}
function play(){
    if(playing){pause();return}
    if(now>=total-.001){held=oneStep=-1;flatFrame();draw(0)}
    else if(held>=0){
        const next=held+1;
        held=oneStep=-1;
        if(next<timeline.length)draw(timeline[next].start+.001);
    }
    playing=true;previous=performance.now();playbackStatus();
}
function seekStep(k){
    held=oneStep=-1;flatFrame();k=clamp(k,0,timeline.length-1);
    draw(timeline[k].start+.001);pause();
}
function switchTo(m){
    pause();setMode(m);if(!rec&&location.hash!=='#'+m)history.replaceState(null,'','#'+m);
}
function tick(clock){
    if(playing){
        now+=Math.min(.15,Math.max(0,(clock-previous)/1000))*tempo;
        const boundary=timeline[last+1]?.start;
        if(boundary!==undefined&&now>=boundary&&($('#study').checked||oneStep===last)){
            // Hold the final pose with the current caption still visible.
            now=boundary-.001;held=last;oneStep=-1;pause();
        }else if(now>=total){now=total;held=oneStep=-1;pause()}
        stale=true;
    }
    previous=clock;
    if(stale)draw(now);requestAnimationFrame(tick);
}
function openChapter(){
    const [id,chapter,style]=location.hash.slice(1).split('/');
    setMode(id||'plain');
    if(style==='study')$('#study').checked=true;
    if(/^[1-9]\d?$/.test(chapter)&&Number(chapter)<=timeline.length)seekStep(Number(chapter)-1);
    playbackStatus();
}
if(!rec){
    $('#play').onclick=play;
    $('#study').onchange=playbackStatus;
    $('#repeat').onclick=()=>{seekStep(last);oneStep=last;play()};
    $('#prev').onclick=()=>seekStep(last-1);$('#next').onclick=()=>seekStep(last+1);
    $('#step').onchange=e=>seekStep(+e.target.value);
    $('#rate').onchange=e=>tempo=Number(e.target.value);
    $('#home').onclick=()=>{flatFrame();view='auto';$('#view').value='auto'};
    $('#view').onchange=e=>{view=e.target.value;stale=true};
    $('#seek').oninput=e=>{held=oneStep=-1;draw(+e.target.value);pause()};
    document.querySelectorAll('[data-mode]').forEach(b=>b.onclick=()=>switchTo(b.dataset.mode));
    canvas.onpointerdown=e=>{pause();canvas.setPointerCapture(e.pointerId);drag=[e.clientX,e.clientY,yaw,pitch]};
    canvas.onpointermove=e=>{if(!drag)return;yaw=drag[2]-(e.clientX-drag[0])*5/canvas.clientWidth;pitch=drag[3]-(e.clientY-drag[1])*4/canvas.clientWidth;stale=true};
    canvas.onlostpointercapture=canvas.onpointerup=()=>drag=null;
    canvas.ondblclick=flatFrame;
    canvas.addEventListener('wheel',e=>{e.preventDefault();pause();zoom=clamp(zoom*Math.exp(-e.deltaY*.0012),.4,4);stale=true},{passive:false});
    window.addEventListener('keydown',e=>{
        if(e.target.matches('button,select,input')||e.altKey||e.ctrlKey||e.metaKey)return;
        if(e.code==='Space'){e.preventDefault();play()}
        if(e.key==='ArrowRight'){e.preventDefault();seekStep(last+1)}
        if(e.key==='ArrowLeft'){e.preventDefault();seekStep(last-1)}
    });
    addEventListener('hashchange',openChapter);
    document.addEventListener('visibilitychange',()=>{if(document.hidden&&playing)pause()});
}
if(rec)setMode(location.hash.slice(1)||'plain');else openChapter();
if(!rec)requestAnimationFrame(tick);
if(rec)window.wc={setMode,draw,canvas,renderer:render,info:()=>({timeline,total,mode})};
window.wcReady=true;
}
