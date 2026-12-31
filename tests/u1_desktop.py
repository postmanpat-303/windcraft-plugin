"""Test the signed-off package in an isolated SolidCraft profile. Never touches live plugins.
Usage: python tests/u1_desktop.py --reviewed <zip-sha256> [--designs DIR] [--legacy FILE]
"""
from pathlib import Path
import argparse,sys,hashlib,zipfile,json,os
ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT/'tools'))
import host, air_release
from u1_validate import validate
host.ZIP=air_release.OUT
inspect=('document.inspect',dict(timeline='summary',bodies=False,measure=False,history=True))
count=('inspect.measure',dict(count_only=True))
sha=lambda f:hashlib.sha256(f.read_bytes()).hexdigest()

def install(h,reviewed,grant=True,sync=True):
    p=h.inspect()
    assert p['version']==air_release.VERSION and p['id']=='windcraft'
    assert sha(host.ZIP)==reviewed==p['archive']
    assert p['capabilities']==['commands@0.2','dialog@0.1','storage@0.1','user-storage@0.1']
    assert p['entries']==['windcraft.air','windcraft.plates','windcraft.share','windcraft.report','windcraft.folder']
    assert p['commands']==sorted(['storage.get','storage.set','document.inspect','document.metadata.set','timeline.add','timeline.delete','timeline.inspect','view.fit','appearance.list','model.body_features','model.mesh'])
    assert p['permissions']==dict(clock=False,command_groups=[],files=[dict(name='plates',read=False,write=True)],input_folder=False,net=False)
    assert not p.get('warnings')
    with zipfile.ZipFile(host.ZIP) as z:
        assert z.testzip() is None
        for n in z.namelist():
            assert n in ['windcraft.wasm','plugin.json','windcraft.svg','share.svg'] or (n.startswith('tiles/') and n.endswith('.png'))
            assert z.read(n)==(air_release.TARGET/n).read_bytes()
        manifest=json.loads(z.read('plugin.json'))
    assert manifest==air_release.manifest()
    schema=manifest['runtime']['entries'][1]['input_schema']
    assert schema['x-solidcraft-preview'] is False and schema['properties']['brim']['default'] is False
    assert 'WindCraft Air' not in json.dumps(manifest)
    h.folder=h.home/'test folder with spaces'
    h.folder.mkdir()
    approve={k:p['limits'][k] for k in ('fuel','memory_mib')}
    if grant:approve['folders']=[dict(name='plates',path=str(h.folder),read=False,write=True)]
    h.approval=p['approval']
    result=h.cmd([('plugin.install',{'path':str(host.ZIP),'approval':p['approval'],'archive':p['archive'],'approve':approve})])[0]
    assert result['id']=='windcraft'
    if grant and sync:
        result=h.cmd([h.entry(dict(root=str(h.folder)),'folder')])[0]['result']
        assert Path(result['root'])==Path(result['destination'])==h.folder

def run(h,params,options,source=None):
    before=set(h.folder.iterdir())
    commands=[inspect,count,h.entry({},'report'),h.entry(options,'plates'),inspect,count,h.entry({},'report')]
    if source is None:commands.insert(0,h.entry(params,'air'))
    original=sha(source) if source else None
    state,n,current,save,after,n2,report=h.cmd(commands,source=source)[-7:]
    assert current['result']==report['result']
    assert state['timeline']==after['timeline'] and n==n2
    if source:assert sha(source)==original
    r=save['result']
    assert Path(r['destination'])==h.folder
    assert r['file'].startswith('WindCraft - ') and 'WindCraft Air' not in str(r)
    file=h.folder/r['file']
    assert file.is_file() and file.suffix=='.3mf' and 0<file.stat().st_size==r['bytes']<=1048576
    new_files={file}
    s=current['result']['settings']
    assert s['construction']=='air' and r['code']==current['result']['code']
    scope=options.get('scope','all')
    fit=scope=='fit' or (scope=='all' and options.get('fits',True))
    spares=scope in ['all','mount','axle'] and options.get('spares',True)
    result=validate(file,recipe=r['code'],layout='print' if scope=='all' else scope,
                    fits=(1+int(s['double'])) if fit else 0,spares=spares,
                    brim=options.get('brim',False) and scope not in ('fit','mount','axle'),
                    stabilize=options.get('stabilize',True))
    assert result['objects']==r['parts'] and result['plates']==len(r['plates'])
    if options.get('notes',True):
        sheet=h.folder/r['workshop']
        new_files.add(sheet)
        text=sheet.read_text(encoding='utf-8')
        assert 'WINDCRAFT AIR' not in text and 'WindCraft Air' not in text
        if scope not in ['fit','mount','axle']:
            assert ('Rotor brims selected at 2 mm' if options.get('brim',False) else 'Rotor brims are off') in text
        assert r['code'] in text and all(t in text for t in r['plates'])
        if s['base']=='pole':
            assert f"{s.get('pole_mm',20):g} mm outside diameter" in text
            assert '41 mm' in text and '26 mm below' in text and '6 mm through-hole' in text
        if s['base']=='clamp':assert '4 × M6 flat washers' in text and '2 × M6 nylon locknuts' in text
        if s['bearing'] and s['base']!='none':
            assert ('2 × 608' if s['double'] else '1 × 608') in text
            if s.get('keyed'):
                assert '7.90 mm shaft' in text and '13.6 mm axle key' in text and 'M8' not in text
            else:
                assert ('100 mm partly' if s['double'] else '70 mm partly') in text
        if not s['bearing']:assert 'partly threaded' not in text and 'sealed bearing' not in text
        if not s['bearing'] and s['base']=='stake':assert 'No bought hardware' in text
    else:assert r['workshop'] is None
    assert set(h.folder.iterdir())-before==new_files
    print(file.name,r['bytes'],r['parts'],'objects',len(r['plates']),'plates',save.get('usage',{}),flush=True)
    return dict(result=r,sha256=sha(file),usage=save.get('usage',{}),before=state.get('undo'),after=after.get('undo'))

