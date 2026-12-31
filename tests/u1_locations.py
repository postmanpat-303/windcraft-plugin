"""WindCraft location and File export checks. CLI only, disposable settings."""
from pathlib import Path
import xml.etree.ElementTree as ET
import argparse, io, json, os, sys, tempfile, zipfile
import u1_desktop as t
a=t.air_release
ROOT=t.ROOT

def setup(archive,companion,for_gui=False):
    h=t.host.Host()
    h.env.update(SOLIDCRAFT_SETTINGS_DIR=str(h.home/'settings'),SOLIDCRAFT_RECOVERY_DIR=str(h.home/'recovery'))
    if for_gui:
        h.plugins=h.home/'local'/'SolidCraft'/'plugins'
        h.plugins.mkdir(parents=True)
        h.cli=['solidcraft-cli','--keep-plugin-approvals']
    assert t.sha(a.OUT)==archive and t.sha(a.SAVE_AS)==companion
    t.install(h,archive)
    plan=h.cmd([("plugin.install",{"path":str(a.SAVE_AS),"dry_run":True})])[0]
    assert plan['id']=='windcraft-save-as' and plan['version']==a.VERSION
    assert plan['archive']==companion
    assert plan['commands']==sorted(['document.inspect','timeline.inspect','model.mesh']) and plan['entries']==['windcraft-save-as.plates']
    assert plan['capabilities']==['formats@0.2','dialog@0.1']
    assert plan['permissions']==dict(clock=False,command_groups=[],files=[],input_folder=False,net=False)
    assert not plan.get('warnings')
    with zipfile.ZipFile(a.SAVE_AS) as z:
        assert set(z.namelist())=={'windcraft.svg','plugin.json','windcraft.wasm'}
        assert json.loads(z.read('plugin.json'))==a.save_as_manifest()
        for name in z.namelist(): assert z.read(name)==(a.AS_TARGET/name).read_bytes()
    h.exporter=plan['approval']
    p=h.cmd([('plugin.install',{'path':str(a.SAVE_AS),'approval':plan['approval'],'archive':companion,
         'approve':{k:plan['limits'][k] for k in ('fuel','memory_mib')}})])[0]
    assert p['id']==plan['id'] and p['installed']
    h.source=h.home/'Sunflower test.sc'
    h.cmd([h.entry(dict(bearing=False,pole_mm=28.4,wind=7.2),'air')],out=[h.source])
    return h

def export(to,opts=None,replace=False):
    return ('file.export',dict(path=str(to),format='windcraft-save-as.plates',options=opts or {},overwrite=replace))

def reject(h,steps,match,source=None):
    try:
        r=h.cmd(steps,source=source,succeed=False)
    except ValueError as ex:
        raise AssertionError((str(ex)[:250],steps[0][0],match)) from ex
    assert match.casefold() in json.dumps(r,ensure_ascii=False).casefold(),str(r)[-430:]

def hashes(folder):
    return {f.relative_to(folder).as_posix():t.sha(f) for f in folder.rglob('*') if f.is_file()}

