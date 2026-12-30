// Analyse the silhouettes orthographically. This runs only on request and
// always uses the same triangle buffers as the live view. A polar ray at each
// angle is clipped against the three half-planes of each windward triangle.
const N=2048, R=96, TAU=2*Math.PI;
const vectors=fn=>Float64Array.from({length:N},(_,i)=>fn(i*TAU/N));
const vx=vectors(Math.cos),vy=vectors(Math.sin);
function shadow({pos,idx},outer){
  const inner=18,dr=(outer-inner)/R,mask=new Uint8Array(N*R);
  const x=new Float64Array(3),y=x.slice(),a=x.slice();
  for(let f=0;f<idx.length;f+=3){
    for(let k=0;k<3;k++){
      const i=idx[f+k]*3;x[k]=pos[i];y[k]=pos[i+1];
    }
    const area=(x[1]-x[0])*(y[2]-y[0])-(y[1]-y[0])*(x[2]-x[0]);
    if(area<=1e-8)continue;
    for(let k=0;k<3;k++){
      a[k]=Math.atan2(y[k],x[k])*N/TAU;
      if(k)a[k]-=N*Math.round((a[k]-a[0])/N);
    }
    const aa=Math.ceil(Math.min(a[0],a[1],a[2])-1e-7),bb=Math.floor(Math.max(a[0],a[1],a[2])+1e-7);
    for(let j=aa;j<=bb;j++){
      const i=(j+N)%N;
      let lo=inner,hi=outer;
      for(let k=0;k<3;k++){
        const d=(k+1)%3,dx=x[d]-x[k],dy=y[d]-y[k];
        const A=dx*vy[i]-dy*vx[i],B=dx*y[k]-dy*x[k]-1e-9;
        if(A>1e-12)lo=Math.max(lo,B/A);
        else if(A< -1e-12)hi=Math.min(hi,B/A);
        else if(B>0)hi=-1;
      }
      if(lo>hi)continue;
      const from=Math.ceil((lo-inner)/dr-.5),to=Math.floor((hi-inner)/dr-.5);
      for(let r=from;r<=to;r++)mask[r*N+i]=1;
    }
  }
  return mask;
}
function harmonics(mask,order){
  // Correcting for the phase offset is unnecessary for magnitudes.
  const mag=[];
  for(let h=0;h<=6;h++){
    const step=h*order,row=new Float64Array(R);
    for(let r=0;r<R;r++){
      let x=0,y=0;
      for(let j=0;j<N;j++)if(mask[r*N+j]){
        const i=(j*step)&(N-1);
        x+=vx[i];y+=vy[i];
      }
      row[r]=Math.hypot(x,y)/N;
    }
    mag.push(row);
  }
  return mag;
}
export function measurePattern(k,speed){
  const s=k.settings;
  if(!s.double)return null;
  const outer=k.report.front_mm/2,m=s.count,n=s.rear_count,diff=m-n;
  const f=harmonics(shadow(k.parts[0],outer),m),b=harmonics(shadow(k.parts[1],outer),n);
  const sign=s.clockwise?-1:1;
  const rear=(s.counter?-1:1)*speed;
  const weights=Array.from({length:R},(_,j)=>(18+(outer-18)*(j+.5)/R)*2/(R*(outer+18)));
  const sum=fn=>weights.reduce((a,w,j)=>a+w*fn(j),0);
  // Mean over independent relative phases in the common annulus.
  const front=sum(j=>f[0][j]),seen=sum(j=>(1-f[0][j])*b[0][j]),open=1-front-seen;
  const candidates=[];
  for(let p=-6;p<=6;p++){
    if(!p||(!diff&&p<0))continue;
    const q=(diff-p*m)/n;
    if(!q||!Number.isInteger(q)||Math.abs(q)>6)continue;
    const curve=weights.map((_,j)=>2*f[Math.abs(p)][j]*b[Math.abs(q)][j]);
    const amp=sum(j=>curve[j]);
    const power=sum(j=>curve[j]**2);
    const rate=sign*(p*m+q*n*rear);
    candidates.push({p,q,rate,gain:diff?rate/diff:null,amp,power,curve});
  }
  candidates.sort((a,b)=>b.power-a.power);
  const band=candidates[0];
  const strongest=band.curve.indexOf(Math.max(...band.curve));
  return {front,seen,open,band,radius:18+(outer-18)*(strongest+.5)/R,outer,diff,relative:1-rear};
}

const pct=x=>(x*100).toFixed(1)+'%';
const short=x=>String(+x.toFixed(2));
export function patternCard(kit,ratio){
  const a=measurePattern(kit,ratio),b=a.band;
  const data=[[a.front,kit.parts[0].color,'Front'],[a.seen,kit.parts[1].color,'Rear'],[a.open,'#dbe5dc','Open']];
  const bar='<div class="exposure">'+data.map(([x,c])=>'<i style="width:'+pct(x)+';background:'+c+'"></i>').join('')+'</div>';
  const labels='<div class="row">'+data.map(([x,c,t])=>'<span><i class="dot" style="background:'+c+'"></i>'+t+' <b>'+pct(x)+'</b></span>').join('')+'</div>';
  let finding;
  if(!a.relative)finding='The two shapes stay together. Change rear speed or spin direction to make them cross.';
  else if(!a.diff)finding='Look for '+short(Math.abs(b.rate))+' pulses in a single front turn. Curved edges can make rings travel across the face.';
  else if(Math.abs(b.gain)<1e-6)finding='The main bands hover while both rotors turn. Change the rear speed to set them moving.';
  else finding='Look for '+Math.abs(a.diff)+(Math.abs(a.diff)===1?' band':' bands')+' moving '+(b.gain>0?'anticlockwise':'clockwise')+' at '+short(Math.abs(b.gain))+'× the front speed.';
  const caption=b.p===1&&b.q===-1?'The main blade counts give the strongest signal here.':'Fine ribs or edges can overpower the blade-count estimate. This reading uses the stronger repeat in the projected shape.';
  const curve=b.curve.map((x,j)=>[j*380/(R-1),61-56*x/.21].map(x=>x.toFixed(2)).join(',')).join(' ');
  const [peakX,peakY]=curve.split(' ')[b.curve.indexOf(Math.max(...b.curve))].split(',');
  return '<p id="finding"><b>'+finding+'</b></p>'+(a.relative?'<p>'+caption+'</p>':'')+
    '<h2>What shows through</h2>'+bar+labels+
    '<p class="sub">Head-on area between the hub and the smaller blade tips, averaged across relative positions. Open area alone cannot predict airflow.</p>'+
    '<h2>Where to look</h2><svg viewBox="0 0 380 64" role="img" aria-label="Local pattern strength from hub to tip"><path fill="#d4eadd" d="M0 61 L'+curve+' L380 61 Z"/><polyline fill="none" stroke="#097456" stroke-width="2" points="'+curve+'"/><path d="M'+peakX+' 61 V'+peakY+'" stroke="#597d6e" stroke-dasharray="3 3"/><circle fill="#f3a528" stroke="#493417" cx="'+peakX+'" cy="'+peakY+'" r="4"/></svg>'+
    '<div class="row"><small>Hub</small><b>Peak near '+Math.round(a.radius)+' mm radius</b><small>Tip</small></div>'+
    '<p class="sub">The chart estimates contrast from the first six repeating details of each silhouette. Colour, shadows, viewing angle and actual rotation speeds affect what you see.</p>';
}
