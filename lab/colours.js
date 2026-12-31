import {palettes} from './catalog.js';

const byId=id=>document.getElementById(id);
const palette=s=>palettes.find(q=>q[0]===s.palette);
export const paletteName=s=>palette(s)[1];
const pair=s=>s.rotor_colours??palette(s).slice(2);
export function parseHex(input){
  const hex=input.trim().replace(/^#/,'').toUpperCase();
  if(/^[0-9A-F]{3}$/.test(hex))return '#'+[...hex].map(v=>v+v).join('');
  if(/^[0-9A-F]{6}$/.test(hex))return '#'+hex;
  return null;
}
export function setupColours(settings,apply){
  const panel=byId('customColours'),error=byId('colourError');
  const controls=['front','rear'].map(side=>[byId(side+'Colour'),byId(side+'Hex')]);
  const clear=()=>{error.hidden=true;};
  for(const [index,[well,text]] of controls.entries()){
    function select(value){
      clear();
      const next=[...pair(settings())];
      well.value=value;text.value=value;
      if(next[index]===value)return;
      next[index]=value;
      apply(next,index);
    }
    const pick=()=>select(well.value.toUpperCase());
    well.addEventListener('input',pick);
    well.addEventListener('change',pick);
    text.addEventListener('focus',()=>text.select());
    text.addEventListener('input',clear);
    text.addEventListener('keydown',e=>{
      if(e.key==='Escape'){text.value=pair(settings())[index];clear();text.blur();}
      if(e.key==='Enter'){e.preventDefault();text.blur();}
    });
    text.addEventListener('change',()=>{
      const value=parseHex(text.value);
      if(value){select(value);return;}
      text.value=pair(settings())[index];
      error.textContent='Enter a hex colour such as #0F8 or #2266CC. The previous colour is still selected.';
      error.hidden=false;
    });
  }
  byId('swapColours').onclick=()=>{
    clear();
    const [front,rear]=pair(settings());
    if(settings().double&&front!==rear)apply([rear,front],null);
  };
  return function sync(){
    const s=settings(),custom=!!s.rotor_colours,colours=pair(s);
    panel.classList.toggle('active',custom);
    byId('palette-name').textContent=custom?'Custom':paletteName(s);
    byId('pairPreview').style.background=s.double?
      'linear-gradient(125deg,'+colours[0]+' 50%,'+colours[1]+' 50%)':colours[0];
    controls.forEach(([well,text],i)=>{
      if(well.value.toUpperCase()!==colours[i])well.value=colours[i];
      if(document.activeElement!==text)text.value=colours[i];
    });
    byId('colourRecipe').hidden=!custom;
    byId('colourRecipe').textContent='This code uses '+paletteName(s)+'. Choose Save design to keep your exact colours.';
    byId('colourHelp').textContent=custom?
      'Studio files and U1 projects keep your colours. The SolidCraft code uses '+paletteName(s)+'.':
      'Pick a colour or enter a hex code. Choose a palette above to go back.';
  };
}