def first_save(archive):
    # A normal installation grants writes without disclosing an absolute path.
    # SolidCraft's desktop renderer rejects unsupported property keywords even
    # when the CLI accepts the package. Check the shipped ZIP, not the builder.
    with zipfile.ZipFile(a.OUT) as z:
        entries=json.loads(z.read('plugin.json'))['runtime']['entries']
    form=next(e['input_schema'] for e in entries if e['name']=='plates')['properties']
    assert form['save_to']['default']=='approved'
    assert form['subfolder']['x-solidcraft-visible-when']==dict(field='save_to',eq='subfolder')
    assert not any(key.isupper() for item in form.values() for key in item)
    assert form['destination']['format']=='directory'
    assert not {'save_to','subfolder','destination'} & a.save_entry(True)['input_schema']['properties'].keys()
    h=t.host.Host()
    t.install(h,archive,sync=False)
    source=h.home/'Web double.sc'
    h.cmd([h.entry(dict(style='web',diameter=218,double=True,bearing=False),'air')],out=[source])
    original=t.sha(source)
    status=h.entry({},'folder')
    def unmapped():
        loc=h.cmd([status])[0]['result']
        assert loc['root']==loc['destination']=='',loc
        assert t.sha(source)==original
    def save(serial,relative='',**options):
        before=hashes(h.folder)
        r=h.cmd([h.entry(options,'plates')],source=source)[0]['result']
        assert r['destination'] is None and r['subfolder']==relative,r
        assert not Path(r['folder']).is_absolute() and str(h.folder) not in r['message']
        assert r['file'].startswith(f'WindCraft - {serial:04d} - ')
        folder=h.folder/relative
        model=folder/r['file']
        sheet=folder/r['workshop']
        assert model.parent==sheet.parent==folder
        with zipfile.ZipFile(model) as z:
            plates=ET.fromstring(z.read('Metadata/model_settings.config')).findall('plate')
            assert len(plates)==len(r['plates'])==6 and all(p.find('model_instance') is not None for p in plates)
        notes=sheet.read_text(encoding='utf-8')
        assert r['code'] in notes and all(title in notes for title in r['plates'])
        added={p.relative_to(h.folder).as_posix():t.sha(p) for p in (model,sheet)}
        assert not before.keys() & added.keys() and hashes(h.folder)=={**before,**added}
        unmapped()

    unmapped()
    save(1)
    save(2,destination='')
    before=hashes(h.folder)
    for opts,reason in [
        (dict(save_to='subfolder',subfolder='../Outside'),'subfolder'),
        (dict(destination=str(h.folder)),'full path'),
        (dict(save_to='subfolder',subfolder=''),'subfolder'),
    ]:
        reject(h,[h.entry(opts,'plates')],reason,source)
        assert hashes(h.folder)==before and not (h.home/'Outside').exists()
        unmapped()
    # Retry on the same saved document. Rejected saves must not consume 0003.
    child='Garden/Blue'
    assert not (h.folder/'Garden').exists()
    save(3,child,save_to='subfolder',subfolder=child)
    save(4,child)
    save(5,save_to='approved')

    denied=t.host.Host()
    t.install(denied,archive,grant=False,sync=False)
    before=hashes(h.folder)
    reply=denied.cmd([denied.entry({},'plates')],source=source,succeed=False)
    assert 'permission denied' in str(reply).lower() and 'plates' in str(reply),reply
    assert not list(denied.folder.iterdir())
    assert not list(denied.home.rglob('*.3mf')) and not list(denied.home.rglob('* - Workshop.txt'))
    assert hashes(h.folder)==before and t.sha(source)==original
    # Review the same ZIP, this time approving plates, without setting a
    # display path or recreating the document. The first retry should work.
    params=dict(path=str(a.OUT),replace=True,approval=denied.approval,archive=archive,
                approve=dict(memory_mib=64,fuel=10_000_000_000,folders=[
                    dict(name='plates',path=str(denied.folder),read=False,write=True)]))
    plan=denied.cmd([('plugin.install',dict(params,dry_run=True))])[0]
    assert plan['approval']==denied.approval and plan['archive']==archive and not plan.get('warnings')
    assert denied.cmd([('plugin.install',params)])[0]['installed']
    first=denied.cmd([denied.entry({},'plates')],source=source)[0]['result']
    assert first['file'].startswith('WindCraft - 0001 - ') and len(first['plates'])==6
    assert (denied.folder/first['file']).is_file() and (denied.folder/first['workshop']).is_file()
    assert hashes(h.folder)==before and t.sha(source)==original
    print('PASS first saves, retry, remembered subfolder, six plates, grant denial and later approval.',flush=True)

