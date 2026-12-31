"""Build the Air-only desktop designer with Snapmaker U1 project export."""
from pathlib import Path
from copy import deepcopy
import argparse, hashlib, json, os, shutil, subprocess, zipfile
from manifest import ROOT, PACKAGE, make, eq, no, all_of, STYLES

WORK=ROOT/'work'
TARGET=WORK/'u1-release'/'windcraft'
ART=WORK/'air-art'
VERSION='2.7.0'
VANE_READS=['model.mesh','timeline.inspect']
SLICERS=json.loads((ROOT/'src/u1/slicers.json').read_text(encoding='utf-8'))
OUT=ROOT/'dist'/f'WindCraft-{VERSION}.zip'
SAVE_AS=ROOT/'dist'/f'WindCraft-Save-As-{VERSION}.zip'
AS_TARGET=WORK/'u1-release'/'windcraft-save-as'
IMAGE='x-solidcraft-image'
VISIBLE='x-solidcraft-visible-when'
DEFAULTS='x-solidcraft-defaults'
AIR_PRESETS=json.loads((ROOT/'air-presets.json').read_text(encoding='utf-8'))
COMMUNITY=[('smiley','Acid Smiley'),('shamrock','Shamrock'),('fart','Fart Tail')]

def information(title):
    return {'type':'string','title':title,'default':'','maxLength':768,
            'x-solidcraft-enabled-when':{'any':[]}}

def slicer_fields():
    fields={'slicer':dict(type='string',title='Slicer',default='u1',
            description='Choose the slicer you will use. Snapmaker U1 opens as a project. Other slicers receive a separate 3MF model for each plate.',
            oneOf=[dict(const=p['id'],title=p['label']) for p in SLICERS])}
    custom=[]
    for profile in SLICERS[1:]:
        target=profile['id']
        key='bed_'+target
        sizes=profile['beds']
        fields[key]=dict(type='string',title='Bed size' if target in ('orca','generic') else 'Printer',
            default=sizes[0][0],description='Choose the bed to lay out your parts. Select your actual printer, nozzle and material in the slicer.',
            oneOf=[dict(const=b[0],title=b[1]) for b in sizes]+[dict(const='custom',title='Custom size…')])
        fields[key][VISIBLE]=eq('slicer',target)
        custom.append(all_of(eq('slicer',target),eq(key,'custom')))
    for axis,label in [('x','Bed width'),('y','Bed depth')]:
        fields['size_'+axis]=dict(type='number',title=label,unit='mm',default=220.,minimum=120.,maximum=500.,
            description='Usable rectangular print area in mm. WindCraft leaves 5 mm at each edge.')
        fields['size_'+axis][VISIBLE]={'any':custom}
    return fields

