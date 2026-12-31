"""Check WindCraft deliveries in an isolated 0.78 CLI profile, never a live document."""
import argparse, io, json, zipfile, struct, re, sys
from pathlib import Path
import xml.etree.ElementTree as ET
import u1_locations as loc

def check_pack(files,code):
    assert len(files)==4 and {Path(k).suffix for k in files}=={'.sc','.3mf','.png','.txt'}
    get=lambda ext:next(v for k,v in files.items() if k.endswith(ext))
    pic=get('.png')
    assert pic.startswith(b'\x89PNG') and struct.unpack('>II',pic[16:24])==(1024,1024)
    guide=get('.txt').decode()
    assert code in guide and 'https://workshop.solidcraft.io/publish' in guide
    assert 'mrgreen' in guide and 'WC2/' not in guide
    for ext in ('.sc','.3mf'):
        with zipfile.ZipFile(io.BytesIO(get(ext))) as z:
            assert z.testzip() is None
            raw=b''.join(z.read(n) for n in z.namelist())
            for key in (b'/users/',b'\\users\\',b'wc2/',b'private customer',b'org.windcraft.plates',b'windcraft.stl',b'printer_settings'):
                assert key not in raw.lower(),(ext,key)
            if ext=='.3mf':
                root=ET.fromstring(z.read('3D/3dmodel.model'))
                assert code.encode() in raw
                assert len(root.findall('.//{*}item'))==len(root.findall('.//{*}object'))==1
                vertices=[tuple(float(e.attrib[c]) for c in 'xyz') for e in root.findall('.//{*}vertex')]
                assert set(x[2] for x in vertices)=={0.,2.8}
                assert all(5<=v<=195 for p in vertices for v in p[:2])
                assert len(vertices)>200
                assert not any(n.startswith('Metadata/') for n in z.namelist())
            else:
                assert 'document.json' in z.namelist()
    return get('.sc')

def test(h,out):
    t=loc.t
    src=h.home/'test.sc'
    base=dict(style='web',diameter=218,pole_mm=28.4,base='pole',bearing=False,count=12,rear_count=14)
    def create(opts):
        return h.entry({**base,**opts},'air')
    cases=[
        ('WV1-SMILEY',dict(tail='community',community_vane='smiley')),
        ('WV1-SHAMROCK',dict(tail='community',community_vane='shamrock')),
        ('WV1-ROUND-GOLD',dict(tail='custom')),
        ('WV1-PENNANT-INK-GO',dict(tail='custom',vane_shape='pennant',vane_colour='ink',vane_text='go')),
        ('WV1-SHIELD-CORAL-WIND',dict(tail='community',community_vane='code',vane_code='wv1-shield-coral-wind')),
    ]
    for i,(code,settings) in enumerate(cases):
        dest=h.home/f'v{i}.sc'
        response=h.cmd([create(settings)],source=src if src.exists() else None,out=[dest])[0]['result']
        assert response['vane_code']==code and response['code'].split('/')[15]==code
        assert response['settings']['pole_mm']==28.4 and response['settings']['style']=='web'
        assert len(response['parts'])==15
        src=dest
        original=t.sha(src)
        opts=dict(scope='share',name='Private customer')
        zipped=h.home/f'pack-{i}.zip'
        x,y,r,u,z,f,g=h.cmd([t.inspect,t.count,h.entry(opts,'plates'),loc.export(zipped,opts),h.entry({},'report'),t.inspect,t.count],source=src)
        assert x['timeline']==f['timeline'] and y==g and t.sha(src)==original
        assert z['result']['vane_code']==code
        result=r['result']
        assert result['parts']==1 and len(result['files'])==3 and result['workshop']
        folder=Path(result['folder'])
        assert folder.parent==h.folder
        payload={f.name:f.read_bytes() for f in folder.iterdir()}
        with zipfile.ZipFile(zipped) as z:
            assert len(z.namelist())==4 and not z.testzip()
            assert {Path(f).name:z.read(f) for f in z.namelist()}==payload
        check_pack(payload,code)
        if out:
            isolated=out/code
            isolated.mkdir(parents=True,exist_ok=True)
            for name,data in payload.items():(isolated/name).write_bytes(data)
        native=next(folder.glob('*.sc'))
        inspection=h.cmd([('document.inspect',dict(timeline='summary',bodies='names',measure=False,sketches=False))],source=native)[0]
        assert len(inspection['bodies'])==1 and all(not row.get('error') and not row.get('warning') for row in inspection['timeline'])
        targets=['u1','orca','creality','anycubic','generic','bambu']
        for target in targets:
            p=h.cmd([h.entry(dict(scope='vane',slicer=target),'plates')],source=src)[0]['result']
            assert len(p['plates'])==len(p['files'])==p['parts']==1
            plate=h.folder/p['file']
            assert plate.suffix=='.3mf' and plate.is_file()
            if target=='u1':
                with zipfile.ZipFile(plate) as archive:
                    conf=json.loads(archive.read('Metadata/project_settings.config'))
                    assert conf['enable_support']=='0' and conf['brim_type']=='no_brim'
                    assert conf['filament_colour'][2]==['#FFDF00','#159657','#FFDF00','#263854','#EF5849'][i]
        full=h.cmd([h.entry(dict(scope='all'),'plates')],source=src)[0]['result']
        assert len(full['plates'])==6 and full['parts']>15
        assert t.sha(src)==original
        print('OK',code,'1 native solid, folder = ZIP, six slicers, full project',full['parts'],'objects',flush=True)
    loc.reject(h,[create(dict(tail='community',community_vane='code',vane_code='bad'))],'vane code',source=src)
    loc.reject(h,[create(dict(tail='custom',vane_text='X!'))],'four letters',source=src)
    loc.reject(h,[h.entry(dict(scope='share'),'plates')],'community vanes',source=h.source)
    loc.reject(h,[create(dict(base='none')),h.entry(dict(scope='vane'),'plates')],'choose a mount')
    loc.reject(h,[h.entry(dict(scope='vane',slicer='generic',bed_generic='custom',size_x=120,size_y=120),'plates')],'bed is too small',source=src)
    # Regular single-vane reprints remain available on older mount patterns.
    for shape in ('arrow','leaf'):
        r=h.cmd([create(dict(tail=shape)),h.entry(dict(scope='vane'),'plates')])[-1]['result']
        assert r['parts']==1
    print('Legacy vane reprints, malformed inputs and no-mount checks passed', flush=True)

if __name__=='__main__':
    args=argparse.ArgumentParser()
    args.add_argument('--reviewed',required=True)
    args.add_argument('--companion',required=True)
    args.add_argument('--output',type=Path)
    opt=args.parse_args()
    h=loc.setup(opt.reviewed,opt.companion)
    print('Private test profile',h.home,flush=True)
    test(h,opt.output)
