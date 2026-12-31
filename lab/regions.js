import atlas from './wind-averages.json' with {type:'json'};
import {compareBlades,rankBlades} from './blade-advice.js';
import {maxWind} from './wind.js';

const $=id=>document.getElementById(id);
const months=['Year','January','February','March','April','May','June',
  'July','August','September','October','November','December'];
const label=(tag,text,cls='')=>{
  const el=document.createElement(tag);el.textContent=text;el.className=cls;return el;
};
const norm=text=>String(text).normalize('NFD').replace(/\p{M}/gu,'').toLowerCase()
  .replace(/ø/g,'o').replace(/ł/g,'l').replace(/ß/g,'ss').replace(/[^a-z0-9\p{L}]+/gu,' ').trim();
const aliases={USA:'us united states of america',GBR:'uk united kingdom great britain',
  IRL:'ie eire republic of ireland',AUS:'au',CAN:'ca',NZL:'nz',NLD:'holland',DEU:'de deutschland',
  ESP:'es espana',FRA:'fr',ARE:'uae',ZAF:'za south africa',KOR:'south korea',CZE:'czech republic',
  TUR:'turkey turkiye',IND:'india',PRT:'portugal',CHE:'switzerland suisse schweiz'};
const issues={bed:'Check bed fit',clearance:'Check clearance',stiffness:'Check stiffness',
  drive:'Check drive',unavailable:'No estimate'};
const value=n=>n==null?'—':Number(n.toFixed(2))+' mm';
const fitted=(candidate,s)=>Object.entries(candidate.patch).every(([key,v])=>s[key]===v);
const eligible=candidate=>candidate.starts&&!candidate.concern;
const rearText=c=>c.inflow==null?'':' · Rear inflow '+Math.round(c.inflow*100)+'%';
const countries=atlas.countries;
const shortlist=['IRL','GBR','USA','CAN','AUS','NZL','DEU','NLD','IND','ZAF','BRA','JPN'];
const countryMap=new Map(countries.map(c=>[c.code,c]));
function entries(){
  const all=[];
  for(const country of countries){
    const words=norm(country.name+' '+country.code+' '+(aliases[country.code]||''));
    for(const place of [country,...country.regions]){
      const key=norm(place.name);
      all.push({country,place,key,words:place===country?words:key+' '+words});
    }
  }
  return all;
}
function findPlaces(index,query){
  const q=norm(query);
  if(!q)return shortlist.flatMap(code=>{
    const c=countryMap.get(code);
    return c?[{country:c,place:c}]:[];
  });
  const parts=q.split(' ');
  const scored=[];
  for(const row of index){
    if(!parts.every(part=>row.words.includes(part)))continue;
    const score=row.key===q?0:row.place===row.country&&row.words.split(' ').includes(q)?1:
      row.key.startsWith(q)?2:row.key.includes(q)?3:row.place===row.country?4:5;
    scored.push({row,score});
  }
  return scored.sort((a,b)=>a.score-b.score).slice(0,40).map(x=>x.row);
}