def save_entry(choose=False):
    native=eq('slicer','u1')
    rotors={'field':'scope','in':['all','rotors','front','rear']}
    fields={
      **slicer_fields(),
      'current':information('Windmill'),
      'save_to':dict(type='string',title='Save to',default='approved',
           oneOf=[dict(const='approved',title='Approved folder'),dict(const='subfolder',title='Subfolder')],
           description='Use the plates folder chosen during installation or a subfolder inside it.'),
      'subfolder':{'type':'string','title':'Subfolder','maxLength':160,VISIBLE:eq('save_to','subfolder'),
           'description':'Type a name such as Garden or Garden/Blue. WindCraft will create missing subfolders.'},
      'destination':dict(type='string',title='Quick save',format='directory',maxLength=760,
           description='Browse only inside your approved plates folder. If SolidCraft denies a path, browse back to that folder or cancel and reopen Export plates.'),
      # SolidCraft drops live hints if a directory is outside the grant. Keep
      # the one-off route readable even with just the declared fields.
      'other_folders':{**information('Other folders'),'default':'File → Export',
           'description':'Cancel and choose File → Export → Additional Formats → WindCraft plates. The optional Save As companion lets you pick a folder or ZIP.'},
      'scope':dict(type='string',title='Parts',default='all',oneOf=[
          dict(const=key,title=label) for key,label in [
            ('all','Complete kit'),('rotors','Rotors only'),('front','Front rotor'),
            ('rear','Rear rotor'),('mount','Mount and fittings'),('vane','Tail vane only'),
            ('share','Share to community'),('axle','Printed axle and key'),('fit','Fit samples only')]]),
      'add_veins':{'type':'boolean','title':'Leaf veins','default':False,
                'description':'Raise a 0.6 mm pattern on the front of a hand-drawn vane. Leaves the open design unchanged.'},
      'fits':{'type':'boolean','title':'Include fit samples','default':True,VISIBLE:eq('scope','all')},
      'spares':{'type':'boolean','title':'Include spare keys','default':True,VISIBLE:{'field':'scope','in':['all','mount','axle']}},
      'brim':{'type':'boolean','title':'2 mm rotor brims','default':False,
              'description':'Optional. Try a 2 mm outer brim if the petal tips lift.',
              VISIBLE:all_of(native,rotors)},
      'reserve':{'type':'boolean','title':'Allow space for 2 mm rotor brims','default':False,
              'description':'Leaves room around the rotor only. Set a brim in the slicer if the petal tips lift.',
              VISIBLE:all_of(no(native),rotors)},
      'stabilize':{'type':'boolean','title':'4–6 mm fitting brims','default':True,
              'description':'Adds grip to tall or narrow parts such as the mast and yoke. Turn off to omit fitting brims.',
              VISIBLE:all_of(native,{'field':'scope','in':['all','mount']})},
      'notes':{'type':'boolean','title':'Save workshop list','default':True,VISIBLE:no(eq('scope','share')),
                   'description':'Write a matching text file with hardware quantities, pole dimensions, plate names and assembly order.'},
      'name':dict(type='string',title='Project name',default='',maxLength=56,
                  description='Optional. Leave blank for the current model name. Each export is numbered.'),
      'summary':information('Print plan'),
    }
    # Sharing creates a standalone model with no machine-specific settings.
    for key in slicer_fields():
        field=fields[key]
        show=no(eq('scope','share'))
        field[VISIBLE]=all_of(show,field[VISIBLE]) if VISIBLE in field else show
    fields={'scope':fields.pop('scope'),**fields}
    schema={'type':'object','title':'WindCraft · Export plates','x-solidcraft-icon':'windcraft.svg',
            'x-solidcraft-submit-label':'Save plates','x-solidcraft-field-order':'declared',
            'x-solidcraft-preview':False,'additionalProperties':False,'properties':fields}
    if choose:
        fields.pop('save_to')
        fields.pop('subfolder')
        fields.pop('destination')
        fields.pop('other_folders')
        summary=fields.pop('summary')
        fields['vane_inks']=dict(type='string',title='Vane colours',default='gold',
            oneOf=[dict(const=k,title=t) for k,t in [('gold','Gold and red'),('mint','Mint and blue'),('white','Cream and ink'),('custom','Custom colours')]],
            description='Save As cannot read paint. Pick the base and detail colours here, or use Model → Export plates to copy body colours.')
        for key,title,hue in [('vane_hex','Vane colour','#FFCF00'),('detail_hex','Details','#EA4335')]:
            fields[key]={'type':'string','title':title,'default':hue,'maxLength':7,'description':'Six hexadecimal digits, e.g. #FFCF00.',VISIBLE:eq('vane_inks','custom')}
        fields['summary']=summary
        fields['name']['description']='Optional. Choose a different name to keep both copies in the same folder.'
        schema.pop('x-solidcraft-submit-label')
        schema.pop('x-solidcraft-preview')
        schema['title']='WindCraft · Export plates as'
        return dict(name='plates',kind='exporter',effect='read',extensions=['wcplates'],output='files',
             label='WindCraft plates',dialog_hook=True,input_schema=schema,
             host_ui=False,slots=[])
    return dict(name='plates',effect='edit',dialog_hook=True,input_schema=schema,
                slots=[dict(kind='ribbon',name='Model',label='Export plates')])

def share_entry():
    # Use the same write grant, numbering and file checks as Export plates.
    entry=save_entry()
    entry['name']='share'
    entry['slots'][0]['label']='Share to community'
    schema=entry['input_schema']
    schema['title']='WindCraft · Share to community'
    schema['x-solidcraft-icon']='share.svg'
    schema['x-solidcraft-submit-label']='Prepare files'
    f=schema['properties']
    f['current']['title']='Tail vane'
    f['summary']['title']='Workshop'
    f['name'].update(title='Vane name',description='Optional. Include only details you intend to share.')
    f['other_folders']['description']='For another folder use File → Export → Additional Formats → WindCraft plates → Share to community.'
    f['review']={**information('Autofill'),'default':'Optional extension',
                 'description':'Open Workshop.txt for the browser extension. It fills the name, summary, formatted description and tags. Review the draft, add files and publish yourself. Nothing is uploaded here.'}
    schema['properties']={k:f[k] for k in ('current','name','add_veins','save_to','subfolder','destination','other_folders','summary','review')}
    return entry