def test(h):
    original=t.sha(h.source)
    root=h.folder
    other=h.home/'Other folder'
    other.mkdir()
    (other/'Leave me.txt').write_text('Original unrelated file')
    child=root/"Seedling #1"/"Rose & Alice's Été"
    # Assigning a folder never mutates the design or the stored serial.
    status=h.entry({},'folder')
    s=h.cmd([status])[0]['result']
    assert Path(s['destination'])==Path(s['root'])==root
    options=dict(name='Été')
    def save(to=None,options=options):
        op=options.copy()
        if to is not None:op['destination']=str(to)
        return h.entry(op,'plates')
    def both(path,opts):
        p=h.cmd([t.inspect, save(path,opts), status, export(other,opts),t.inspect,status],source=h.source)
        assert p[0]==p[4] and p[2]==p[5]
        pos=p[1]['result']
        assert Path(pos['destination'])==Path(p[2]['result']['destination'])==path
        assert p[0]['metadata']['org.windcraft.plates']['code']==pos['code']
        assert not any(v in json.dumps(p[0]['metadata']) for v in ['destination','u1.serial','u1.location',root.name])
        files=[Path(n) for n in p[3]['files']]
        assert all(f.parent==other for f in files)
        assert len(files)==(2 if opts.get('notes',True) else 1)
        for f in files:
            first=path/pos['workshop' if f.suffix=='.txt' else 'file']
            assert t.sha(f)==t.sha(first)
            if f.suffix=='.txt':assert '28.4 mm outside diameter' in f.read_text(encoding='utf-8')
        return pos['file']
    assert '0001' in both(child,options)
    p=h.cmd([save(),status],source=h.source)
    assert p[0]['result']['file'].startswith('WindCraft - 0002') and Path(p[1]['result']['destination'])==child
    assert (child/p[0]['result']['file']).is_file()
    assert not list(root.glob('*.3mf'))
    assert (other/'Leave me.txt').read_text()=='Original unrelated file'
    static=hashes(other)
    reject(h,[export(other,options)],'exist',source=h.source)
    assert static==hashes(other)
    r=h.cmd([export(other,options,True)],source=h.source)
    assert static==hashes(other) and len(r[0]['files'])==2
    for scope in ['front','rear','rotors','fit','mount','all']:
        opts={'scope':scope,'name':'Breeze '+scope,'notes':scope!='fit','brim':scope=='rear','stabilize':False}
        loc=root/('Set '+scope)
        loc.mkdir()
        both(loc,opts)
    # Case-sensitive prefix boundary and grant confinement. Paths never leak to .sc.
    rejected=['',str(other),str(root)+' alias',str(root)+r'\..\Other folder',str(root)+r'\.hidden',
              str(root)+r'\AUX',r'\\server\project','D:/missing',str(root)+'/a:stream',str(root)+'/'+'A'*780]
    before=hashes(root),hashes(other)
    prior=h.cmd([status])[0]['result']
    for path in rejected:
        reply=h.cmd([save(path)],source=h.source,succeed=False)
        assert 'error' in reply
    assert before==(hashes(root),hashes(other)) and h.cmd([status])[0]['result']==prior
    retry=h.cmd([save(root)],source=h.source)[0]['result']
    assert Path(retry['destination'])==root and retry['file'].startswith('WindCraft - 0009 - ')
    # Export another location with the native ZIP button, including sibling files.
    zipped=h.home/'Sunflower bundle.zip'
    q=h.cmd([export(zipped,options)],source=h.source)[0]
    assert q['files']==[str(zipped)]
    with zipfile.ZipFile(io.BytesIO(zipped.read_bytes())) as z:
        assert len(z.namelist())==2 and z.testzip() is None
        for n in z.namelist():assert z.read(n)==(other/n).read_bytes()
    missing=h.home/'Refused'
    reject(h,[export(missing)],'Build or update')
    reject(h,[('document.metadata.remove',{'key':'org.windcraft.plates'}),export(missing)],'Build or update',source=h.source)
    reject(h,[('solid.box',dict(name='Extra',length=5,width=5,height=5,corner=[350,350,0])),export(missing)],'later features',source=h.source)
    reject(h,[export(missing,{'name':'../bad'})],'short name',source=h.source)
    assert not missing.exists()
    assert t.sha(h.source)==original
    print(f'PASS folders, persistence, full metadata, native folder and ZIP, duplicate handling, 6 scopes, {len(rejected)} invalid paths, untouched file, no history changes.',flush=True)

if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('--reviewed',required=True)
    parser.add_argument('--companion',required=True)
    parser.add_argument('--for-gui',action='store_true')
    args=parser.parse_args()
    h=setup(args.reviewed,args.companion,args.for_gui)
    print('Private test folder',h.home,flush=True)
    if args.for_gui:
        (ROOT/'work'/'gui-profile.txt').write_text(str(h.home),encoding='utf-8')
    else:
        first_save(args.reviewed)
        test(h)
