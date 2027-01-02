/* WindCraft's original explanatory illustrations. These are schematic views.
   The colours, streamlines, magnification and rotation rates illustrate the
   principles. They don't represent measured speeds, loads or noise levels. */
'use strict';
(() => {
  const size = [800, 720];
  const cards = {
    drag:  ['NASA Glenn', 'Shape changes drag', 'Tom Benson & team', '#7AF2D3', '#0E4D50', '#061F2B'],
    wake:  ['NASA Lewis', 'The gap between rotors', 'James H. Dittmar', '#9FD8FF', '#1B487B', '#0A1930'],
    loop:  ['MIT Lincoln Laboratory', 'A blade that loops back', 'Tom Sebastian & team', '#FFD679', '#5C3834', '#23172C'],
    moire: ['Boston University', 'The moiré effect', 'Kenneth Brecher & Yann-Bor Lin', '#FFA9C5', '#552566', '#181433']
  };
  const page = document.querySelector('canvas'), ctx = page.getContext('2d',{alpha:false});
  const TAU = 2*Math.PI, {sin,cos,sqrt,pow,abs,floor,exp,min,max,atan2} = Math;
  const polar = (x,y,r,a) => [x+r*cos(a),y+r*sin(a)];
  const repeat = (n,fn) => {for(let j=0;j<n;j++)fn(j,j/n)};
  const frac = x => x-floor(x);
  function paint(p,fill,stroke,width=1) {
    if(fill){ctx.fillStyle=fill;ctx.fill(p)}
    if(stroke){ctx.lineWidth=width;ctx.strokeStyle=stroke;ctx.stroke(p)}
  }
  function line(points,ink,w,fill) {
    const p=new Path2D();points.forEach(([x,y],j)=>j?p.lineTo(x,y):p.moveTo(x,y));
    if(fill)p.closePath();
    paint(p,fill,ink,w);
  }
  function rect(x,y,w,h,r,fill,border,weight) {
    const p=new Path2D();p.roundRect(x,y,w,h,r);
    paint(p,fill,border,weight);
  }
  function ellipse(x,y,rx,ry,fill,border,w) {
    const p=new Path2D();p.ellipse(x,y,rx,ry,0,0,TAU);paint(p,fill,border,w);
  }
  function disk(x,y,r,fill,stroke,w){ellipse(x,y,r,r,fill,stroke,w)}
  function stops(g,a) {a.forEach((v,i)=>g.addColorStop(i/(a.length-1),v));return g}
  const linear = (x,y,a,b,...colors)=>stops(ctx.createLinearGradient(x,y,a,b),colors);
  const radial = (x,y,r,...colors)=>stops(ctx.createRadialGradient(x,y,0,x,y,r),colors);
  const glow = (x,y,r,c) => disk(x,y,r,radial(x,y,r,c,c.slice(0,7)+'00'));
  function words(s,x,y,px,ink,weight=600,anchor='left',room=720,spacing=0) {
    ctx.textAlign=anchor;ctx.textBaseline='middle';ctx.fillStyle=ink;
    ctx.font=weight+' '+px+'px "Segoe UI", "Helvetica Neue", Arial, sans-serif';
    ctx.letterSpacing=spacing+'px';
    if(ctx.measureText(s).width>room)throw Error('Label too long at '+px+' px — '+s);
    ctx.fillText(s,x,y);
    ctx.letterSpacing='0px';
  }
  function shadow(blur,colour,dy=0){ctx.shadowBlur=blur;ctx.shadowColor=colour;ctx.shadowOffsetY=dy}
  function bezier(d,fill,stroke,width){paint(new Path2D(d),fill,stroke,width)}
  function frame(key) {
    const [label,,,accent,light,dark]=cards[key];
    ctx.fillStyle=linear(0,0,800,550,dark,light,dark);ctx.fillRect(0,0,...size);
    ctx.fillStyle=linear(0,0,0,560,'#030B1770','#040E1F05','#040E1F05','#03081451');ctx.fillRect(0,0,800,570);
    // Faint engineer's grid behind the object, kept away from the type.
    for(let i=0;i<24;i++)for(let j=0;j<14;j++){
      const d=(i%3===0&&j%3===0);
      disk(i*34+9,105+j*34,d?1.9:1,d?accent+'2a':accent+'19');
    }
    line([[40,94],[760,94]],accent+'45',1.4);
    rect(40,38,9,30,4,accent);
    words(label,68,51,39,'#F9FBFA',650,'left',595,-.8);
    disk(733,52,25,'#ffffff0d',accent+'9f',2);
    line([[725,60],[741,44],[726,44]],accent,3.8);
    line([[741,44],[741,59]],accent,3.8);
  }
  function caption(key){
    const [,title,by,accent,,dark]=cards[key];
    ctx.fillStyle=linear(0,514,0,720,dark,'#091625');ctx.fillRect(0,536,800,184);
    line([[0,536],[800,536]],accent+'4d',1.5);
    rect(40,534,70,5,2.5,accent);
    words(title,38,598,54,'#FFFDF4',720,'left',728,-1.7);
    words(by,40,663,40,accent,600,'left',677,-.65);
  }
  function glint(p,ink,r=3.6){
    glow(...p,5*r,ink+'68');disk(...p,r,ink);disk(...p,r*.5,'#FFFFFF');
  }
  // An equal frontal height comparison, viewed side on. The plate separates
  // the flow sharply. The foil lets the outer flow turn back in gradually.
  function drag(t) {
    const xs=[251,235],ys=[207,415];
    for(let j=0;j<2;j++){
      const axis=xs[j],mid=ys[j];
      glow(315,mid,167,'#43EDCE23');
      for(const sign of [-1,1]) for(let i=0;i<7;i++){
        const d=9+13.8*i;
        const flow=x=>{
          const u=x-axis;
          const approach=exp(-pow(min(u-4,0)/(j?73:86),2));
          const recovery=j?exp(-pow((max(u-80,0))/142,1.88)):exp(-max(u-8,0)/469);
          const edge=62-i*7.7;
          const swirl=(j?2:11)*sin(u*.022-TAU*t*2+sign*.25)*min(1,max(0,(u-(j?235:41))/130))*(1-i/7);
          return [x,mid+sign*(d+edge*approach*recovery)+swirl];
        };
        const stroke=Array.from({length:137},(_,s)=>flow(-8+s*6));
        line(stroke,i===0?'#64E7C986':'#59EAC644',i===0?2.6:1.55);
        const speed=4,offset=.17*i+(sign===1?.06:.63)+.25*j;
        repeat(5,k=>{
          const x=frac(t*speed/5+offset+k/5)*872-34;
          const [a,b]=flow(x-32),[c,e]=flow(x);
          const ink=linear(a,b,c,e,'#A9FFF500',i>4?'#75DAD79D':'#A0FFF6E5');
          line([flow(x-32),flow(x-21),flow(x-10),[c,e]],ink,i>3?2.1:2.9);
        });
      }
      // Alternating eddies within the separated wake, with no numerical scale.
      if(j===0){
        repeat(5,k=>{
          for(const s of [-1,1]){
            const u=frac(k/5+t*.4+(s>0?0:.1)),x=axis+33+u*504;
            const r=27*(1-u*.53),y=mid+s*(28-17*u)+5*sin(u*TAU*1.6);
            const spiral=[];
            repeat(63,(_,p)=>{
              const a=TAU*(1.72*p-2.25*u)*s;
              spiral.push([x+r*p*cos(a)*1.5,y+r*p*sin(a)]);
            });
            ctx.globalAlpha=pow(sin(Math.PI*u),.58);
            line(spiral,'#62D6C185',2);
            ctx.globalAlpha=1;
          }
        });
      }else{
        repeat(3,i=>{
          const x=557+frac(i/3+t)*267;
          line([[x-61,mid],[x,mid]],linear(x-61,mid,x,mid,'#6DE8DC00','#82FBED99'),2.1);
        });
      }
    }
    ctx.save();shadow(19,'#000A',7);
    rect(236,148,30,118,6,linear(236,148,268,148,'#FFEFAD','#F4A741','#9F4F11'),'#FFE8A0',1.75);
    ctx.restore();
    ellipse(240,207,9,59,linear(240,149,240,265,'#FFFEDA','#FFCD6A','#EE8A2C'),'#FFF3BA',2);
    line([[259,156],[259,257]],'#FFE89A',2);
    const foil='M226 415 C226 342 315 328 566 415 C315 502 226 488 226 415Z';
    ctx.save();shadow(20,'#0009',6);
    bezier(foil,linear(248,352,248,480,'#FFFECD','#FFDA73','#F5A434','#A54819'),'#FFDF80',2);
    ctx.restore();
    bezier('M228 415C263 438 449 421 566 415C324 498 227 493 228 415Z','#9042133B');
    bezier('M241 389 Q277 327 489 395 Q293 344 241 389Z','#FFFFDA93');
    line([[0,313],[800,313]],'#BDFBEA22',1.2);
  }
  // Two contra-rotating, eight-bladed rows after the F7–A7 apparatus.
  // Project each swept blade from its own rotor plane, then depth sort it.
  function wake(t) {
    const y=298, xA=269, xB=520-42*(1-cos(TAU*t)), gap=xB-xA;
    function project(x,r,a,offset,sign) {
      const phase=a+sign*(.39*r*r-.07*r)+offset;
      return [x+55*r*sin(phase)+sign*12*offset, y-164*r*cos(phase)+r*7*sin(phase),sin(phase)];
    }
    function blades(x,sign,front){
      const angles=Array.from({length:8},(_,j)=>TAU*(j/8+t*sign)+sign*.12);
      angles.sort((a,b)=>sin(a+.3*sign)-sin(b+.3*sign));
      for(const a of angles) {
        const near=sin(a+.30*sign);
        if((near>=0)!==front)continue;
        const v=(u,d)=>{
          const r=.205+.795*u,w=(.12+.05*sin(u*3.94))*(1-.39*u);
          const roll=sign*(u-.5)*.11;
          const p=project(x,r,a,roll+d*w,sign);
          p[0]+=sign*pow(u,2)*16+d*(9.7-5*u);
          p[1]+=d*4*(1-u)*sin(a);
          return p;
        };
        const edge=d=>Array.from({length:19},(_,j)=>v(j/18,d));
        const l=edge(-1),r=edge(1),[p,q]=l[0],[z,h]=r.at(-1);
        const pearl=front?['#224770','#78BDEE','#ECFAFF','#78BBF0']:['#143965','#456C9A','#A2D8F7','#5286B8'];
        line([...l,...r.reverse()],'#071D3480',1.8,linear(p,q,z,h,...pearl));
        line([...edge(-.75),...edge(-.35).reverse()],null,0,front?'#FBFEFF4A':'#B8E8FF1B');
        line(l,front?'#CFF9FFA8':'#A6D9FF73',1.85);
        line([v(.93,-1),v(.93,1),v(1,1),v(1,-1)],null,0,front?'#FFC962':'#D99E40');
      }
    }
    glow(376,274,239,'#62A6FD21');
    const air=p=>[0,1,2,3,4,5].forEach(i=>{
      const a=i/6*TAU+p*.23;
      const at=x=>{
        const f=max(0,(x-xA)/251),theta=a+f*2.35-TAU*t;
        const radius=138-12*min(1,f);
        return [x, y+radius*cos(theta)+7*sin(theta)];
      };
      if((cos(a-t*TAU+.8)>0?1:0)!==p)return;
      line(Array.from({length:71},(_,k)=>at(xA+gap*k/70)),'#95E4FF36',1.6);
      for(let j=0;j<2;j++){
        const f=frac(t*1.5+i*.14+j*.5);
        const path=Array.from({length:13},(_,k)=>at(xA+gap*max(0,f-.15+k*.0125)));
        ctx.globalAlpha=sin(Math.PI*f)*.9;
        line(path,linear(path[0][0],path[0][1],...path.at(-1),'#71EFFF00','#B2FFFFD6'),3);
        ctx.globalAlpha=1;
      }
    });
    for(const dy of [-136,-83,83,136]){
      const dx=dy+18;
      const colour=linear(0,0,228,0,'#8EEFFF00','#B4E9FF8A');
      line([[0,y+dy],[214,y+dy]],colour,1.8);
      const progress=frac(t*3+dx*.008),x=progress*204;
      ctx.globalAlpha=sin(Math.PI*progress);
      line([[x-46,y+dy],[x,y+dy]],linear(x-50,0,x,0,'#A9F2FF00','#BDF1FF'),3);
      ctx.globalAlpha=1;
      line([[199,y+dy-6],[214,y+dy],[199,y+dy+6]],'#C4ECFF',2.4);
      line([[xB+80,y+dy],[800,y+dy*.81]],linear(xB+80,0,800,0,'#8AE8FE9D','#80CCFF00'),1.8);
    }
    air(0);
    blades(xA,1,false);blades(xB,-1,false);
    const metal=linear(0,y-39,0,y+39,'#6189AE','#D5E7F5','#6A98BE','#335580','#0C274C','#2C5380');
    const hub=linear(0,y-39,0,y+39,'#96BCE3','#FEFFFF','#9BB9D9','#366392','#17386B','#234377');
    ctx.save();shadow(15,'#03162D89',8);
    bezier('M56 297 Q109 260 219 261 L554 261 C649 265 710 284 749 298 C710 312 649 331 554 335 L219 335 Q109 336 56 297Z',hub,'#BEDFFF98',1.5);
    ctx.restore();
    for(const x of [xA,xB]){
      rect(x-32,256,64,84,14,metal,'#E7F0F56F',1);
      rect(x-21,256,42,84,11,linear(0,254,0,345,'#245483','#547FA2','#0B325B','#041631','#193D68'));
      rect(x-5,256,10,84,3,linear(0,254,0,345,'#EFA529','#FFE6A5','#E7A449','#A25C1A'));
    }
    air(1);
    blades(xA,1,true);blades(xB,-1,true);
    for(const x of [xA,xB]){
      line([[x,463],[x,506]],'#C5D8F98A',2.3);
      line([[x,479],[x,503]],'#FFCD70',3.3);
    }
    line([[xA,491],[xB,491]],'#FFCB6A',2.7);
    line([[xA+16,484],[xA+2,491],[xA+16,498]],'#FFCB6A',2.7);
    line([[xB-16,484],[xB-2,491],[xB-16,498]],'#FFCB6A',2.7);
  }
  // The two returning blades are drawn as twisted ribbons in space.
  // Let a highlight travel along one closed edge to show where it joins.
  function loop(t) {
    const x=400,y=312;
    glow(x,y,309,'#FF934423');
    function project(u,v,side){
      const a=u*Math.PI;
      const turn=-.43+.06*sin(t*TAU),e=1+.055*cos(TAU*t);
      const twist=.86*cos(a)-.23;
      const tx=264*cos(a),ty=156*cos(2*a)-7*sin(a),speed=Math.hypot(tx,ty);
      const w=18+7*sin(a)**2;
      const X=side*(264*sin(a)-v*w*ty/speed*cos(twist));
      const Y=side*(78*sin(2*a)+7*cos(a)+v*w*tx/speed*cos(twist));
      const Z=side*(-28*sin(2*a)-v*w*sin(twist)*.65+8*sin(a)**2);
      return [x+X*cos(turn)-Y*sin(turn),y+(.80*(X*sin(turn)+Y*cos(turn))-.59*Z)*e,Z];
    }
    function strip(side,v0,v1,now){
      const f=v=>Array.from({length:101},(_,i)=>project(i/100,v,side));
      const a=f(v0),b=f(v1);
      const [x0,y0]=project(.008,0,side),[x1,y1]=project(.49,0,side);
      const g=linear(x0,y0,x1,y1,...now);
      line([...a,...b.reverse()],null,0,g);
    }
    function drawSide(side) {
      ctx.save();ctx.translate(0,8);shadow(14,'#110C1DF0',12);
      strip(side,-1,1,['#211120','#743724','#442024','#823813','#C36937']);
      ctx.restore();
      strip(side,-1,1,['#A45528','#FFCD65','#FFEBAC','#D07C33','#9D4A18','#FDB541','#FFF1BC']);
      strip(side,-1,-.38,['#662916','#BD5921','#DA8D3A','#E89733','#6F321B','#CF8332','#FFF2A2']);
      strip(side,-.4,.46,['#B55719','#ED9E44','#FFC449','#F9A63C','#DA7826','#F29D33','#FFCE65']);
      strip(side,.56,.83,['#A15112','#FFC652','#FFFFCF','#FFE099','#D77720','#FFF1B1','#FFF7C6']);
      line(Array.from({length:101},(_,i)=>project(i/100,1,side)),'#FFEFADB5',1.9);
      line(Array.from({length:101},(_,i)=>project(i/100,-1,side)),'#F9A548AB',1.4);
      // An edge trace, not a velocity vector.
      const k=frac(t+(side===1?0:.5));
      for(let i=0;i<22;i++){
        const f=k-i*.008;
        if(f>.015&&f<.98){ctx.globalAlpha=(1-i/22)**1.4;line([project(f,1,side),project(f+.011,1,side)],'#FFFCE1',4)}
      }
      ctx.globalAlpha=1;
      if(k<.98&&k>.02)glint(project(k,1,side).slice(0,2),'#FFFCB7',5.9);
    }
    ctx.save();ctx.translate(x,y);ctx.rotate(-.43);
    ctx.setLineDash([6,9]);ellipse(0,0,305,147,null,'#FFD4854D',1.9);ctx.restore();
    const lower=linear(337,0,462,0,'#693821','#B86725','#FFB33C','#9C4F1D','#401E22');
    ellipse(x,y+21,52,39,lower,'#FFB459',1.3);
    drawSide(-1);drawSide(1);
    rect(x-47,y-6,94,30,7,lower);
    ellipse(x,y+1,47,37,radial(x-16,y-18,55,'#FFF5B4','#FFD163','#DB7F1B','#8B4017'),'#FFE198',2);
    ellipse(x,y-2,31,24,null,'#99451DA8',2);
    ellipse(x,y-3,18,14,linear(x,y-12,x,y+12,'#201C26','#864720'),'#FFF4C6',2.2);
  }
  // Twelve and fourteen moving apertures are the only source of the beat.
  // Advancing each by one full pitch closes the loop without a speed jump.
  function moire(t) {
    const x=400,y=313;
    glow(x,y,330,'#C751C03B');
    disk(x,y,189,radial(x,y,190,'#FFD873','#FFF6BB','#FFFCE4','#FFDF94'));
    const net=(n,angle,front)=>{
      ctx.save();ctx.translate(x,y);ctx.rotate(angle);
      const scale=front?.93:1;
      ctx.scale(scale,scale);
      for(let i=0;i<n;i++){
        ctx.rotate(TAU/n);
        const blade=front?'M-6 -15 C-25 -64 -40 -165 -6 -205 Q23 -180 13 -98 Q8 -43 6 -15Z':
          'M-6 -15 C-14 -76 -25 -165 6 -207 Q36 -168 19 -90 Q8 -36 6 -15Z';
        const bright=front?['#FFB6A1','#FA5893','#BD397E','#5D246B']:['#3BDCCF','#0A9FC4','#3556AE','#402360'];
        const stripe=linear(-38,-182,14,-26,...bright);
        bezier(blade,stripe,front?'#FFDCCFBF':'#9EF9FFD9',1.45);
        bezier(front?'M-6 -201 Q-37 -157 -11 -52 Q-26 -161 -6 -201':'M6 -204 Q33 -164 9 -62 Q22 -157 6 -204',
          front?'#FFF5BEE6':'#E3FEFFE6');
      }
      ctx.restore();
    };
    ctx.save();
    ctx.setLineDash([2,10]);disk(x,y,215,null,'#FDD3FF75',1.8);
    ctx.restore();
    net(14,t*TAU/14+.10,false);
    net(12,-t*TAU/12,true);
    disk(x,y,35,radial(x-6,y-9,43,'#854681','#321D4E','#140E2B'),'#FFC8B6',3);
    disk(x,y,24,null,'#C989BC',1.8);disk(x,y,12,radial(x-5,y-7,18,'#FFFFE9','#FFE6AA','#F4868C'));
    for(const [x0,side,color,k] of [[109,-1,'#FFB2BD','12'],[691,1,'#92F5EF','14']]){
      const a=side===1?-.61:Math.PI+.61;
      ctx.save();ctx.translate(x0,y);
      const arc=new Path2D();arc.arc(0,0,50,a,a+side*4.68,side<0);paint(arc,null,color,3);
      const stop=a+side*4.68;
      const at=(r,shift)=>polar(0,0,r,stop+side*shift);
      line([at(39,-.21),at(50,.055),at(59,-.20)],color,3.8);
      words(k,0,-1,44,color,700,'center',84,-1.2);
      ctx.restore();
    }
  }
  window.drawStudy=(key,t)=>{
    ctx.resetTransform();ctx.globalAlpha=1;
    ctx.lineJoin='round';ctx.lineCap='round';
    frame(key);ctx.save();
    ctx.beginPath();ctx.rect(0,96,800,436);ctx.clip();
    ({drag,wake,loop,moire})[key](t);
    ctx.restore();caption(key);
  };
})();
