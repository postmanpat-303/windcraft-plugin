"""WindCraft 2.4 UI contracts and exports on a disposable SolidCraft profile.

Run after tools/build_air.py --verify. Both hashes must match the reviewed
packages. The desktop and the user's files are never opened.
"""
from pathlib import Path
import argparse, io, json, zipfile
import xml.etree.ElementTree as ET
import u1_locations as loc

CORE = '{http://schemas.microsoft.com/3dmanufacturing/core/2015/02}'
catalog = loc.a.SLICERS


def inspect_manifest():
    m, other = loc.a.manifest(), loc.a.save_as_manifest()
    main = m['runtime']['entries'][1]
    extra = other['runtime']['entries'][0]
    assert main['slots'] == [dict(kind='ribbon',name='Model',label='Export plates')]
    assert extra['host_ui'] is False and not extra['slots'] and extra['output']=='files'
    assert 'permissions' not in other['runtime'] and sorted(other['runtime']['commands'])==sorted(['document.inspect','timeline.inspect','model.mesh'])
    share=m['runtime']['entries'][2]
    assert share['name']=='share' and share['slots']==[dict(kind='ribbon',name='Model',label='Share to community')]
    assert share['input_schema']['x-solidcraft-preview'] is False
    assert 'scope' not in share['input_schema']['properties']
    assert all(t not in json.dumps([m,other]) for t in ('Save plates as','Snapmaker plates'))
    keys = [r['id'] for r in catalog]
    assert keys==['u1','bambu','creality','anycubic','orca','generic']
    for entry in [main,extra]:
        fields=entry['input_schema']['properties']
        assert list(fields)[:2]==['scope','slicer']
        assert fields['slicer']['x-solidcraft-visible-when']=={'not':{'field':'scope','eq':'share'}}
        assert {o['const'] for o in fields['scope']['oneOf']} >= {'all','vane','share'}
        assert [x['const'] for x in fields['slicer']['oneOf']]==keys
        assert fields['slicer']['default']=='u1'
        assert not fields['brim']['default'] and not fields['reserve']['default']
        assert fields['notes']['default']
        for target in catalog[1:]:
            beds=fields['bed_'+target['id']]
            assert [b['const'] for b in beds['oneOf']]==[b[0] for b in target['beds']]+['custom']
            assert beds['default']==target['beds'][0][0]


def validate_portable(data, bed, code):
    with zipfile.ZipFile(io.BytesIO(data)) as z:
        assert set(z.namelist())=={'[Content_Types].xml','_rels/.rels','3D/3dmodel.model'}
        assert not z.testzip()
        xml=z.read('3D/3dmodel.model')
        assert code.encode() in xml
        assert b'Snapmaker' not in xml and b'C:\\Users\\' not in xml
        r=ET.fromstring(xml)
    assert r.get('unit')=='millimeter' and not r.get('requiredextensions')
    objects=r.findall(f'{CORE}resources/{CORE}object')
    items=r.findall(f'{CORE}build/{CORE}item')
    assert [s.get('objectid') for s in items]==[s.get('id') for s in objects]
    assert items and not any(s.get('transform') for s in items)
    rects=[]
    for obj in objects:
        assert not any(c in obj.get('name') for c in r'\/')
        verts=obj.findall(f'{CORE}mesh/{CORE}vertices/{CORE}vertex')
        v=[[float(x.get(k)) for x in verts] for k in ('x','y','z')]
        lo,hi=list(map(min,v)),list(map(max,v))
        assert abs(lo[2])<1e-6 and 0<hi[2]<180
        assert all(lo[i]>=4.99999 and hi[i]<=bed[i]-4.99999 for i in [0,1]),(lo,hi,bed)
        assert all(any(hi[i]+3.99999<=a[i] or b[i]+3.99999<=lo[i] for i in [0,1]) for a,b in rects)
        rects.append((lo,hi))
    return len(items)


