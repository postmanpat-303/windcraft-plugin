/* A late-summer landscape for WindCraft. Painted in depth layers at
   render time, without external images, logos or fonts. The two mechanical
   subjects are independent ray-traced meshes from three-and-26.py. */
'use strict';
(()=>{
const W=1920,H=1080,pi=Math.PI,T=2*pi;
const {sin,cos,min,max,sqrt,floor,abs,exp}=Math;
const canvas=document.querySelector('canvas'),out=canvas.getContext('2d',{alpha:false});
let ctx=out;
function sheet(draw){
 const c=document.createElement('canvas');c.width=W;c.height=H;
 const before=ctx;
 ctx=c.getContext('2d');draw();ctx=before;
 return c;
}
let seed=285522;
function rnd(){seed=(Math.imul(seed,1664525)+1013904223)>>>0;return seed/4294967296}
const range=(a,b)=>a+(b-a)*rnd();
const pick=xs=>xs[floor(rnd()*xs.length)];
const ramp=(g,colors)=>{colors.forEach((v,i)=>g.addColorStop(i/(colors.length-1),v));return g};
const col=(a,b,c,d,...stops)=>ramp(ctx.createLinearGradient(a,b,c,d),stops);
const rad=(x,y,r,...stops)=>ramp(ctx.createRadialGradient(x,y,0,x,y,r),stops);
function rect(x,y,w,h,fill){ctx.fillStyle=fill;ctx.fillRect(x,y,w,h)}
function oval(x,y,w,h,c,angle=0){ctx.beginPath();ctx.ellipse(x,y,w,h,angle,0,T);ctx.fillStyle=c;ctx.fill()}
function dot(x,y,r,c){oval(x,y,r,r,c)}
function path(data,fill,stroke,width=1){
 const p=typeof data==='string'?new Path2D(data):data;
 if(fill){ctx.fillStyle=fill;ctx.fill(p)}
 if(stroke){ctx.strokeStyle=stroke;ctx.lineWidth=width;ctx.stroke(p)}
}
function line(list,colour,width=1,fill=null){
 const p=new Path2D();list.forEach(([x,y],i)=>i?p.lineTo(x,y):p.moveTo(x,y));
 if(fill)p.closePath();
 path(p,fill,colour,width);
}
const clip=x=>max(0,min(1,x));
const perlin=new Float32Array(512*512);
for(let n=0;n<perlin.length;n++)perlin[n]=rnd();
function noise(x,y){
 let X=floor(x),Y=floor(y);
 const q=(i,j)=>perlin[(i&511)|((j&511)<<9)];
 const u=x-X,v=y-Y;
 const a=u*u*(3-2*u),b=v*v*(3-2*v);
 return (q(X,Y)*(1-a)+q(X+1,Y)*a)*(1-b)+(q(X,Y+1)*(1-a)+q(X+1,Y+1)*a)*b;
}
function clouds(){
 // High translucent banks of cloud above a low horizon.
 const sky=ctx.getImageData(0,0,W,830),d=sky.data;
 const lumps=[
  [-17,275,181,64,.78],[140,307,169,22,.58],[102,256,61,24,.46],
  [740,205,136,18,.20],[860,179,161,39,.32],[957,177,128,56,.51],
  [1058,204,167,18,.27],[1964,295,255,86,.74],[1838,338,217,27,.56],
  [820,489,213,50,.29],[980,461,100,54,.40],[1004,491,212,37,.42],
  [148,571,191,68,.58],[1942,521,217,67,.64]
 ];
 for(let y=0;y<830;y++)for(let x=0;x<W;x++){
  const i=(y*W+x)*4;
  let m=0;
  for(const [u,v,w,h,g] of lumps){
   const dx=(x-u)/w,dy=(y-v)/h;
   const val=dx*dx+dy*dy;
   if(val<3)m+=g*(1-val/3)**3;
  }
  const f=noise(x/192+3,y/67)+noise(x/80,y/40)*.47+noise(x/30,y/20)*.27+noise(x/16,y/11)*.11+noise(x/5,y/6)*.05;
  const density=clip((m+f*.42-.51)*2.8);
  const a=clip(.81*density*(.63+.37*clip(m*1.32))+.032*f);
  const l=rnd()*3-1.5;
  d[i]=d[i]*(1-a)+255*a+l;d[i+1]=d[i+1]*(1-a)+253*a+l;d[i+2]=d[i+2]*(1-a)+237*a+l;
 }
 ctx.putImageData(sky,0,0);
}
function softened(layer,r){
 ctx.save();
 ctx.filter='blur('+r+'px)';
 ctx.drawImage(layer,0,0);ctx.restore();
}
const land=sheet(()=>{
 const sky=col(0,-50,0,845,'#0966A4','#2C94C4','#67BEDE','#BCE0DA','#FFF0C0');
 rect(0,0,W,H,sky);
 rect(0,0,W,880,rad(1770,70,945,'#FFE39D38','#FFE5AD15','#FFE8B600'));
 clouds();
});
function ridge(y,amp,phi,x){
 return y+amp*(.48*sin(x*.006+phi)+.36*cos(x*.011+.4*phi)+.53*cos(x*.002+2*phi));
}
function hill(y,amp,phi,top,bottom,trees=0,rough=3){
 const f=x=>ridge(y,amp,phi,x)+rough*(noise(x/49,7*phi)+.5*noise(x/16,phi));
 const pts=[[-25,1160]];
 for(let x=-25;x<=W+25;x+=2)pts.push([x,f(x)]);
 pts.push([W+25,1160]);
 line(pts,null,0,col(0,y-amp,0,y+110,top,bottom));
 for(let k=0;k<trees;k++){
  const x=range(-10,W+10),h=range(3,10);
  oval(x,f(x),h,h*range(.7,1.3),top);
 }
 return f;
}
function tree(x,y,h,slim=false){
 const w=h*(slim?.14:range(.28,.50));
 oval(x+w*.48,y+1,w*1.52,h*.08,'#112D3755');
 rect(x-h*.037,y-h*.51,h*.074,h*.55,'#304431');
 const green=pick([['#C7CE51','#77993A','#28634A','#153F3A'],['#B1CB57','#639B48','#277461','#174639'],['#99BD55','#54914D','#2B725A','#214D46']]);
 const px=x-w*.13,py=y-h*.52;
 oval(px,py,w,h*.41,col(x-w*.5,y-h,x+w*.35,y,green[0],green[2],green[3]));
 for(let i=0;i<92;i++){
  const t=rnd()*T,r=sqrt(rnd()),a=cos(t)*r,b=sin(t)*r;
  const rx=w*a+(slim?0:noise(i,.7)*2),ry=h*b*.4;
  const k=clip((a*.42+b*.7)*.5+rnd()*.34+.39);
  const radius=range(.06,.245)*w;
  oval(px+rx,py+ry,radius,radius*1.11,green[floor(k*3.999)]);
 }
}
function cottage(x,y){
 ctx.save();ctx.translate(x,y);
 oval(13,2,68,5,'#534A2294');
 rect(-47,-39,78,40,'#F9E8BF');
 line([[31,-39],[47,-67],[65,-41],[65,0],[31,0]],null,0,'#A9B6A1');
 rect(-30,-75,10,26,'#FFF1C7');rect(-32,-76,14,4,'#673C2F');
 line([[-54,-37],[-34,-65],[48,-65],[31,-37]],null,0,col(0,-65,0,-38,'#FAAB63','#CC5535','#9A3527'));
 line([[-54,-36],[30,-36],[48,-66],[68,-36]],'#794631',4);
 for(let i=0;i<6;i++)line([[-53+i*14,-39],[-34+i*14,-64]],'#88433055',1);
 for(const a of [-39,-20,12,43]){
  rect(a-1,-27,12,17,'#D59B63');rect(a,-26,10,14,'#225157');
  rect(a+4,-26,1.8,14,'#FCDE9B');rect(a,-20,10,1.2,'#FCDE9B');
 }
 rect(-6,-24,13,24,'#1A5454');
 ctx.restore();
}
function daisy(x,y,r,colour,t){
 ctx.save();
 ctx.translate(x,y);ctx.rotate(t);
 ctx.scale(1,range(.59,.98));
 dot(0,0,r*.58,colour);
 const n=10+floor(rnd()*5);
 for(let i=0;i<n;i++){
  ctx.rotate(T/n);
  oval(0,-r*.64,.21*r,.47*r,colour);
  oval(-.07*r,-r*.67,.045*r,.28*r,'#FFFFFF45');
 }
 dot(0,0,r*.39,'#AB5123');
 dot(-1,-1,r*.32,'#FFB927');
 dot(-3,-3,r*.16,'#FFDA4A');ctx.restore();
}
const wide=sheet(()=>{
 ctx.drawImage(land,0,0);
 const far=sheet(()=>{
  hill(653,74,7.2,'#83BDCE','#A2CACA',0,10);
  hill(685,55,3.8,'#458EAB','#81B7AF',0,8);
  hill(698,52,1.35,'#408E8B','#96B892',650,6);
  hill(730,56,2.7,'#3D7C6A','#569375',620,5);
 });
 softened(far,2.3);
 const mid=sheet(()=>{
  hill(769,48,1.1,'#C6C948','#598641');
  hill(791,34,2.12,'#DFD553','#77A43A');
  const f=hill(800,62,.45,'#A9C551','#4C9958');
  for(let i=0;i<36;i++){
   const x=rnd()*W;
   if(abs(x-954)>143)tree(x,f(x)+5,range(16,54),rnd()<.2);
  }
  for(const [x,h] of [[818,43],[842,74],[869,87],[906,45],[1003,77],[1037,80],[1060,61],[1100,38]]){
   tree(x,f(960)+6,h,x===869||x===1037);
  }
  cottage(934,f(960)-1);
  // A soft curving lane catches the light behind the house.
  const y=f(960);
  path('M928 '+y+' C798 910 1075 828 758 975 L831 985 Q1000 886 923 846 Q884 824 943 '+y,'#FFE29A');
  for(let i=0;i<5600;i++){
   const x=rnd()*W;
   const y=f(x)+rnd()*124;
   oval(x,y,range(.5,2.2),range(.4,1.7),pick(['#FBDB5599','#FFFFBF8E','#FE9F4088','#23482D35']));
  }
  const front=hill(857,41,5.7,'#387545','#154330');
  for(let i=0;i<340;i++){
   const x=rnd()*W;
   oval(x,front(x),range(3,18),range(4,17),pick(['#397341','#508138','#588B40','#427446']));
  }
 });
 softened(mid,1.75);
 const near=sheet(()=>{
  const f=hill(895,36,2.7,'#729835','#0E4745');
  for(let i=0;i<1350;i++){
   const x=rnd()*W,len=range(16,94),y=f(x)+range(-8,100);
   const v=range(-21,32);
   line([[x,y],[x+v*.3,y-len*.5],[x+v,y-len],[x+6,y]],null,0,pick(['#83AF42','#33733A','#AAC335','#D1C462','#418650']));
   if(rnd()<.31)dot(x+v,y-len,range(2,7),pick(['#FFC744','#FC8A29','#FFD937','#FFD979','#FDFBD3','#F36C41']));
  }
 });
 softened(near,3.2);
});
const meadow=sheet(()=>{
 const fg=sheet(()=>{
  for(const [x,y,h,r] of [[28,1014,374,34],[125,1014,256,31],[760,1054,194,16],[839,1045,221,22],[1028,1044,190,20],[936,1061,184,30],[1750,1008,223,21],[1819,1018,337,32],[1899,1018,425,39],[1657,1065,221,28]]){
   const tx=x+range(-28,25),ty=y-h;
   path('M'+x+' '+y+' Q'+(x+18)+' '+(y-h*.6)+' '+tx+' '+ty,null,'#89A331',r*.16);
   for(let j=0;j<3;j++){
    const a=range(.22,.80),l=range(14,32),sg=j%2?-1:1;
    oval(x+(tx-x)*a+l*.66*sg+5,y-h*a,l*1.35,l*.4,pick(['#36884C','#8AB531','#89A737','#1A613E']),-.70*sg);
   }
   daisy(tx,ty,r,pick(['#FFFEE4','#FFF7CA','#FFE070','#FFFEE8','#FFC761']),range(-.55,.55));
  }
  for(let i=0;i<100;i++){
   const x=rnd()*W,y=range(812,962),r=range(6,25);
   if(y<864&&x>90&&x<1800)continue;
   daisy(x,y,r,pick(['#F45851','#FFE78F','#FBAD15','#FFBC27','#E6485B','#FFEE9C']),rnd()*1.7);
  }
 });
 softened(fg,5.5);
 for(let i=0;i<175;i++){
  let x=rnd()*W,y=range(612,994);
  if(y<784&&x>190&&x<1715)continue;
  const r=range(2,22);
  dot(x,y,r,rad(x,y,r,'#FFF1A131','#FFEEAB3B','#FFFFDF15'));
 }
});
function type(str,x,y,px,weight,ink,align='center',space=0){
 ctx.fillStyle=ink;ctx.font=weight+' '+px+'px "Segoe UI", "Helvetica Neue", Arial, sans-serif';
 ctx.textAlign=align;ctx.textBaseline='middle';ctx.letterSpacing=space+'px';
 const width=ctx.measureText(str).width;
 if(width>848)throw Error('Label exceeds its half of the frame: '+str);
 ctx.fillText(str,x,y);ctx.letterSpacing='0px';
 return width;
}
function arrow(x,y,r,d,colour){
 ctx.save();ctx.translate(x,y);ctx.scale(d,1);
 const p=new Path2D(),a=-.68,b=4.05;
 p.arc(0,0,r,a,b);
 path(p,null,colour,4.6);
 const pt=(len,delta)=>[len*cos(b+delta),len*sin(b+delta)];
 line([pt(r-10,-.23),pt(r,.22),pt(r+9,-.22)],colour,4.6);
 ctx.restore();
}
const legend=sheet(()=>{
 ctx.lineCap=ctx.lineJoin='round';
 // A single horizon of ink leaves the whole swept circle visible.
 const fade=ctx.createLinearGradient(0,759,0,H);
 for(const [p,c] of [[0,'#03182D00'],[.17,'#04233928'],[.36,'#031D31AE'],[.54,'#061D30F3'],[1,'#041728']])fade.addColorStop(p,c);
 rect(0,759,W,322,fade);
 line([[960,900],[960,1031]],'#A4D9DD61',2);
 function heading(x,num,word,col){
  ctx.font='720 76px "Segoe UI",Arial,sans-serif';ctx.letterSpacing='-1.6px';
  const measure=ctx.measureText(num+' '+word).width;
  ctx.letterSpacing='0px';
  const n=type(num,x-measure*.5,925,76,720,col,'left',-1.6);
  type(' '+word,x-measure*.5+n,925,76,720,'#FFFEF8','left',-1.6);
 }
 heading(480,'3','blades','#72E4F9');heading(1440,'26','petals','#FFCA4C');
 const light='#E6F3F4',blue='#75E9FF',gold='#FFD452',orange='#FF8849';
 const sub='One rotor drives a generator';
 ctx.font='550 45px "Segoe UI",Arial,sans-serif';
 const a=480-ctx.measureText(sub).width/2-29;
 path('M'+(a+20)+' 982 l-16 27 h14 l-5 18 24 -29 h-15 l9 -16 Z',blue);
 type(sub,a+58,1003,45,550,light,'left',-.2);
 arrow(1202,1004,21,-1,gold);
 type('12 front',1243,1003,46,630,gold,'left',-.3);
 dot(1445,1006,4,'#B6D7DD80');
 arrow(1509,1004,21,1,orange);
 type('14 rear',1549,1003,46,630,orange,'left',-.3);
});
window.landscapeLayer=function(layer){
 ctx=out;
 ctx.imageSmoothingEnabled=true;ctx.imageSmoothingQuality='high';
 if(layer==='sky')return wide;
 if(layer==='captions')return sheet(()=>{ctx.drawImage(meadow,0,0);ctx.drawImage(legend,0,0)});
 throw Error('Unknown landscape layer');
};
})();
