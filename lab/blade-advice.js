import {airPatterns} from './catalog.js';
import {maxWind} from './wind.js';

// Start from the resolved Studio settings. Build the whole assembly so the bed
// check includes the user's mount and vane. The UI can yield between builds.
// Keep just the reports, never nine sets of WebAssembly mesh buffers.
export function* compareBlades(settings,build){
  const base={...settings,construction:'air',mode:'design',code:'',layout:'assembly',plate:0};
  for(const [id,name,count,sweep] of airPatterns){
    const patch={style:id,count,sweep};
    if(base.double)Object.assign(patch,{rear_count:count+2,rear_style:'match'});
    const {report,plan}=build({...base,...patch});
    yield {id,name,patch,report,oversize:plan.oversize};
  }
}

const positive=x=>Number.isFinite(x)&&x>0;
const nonnegative=x=>Number.isFinite(x)&&x>=0;
const fraction=x=>nonnegative(x)&&x<=1;
const threshold=x=>x===null||positive(x);
const exceeds=(wind,threshold)=>positive(threshold)&&wind>threshold;

function assess(candidate,s={}){
  const {report:r,oversize}=candidate??{};
  const sides=s.double?[r?.front,r?.rear]:[r?.front];
  const diameters=[r?.front_mm,r?.rear_mm];
  const start=sides.every(x=>positive(x?.start_m_s))?Math.max(...sides.map(x=>x.start_m_s)):null;
  const tip=sides.every(x=>nonnegative(x?.tip_mm))?Math.max(...sides.map(x=>x.tip_mm)):null;
  const gaps=[];
  if(s.double)gaps.push(r?.clearance_margin_mm);
  if(s.base!=='none')gaps.push(r?.stock_mount_margin_mm);
  const margin=gaps.length&&gaps.every(Number.isFinite)?Math.min(...gaps):null;
  const inflow=s.double&&fraction(r?.rear?.wind_factor)?r.rear.wind_factor:null;

  // A stale or incomplete report cannot establish a successful start. A null
  // threshold is meaningful in the engine, where drag can outweigh drive at
  // every speed. Keep that distinct from an attainable start in stronger wind.
  const current=nonnegative(s.wind)&&s.wind<=maxWind&&nonnegative(r?.wind_m_s)
    &&Math.abs(s.wind-r.wind_m_s)<1e-9;
  const starts=current&&exceeds(s.wind,start)&&sides.every(x=>x?.starts===true);
  const sensitive=!current||sides.some(x=>!exceeds(s.wind,x?.start_high_drag_m_s))||
    (!!s.double&&(!s.counter||r?.rear?.phase_start_fraction!==1||!exceeds(s.wind,r?.rear?.start_deep_shadow_m_s)));

  // Use the same screens as Studio and src/physics.rs. Check the signed
  // clearance before rounding. The unsupported span starts at the 18 mm hub.
  let concern=null;
  if(!current||!Array.isArray(oversize)||!Array.isArray(r?.warnings)||tip==null||
     !nonnegative(r.shaft_stress_mpa)||(gaps.length&&margin==null)||
     (s.double&&(inflow==null||!fraction(r.rear.phase_start_fraction)||!threshold(r.rear.start_deep_shadow_m_s)))||
     sides.some((x,i)=>typeof x?.starts!=='boolean'||!nonnegative(x?.stress_mpa)||
       !threshold(x.start_m_s)||!threshold(x.start_high_drag_m_s)||
       !positive(diameters[i])||!['CW','CCW','none'].includes(x.rotation))){
    concern='unavailable';
  }else if(oversize.length){
    concern='bed';
  }else if(margin!=null&&margin<=2){
    concern='clearance';
  }else if(((!s.bearing||s.keyed)&&r.shaft_stress_mpa>5)||
           sides.some((x,i)=>x.stress_mpa>5||x.tip_mm>.1*(diameters[i]/2-18))||
           r.warnings.some(w=>/stress|bending|deflection/i.test(w))){
    concern='stiffness';
  }else if(start==null||inflow===0||sides.some((x,i)=>{
    const clockwise=i===1&&s.counter?!s.clockwise:s.clockwise;
    return x.rotation!==(clockwise?'CW':'CCW');
  })){
    concern='drive';
  }
  return {...candidate,start,tip,margin,inflow,concern,starts,sensitive};
}

// This ordering helps compare prototypes. It predicts neither RPM nor
// service life. Prefer a clean screen, then a reliable start. In light air or with
// a sensitive start, minimise the wind needed by the harder-to-start rotor.
// Once both clear the extra drag, wake and phase checks, favour less flex
// and more rear airflow. Equal relative changes have equal weight here.
const group=x=>x.concern==='unavailable'?4:x.concern==='drive'?3:
  x.margin!=null&&x.margin<=0?2:x.concern?1:0;
const flex=x=>x.tip==null||x.inflow===0?Infinity:x.tip/(x.inflow??1);
const compare=(x,y)=>x===y?0:x<y?-1:1;
export function rankBlades(candidates,settings){
  return Array.from(candidates,c=>assess(c,settings)).sort((a,b)=>{
    const priority=group(a)-group(b)||Number(b.starts)-Number(a.starts)||
      Number(a.sensitive)-Number(b.sensitive);
    if(priority)return priority;
    const byStart=compare(a.start??Infinity,b.start??Infinity);
    const byFlex=compare(flex(a),flex(b));
    return a.starts&&!a.sensitive?byFlex||byStart:byStart||byFlex;
  });
}
