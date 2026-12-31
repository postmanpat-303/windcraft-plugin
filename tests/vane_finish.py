"""Exercise the plugin and Save As using temporary profiles and generated designs."""
import argparse
import io
import json
from pathlib import Path
import xml.etree.ElementTree as ET
import zipfile
import u1_locations as loc

def share(h, source, tag):
    dst=h.home/(tag+'.zip')
    before=loc.t.sha(source)
    opts={'scope':'share'}
    frames,primary,_,after=h.cmd([loc.t.inspect,h.entry({},'share'),loc.export(dst,opts),loc.t.inspect],source=source)
    assert before==loc.t.sha(source)
    assert frames['timeline']==after['timeline']
    r=primary['result']
    files={Path(x).suffix:h.folder/x for x in [*r['files'],r['workshop']]}
    assert set(files)=={'.txt','.sc','.3mf','.png'}
    with zipfile.ZipFile(dst) as z:
        assert len(z.namelist())==4 and not z.testzip()
        for item in z.namelist():
            assert z.read(item)==files[Path(item).suffix].read_bytes()
    return files

def check_print(path):
    with zipfile.ZipFile(path) as z:
        root=ET.fromstring(z.read('3D/3dmodel.model'))
    assert len(root.findall('.//{*}item'))==1
    vertices=[tuple(float(e.attrib[c]) for c in 'xyz') for e in root.findall('.//{*}vertex')]
    assert {v[2] for v in vertices}=={0.,2.8,3.4}
    assert all(5<=v<=265 for point in vertices for v in point[:2])
    edges=set()
    for tri in root.findall('.//{*}triangle'):
        points=tuple(int(tri.attrib[k]) for k in ('v1','v2','v3'))
        assert len(set(points))==3
        for a,b in zip(points,points[1:]+points[:1]):
            assert (a,b) not in edges and a<len(vertices)
            edges.add((a,b))
    assert all((b,a) in edges for a,b in edges)
    return vertices

def test(h, out):
    out.mkdir(parents=True,exist_ok=True)
    for code in ('WV1-SMILEY','WV1-SHAMROCK','WV1-FART','WV1-ROUND-GREEN','WV1-SHIELD-CORAL-WIND','WV1-PENNANT-INK-GO'):
        doc=h.home/f'{code}.sc'
        opts=dict(tail='community',community_vane='code',vane_code=code,leaf_veins=True,pole_mm=28.4)
        build=h.cmd([h.entry(opts,'air')],out=[doc])[0]['result']
        assert build['vane_code']==code and int(build['code'].split('/')[3])&32
        assert build['settings']['leaf_veins'] is True
        print(code,'built',flush=True)
        a=share(h,doc,code)
        check_print(a['.3mf'])
        assert 'Leaf veins    On' in a['.txt'].read_text('utf8')
        assert code in a['.txt'].read_text('utf8')
        assert a['.png'].read_bytes().startswith(b'\x89PNG')
        (out/(code+'.png')).write_bytes(a['.png'].read_bytes())
        with zipfile.ZipFile(a['.sc']) as z:
            geom=json.loads(z.read('document.json'))
            assert geom['features'][-1]['name']=='WindCraft / Leaf veins'
            assert geom['features'][-1]['operation']=='join'
        # Editable standalone copies re-open as current geometry. They have
        # no project metadata, and must never advertise a stale recipe.
        # Save As cannot read paint, so compare geometry and join instead.
        inspect=('document.inspect',dict(timeline='summary',bodies=True,measure=False,sketches=False))
        ins,saved,_=h.cmd([inspect,h.entry({'name':'Reopened'},'share'),
                          loc.export(h.home/('reopen-'+code+'.zip'),dict(scope='share',name='Reopened'))],source=a['.sc'])
        assert len(ins['bodies'])==1 and not any(f.get('error') for f in ins['timeline'])
        m=saved['result']
        assert m['code'] is None
        text=(h.folder/m['workshop']).read_text('utf8')
        assert 'WV1-' not in text and 'Leaf veins    On' in text
        p=next(h.folder/f for f in m['files'] if f.endswith('.3mf'))
        check_print(p)
        with zipfile.ZipFile(h.home/('reopen-'+code+'.zip')) as z:
            u=next(n for n in z.namelist() if n.endswith('.3mf'))
            assert check_print(io.BytesIO(z.read(u)))==check_print(p)
        print(code,'OK, joined, reopened, shared and saved in both forms',flush=True)

if __name__=='__main__':
    args=argparse.ArgumentParser(description=__doc__)
    args.add_argument('--reviewed',required=True)
    args.add_argument('--companion',required=True)
    args.add_argument('--out',type=Path,default=Path('work/vein-samples'))
    opt=args.parse_args()
    test(loc.setup(opt.reviewed,opt.companion),opt.out)
