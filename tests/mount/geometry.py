from pathlib import Path
import numpy as np
import manifold3d as md
import trimesh
import igl.copyleft.cgal as cgal
from collections import defaultdict
from itertools import combinations
import csv, sys
sets=defaultdict(dict)
parts={}
mesh={}
solid={}
for row in csv.reader(Path('index.csv').read_text().splitlines()):
    assembly,name,id=row
    sets[assembly][name]=id
    parts[id]=name
assert len(sets)==216 and len(parts)>=53,(len(sets),len(parts))
def load(id,dtype=np.float64):
    obj=Path(f'out/{id}.obj').read_text().splitlines()
    pts=np.array([p[2:].split() for p in obj if p.startswith('v ')],dtype=dtype)
    tri=np.array([p[2:].split() for p in obj if p.startswith('f ')],dtype=np.int64)-1
    _,color,buy,x,y,z=obj[0].split()
    m=trimesh.Trimesh(pts,tri,process=False)
    m.metadata.update(name=parts[id],color=color,buy=(buy=='true'),up=np.array([x,y,z],float))
    return m
def collect():
    for id in parts:
        m=load(id);mesh[id]=m
        solid[id]=md.Manifold(md.Mesh64(m.vertices,m.faces.astype(np.uint64)))
def checks():
    nbad=0;worst=10
    for id,name in parts.items():
        m=mesh[id]; mo=solid[id]
        assert m.is_watertight and m.is_volume and m.is_winding_consistent and m.body_count==1 and m.volume>0, name
        assert mo.status()==md.Error.NoError and len(mo.decompose())==1,(name,mo.status())
        for dtype in [np.float64,np.float32]:
            check=load(id,dtype)
            assert len(np.unique(check.vertices,axis=0))==len(m.vertices), (name,'duplicate')
            q=cgal.remesh_self_intersections(check.vertices,check.faces,detect_only=True,first_only=False)[2]
            if q.size:
                print(name,id,'self-intersections',dtype,len(q),q[:2])
                nbad+=1
        worst=min(worst,float(m.area_faces.min()))
        up=m.metadata['up']
        height=m.vertices@up
        on=np.abs(height[m.faces]-height.min())<1e-6
        bottom=on.all(axis=1)
        contact_area=m.area_faces[bottom].sum()
        if contact_area<0.7 and not m.metadata['buy']:
            print('bed adhesion?',id,name,contact_area);nbad+=1
        unsupported=(m.face_normals@up < -np.sqrt(0.5)-1e-4)&~bottom
        g=(2-m.euler_number)//2
        if not m.metadata['buy']:print(f'{name:26} V(cc)={m.volume*.001:7.3f} Bed={contact_area:7.1f} Slope>45={m.area_faces[unsupported].sum():6.1f} H={height.ptp() if hasattr(height,"ptp") else np.ptp(height):5.1f} G={g}')
    print(f'{len(parts)} solids checked, min area {worst:.7f} mm² and {nbad} issues')
    return nbad
def contacts():
    done=set(); errors=0
    for a,out in sets.items():
        for i,j in combinations(sorted(out.values()),2):
            if (i,j) in done: continue
            done.add((i,j))
            if np.any(np.minimum(mesh[i].bounds[1],mesh[j].bounds[1])-np.maximum(mesh[i].bounds[0],mesh[j].bounds[0])<0.00001):continue
            u=solid[i]^solid[j]
            if abs(u.volume())>1e-7:
                print('Overlap',parts[i],parts[j],a,u.volume(),u.bounding_box())
                errors+=1
    print(f'{len(done)} pairs in {len(sets)} configurations, {errors} volumetric collisions')
    return errors
if __name__=='__main__':
    collect();sys.exit(checks()+contacts())
