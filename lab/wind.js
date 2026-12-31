// Stored recipes and the force model always use metres per second. Convert
// at the UI boundary only. An international mile is exactly 1609.344 metres.
export const metric='km/h',imperial='mph',maxWind=20;
export const windScale=unit=>unit===imperial?3600/1609.344:3.6;
export const shownWind=(ms,unit,places=1)=>Number((ms*windScale(unit)).toFixed(places));
export function readWind(input,unit){
  // Both ends of the slider reach the exact limits in either unit.
  const value=Number(input);
  if(!Number.isFinite(value))throw Error('Choose a wind speed.');
  if(value<=0)return 0;
  if(value>=shownWind(maxWind,unit))return maxWind;
  return Number((value/windScale(unit)).toFixed(12));
}

// This is an optical demonstration. Use the mechanical start tests to gate
// each shaft independently, then a common, gently compressed display scale
// to keep the optical presets and the selected rear-speed ratio intact.
// Even at 2×, limit the sum of the two fundamental blade-passing rates to
// two cycles per second. The result is a screen angle, never a measured RPM.
export function windMotion(s,report,ratio,playback){
  const front=!!report.front.starts && s.wind>0;
  const rear=!!(s.double && ratio>0 && report.rear?.starts && s.wind>0);
  const ceiling=Math.min(35,360/(s.count+(s.double?s.rear_count*ratio:0)));
  const rate=ceiling*Math.sqrt(Math.max(0,Math.min(1,s.wind/maxWind)))*playback;
  return {front:front?rate:0,rear:rear?rate*ratio:0};
}
