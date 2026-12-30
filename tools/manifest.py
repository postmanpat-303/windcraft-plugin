"""Generate the SolidCraft dialog annotations from the reviewed field catalogue."""
from pathlib import Path
import json
ROOT=Path(__file__).resolve().parents[1]
PACKAGE=ROOT/'windcraft'
STYLES={'sunflower':'Sunflower','spiral':'Spiral','optical':'Ripple','honeycomb':'Honeycomb','web':'Spiderweb','snowflake':'Snowflake','rose':'Rose','toroidal':'Toroidal loop'}
COUNTS=[12,8,16,8,12,6,8,10]
PALETTES={'sunrise':'Harvest','lagoon':'Lagoon','eclipse':'Eclipse','berry':'Berry','peacock':'Peacock','frost':'Frost','orchard':'Orchard','ember':'Ember'}
def eq(key,value):return {'field':key,'eq':value}
def no(cond):return {'not':cond}
def all_of(*args):return {'all':list(args)}
def one(key,values):return {'field':key,'in':values}
def make(images=False):
    fields={}
    def add(key,title,default,choices=None,bounds=None,unit=None,tooltip=None,section=None,fold=False,when=None,art=None,**extra):
        typ={bool:'boolean',str:'string',int:'integer',float:'number'}[type(default)]
        prop={'title':title,'type':typ,'default':default}
        if choices:
            options=[]
            for k,v in choices.items():
                opt={'const':k,'title':v}
                if images and art:opt[art]='tiles/'+k+'.png'
                options.append(opt)
            prop['oneOf']=options
        if bounds:prop.update(minimum=bounds[0],maximum=bounds[1])
        if unit:prop['unit']=unit
        if tooltip:prop['description']=tooltip
        if section:
            prop['x-solidcraft-section']=section
            if fold:prop['x-solidcraft-section-open']=False
        if when:prop['x-solidcraft-visible-when']=when
        prop.update(extra)
        fields[key]=prop
    edit=no(one('mode',['code','shuffle','preset']))
    dimensions=no(eq('mode','code'))
    manual=no(one('mode',['code','preset']))
    twin=no(eq('double',False))
    picture='x-solidcraft-image'
    add('mode','Start with','design',{'design':'My design','preset':'Starter pair','shuffle':'Shuffle by number','code':'Load WC1 code'},section='Windmill')
    pairs={x['id']:x['title'] for x in json.loads((ROOT/'presets.json').read_text(encoding='utf8'))}
    add('preset','Starter pair','sun-garden',pairs,when=eq('mode','preset'),art=picture)
    add('seed','Design number',42,bounds=(1,999999),when=eq('mode','shuffle'),tooltip='Each number makes a repeatable pattern. Build once, then reopen to fine-tune.')
    add('code','Recipe','',when=eq('mode','code'),maxLength=384,tooltip='Paste a code from WindCraft Studio or Build report.')
    add('style','Front pattern','sunflower',STYLES,when=edit,art=picture)
    add('double','Two rotors',True,when=manual)
    add('rear_style','Rear pattern','match',{'match':'Same as front',**STYLES},when=all_of(edit,twin),art=picture)
    add('diameter','Largest rotor',180.,bounds=(120,240),unit='mm',when=dimensions)
    add('bearing','Use 608 bearings',True,when=dimensions,tooltip='One 8 × 22 × 7 mm bearing per rotor on a steel M8 shank. Turn off for a printed axle.')
    add('palette','Colours','sunrise',PALETTES,art='x-solidcraft-swatch',when=edit)
    add('layout','Output','assembly',{'assembly':'Assembled windmill','rotors':'Rotor preview','print':'Print layout','front':'Front rotor only','rear':'Rear rotor only','mount':'Mount parts only','fit':'Bore samples'},section='Build and print',tooltip='Assembly includes purchased parts for reference. Choose Print layout to exclude them.')
    add('hardware','Show bought parts',True,when=no(one('layout',['rotors','print','front','rear','mount','fit'])))
    add('plate','Plate (0 for all)',0,bounds=(0,40),when=one('layout',['mount','print']),tooltip='Choose one numbered plate before exporting a 3MF. Zero lays the plates side by side.')
    add('bed','Bed width',256.,bounds=(120,500),unit='mm',tooltip='Use the smaller dimension of the usable rectangular print area.')
    add('margin','Edge margin',3.,bounds=(0,15),unit='mm',tooltip='Space around the group. Individual pieces have at least 4 mm between footprints.')
    add('ratio','Front scale',85.,bounds=(70,100),unit='%',when=all_of(manual,twin),section='Airflow and pattern',fold=True,tooltip='A smaller front rotor leaves more air for the second rotor. Minimum diameter 120 mm.')
    add('count','Front blades',12,bounds=(5,20),when=edit,**{'x-solidcraft-defaults':[{'when':eq('style',s),'value':n} for s,n in zip(STYLES,COUNTS)]})
    add('rear_count','Rear blades',14,bounds=(5,20),when=all_of(edit,twin),tooltip='A difference of one or two makes a broad travelling pattern. Equal counts can create a pulse.',**{'x-solidcraft-defaults':[{'when':{'any':[eq('rear_style',s),all_of(eq('style',s),eq('rear_style','match'))]},'value':n+2} for s,n in zip(STYLES,COUNTS)]})
    add('pitch','Target pitch',25.,bounds=(10,35),unit='°',when=edit,tooltip='The actual slope is limited by the 14 mm depth and local blade width.')
    add('sweep','Curve',55.,bounds=(0,100),unit='%',when=edit,tooltip='Adjust sweep within the selected pattern.')
    add('thickness','Blade wall',2.,bounds=(1.6,3.2),unit='mm',when=manual,tooltip='Nominal skin thickness. Check the narrowest ribs in your slicer.')
    add('clockwise','Clockwise front',False,when=manual,tooltip='Target direction from the windward side.')
    add('counter','Opposing rotation',True,when=all_of(edit,twin))
    add('phase','Initial offset',12.,bounds=(0,360),unit='°',when=all_of(edit,twin),tooltip='Starting pose in the assembly. It does not lock the two rotors together.')
    add('base','Mount','pole',{'pole':'20 mm pole socket','stake':'Garden stake','clamp':'Post clamp','none':'No mount'},when=dimensions,section='Mounting and fit',fold=True)
    add('tail','Tail vane','leaf',{'leaf':'Leaf','arrow':'Arrow'},when=all_of(dimensions,no(eq('base','none'))))
    add('gap','Rotor gap',10.,bounds=(8,18),unit='mm',when=all_of(manual,twin),tooltip='The front and rear hubs are 14 mm thick. This is the space between them.')
    add('fit','Bore correction',0.,bounds=(-0.15,0.15),unit='mm',when=dimensions,tooltip='Added to diameter, not radius. Nominal printed bore 8.50 mm. 608 pocket 22.15 mm. Try a fit set first.')
    add('wind','Test wind',4.,bounds=(0,20),unit='m/s',section='Wind test',tooltip='Build, then open Build report for estimates of starting torque, bending and clearance.')
    def schema(title,submit,properties):
        return {'type':'object','title':title,'x-solidcraft-submit-label':submit,'x-solidcraft-field-order':'declared','x-solidcraft-sections':'collapsible','additionalProperties':False,'properties':properties}
    design=schema('WindCraft Designer','Build or update',fields)
    report_fields={}
    for k,n in [('status','Screening'),('front','Front'),('rear','Rear'),('gap','Clearance'),('plates','Print plan'),('advice','Review'),('recipe','WC1 code')]:
        report_fields[k]={'type':'string','title':n,'default':'','maxLength':512}
        if k!='recipe':report_fields[k]['x-solidcraft-enabled-when']={'any':[]}
        else:report_fields[k]['description']='Select and copy to load the same design in another document or in WindCraft Studio. Changes here are ignored.'
    report=schema('WindCraft · Build report','Done',report_fields)
    if images:design['x-solidcraft-icon']='windcraft.svg'
    entries=[{'name':name,'effect':effect,'dialog_hook':True,'input_schema':sc,'slots':[{'kind':'ribbon','name':'Model','label':label}]} for name,label,effect,sc in [('design','WindCraft','edit',design),('report','Build report','read',report)]]
    return {'id':'windcraft','name':'WindCraft','version':'1.0.0','min_host_version':'0.76.0',
    'description':'Design, test and print single or twin garden windmills. Eight patterns, interchangeable rotors, 608 or printed hubs and a self-aligning tail.',
    'capabilities':['commands@0.2','dialog@0.1','storage@0.1'],
    'runtime':{'module':'windcraft.wasm','data_format':1,
    'commands':['storage.get','storage.set','document.inspect','timeline.add','timeline.delete','view.fit'],
    'entries':entries,'limits':{'fuel':1200000000,'memory_mib':32,'host_calls':80,'deadline_ms':5000}}}
if __name__=='__main__':
    import sys
    (PACKAGE/'plugin.json').write_text(json.dumps(make('--images' in sys.argv),indent=2,ensure_ascii=False)+'\n',encoding='utf8')