def save_as_manifest():
    return dict(id='windcraft-save-as',name='WindCraft file export',version=VERSION,min_host_version='0.78.0',
        description='File → Export. Save WindCraft plates or a Workshop vane pack to a folder or ZIP.',
        capabilities=['formats@0.2','dialog@0.1'],
        runtime=dict(module='windcraft.wasm',commands=['document.inspect',*VANE_READS],
                     limits=dict(fuel=10_000_000_000,memory_mib=64,host_calls=24,deadline_ms=5000),
                     entries=[save_entry(True)]))

def folder_entry():
    return dict(name='folder',effect='edit',host_ui=False,slots=[],
        input_schema={'type':'object','title':'WindCraft folder','x-solidcraft-preview':False,
        'additionalProperties':False,'properties':{'root':{
            'title':'Approved folder','type':'string','maxLength':760,
            'description':'Record the folder already approved for plates. This setting never grants write access.'}}})

def manifest():
    m=make(True)
    m.update(version=VERSION,min_host_version='0.78.0',updates={'github':'postmanpat-303/windcraft-plugin'},
             description='Design support-free windmills. Pick a community tail vane or create your own. Export printable plates or share an editable vane on Workshop.')
    m['capabilities'].append('user-storage@0.1')
    air,report=m['runtime']['entries']
    m['runtime']['entries']=[air,save_entry(),share_entry(),report,folder_entry()]
    m['runtime']['commands'].append('document.metadata.set')
    m['runtime']['commands'].extend([*VANE_READS,'model.body_features','appearance.list'])
    m['runtime']['permissions']={'files':[dict(name='plates',write=True)]}
    m['runtime']['limits'].update(fuel=10_000_000_000,memory_mib=64)
    for entry,label in [(air,'WindCraft'),(report,'WindCraft report')]:
        entry['slots'][0]['label']=label
    air['name']='air'
    air['input_schema']['title']='WindCraft'
    report['input_schema']['properties']['recipe']['title']='Design code'
    details=report['input_schema']['properties']
    details.update(drive=information('Axle hardware'),mounting=information('Mount hardware'),
                   fitting=information('Workshop'))
    details['vane_code']=dict(type='string',title='Vane code',default='',maxLength=48,
        description='Copy just the vane to use it with another windmill. Changes here are ignored.')
    details['recipe']=details.pop('recipe')
    fields=air['input_schema']['properties']
    fields['bearing'].update(default=False,description='Off uses a printed 8 mm axle with plain hubs. Turn on for 608 bearings and choose a steel or printed shaft.')
    fields['gap'].update(default=12.)
    fields['base']['oneOf'][0]['title']='Round pole socket'
    pole={'type':'number','title':'Pole outside diameter','default':20.,'minimum':12.,'maximum':32.,'unit':'mm',
          'description':'Measure the pole across its outside. Enter 12 to 32 mm, including 19.05 or 25.4. The socket adds 0.6 mm clearance.',
          VISIBLE:all_of(no(eq('mode','code')),eq('base','pole'))}
    ordered={}
    for k,v in fields.items():
        if k=='palette':
            ordered['studio_colours']={'type':'boolean','title':'Use Studio colours','default':True,
                VISIBLE:v[VISIBLE],
                'description':'Keep the exact front and rear colours from your recipe. Turn off to choose a named palette.'}
        ordered[k]=v
        if k=='bearing':
            ordered['keyed']={'type':'boolean','title':'Print 608 axle','default':False,
                'description':'Trial for light airflow. Keep the 608 bearings and replace the bolt, washer and nut with a 7.90 mm shaft and key.',
                VISIBLE:all_of(no(eq('mode','code')),eq('bearing',True),no(eq('base','none')))}
        if k=='base':ordered['pole_mm']=pole
        if k=='tail':
            v.update(title='Tail',description='Swap the vane without changing the mount or the two tail keys.')
            v['oneOf'].extend([dict(const='community',title='Community vanes'),dict(const='custom',title='Create your own')])
            ordered['leaf_veins']={'type':'boolean','title':'Leaf veins','default':True,VISIBLE:v[VISIBLE],
                'description':'A low centre ridge on Leaf or Arrow, or 0.6 mm raised veins on a custom or community vane. The back stays flat.'}
            gallery=all_of(v[VISIBLE],eq('tail','community'))
            custom=all_of(v[VISIBLE],eq('tail','custom'))
            def shapes(label,items,visible):
                return {'type':'string','title':label,'default':items[0][0],VISIBLE:visible,
                        'oneOf':[{'const':key,'title':title,IMAGE:'tiles/vane-'+key+'.png'} for key,title in items]}
            ordered['community_vane']=shapes('Community design', [*COMMUNITY,('code','Paste a vane code')],gallery)
            ordered['vane_code']={'type':'string','title':'Vane code','default':'','maxLength':48,
                'description':'Paste the WV1 code from a Workshop listing. Only the tail changes.',
                VISIBLE:all_of(gallery,eq('community_vane','code'))}
            ordered['vane_shape']=shapes('Template',
                [('round','Round badge'),('shield','Shield'),('pennant','Pennant')],custom)
            ordered['vane_text']={'type':'string','title':'Cutout text','default':'','maxLength':4,VISIBLE:custom,
                'description':'Up to four letters A–Z, digits or spaces. Leave blank for a plain template.'}
            ordered['vane_colour']={'type':'string','title':'Vane colour','default':'gold',VISIBLE:custom,
                'oneOf':[dict(const=key,title=label) for key,label in [('gold','Sunflower yellow'),('green','Shamrock green'),
                    ('blue','Lagoon blue'),('coral','Coral'),('ivory','Ivory'),('ink','Midnight blue')]]}
    fields=air['input_schema']['properties']=ordered
    fields['mode']['oneOf'][-1]['title']='Load recipe'
    fields['code']['description']='Paste the entire Studio code to load a WC2 design with its colours. WC1 converts to a 1 mm skin and 52° fin.'
    fields['thickness'].update(title='Petal skin',default=1.,minimum=.8,maximum=1.4,
        description='Base skin in mm. At 0.20 mm, 1 mm gives five flat layers. Roots are reinforced.')
    fields['pitch'].update(title='Fin angle',default=52.,minimum=50.,maximum=62.,
        description='Angle above the bed. The raised edge catches the wind while its base prints flat.')
    for key in ['thickness','pitch']:
        fields[key][VISIBLE]=no(eq('mode','code'))
    fields['layout']['description']='Build your design, then choose Export plates and select your slicer. Assembly includes reference hardware.'
    fields['layout']['oneOf'][-1]['title']='Fit samples first'
    fields['bed'].update(default=270.,description='Usable print width. The Snapmaker U1 has a 270 mm square bed.')
    fields['margin'].update(default=8.)
    fields['wind']['description']='Open WindCraft report after building for estimates of starting torque, bending and clearance.'
    for k in ['style','rear_style']:
        fields[k]['oneOf'].append(dict(const='fan',title='Swept fan'))
        for choice in fields[k]['oneOf']:
            name=choice['const']
            if name=='match':name='sunflower'
            if name=='toroidal':choice['title']='Open loop'
            choice[IMAGE]=f'tiles/air-{name}.png'
    fields['count'][DEFAULTS].append({'when':eq('style','fan'),'value':9})
    fields['rear_count'][DEFAULTS].append({'when':{'any':[eq('rear_style','fan'),all_of(eq('style','fan'),eq('rear_style','match'))]},'value':11})
    fields['preset']['oneOf'].extend(dict(const=x['id'],title=x['title']) for x in AIR_PRESETS)
    for choice in fields['preset']['oneOf']:
        choice[IMAGE]='tiles/air-'+choice['const']+'.png'
    return m