def refused(h,steps,reason,source=None):
    before={n:sha(n) for n in h.folder.iterdir() if n.is_file()}
    results=h.cmd(steps,source=source,succeed=False)
    assert reason.lower() in json.dumps(results).lower(),str(results)[-650:]
    assert before=={n:sha(n) for n in h.folder.iterdir() if n.is_file()}

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('--reviewed',required=True)
    parser.add_argument('--designs',type=Path)
    parser.add_argument('--legacy',type=Path)
    parser.add_argument('--quick',action='store_true')
    args=parser.parse_args()
    h=host.Host()
    print('Private test folder',h.home,flush=True)
    install(h,args.reviewed)
    rows=[run(h,{},{})]
    if args.quick:return
    rows.append(run(h,{},{}))
    assert rows[-1]['sha256']==rows[0]['sha256']
    for params,options in [
      ({},dict(brim=True)),
      ({},dict(stabilize=False,brim=False)),
      ({},dict(stabilize=False,brim=True)),
      (dict(pole_mm=25.4,layout='front',style='fan',fit=.1),dict(name='Fan 25-4')),
      (dict(pole_mm=12,double=False,bearing=False),dict(fits=False,spares=False)),
      (dict(pole_mm=32,diameter=240,ratio=100,count=20,rear_count=20,style='toroidal',gap=18),{}),
      (dict(pole_mm=19.05,mode='preset',preset='loop-dance',layout='fit'),dict(scope='mount')),
      (dict(base='clamp',diameter=240,count=20,rear_count=20,ratio=100,style='snowflake',bearing=False,tail='arrow'),{}),
      (dict(base='stake',bearing=False,layout='mount'),{}),
      (dict(base='none'),dict(scope='rotors',notes=False)),
      (dict(base='none',double=False),dict(scope='fit')),
      (dict(layout='print',plate=1),dict(scope='rear')),
      (dict(base='stake'),dict(scope='front')),
      (dict(pole_mm=24.3),dict(scope='axle')),
      (dict(pole_mm=24.3,bearing=True,keyed=True,gap=10),{}),
      (dict(bearing=True,keyed=True,gap=10),dict(scope='axle')),
      (dict(bearing=True,keyed=True,double=False,base='clamp'),dict(scope='axle',spares=False)),
      (dict(bearing=True,keyed=True,double=False,base='stake'),{}),
      (dict(bearing=True,keyed=True,double=True,base='clamp'),dict(scope='mount')),
      (dict(bearing=True,keyed=False),dict(scope='mount')),
    ]:rows.append(run(h,params,options))
    if args.designs:
        for name in ['Double sunflower','Loop dance','Fan duet']:
            rows.append(run(h,{},dict(name=name),args.designs/f'WindCraft Air - {name} 608.sc'))
    refused(h,[h.entry({},'plates')],'Build a design')
    if args.legacy:refused(h,[h.entry({},'plates')],'Earlier raised',args.legacy)
    for params,opts,message in [
       ({},{'name':'../out'},'short name'),({},{'name':'bad.cmd'},'short name'),
       ({'double':False},{'scope':'rear'},'one rotor'),
       ({'base':'none'},{'scope':'mount'},'Choose a mount'),
       ({'base':'none'},{'scope':'axle'},'Choose a mount'),
       ({'bearing':True},{'scope':'axle'},'steel bolt')]:
        refused(h,[h.entry(params,'air'),h.entry(opts,'plates')],message)
    jig=('solid.box',dict(name='Extra',length=5,width=5,height=5,corner=[350,350,0]))
    refused(h,[h.entry({},'air'),jig,h.entry({},'plates')],'later features')
    record=dict(archive=args.reviewed,home=str(h.home),exports=rows)
    (host.WORK/'u1-desktop.json').write_text(json.dumps(record,indent=2))
    print(len(rows),'verified U1 exports and rejection checks passed.')
if __name__=='__main__':main()
