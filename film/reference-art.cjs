// Small, original editorial illustrations for the eight linked projects.
// These are diagrams drawn for the credits. No model files or photos are bundled.
const series=(n,draw)=>Array.from({length:n},(_,i)=>draw(i)).join('');
const circle=(x,y,r,c,a=1)=>'<circle cx="'+x+'" cy="'+y+'" r="'+r+'" fill="'+c+'" opacity="'+a+'"/>';
const gradient=(id,...colors)=>'<linearGradient id="'+id+'" x1="0%" y1="0%" x2="35%" y2="100%">'+colors.map((c,i)=>'<stop offset="'+100*i/(colors.length-1)+'%" stop-color="'+c+'"/>').join('')+'</linearGradient>';
const rotate=(n,i,content)=>'<g transform="rotate('+(360*i/n)+')">'+content+'</g>';
const scene=(key,alt,rect,content)=>'<svg class="art" role="img" aria-label="'+alt+'" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 '+rect+'"><title>'+alt+'</title>'+content.replaceAll('@',key+'-')+'</svg>';
const shadow='<filter id="@blur" x="-80%" y="-80%" width="260%" height="260%"><feGaussianBlur stdDeviation="3"/></filter>';
function sunflower(){
 const field=series(30,i=>circle(i*67%365-18,90+i*21%160,7+i*19%25,['#d5e889','#fff1bb','#517236','#153b35'][i%4],.46));
 const seeds=series(119,i=>{const a=i*2.39996,r=3.47*Math.sqrt(i);return circle((Math.cos(a)*r).toFixed(1),(Math.sin(a)*r).toFixed(1),1.85,['#bb8532','#e1b254','#996133','#e7c55b'][i%4],.87)});
 const petals=(scale,turn,clr,flip)=>'<g transform="rotate('+turn+') scale('+flip*scale+' '+scale+')">'+series(15,i=>rotate(15,i,
 '<path d="M-5 -34 C-12 -54 -21 -78 1 -105 C26 -87 12 -51 5 -34Z M0 -44 Q17 -78 1 -95 Q-13 -76 0 -44" fill-rule="evenodd" stroke="#ad6500" stroke-width=".6" fill="url(#@'+clr+')"/><path d="M-11 -64 Q-19 -85 1 -105 Q-14 -81 -8 -63Z" fill="#ffffa6" opacity=".8"/>'))+'</g>';
 return scene('sun','Open yellow petals around a dark perforated flower centre in a garden','310 230',
 '<defs>'+shadow+gradient('@sky','#74b1d0','#d3edea','#7f9957','#2f694f')+gradient('@sun','#fff844','#ffce00','#ce7300')+gradient('@back','#ffe335','#dfa200','#d58000')+'</defs>'+
 '<rect width="310" height="230" fill="url(#@sky)"/><g filter="url(#@blur)">'+field+'</g><path d="M134 236V117" stroke="#2f372a" stroke-width="12"/><path d="M131 236V117" stroke="#635535" stroke-width="2"/>'+
 '<g transform="translate(154 111) rotate(-8) scale(.93 1)"><g transform="translate(-10 -2)">'+petals(1,12,'back',-1)+'</g>'+petals(.94,0,'sun',1)+circle(0,0,45,'#4d3518')+circle(0,0,42,'#251d15')+seeds+circle(0,0,7,'#392318')+circle(0,0,3.8,'#1c130d')+'</g>');
}
function fan(){
 const paths=series(9,i=>rotate(9,i,'<path fill="url(#@steel)" stroke="#335366" stroke-width="1" d="M-3 -9 C-6 -45 -36 -75 -69 -77 L-48 -99 C-24 -95 2 -49 5 -10Z"/><path fill="#d2ecee" d="M-1 -14 Q-10 -69 -69 -77 Q-18 -81 -1 -14"/>'));
 const rotor='<g transform="skewX(-11) scale(1 .89) rotate(14)">'+paths+circle(0,0,18,'url(#@hub)')+circle(0,0,4.7,'#2f4246')+'</g>';
 return scene('fan','Nine curved grey fan blades next to a small wired electric motor','310 230',
 '<defs>'+shadow+gradient('@wood','#a86846','#c48652','#e7b577','#b57544')+gradient('@steel','#edf7f6','#8bb7c4','#466a7a')+gradient('@hub','#d8ebee','#77a3b2')+'</defs><rect width="310" height="230" fill="url(#@wood)"/>'+
 series(11,i=>'<path d="M0 '+i*23+'q110 -30 320 -12" stroke="#582a19" opacity=".12" fill="none" stroke-width="2"/>')+
 '<path d="M86 46 Q28 73 31 133" fill="none" stroke="#632820" stroke-width="4"/><path d="M75 41 Q20 73 25 133" fill="none" stroke="#222e37" stroke-width="3"/>'+
 '<ellipse cx="70" cy="58" rx="35" ry="15" opacity=".5" fill="#46261a" filter="url(#@blur)"/><rect x="44" y="32" width="55" height="35" rx="15" fill="#33444a"/><ellipse cx="71.5" cy="35" rx="27.5" ry="19" fill="url(#@steel)" stroke="#476a72"/><path d="M71 35V9" stroke="#374850" stroke-width="5"/><path d="M72 32V9" stroke="white" opacity=".65" stroke-width="2"/>'+
 '<g transform="translate(34 151) rotate(-14)"><rect x="-12" y="-25" width="24" height="53" rx="4" fill="#2f5843"/><rect x="-7" y="-5" width="14" height="18" fill="#223233"/><rect x="-10" y="24" width="20" height="10" fill="#e1dfbb"/></g>'+
 '<g transform="translate(185 133)" opacity=".55" filter="url(#@blur)">'+rotor+'</g><g transform="translate(190 121)">'+rotor+'</g>');
}
function suspended(){
 const ring=(x,y,a,id)=>'<g transform="translate('+x+' '+y+') rotate('+a+') skewX(-5) scale(.90 1)">'+series(5,i=>rotate(5,i,'<path fill-rule="evenodd" fill="url(#@'+id+')" stroke="#533657" stroke-width="1" d="M-6 7 C-75 -25 -60 -91 0 -95 C63 -99 61 -30 4 5L0 0 C48 -38 48 -84 2 -87 C-40 -84 -52 -28 -6 0Z"/><path d="M-2 -94 C48 -101 65 -52 26 -20 C61 -66 34 -92 -2 -94" fill="#f2d9ec" opacity=".6"/>'))+'</g>';
 return scene('hang','A pair of purple toroidal rotors hangs below a horizontal beam','310 230',
 '<defs>'+shadow+gradient('@sky','#62a5ca','#bfe0ef','#e1f1f5')+gradient('@plum','#5c385b','#dbacd0','#805384','#46254d')+gradient('@dark','#6a436c','#ae76a0','#523556','#301a35')+'</defs>'+
 '<rect width="310" height="230" fill="url(#@sky)"/><g fill="white" filter="url(#@blur)" opacity=".75"><ellipse cx="272" cy="72" rx="45" ry="16"/><ellipse cx="248" cy="85" rx="69" ry="15"/><ellipse cx="10" cy="173" rx="72" ry="32"/></g>'+
 '<path d="M0 0H310L166 17 0 24Z" fill="#473343"/><path d="M0 0H310L72 10 0 12Z" fill="#815e59"/><rect x="114" y="12" width="34" height="18" rx="4" fill="#32263b"/><path d="M131 16V127" stroke="#32243b" stroke-width="9"/><path d="M133 26V118" stroke="#ac8db0" stroke-width="2"/>'+
 '<path d="M135 124 H242 L271 152 H232 Z" fill="#50324b"/>'+ring(137,122,34,'dark')+ring(165,124,-13,'plum')+circle(165,124,15,'#35253f')+circle(169,121,7,'#79587a'));
}
function rings(){
 const parts=['#1caea7','#5cba16','#fe7022','#f8c000','#138bd2','#ed3438','#50cdb9','#a4da08'];
 const rows=parts.map((c,i)=>{
   const s=(1.03-i*.083).toFixed(3);
   return '<g transform="translate(157 '+(157-i*15.3)+') scale('+s+' '+s+')"><g transform="scale(1 .465) rotate('+(i*18)+')">'+
    series(5,j=>rotate(5,j,'<path d="M-12 0C-124 -66 -44 -160 40 -124 C123 -87 67 -19 12 0L6 -6C70 -51 73 -108 12 -118 C-62 -115 -55 -52 -8 -9Z" fill="url(#@r'+i+')" stroke="#00000032" stroke-width="1.5"/><path fill="#fff" opacity=".6" d="M-45 -88 C-38 -132 21 -143 55 -115 Q-12 -145 -45 -88"/>'))+'</g>'+
    '<rect x="-28" y="-15" width="56" height="19" fill="#26353d"/><ellipse cy="-15" rx="28" ry="13" fill="#566266"/><ellipse cy="-15" rx="14" ry="7" fill="#15242c"/></g>';
 }).join('');
 return scene('stack','A stack of multicoloured loop propellers with progressively smaller diameters','310 230',
 '<defs>'+shadow+gradient('@paper','#eaf0f4','#ffffff','#cfdae1')+parts.map((c,i)=>gradient('@r'+i,c,c,'#1f3842')).join('')+'</defs><rect width="310" height="230" fill="url(#@paper)"/><ellipse cx="152" cy="181" rx="133" ry="36" fill="#102526" opacity=".17" filter="url(#@blur)"/>'+rows);
}
function shapes(){
 const arrows=series(3,i=>'<path d="M24 '+(50+i*61)+'h48m-10 -8l10 8 -10 8" stroke="#87ebda" stroke-width="5" stroke-linecap="round" fill="none"/>');
 return scene('shape','NASA Glenn’s equal frontal area comparison of a plate, sphere and airfoil','220 220',
 '<defs>'+gradient('@bg','#0a4646','#0e3542')+'</defs><rect width="220" height="220" fill="url(#@bg)"/>'+arrows+'<path d="M90 27v45M90 88v45M90 149v45" stroke="#bce6d5" stroke-dasharray="3 4" stroke-width="1.6"/><path d="M114 26V73" stroke-width="9" stroke="#ffedb3"/>'+circle(126,110,23,'#ffedb3')+'<path fill="#ffedb3" d="M105 170 C105 137 149 145 207 171 C144 192 105 205 105 170Z"/>');
}
function rig(){
 const prop=(x,a)=>'<g transform="translate('+x+' 107) scale('+(x<100?-.36:.36)+' .78) rotate('+a+')">'+series(8,i=>rotate(8,i,'<path d="M-4 -9 C-9 -44 -9 -82 -45 -91 Q-29 -98 -7 -88 Q14 -65 10 -12Z" fill="url(#@metal)" stroke="#edf9fe" stroke-width="1.4"/>'))+'</g>';
 return scene('rig','Two eight-bladed F7–A7 propellers used in the NASA Lewis wind tunnel','220 220',
 '<defs>'+gradient('@bg','#102744','#224878')+gradient('@metal','#fffef7','#93bfee','#416998')+'</defs><rect width="220" height="220" fill="url(#@bg)"/>'+
 '<path d="M0 107H220" stroke="#9ebedc" stroke-dasharray="3 5"/><path d="M0 88H55Q89 90 215 107Q132 129 0 129Z" fill="url(#@metal)"/>'+
 prop(67,9)+prop(137,24)+'<rect x="49" y="89" width="105" height="37" rx="7" fill="url(#@metal)"/><path d="M66 90V126M135 90V126" stroke="#255082" stroke-width="6"/><path d="M154 90Q201 91 215 107Q182 125 154 126Z" fill="url(#@metal)"/><path d="M67 190v16m0 -8h70m0 -8v16" stroke="#fdd57d" stroke-width="3.7"/>');
}
function drone(){
 const rotor=(x,y,a)=>'<g transform="translate('+x+' '+y+') rotate('+a+')">'+series(2,i=>rotate(2,i,'<path fill-rule="evenodd" d="M-2 2 Q-34 -11 0 -50 Q35 -21 3 2Z M0 -6 Q16 -23 0 -46 Q-21 -12 0 -6" fill="url(#@blue)"/><path fill="#80efff" d="M-14 -17 Q-13 -36 0 -50 Q-12 -30 -14 -17Z"/>'))+circle(0,0,7,'#162f47')+circle(0,0,3,'#d7e8ef')+'</g>';
 return scene('mit','Four blue two-loop propellers on a small quadcopter','220 220','<defs>'+gradient('@blue','#5ee4ef','#0588b7','#073787')+gradient('@motor','#c9d6d9','#85969e','#556770')+'</defs><rect width="220" height="220" fill="#ffedcf"/><path d="M52 51L169 168 M52 168L169 51" stroke="#253741" stroke-width="7"/><path d="M52 49L169 166 M52 166L169 49" stroke="#94a7ae" stroke-width="2"/><rect x="66" y="92" width="86" height="36" rx="18" fill="url(#@motor)"/><rect x="121" y="102" width="21" height="12" rx="3" fill="#e0e7e9"/>'+rotor(52,51,43)+rotor(169,51,139)+rotor(52,168,132)+rotor(169,168,51));
}
function radial(){
 const spoke=(x,y,c,a)=>'<g transform="translate('+x+' '+y+') rotate('+a+')">'+series(44,i=>rotate(44,i,'<path fill="'+c+'" d="M0 0L-3.28 -94L3.28 -94Z"/>'))+'</g>';
 return scene('moire','Offset equal-spaced radial grids from the Project LITE moiré demonstrations','220 220','<rect width="220" height="220" fill="#F4EBDF"/><circle cx="110" cy="110" r="103" fill="#fefbf3"/><g style="mix-blend-mode:multiply">'+spoke(97,107,'#b52e47',2)+spoke(124,113,'#155478',5)+'</g>'+circle(97,107,4,'#b52e47')+circle(124,113,4,'#155478'));
}
module.exports={sunflower,fan,suspended,rings,shapes,rig,drone,radial};
