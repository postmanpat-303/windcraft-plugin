// Take only a validated code or the plain name and part count. Never copy
// markdown, links, claims of fit, licence choices or credits from an archive.
// The original .sc, images, sign-in details and confirmation stay with the maker.
export const site = 'https://workshop.solidcraft.io';
export const publish = site + '/publish';
export const windcraft = site + '/plugin/mrgreen/windcraft';
export const browse = site + '/search?q=windcraft-vane&kind=model&sort=new';
export const standardTags = ['windcraft-vane', 'windcraft', 'tail-vane', 'windmill', 'garden', 'wind-spinner'];
const gallery = {
  FART: ['Fart Tail', 'A yellow puff with three curled openings', '2.5.1'],
  SMILEY: ['Acid Smiley', 'A yellow smiley face with a cutout grin', '2.5.0'],
  SHAMROCK: ['Shamrock', 'A green shamrock with tiny shamrock cutouts', '2.5.0']
};
const shapes = {ROUND:'Round badge', SHIELD:'Shield', PENNANT:'Pennant'};
const colours = {GOLD:'sunflower yellow',GREEN:'shamrock green',BLUE:'lagoon blue',CORAL:'coral',IVORY:'ivory',INK:'midnight blue'};
export function decode(value) {
  const err = () => { throw Error('Use a full WV1 vane code, such as WV1-FART. Choose Hand-drawn if you changed its shape.'); };
  if (typeof value !== 'string' || value.length > 48 || !/^[\x20-\x7e]*$/.test(value)) err();
  const code=value.trim().toUpperCase();
  const fixed=/^WV1-(FART|SMILEY|SHAMROCK)$/.exec(code);
  if (fixed) {
    const [name,about,version]=gallery[fixed[1]];
    return {code,name,about,version,original:true,art:fixed[1]};
  }
  const m=/^WV1-(ROUND|SHIELD|PENNANT)-(GOLD|GREEN|BLUE|CORAL|IVORY|INK)(?:-([A-Z0-9_]{1,4}))?$/.exec(code);
  if (!m || (m[3] && (m[3].startsWith('_') || m[3].endsWith('_')))) err();
  const text=(m[3]||'').replaceAll('_',' ');
  const name=shapes[m[1]]+(text?' '+text:'');
  const about='A '+shapes[m[1]].toLowerCase()+' in '+colours[m[2]]+(text?' with “'+text+'” cut out':'');
  return {code,name,about,version:'2.5.0',original:false,art:m[1]};
}
export function fromWorkshop(text) {
  const err='Choose Workshop.txt from Share to community or enter a WV1 code.';
  if(typeof text!=='string' || text.length>32768 || text.includes('\0'))throw Error(err);
  const lines=text.replace(/^\uFEFF/,'').split(/\r\n?|\n/);
  const matches=lines.filter(x=>/^\s*Vane code\b/i.test(x));
  const finish=lines.filter(x=>/^Leaf veins[ \t]+(On|Off)$/.test(x));
  if(finish.length>1)throw Error(err);
  const veins=finish.length && finish[0].endsWith('On') ? {veins:true}:{};
  const hand=/^WindCraft · ([\p{L}\p{N} _-]{1,52}) · Tail vane$/u.exec(lines[0]);
  if(hand){
    if(matches.length || /WV1-/i.test(text) || !lines.includes('CUSTOM TAIL VANE') ||
       !lines.includes('DESCRIPTION FOR WORKSHOP') || !lines.includes('BEFORE YOU SHARE') ||
       !lines.includes(standardTags.join(', ')) || !/[\p{L}\p{N}]/u.test(hand[1]))throw Error(err);
    const details=lines.filter(line=>/^Detail \d/.test(line));
    if(details.length>4 || details.some((line,i)=>!line.startsWith('Detail '+(i+1)+'   #')))throw Error(err);
    return {hand:true,name:hand[1].trim(),pieces:1+details.length,...veins};
  }
  if(!/^WindCraft · .+ vane$/i.test(lines[0]) || !lines.includes('DESCRIPTION FOR WORKSHOP') || matches.length!==1)throw Error(err);
  const line=/^Vane code[ \t]+(WV1-[A-Za-z0-9_-]+)[ \t]*$/i.exec(matches[0]);
  if(!line)throw Error(err);
  return {...decode(line[1]),...veins};
}
export async function readPack(file) {
  if(!file || file.size>32768 || !/\.txt$/i.test(file.name))throw Error('Choose a small Workshop.txt file. Leave the CAD, image and 3MF for the Workshop upload fields.');
  return fromWorkshop(await file.text());
}
function clean(s,limit,label) {
  if(typeof s!=='string'||s.length>limit)throw Error(label+' needs '+limit+' characters or fewer.');
  const v=s.normalize('NFC').trim().replace(/\s+/g,' ');
  if(/[\p{Cc}\p{Cf}<>]/u.test(v))throw Error('Use plain text for '+label.toLowerCase()+'.');
  return v;
}
function plain(v) {return v.replace(/[\\*_~|[\]#\x60]/g,'\\$&');}
export function makeDraft({mode='pack',code='',name='',about='',notes='',credit='',mount=false,pieces=1,veins=false}={}) {
  if(!['pack','hand'].includes(mode)) throw Error('Choose a vane source.');
  const d=mode==='pack'?decode(code):null;
  if(!d&&!mount)throw Error('Check the two-key fitting before describing a hand-drawn vane as compatible.');
  const n=clean(name,52,'Design name')||d?.name;
  if(!n || !/[\p{L}\d]/u.test(n))throw Error('Give the vane a name.');
  const detail=clean(about,220,'Design detail')||(d?d.about+'.':'A hand-drawn tail vane for the WindCraft garden windmill.');
  const testing=clean(notes,240,'Test notes');
  const maker=clean(credit,70,'Credit');
  const title='WindCraft · '+n+' · Tail vane';
  const fallback=n+' fits the two-key WindCraft mount. Reuse the tail keys and print just the vane.';
  let summary=d?d.about+' for the WindCraft windmill. Reuse both tail keys.':fallback;
  if(about.trim())summary=detail.replace(/[.,!?\s]+$/,'')+'. Fits the two-key WindCraft mount.';
  if(summary.length>160)summary=fallback;
  const desc=[plain(detail),'','## Fit and assembly','This vane fits the two-key yoke on the [WindCraft garden windmill]('+windcraft+'). Slide the narrow end into the yoke, line up both slots and refit the keys. Check that the head turns freely.'];
  if(d)desc.push('','## Use this vane in WindCraft','In WindCraft '+(veins?'2.6.0':d.version)+' or later, choose **My design → Mounting and fit → Tail → Community vanes → Paste a vane code**. Enter **'+d.code+'**'+(veins?', turn on **Leaf veins**':'')+' and build. To print a spare, choose **Export plates → Parts → Tail vane only**.');
  else desc.push('','## Use this vane','Use the attached SolidCraft design for this custom outline. A built-in vane code would give you a different shape.');
  desc.push('','## Printing','Start with PETG at 0.20 mm layers. Lay the broad face flat at 100% scale in millimetres. Inspect the first layer and any overhangs in your slicer before printing.');
  if(veins)desc.push('Print the keyed vane with the raised leaf veins facing up. The veins add 0.6 mm above the flat face and print in the same colour.');
  if(!d&&Number.isInteger(pieces)&&pieces>1&&pieces<=5){
    desc.push('Print all '+pieces+' pieces separately. Use the .sc as an alignment guide and bond the details to the matching faces. Keep the two key slots clear.');
  }
  if(testing)desc.push('','**Maker’s test notes** · '+plain(testing));
  desc.push('','## Credits');
  if(maker)desc.push(plain(maker),'');
  desc.push(d?.original?'Original vane by mrgreen for WindCraft.':d?'Made with the WindCraft two-key template by mrgreen.':'Designed for the WindCraft two-key mount by mrgreen.');
  desc.push('','[More WindCraft tail vanes]('+browse+')');
  const tags=standardTags.join(', ');
  if(title.length>80||summary.length>160)throw Error('Shorten the design name or detail.');
  return {name:title,summary,description:desc.join('\n'),tags};
}