export function regionalWind({state,current,build,format,modal,close,selectWind,selectBlades}){
  let country=null,place=null,month=0,index,displayUnit;
  let previous='',serial=0,pending,ranked=[];
  const placeName=()=>place===country?country.name:place.name+', '+country.name;
  const speed=()=>place.wind[month];
  const periodName=()=>month?months[month]:'Annual';
  const expose=(name,visible)=>{$(name).hidden=!visible;};
  const text=(name,t)=>{$(name).textContent=t;};
  const icon=c=>{
    const e=document.createElement('img');e.alt='';
    e.src=document.querySelector('#patterns [data-style="'+c.id+'"] img').src;
    return e;
  };
  text('period',atlas.period);

  function choose(c,area){
    close();
    country=c;place=area;month=0;
    showLocation();
    setMean();
    if(!$('windRegionLabel').hidden)$('windRegion').focus({preventScroll:true});
  }
  function picker(){
    if(!current())return;
    index??=entries();
    modal('Wind by region',
      '<label for="windSearch">Find a country or region</label>'+
      '<input type="search" id="windSearch" autocomplete="off" placeholder="Try Dublin, Texas or New Zealand" maxlength="100">'+
      '<select id="windCountry" aria-label="All countries and territories"></select>'+
      '<p id="placeCount" role="status"></p><div id="placeMatches"></div>'+
      '<p class="windHelp">Pick a place to try its annual average. You can then change the month and compare blades. You decide whether to apply a suggestion.</p>'+
      '<p class="windHelp">NASA POWER · '+atlas.period+' · 10 m above ground. These are historical averages.</p>');
    const select=$('windCountry');
    select.add(new Option('All countries and territories ('+countries.length+')',''));
    for(const c of countries)select.add(new Option(c.name+' · '+format(c.wind[0]),c.code));
    select.onchange=()=>{const c=countryMap.get(select.value);if(c)choose(c,c);};
    const search=$('windSearch');
    const render=()=>{
      const results=findPlaces(index,search.value);
      text('placeCount',!results.length?'No matches. Try a country or a shorter name.':
        !search.value.trim()?'Annual averages':results.length===40?'Top 40 matches · annual averages':'Matching annual averages');
      $('placeMatches').replaceChildren(...results.map(({country:c,place:area})=>{
        const b=label('button',''),name=label('span',area.name);
        name.append(label('small',c===area?(c.regions.length?c.regions.length+' regional choices':'Country or territory'):c.name));
        b.append(name,label('b',format(area.wind[0])));b.onclick=()=>choose(c,area);return b;
      }));
      $('placeMatches').scrollTop=0;
    };
    search.oninput=render;render();
    search.onkeydown=e=>{
      if(e.isComposing)return;
      if(e.key==='ArrowDown'){$('placeMatches').firstElementChild?.focus();e.preventDefault();}
      if(e.key==='Enter'){$('placeMatches').firstElementChild?.click();e.preventDefault();}
    };
    if(!matchMedia('(pointer:coarse)').matches)search.focus();
  }
  function showLocation(){
    displayUnit=state().unit;
    text('regionTitle',placeName());
    expose('windPlace',true);
    expose('windRegionLabel',country.regions.length>0);
    const select=$('windRegion');
    select.replaceChildren(...[country,...country.regions].map((r,i)=>
      new Option((i?r.name:'Whole area')+' · '+format(r.wind[0]),String(i),false,r===place)));
    select.onchange=()=>{
      place=select.selectedIndex===0?country:country.regions[select.selectedIndex-1];
      showMonths();setMean();
    };
    showMonths();
  }
  function showMonths(){
    const select=$('windMonth');
    select.replaceChildren(...place.wind.map((ms,i)=>new Option((i?months[i]:'Annual')+' · '+format(ms),String(i))));
    const high=Math.max(1,...place.wind.slice(1));
    $('monthBars').replaceChildren(...place.wind.slice(1).map((ms,i)=>{
      const b=label('button','');
      b.title=months[i+1]+' · '+format(ms);
      b.setAttribute('aria-label',b.title);
      const bar=label('i','');bar.style.setProperty('--height',Math.max(3,Math.round(31*ms/high))+'px');
      b.append(bar,months[i+1][0]);
      b.onclick=()=>{month=i+1;setMean();};return b;
    }));
    select.onchange=()=>{month=select.selectedIndex;setMean();};
    markMonth();
  }
  function markMonth(){
    text('regionTitle',placeName());
    $('windMonth').value=String(month);
    Array.from($('monthBars').children).forEach((el,i)=>el.setAttribute('aria-pressed',String(i+1===month)));
    text('regionPrompt',periodName()+' · '+format(speed())+' · Change place');
  }
  function setMean(){
    markMonth();
    if(Number.isFinite(speed())&&speed()>=0&&speed()<=maxWind)selectWind(speed());
    refresh();
  }
  function reset(focus=true){
    country=place=null;previous='';ranked=[];serial++;clearTimeout(pending);
    expose('windPlace',false);
    text('regionTitle','Wind by region');
    text('regionPrompt','Find average winds and compare blades');
    if(focus)$('chooseWind').focus({preventScroll:true});
  }
  function status(c){
    return issues[c.concern]||(!c.starts?'May stall':c.sensitive?'Sensitive start':'May start');
  }
  function install(c){
    // Clicking Try can blur a numeric input before the pending animation frame.
    // Commit that change first. A fresh comparison invalidates the old row.
    if(!current()||!eligible(c)||!ranked.includes(c))return;
    if($('modal').open)close();
    selectBlades(c.patch,c.name);
  }
  function renderAdvice(){
    if(!place||!ranked.length)return;
    const {settings:s,report}=state(),c=ranked[0];
    const manual=Math.abs(s.wind-speed())>1e-8;
    const labelSpeed=(manual?'Manual wind':'Blade check')+' · '+format(s.wind);
    const advice=$('regionAdvice');
    const title=label('div','','recTitle'),cols=label('div','');
    cols.append(label('small',labelSpeed),label('strong',c.concern?'Review the design':!c.starts?'Light wind':fitted(c,s)?c.name:'Suggested · '+c.name));
    if(!c.concern)title.append(icon(c));
    title.append(cols);advice.replaceChildren(title);
    if(c.concern){
      const messages={
        bed:'Check the bed dimensions or reduce the rotor diameter.',
        stiffness:'A thicker skin or smaller diameter may reduce bending.',
        drive:'Check the blade direction, hub and friction.',
        unavailable:'Check the design settings before trying again.',
        clearance:'Try a smaller diameter or thicker skin, then check the gaps.'
      };
      advice.append(label('p','No clear choice. '+messages[c.concern],'warn'));
      if(c.concern==='clearance')advice.append(label('p','The '+c.name+' layout has '+value(c.margin)+' estimated clearance. '+
        (c.margin<=0?'The parts could touch.':'That leaves little room for wobble. Studio flags 2 mm or less.')));
    }else{
      const threshold=c.start==null?'unresolved':format(c.start,2);
      if(!c.starts)advice.append(label('p','This breeze may be too light for '+(s.double?'both rotors':'the rotor')+
        ' to start. Try '+c.name+' above '+threshold+'. Check that the hub spins freely.','warn'));
      else{
        const start=s.double?'Both rotors may start':'The rotor may start';
        advice.append(label('p',start+' above '+threshold+'. '+(c.sensitive?'Extra friction could prevent a start.':'This wind also clears the higher friction test.')));
        const current=Math.max(report.front.tip_mm,report.rear?.tip_mm??0);
        const bend=value(current)===value(c.tip)?'The tips could bend up to '+value(c.tip)+'.':
          'Tip bend could '+(c.tip<current?'fall':'rise')+' from '+value(current)+' to '+value(c.tip)+'.';
        advice.append(label('p',bend+(c.inflow==null?'':' About '+Math.round(c.inflow*100)+'% of the wind reaches the rear rotor.')));
        if(!fitted(c,s)){
          const currentGap=Math.min(s.double?report.clearance_margin_mm:Infinity,s.base==='none'?Infinity:report.stock_mount_margin_mm);
          if(currentGap<=2)advice.append(label('p','Minimum gap would rise from '+value(currentGap)+' to '+value(c.margin)+'.'));
          else if(!report.front.starts||s.double&&!report.rear?.starts)advice.append(label('p','Your current layout may stall at this wind.'));
        }
      }
    }
    const match=fitted(c,s);
    expose('tryBlades',eligible(c)&&!match);
    if(eligible(c)){
      const counts=s.double?c.patch.count+' + '+c.patch.rear_count:c.patch.count;
      if(match)advice.append(label('p','Already selected · '+counts+' blades.'));
      else{
        text('tryBlades','Try '+c.name+' · '+counts);
        $('tryBlades').onclick=()=>install(c);
      }
    }
    expose('compareBlades',true);
  }
  function reportList(){
    if(!current()||!ranked.length)return;
    const {settings:s}=state();
    modal('Compare blades','<p id="chosenWind"></p><div id="bladeList"></div>'+
      '<p class="windHelp">Start is the wind needed by the harder rotor to start. Flex is the largest estimated tip movement. Gap is the smallest available rotor or mount clearance. Rear inflow is the fraction of wind that reaches the rear.</p>'+
      '<p class="windHelp">The comparison checks fit, clearance and stiffness first. It favours easier starts in light wind, then less flex and better rear airflow. These are estimates for testing, not outdoor wind ratings.</p>'+
      '<p class="windHelp">Choose <b>Try</b> to change the pattern, blade count and curve. The diameter, fin angle, thickness, axle, mount, colours and tail stay the same. Use Undo to go back.</p>');
    text('chosenWind',placeName()+' · '+(Math.abs(s.wind-speed())<1e-8?periodName()+' average':'Manual speed')+
      ' · '+format(s.wind)+' · '+s.diameter+' mm');
    for(const c of ranked){
      const row=label('article',''),detail=label('div','');
      if(eligible(c))row.className='viable';
      const count=s.double?c.patch.count+' + '+c.patch.rear_count:c.patch.count;
      detail.append(label('h3',c.name+' · '+count),label('span','Start '+format(c.start,2)+' · Flex '+value(c.tip)),
        label('small',(c.margin==null?'':'Gap '+value(c.margin)+' · ')+status(c)+rearText(c)));
      row.append(icon(c),detail);
      if(fitted(c,s))row.append(label('span','Selected'));
      else if(eligible(c)){
        const b=label('button','Try','primary');b.setAttribute('aria-label','Try '+c.name);
        b.onclick=()=>install(c);row.append(b);
      }else row.append(label('span',c.concern?'Check design':'Below start'));
      $('bladeList').append(row);
    }
  }
  function refresh(){
    if(!place)return;
    const {settings:s,unit}=state();
    if(displayUnit!==unit)showLocation();
    const outside=speed()>maxWind;
    expose('useRegional',outside||Math.abs(s.wind-speed())>1e-8);
    $('useRegional').disabled=outside;
    text('useRegional',outside?'Mean above slider range':'Use '+format(speed())+' average');
    const key=JSON.stringify(s);
    if(previous===key){renderAdvice();return;}
    previous=key;ranked=[];clearTimeout(pending);
    expose('tryBlades',false);expose('compareBlades',false);
    text('regionAdvice','Checking nine blade patterns…');
    const token=++serial,list=[],steps=compareBlades(s,build);
    // Pause on a drag and build one report per task. Never apply a stale result.
    function advance(){
      if(serial!==token)return;
      try{
        const {value,done}=steps.next();
        if(!done){list.push(value);pending=setTimeout(advance,0);return;}
        ranked=rankBlades(list,s);renderAdvice();
      }catch{
        previous='';
        text('regionAdvice','Could not compare these settings. Change the wind or check your design.');
      }
    }
    pending=setTimeout(advance,100);
  }
  $('chooseWind').onclick=picker;
  $('compareBlades').onclick=reportList;
  $('clearWind').onclick=()=>reset();
  $('useRegional').onclick=setMean;
  $('windSource').onclick=()=>modal('About regional winds',
    '<p><b>'+atlas.period+' · 10 m above ground</b></p>'+
    '<p>WindCraft uses monthly and annual mean wind speeds from NASA POWER’s MERRA-2 grid. It weights each cell by the area inside the boundary. All data is in this file. Your location is never requested.</p>'+
    '<p>The grid is about 0.5° by 0.625°. Small islands, coasts and neighbouring districts can share a grid cell. Buildings, trees, local terrain and mounting height can change the wind at your rotor.</p>'+
    '<p>A monthly average is an example speed to try. It cannot tell you how often the windmill will turn, its RPM or its response to a gust. Adjust the slider to compare the wind at your site.</p>'+
    '<p class="windHelp">Area averages derived from <a href="https://power.larc.nasa.gov/docs/methodology/data/sources_meteorology/" target="_blank" rel="noopener noreferrer">NASA POWER / MERRA-2</a> (<a href="https://creativecommons.org/licenses/by/4.0/" target="_blank" rel="noopener noreferrer">CC BY 4.0</a>). Boundaries by <a href="https://www.naturalearthdata.com/" target="_blank" rel="noopener noreferrer">Natural Earth</a>.</p>');
  return {refresh,reset};
}