def cases(folder, m):
    folder.mkdir(parents=True,exist_ok=True)
    def case(name,params,n=None,reply=None,fail=None):
        expect={'error':'invalid_input','message':fail} if fail else {
            'model':{'body_count':n},'reply':{'result':{'settings':{'construction':'air'},**(reply or {})}}}
        obj=dict(entry='air',params=params,expect=expect)
        (folder/f'air-{name}.json').write_text(json.dumps(obj,indent=2)+'\n',encoding='utf-8')
    code='WC2/sunflower/match/11/180/85/12/14/52/55/1/12/10/0/pole/leaf/sunrise'
    plain=code.replace('/11/180','/9/180').replace('/12/10/0/','/12/12/0/')
    keyed=code.replace('/11/180','/27/180')
    case('default',{},15,{'code':plain,'settings':{'construction':'air','bearing':False,'keyed':False,'gap':12.}})
    case('print',{'layout':'print'},14)
    for id,_ in COMMUNITY:
        token='WV1-'+id.upper()
        case('gallery-'+id,{'tail':'community','community_vane':id},15,
             {'code':plain.replace('/leaf/','/'+token+'/'),'vane_code':token})
    for id in ['round','shield','pennant']:
        case('custom-'+id,{'tail':'custom','vane_shape':id,'vane_text':'Go7','vane_colour':'blue'},15,
             {'code':plain.replace('/leaf/','/WV1-'+id.upper()+'-BLUE-GO7/')})
    case('custom-blank',{'tail':'custom','vane_shape':'shield'},15,{'code':plain.replace('/leaf/','/WV1-SHIELD-GOLD/')})
    case('shared',{'tail':'community','community_vane':'code','vane_code':'wv1-pennant-coral-hi'},15,
         {'code':plain.replace('/leaf/','/WV1-PENNANT-CORAL-HI/')})
    fart=plain.replace('/leaf/','/WV1-FART/')
    restored={'code':fart,'vane_code':'WV1-FART','settings':{'construction':'air','tail':'community','community_vane':'fart'}}
    case('fart-shared',{'tail':'community','community_vane':'code','vane_code':'wv1-fart'},15,restored)
    case('fart-recipe',{'mode':'code','code':fart},15,restored)
    case('bad-vane',{'tail':'community','community_vane':'code','vane_code':'WV1-X'},fail='Paste a vane code')
    case('bad-text',{'tail':'custom','vane_text':'A/B'},fail='four letters')
    case('shamrock-recipe',{'mode':'code','code':plain.replace('/leaf/','/WV1-SHAMROCK/')},15,{'code':plain.replace('/leaf/','/WV1-SHAMROCK/')})
    case('preset-vane',{'mode':'preset','preset':'sun-garden','tail':'custom','vane_shape':'shield','vane_text':'Hi'},15,
         {'settings':{'construction':'air','tail':'custom','vane_shape':'shield','vane_text':'HI'}})
    case('steel',{'bearing':True,'gap':10.},18,{'code':code})
    case('keyed',{'bearing':True,'keyed':True,'gap':10.},17,{'code':keyed})
    case('keyed-recipe',{'mode':'code','code':keyed},17,{'code':keyed})
    case('keyed-print',{'layout':'print','bearing':True,'keyed':True},14)
    case('keyed-no-bearing',{'bearing':False,'keyed':True},15,{'code':plain})
    case('keyed-no-frame',{'base':'none','bearing':True,'keyed':True},2,{'settings':{'construction':'air','bearing':True,'keyed':False}})
    case('keyed-single',{'double':False,'bearing':True,'keyed':True},14)
    case('keyed-starter',{'mode':'preset','preset':'sun-garden','bearing':True,'keyed':True},17,{'settings':{'construction':'air','bearing':True,'keyed':True}})
    case('keyed-invalid',{'mode':'code','code':plain.replace('/9/180','/25/180')},fail='complete')
    case('fit',{'layout':'fit'},3)
    case('old-recipe',{'mode':'code','code':code.replace('WC2','WC1').replace('/52/55/1/','/25/55/2/')},18,{'code':code})
    case('new-recipe',{'mode':'code','code':code},18,{'code':code})
    rgb=plain.replace('/sunrise','/eclipse~39DAD3~7322B6')
    colours={'palette':'eclipse','rotor_colours':['#39DAD3','#7322B6']}
    case('studio-colours',{'mode':'code','code':rgb},15,{'code':rgb,'settings':colours})
    pair=keyed.replace('/leaf/sunrise','/WV1-SHAMROCK/eclipse~39DAD3~7322B6/25.4')
    case('studio-keyed',{'mode':'code','code':pair},17,{'code':pair,'settings':{**colours,'pole_mm':25.4,'keyed':True}})
    case('studio-missing-rear',{'mode':'code','code':rgb.split('~7322')[0]},fail='both rotor colours')
    case('studio-malformed',{'mode':'code','code':rgb.replace('39DAD3','FF00GG')},fail='#RRGGBB')
    case('bad-code',{'mode':'code','code':'WC2/bad'},fail='complete')
    for d in [12,19.05,25.4,32]:
        case('pole-'+str(d),dict(pole_mm=d),15,{'code':plain+'/'+str(d)})
    case('too-wide',dict(pole_mm=33),fail='at most 32')
    case('too-small',dict(pole_mm=11),fail='at least 12')
    (folder/'report-blank.json').write_text(json.dumps(dict(entry='report',params={},
        expect=dict(error='invalid_input',message='Build a WindCraft design'))),encoding='utf-8')
    (folder/'plates-blank.json').write_text(json.dumps(dict(entry='plates',params={},
        expect=dict(error='invalid_input',message='WindCraft'))),encoding='utf-8')
    (folder/'share-blank.json').write_text(json.dumps(dict(entry='share',params={},
        expect=dict(error='invalid_input',message='Show the vane'))),encoding='utf-8')
    for s in [*STYLES,'fan']:
        case('dense-'+s,dict(layout='rotors',count=20,rear_count=20,style=s,diameter=240,ratio=100,
            pitch=50,sweep=100,thickness=.8,gap=18,fit=-.15),2,{'report':{'front_mm':240,'beats':0}})
    for p in m['runtime']['entries'][0]['input_schema']['properties']['preset']['oneOf']:
        case('pair-'+p['const'],dict(mode='preset',preset=p['const'],layout='rotors'),2)