def check(h):
    original=h.home/'test-608.sc'
    h.cmd([h.entry(dict(bearing=True,diameter=180,pole_mm=20),'air')],out=[original])
    before=loc.t.sha(original)
    root=h.folder
    saved=[]
    def save(source,opts,bed,expected=None,compare=False):
        a,b,reply,c,d=h.cmd([loc.t.inspect,loc.t.count,h.entry(opts,'plates'),loc.t.inspect,loc.t.count],source=source)
        assert a['timeline']==c['timeline'] and b==d
        r=reply['result']
        assert r['slicer']==opts['slicer'] and r['bed']==bed and Path(r['destination'])==root
        assert len(r['plates'])==len(r['files'])>0 and r['files'][0]==r['file']
        if expected is not None:assert r['parts']==expected,(opts,r)
        folder=Path(r['folder'])
        assert folder.parent==root and folder.name.startswith(f'WindCraft - {len(saved)+1:04} - ')
        payload={f.name:f.read_bytes() for f in folder.iterdir()}
        assert len(payload)==len(r['files'])+int(opts.get('notes',True))
        if r['workshop']:
            sheet=payload['Workshop.txt'].decode('utf8')
            assert r['code'] in sheet and 'Snapmaker' not in sheet and '100%' in sheet
            assert 'nozzle' in sheet and 'WHAT YOU WILL NEED' in sheet
            assert all(p in sheet for p in r['plates'])
            assert opts.get('name','') in sheet
            assert 'Printer G-code' not in sheet
        models=[(name,data) for name,data in sorted(payload.items()) if name.endswith('.3mf')]
        assert all(n.startswith(f'{i:02} ') for i,(n,_) in enumerate(models,1))
        assert sum(len(data) for name,data in models)==r['bytes']
        assert sum(validate_portable(blob,bed,r['code']) for _,blob in models)==r['parts']
        if compare:
            at=h.home/f'one-off {len(saved)}'
            zpath=at.with_suffix('.zip')
            one,other=h.cmd([loc.export(at,opts),loc.export(zpath,opts)],source=source)
            assert {Path(f).name:Path(f).read_bytes() for f in one['files']}==payload
            with zipfile.ZipFile(zpath) as z:
                assert not z.testzip()
                assert {Path(n).name:z.read(n) for n in z.namelist()}==payload
                assert len(z.namelist())==len(payload)
            loc.reject(h,[loc.export(at,opts)],'exist',source=source)
        saved.append(dict(options=opts,bed=bed,plates=r['plates'],parts=r['parts'],bytes=r['bytes']))
        print(len(saved),opts,r['parts'],len(models),'plates',flush=True)

    for target in catalog[1:]:
        key=target['id']
        for i,(bname,_,w,d) in enumerate(target['beds']):
            opts={'slicer':key,'bed_'+key:bname}
            if w==180:
                loc.reject(h,[h.entry(opts,'plates')],'too small',source=original)
                loc.reject(h,[loc.export(h.home/'too-small',opts)],'too small',source=original)
                assert not (h.home/'too-small').exists()
                opts.update(scope='front')
                save(original,opts,[w,d],1,compare=True)
            else:save(original,opts,[w,d],22,compare=i==0)
        save(original,dict(slicer=key,**{'bed_'+key:'custom'},size_x=215.5,size_y=192,scope='rear',notes=False),[215.5,192],1)
    for scope in ('all','front','rear','mount','rotors','fit'):
        opts=dict(name='Été '+scope,slicer='orca',scope=scope,bed_orca='custom',size_x=220,size_y=212,
                  spares=False,fits=False,reserve=scope in ('all','front','rear','rotors'))
        save(original,opts,[220,212],compare=True)
    for s in [dict(style='fan',base='stake',bearing=False,pole_mm=28.4,diameter=235),
              dict(style='toroidal',base='clamp',diameter=240,ratio=100,count=20,rear_count=20,gap=18),
              dict(style='honeycomb',base='none',double=False)]:
        path=h.home/(s['style']+'.sc')
        h.cmd([h.entry(s,'air')],out=[path])
        save(path,dict(slicer='bambu',bed_bambu='a1',reserve=True),[256,256],compare=True)
    existing=loc.hashes(root)
    for options in [dict(slicer='anycubic',bed_anycubic='bogus'),dict(slicer='bogus'),
                    dict(slicer='orca',bed_orca='custom',size_x=110),dict(slicer='creality',name='../test'),
                    dict(slicer='generic',bed_generic='custom',size_y=501)]:
        h.cmd([h.entry(options,'plates')],source=original,succeed=False)
    assert existing==loc.hashes(root) and loc.t.sha(original)==before
    (h.home/'proof.json').write_text(json.dumps(saved,indent=2),encoding='utf-8')
    print('PASS',len(saved),'exports',sum(len(q['plates']) for q in saved),'portable files',
          sum(q['parts'] for q in saved),'objects. Folder and ZIP comparisons, failed saves and original history intact.')


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--reviewed',required=True)
    parser.add_argument('--companion',required=True)
    args=parser.parse_args()
    inspect_manifest()
    h=loc.setup(args.reviewed,args.companion)
    print('Temporary project',h.home,flush=True)
    check(h)
