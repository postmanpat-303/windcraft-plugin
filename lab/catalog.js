import library from '../presets.json' with {type:'json'};
export const patterns = [
  ['sunflower','Sunflower',12,55,'Rounded petals with a broad face for a strong start.'],
  ['spiral','Spiral',8,40,'Long, swept arcs. Add thickness and check flex on wider spirals.'],
  ['optical','Ripple',16,55,'Wavy edges make travelling rings when two patterns cross.'],
  ['honeycomb','Honeycomb',8,42,'Open cells expose flashes of the rear colour. Check the fine ribs.'],
  ['web','Spiderweb',12,55,'Curved crossbars connect the spokes in an open lace pattern.'],
  ['snowflake','Snowflake',6,35,'Branched arms and faceted tips. Choose six arms for a snow crystal.'],
  ['rose','Rose',8,55,'Split petals with a wide face. A smaller front rose lets more air through.'],
  ['toroidal','Toroidal',10,55,'Return loops form a chain of overlapping teardrops.']
];
export const airPatterns = [...patterns,
  ['fan','Swept fan',9,40,'Nine swept vanes and an eleven-blade rear make a two-wave pattern.']
];
export const palettes = [
  ['sunrise','Harvest','#FFB51D','#D55323'],['lagoon','Lagoon','#12A99A','#164769'],
  ['eclipse','Eclipse','#F2EDDA','#273146'],['berry','Berry','#DC356A','#542457'],
  ['peacock','Peacock','#1BC2BB','#4935B8'],['frost','Frost','#D9F9FF','#357DC8'],
  ['orchard','Orchard','#C1D634','#126156'],['ember','Ember','#FD7047','#622247']
];
export const recipes=library.map(({title,params})=>[title,params]);
// Direct links from the workshop use this same list as the downloadable kits.
export const variants=[
  ['Sun garden plain',{bearing:false,gap:14}],
  ['Garden stake',{bearing:false,base:'stake',gap:14}],
  ['Post clamp',{base:'clamp',tail:'arrow',style:'snowflake',count:6,rear_count:8,ratio:96}],
  ['Solo sunflower',{double:false,base:'pole'}],
  ['Compact plain',{diameter:120,double:false,base:'clamp',bearing:false,tail:'arrow'}]
];
export const findPattern=k=>airPatterns.find(t=>t[0]===k);
export function rotorTitle(s) {
  const name=findPattern(s.style)[1];
  if(!s.double)return name;
  return s.rear_style==='match'||s.rear_style===s.style?'Double '+name.toLowerCase():name+' + '+findPattern(s.rear_style)[1].toLowerCase();
}
export function optic(s,ratio=1){
  if(!s.double)return ['Single rotor','Add a second rotor to explore overlapping patterns.'];
  const beats=Math.abs(s.rear_count-s.count);
  if(!s.counter&&beats&&Math.abs(s.count-s.rear_count*ratio)<1e-8)return ['Hovering bands','Both rotors move. Their stripe frequencies match, so the broad bands can appear still.'];
  if(!s.counter&&Math.abs(ratio-1)<1e-8)return ['Parallel spin','The overlap stays fixed on the blades as they turn together.'];
  if(!ratio)return ['Stationary rear','The rear rotor is held still. Look for ripples moving across the open spaces.'];
  if(beats===0)return ['Breathing pattern','Equal blade counts repeatedly line up. Curvature can turn the pulse into travelling rings.'];
  if(beats<4)return [beats===1?'One travelling wave':beats+' travelling waves','A small count difference creates broad bands that seem to move faster than the blades.'];
  return [beats+' repeating bands','A larger count difference gives finer detail. Try one or two for broader waves.'];
}
// Fundamental difference frequency of two angular patterns. Secondary ribs,
// curved vanes, the area of overlap and oblique views affect the visible result.
export function interference(s,ratio){
  if(!s.double)return '';
  const m=s.count,n=s.rear_count;
  const a=s.clockwise?-1:1,b=(s.counter?-1:1)*a*ratio;
  const val=x=>Number(x.toFixed(2));
  if(n===m){
    const pulses=Math.abs(m*a-n*b);
    return pulses>0?val(pulses)+' alignments per front revolution.':'No relative movement.';
  }
  const gain=(m*a-n*b)/(m-n);
  if(Math.abs(gain)<1e-8)return 'Ideal band speed is zero with this preview ratio.';
  return 'Ideal bands move '+val(Math.abs(gain))+'× the front speed, '+(gain<0?'clockwise':'anticlockwise')+'.';
}
export const looks=[
  ['Pulse',{style:'optical',count:16,rear_count:16,sweep:48,ratio:96,phase:10,palette:'peacock'},'1'],
  ['One wave',{style:'spiral',count:9,rear_count:10,sweep:38,ratio:96,phase:18,palette:'eclipse',thickness:2.4,gap:14},'0.65'],
  ['Twin wave',{style:'sunflower',count:12,rear_count:14,sweep:55,ratio:94,phase:12,palette:'sunrise'},'1'],
  ['Hover',{style:'optical',count:13,rear_count:15,counter:false,sweep:38,ratio:95,phase:6,palette:'eclipse'},'lock'],
  ['Still lace',{style:'snowflake',rear_style:'web',count:6,rear_count:12,sweep:45,ratio:90,phase:0,palette:'frost'},'0'],
  ['Drift',{style:'toroidal',count:10,rear_count:11,counter:false,sweep:58,ratio:96,phase:8,palette:'lagoon'},'0.85']
];