def run(test=True,choose=False):
    target=AS_TARGET if choose else TARGET
    out=SAVE_AS if choose else OUT
    m=save_as_manifest() if choose else manifest()
    target.mkdir(parents=True,exist_ok=True)
    (target/'plugin.json').write_text(json.dumps(m,indent=2,ensure_ascii=False)+'\n',encoding='utf-8')
    shutil.copy2(WORK/('save-as.wasm' if choose else 'air-plugin.wasm'),target/'windcraft.wasm')
    shutil.copy2(PACKAGE/'windcraft.svg',target/'windcraft.svg')
    names=['plugin.json','windcraft.wasm','windcraft.svg']
    if not choose:(target/'tiles').mkdir(exist_ok=True)
    refs=set() if choose else {'share.svg'}
    for entry in m['runtime']['entries']:
        for field in entry['input_schema']['properties'].values():
            # SolidCraft's desktop form rejects unrecognised keywords even
            # when the CLI accepts the schema. Catch accidental VISIBLE=...
            # literals from Python dict() before shipping a disabled button.
            if any(key.isupper() for key in field):
                raise ValueError(f'Unsupported desktop field keyword in {field.get("title")}')
            for option in field.get('oneOf',[]):
                for key in (IMAGE,'x-solidcraft-swatch'):
                    if key in option: refs.add(option[key])
    for name in sorted(refs):
        src=ART/name[10:] if name.startswith('tiles/air-') else PACKAGE/name
        shutil.copy2(src,target/name)
        names.append(name)
    if choose:
        folder=target/'tests'
        folder.mkdir(exist_ok=True)
        (folder/'share-blank.json').write_text(json.dumps(dict(entry='plates',params={'scope':'share'},
            expect=dict(error='invalid_input',message='Show the vane'))),encoding='utf-8')
        for name,params in [('blank',{}),('no-sheet',{'notes':False}),('rotors',{'scope':'rotors'})]:
            (folder/f'{name}.json').write_text(json.dumps(dict(entry='plates',params=params,
                expect={'error':'invalid_input','message':'Build or update'})),encoding='utf-8')
    else:
        cases(target/'tests',m)
    (WORK/'air-check').mkdir(exist_ok=True)
    env=dict(os.environ,LOCALAPPDATA=str(WORK/'air-check'/'local'),APPDATA=str(WORK/'air-check'/'roaming'))
    def command(*args,**kw):
        subprocess.run(['solidcraft-cli','plugin',*args],check=True,cwd=ROOT,env=env,**kw)
    command('check',target)
    if test:
        report=WORK/('u1-save-as-cases.json' if choose else 'u1-cases.json')
        with report.open('wb') as stream:
            command('test',target,'--require-cases','--json','--out',report.with_suffix(''),stdout=stream)
        print('Host cases passed',json.loads(report.read_bytes())['passed'])
    out.parent.mkdir(exist_ok=True)
    with zipfile.ZipFile(out,'w') as archive:
        for name in names:
            meta=zipfile.ZipInfo(name,date_time=(2026,1,1,0,0,0))
            archive.writestr(meta,(target/name).read_bytes(),compress_type=zipfile.ZIP_DEFLATED,compresslevel=9)
    command('check',out)
    print(out,out.stat().st_size,hashlib.sha256(out.read_bytes()).hexdigest())

if __name__=='__main__':
    args=argparse.ArgumentParser()
    args.add_argument('--skip-cases',action='store_true')
    args.add_argument('--save-as',action='store_true')
    options=args.parse_args()
    run(not options.skip_cases,choose=options.save_as)
