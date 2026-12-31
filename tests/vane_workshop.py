"""Check WindCraft deliveries in an isolated 0.78 CLI profile, never a live document."""
import argparse, io, json, zipfile, struct, re, sys
from collections import Counter
from pathlib import Path
import xml.etree.ElementTree as ET
import u1_locations as loc
from u1_validate import mesh_arrays
import numpy as np
import shapely

# Measured in the original Fart Tail sketch and solid. The two smallest
# profiles are the mounting slots, followed by the three wind trails.
FART_HOLES_MM2=[14.21,14.21,666.566667,769.066667,989.516667]
FART_VOLUME_MM3=26635.084

def check_fart_mesh(root):
    vertices,faces=mesh_arrays(root.find('.//{*}mesh'),'WV1-FART')
    triangles=vertices[faces]
    a,b,c=triangles.transpose(1,0,2)
    volume=np.sum(a*np.cross(b,c))/6
    top=triangles[(triangles[:,:,2]==2.8).all(axis=1),:,:2]
    face=shapely.union_all(shapely.polygons(top))
    assert face.is_valid and face.geom_type=='Polygon' and len(face.interiors)==5
    holes=sorted((shapely.Polygon(r) for r in face.interiors),key=lambda p:p.area)
    # Allow chord error on the curved print contours. The rectangular slots
    # have straight walls and should survive the 3MF writer's decimal rounding.
    np.testing.assert_allclose(volume,FART_VOLUME_MM3,rtol=.0005)
    np.testing.assert_allclose(sorted(np.ptp(vertices[:,:2],axis=0)),[121.181058,157.790712],rtol=0,atol=.001)
    np.testing.assert_allclose([p.area for p in holes],FART_HOLES_MM2,rtol=.002)
    for slot in holes[:2]:
        x0,y0,x1,y1=slot.bounds
        np.testing.assert_allclose(sorted([x1-x0,y1-y0]),[2.9,4.9],rtol=0,atol=1e-5)
    assert abs(holes[0].centroid.distance(holes[1].centroid)-17)<1e-5

def check_fart_native(h,path):
    with zipfile.ZipFile(path) as archive:
        doc=json.loads(archive.read('document.json'))
    assert [f['type'] for f in doc['features']]==['sketch','extrude']
    name,=doc['features'][1]['body_names']
    assert doc['appearances']['bodies'][name]['color']==[255,223,0]
    sketch,measure=h.cmd([
        ('sketch.inspect',dict(sketch=1)),
        ('inspect.measure',dict(body=name)),
    ],source=path)
    assert sketch['status']=='solved' and sketch['dof']==0
    assert Counter(c['type'] for c in sketch['curves'])==dict(line=11,spline=23,conic=3)
    assert all(c['fixed'] and not c['construction'] for c in sketch['curves'])
    areas=sorted(p['area_mm2'] for p in sketch['profiles'])
    np.testing.assert_allclose(areas,[*FART_HOLES_MM2,9512.53],rtol=0,atol=1e-4)
    body,=measure['bodies']
    assert body['closed'] and abs(body['volume_mm3']-FART_VOLUME_MM3)<.001
    np.testing.assert_allclose([body['bbox']['min'],body['bbox']['max']],
                               [[-1.4,40.35,-66.141566],[1.4,198.140712,55.039491]],rtol=0,atol=.001)

def check_pack(files,code):
    assert len(files)==4 and {Path(k).suffix for k in files}=={'.sc','.3mf','.png','.txt'}
    get=lambda ext:next(v for k,v in files.items() if k.endswith(ext))
    pic=get('.png')
    assert pic.startswith(b'\x89PNG') and struct.unpack('>II',pic[16:24])==(1024,1024)
    guide=get('.txt').decode()
    assert code in guide and 'https://workshop.solidcraft.io/publish' in guide
    assert 'mrgreen' in guide and 'WC2/' not in guide
    if code=='WV1-FART':
        assert 'Fart Tail' in guide and 'Original vane by mrgreen' in guide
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
                if code=='WV1-FART':check_fart_mesh(root)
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
        ('WV1-SMILEY','#FFDF00',dict(tail='community',community_vane='smiley')),
        ('WV1-SHAMROCK','#159657',dict(tail='community',community_vane='shamrock')),
        ('WV1-FART','#FFDF00',dict(tail='community',community_vane='fart')),
        ('WV1-ROUND-GOLD','#FFDF00',dict(tail='custom')),
        ('WV1-PENNANT-INK-GO','#263854',dict(tail='custom',vane_shape='pennant',vane_colour='ink',vane_text='go')),
        ('WV1-SHIELD-CORAL-WIND','#EF5849',dict(tail='community',community_vane='code',vane_code='wv1-shield-coral-wind')),
    ]
    for i,(code,colour,settings) in enumerate(cases):
        dest=h.home/f'v{i}.sc'
        response=h.cmd([create(settings)],source=src if src.exists() else None,out=[dest])[0]['result']
        assert response['vane_code']==code and response['code'].split('/')[15]==code
        assert response['settings']['pole_mm']==28.4 and response['settings']['style']=='web'
        assert len(response['parts'])==15
        if code=='WV1-FART':
            pasted=create(dict(tail='community',community_vane='code',vane_code=code.lower()))
            loaded=h.entry(dict(mode='code',code=response['code']),'air')
            for command in (pasted,loaded):
                restored=h.cmd([command])[0]['result']
                assert restored['code']==response['code'] and restored['vane_code']==code
                assert restored['settings']['tail']=='community' and restored['settings']['community_vane']=='fart'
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
        if code=='WV1-FART':check_fart_native(h,native)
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
                    assert conf['filament_colour'][2]==colour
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
