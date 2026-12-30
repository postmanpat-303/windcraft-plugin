"""Pack true-scale WindCraft assembly meshes and sealed longitudinal sections."""
import sys,json,base64,zlib,hashlib,subprocess
import numpy as np
from pathlib import Path
src=Path.cwd()
sys.path.append(str(src/'work/deps'))
import manifold3d as md
root=Path(__file__).resolve().parent
def pack(v,f):
    verts=np.asarray(v,dtype=np.float64)
    faces=np.asarray(f,dtype=np.uint32)
    assert verts.shape[1]==3 and faces.max()<65535
    return dict(p=np.round(verts,5).tolist(),f=faces.ravel().tolist())
def label(s):
    if s.startswith('D') or ' bolt ' in s: return 'axle'
    if 'nose cap' in s: return 'nose'
    if 'sunflower' in s: return 'front' if s.startswith('Front') else 'rear'
    if '2RS1' in s:return 'race1' if s.startswith('Front') else 'race2'
    if 'Middle' in s:return 'middle'
    if 'Rear' in s:return 'back'
    if 'Mast' in s:return 'mast'
    if 'pole sample' in s:return 'pole'
    if 'locknut' in s:return 'nut'
    if 'washer' in s:return 'washer'
    return {'Axle key':'key','Swivel yoke':'yoke','Leaf tail':'tail','Lower tail key':'tail1','Upper tail key':'tail2','Socket key':'socket','Swivel key':'swivel'}[s]
data=dict(shapes={},options={})
for design in ('plain','keyed','steel'):
    kit=json.loads((root.parent/'assembly'/(design+'.json')).read_text(encoding="utf-8"))
    cfg=kit['settings']
    out=data['options'][design]=dict(code=kit['code'],links={},gap=cfg['gap'],diameter=cfg['diameter'],pole=cfg['pole_mm'])
    for p in kit['parts']:
        tag=label(p['name'])
        part=p['mesh'];key=hashlib.sha256(json.dumps(part).encode()).hexdigest()[:10]
        assert tag not in out['links']
        out['links'][tag]=key
        if key in data['shapes']:continue
        v=np.asarray(part['vertices'],dtype=np.float64)
        f=np.asarray(part['triangles'],dtype=np.uint64)
        entry=data['shapes'][key]=dict(name=p['name'],normal=p['print'],tag=tag,full=pack(v,f),color=p['color'])
        if tag in ('nose','front','rear','race1','race2','middle','back','yoke','washer','nut','mast','pole'):
            body=md.Manifold(md.Mesh64(v,f))
            halves=body.split_by_plane((1.,0.,0.),0.)
            cut=min(halves,key=lambda m:m.bounding_box()[3])
            assert cut.status()==md.Error.NoError and cut.volume()>0 and cut.bounding_box()[3]<.00001
            assert abs(sum(m.volume() for m in halves)-body.volume())<.0001
            q=cut.to_mesh64()
            entry['cut']=pack(q.vert_properties[:,:3],q.tri_verts)
        # Show the actual cross-hole and spring tips from above or behind.
        planes={'tailSection':(2,-46.,1,('yoke','tail')),
                'swingSection':(1,-18.6,-1,('yoke','mast')),
                'socketSection':(1,-158.,-1,('mast','pole'))}
        for label0,(axis,origin,side,parts) in planes.items():
            if tag not in parts:continue
            body=md.Manifold(md.Mesh64(v,f))
            halves=body.split_by_plane(tuple(float(i==axis) for i in range(3)),origin)
            cut=max(halves,key=lambda m:side*(m.bounding_box()[axis]+m.bounding_box()[axis+3]))
            assert abs(sum(m.volume() for m in halves)-body.volume())<.0001
            assert cut.status()==md.Error.NoError and cut.volume()>0 and abs(cut.bounding_box()[axis+(3 if side<0 else 0)]-origin)<1.e-5
            q=cut.to_mesh64()
            entry[label0]=dict(**pack(q.vert_properties[:,:3],q.tri_verts),section=[axis,origin])
pilot=json.loads(subprocess.run([src/'target/release/mill.exe'],input=b'{"construction":"air","layout":"fit","bearing":false}\n',capture_output=True,check=True).stdout)
gauge=pilot['parts'][1]['mesh']
vals=np.array(gauge['vertices']);vals-=(vals.min(0)+vals.max(0))/2
assert '8.500' in pilot['parts'][1]['name'] and np.allclose(np.ptp(vals,axis=0),[29.,29.,14.])
data['shapes']['gauge']=dict(tag='gauge',full=pack(vals,gauge['triangles']),name='Plain 8.50 mm test bore',normal=[0,0,1],color='#e89919')
data['options']['plain']['links']['gauge']='gauge'
blob=json.dumps(data,ensure_ascii=False,separators=(',',':')).encode('utf-8')
(root/'model-data.txt').write_text(base64.b64encode(zlib.compress(blob,9)).decode('ascii'),encoding='ascii')
print(len(data['shapes']),'unique solids,',len(blob),'bytes of mesh data,',len(zlib.compress(blob,9)),'compressed.')
