"""WindCraft 2.4 printable shaft validation with native mill, manifold3d and trimesh.
Pass --out <scratch> to keep the three assembled mesh sets for visualisation.
"""
from pathlib import Path
import itertools, json, math, sys, os, subprocess, argparse
import numpy as np
ROOT=Path(__file__).resolve().parents[1]
sys.path.append(str(ROOT/'work'/'deps'))
import manifold3d as md
import trimesh
MILL=ROOT/'target'/'release'/('mill.exe' if os.name=='nt' else 'mill')
XKEY="Axle key"
YOKE="Swivel yoke"
D8="D8 printed axle"
D79="D7.9 printed axle"

def near(actual,expected,tol=.001):
    assert np.allclose(actual,expected,rtol=0.,atol=tol),(actual,expected,tol)

def solid(v,f):
    m=md.Manifold(md.Mesh64(np.array(v,dtype=np.float64),np.array(f,dtype=np.uint64)))
    assert m.status()==md.Error.NoError and m.volume()>0 and len(m.decompose())==1,m.status()
    return m

def fit(a,b,minimum=0.):
    v=a^b
    assert v.status()==md.Error.NoError and abs(v.volume())<.00001,(v.status(),v.volume(),a.bounding_box(),b.bounding_box())
    if minimum:
        distance=a.min_gap(b,minimum+1.)
        assert distance>=minimum-1e-5,(distance,minimum)

def parts(kit):
    return {p['name']:p['mesh'] for p in kit['parts']}

def test_mesh(m):
    v=np.asarray(m['vertices'])
    f=np.asarray(m['triangles'])
    obj=trimesh.Trimesh(v,f,process=False)
    assert obj.is_watertight and obj.is_winding_consistent and obj.is_volume and obj.body_count==1
    return solid(v,f)

def shape(shapes,n):
    return np.ptp(np.array(shapes[n]['vertices']),axis=0)

def closure(items,bodies,shaft,head,r):
    a=items[shaft]
    v=np.asarray(a['vertices'])
    near([min(v[:,2]),max(v[:,2]),min(v[:,0])],[-43.,head+4,0.4-r])
    core=v[v[:,2]<head-.001]
    near(np.max(np.linalg.norm(core[:,:2],axis=1)),r)
    assert np.max(np.linalg.norm(core[:,:2],axis=1))<=r+1e-6
    section=core[np.isclose(core[:,2],-36.05)]
    near([min(section[:,0]),max(section[:,0]),min(section[:,1]),max(section[:,1])],[.4-r,r,-r,r])
    ring=section[np.argsort(np.arctan2(section[:,1],section[:,0]))]
    x,y=ring[:,:2].T
    X,Y=np.roll(x,-1),np.roll(y,-1)
    cross=x*Y-y*X
    area=.5*sum(cross)
    inertia=sum(cross*(y*y+y*Y+Y*Y))/12
    assert inertia>math.pi*(2*r-.4)**4/64 and area>math.pi*(r-.2)**2
    # Slot faces have a constant Z station. The sides meet the round
    # shank at ±2.45. Check both the narrow strip and the radial wall.
    shoulder=core[np.isclose(core[:,2],-38.95)]
    assert len(shoulder)==len(section)>30
    for ring in [section,shoulder]:
        edge=ring[np.isclose(abs(ring[:,1]),2.45)]
        assert len(edge)==4
        near(min(edge[:,0])-(.4-r),.747,.01)
    assert r-2.45>=1.49
    key=items[XKEY]
    verts=np.array(key['vertices'])
    near(np.min(verts[:,2]),-38.70)
    near(np.max(verts[:,2]),-36.30)
    near(np.ptp(verts,axis=0),[13.6,7.2,2.4])
    # The drive passage in the yoke occupies z −36 to −8.
    yoke=np.asarray(items[YOKE]['vertices'])
    end=float(np.min(yoke[yoke[:,1]>-9,2]))
    near(end,-36)
    near(end-np.max(verts[:,2]),.30)
    near(end-(-38.95+2.4),.55)
    u=np.maximum(0,(3.75-verts[:,0])/8.)
    shift=.625*np.where(u>1.,1.+1.5*(u-1.),.5*u*u*(3-u))
    verts[:,1]-=shift*np.sign(verts[:,1])
    assert np.min(np.abs(verts[verts[:,0]<-4.25+.00001,1]))>.1
    pin=solid(verts,key['triangles'])
    # Actual insertion, with both prongs pinched, then opposing pull stops
    # with relaxed barbs. Geometric checks, not a fatigue or force test.
    for offset in np.arange(11.25,-.01,-.25):
        for target in [bodies[shaft],bodies[YOKE]]:
            fit(pin.translate((float(offset),0,0)),target,.09)
    for offset in (-2.,2.):
        assert (bodies[XKEY].translate((offset,0,0))^bodies[shaft]).volume()>.05
    print(shaft,round(area,3),'mm2',round(inertia,3),'mm4. 46 key positions and both catches passed.',flush=True)

def run(out):
    types=['plain','keyed','steel','single']
    configs=[dict(construction='air',bearing=kind!='plain',keyed=kind in ['keyed','single'],
                  gap=12 if kind=='plain' else 10,pole_mm=24.3,double=kind!='single') for kind in types]
    args='\n'.join(json.dumps(c) for c in configs)+'\n'
    result=subprocess.run([str(MILL)],input=args.encode(),capture_output=True,check=True)
    kit={kind:json.loads(line) for kind,line in zip(types,result.stdout.splitlines(),strict=True)}
    if out:
        out.mkdir(parents=True,exist_ok=True)
        for k,q in kit.items():
            (out/(k+'.json')).write_text(json.dumps(q,separators=(',',':')),encoding='utf-8')
    data={k:parts(q) for k,q in kit.items()}
    for k in ('steel','keyed'):
        diff=set(data[k])-set(data['steel' if k=='keyed' else 'keyed'])
        assert diff==({D79,XKEY} if k=='keyed' else {'M8x100 axle bolt DIN 931','M8 locknut DIN 985','M8 washer ISO 7089'})
    common=set(data['keyed']) & set(data['steel'])
    assert len(common)==15
    for name in common: assert data['keyed'][name]==data['steel'][name],name
    print(len(common),'common meshes preserved between the keyed and steel bearing versions')
    for k,items in data.items():
        bodies={n:test_mesh(m) for n,m in items.items()}
        for n,p in itertools.combinations(items,2):
            try: fit(bodies[n],bodies[p])
            except AssertionError as e:raise AssertionError((k,n,p,e))
        print(k,len(items),'solids,',math.comb(len(bodies),2),'pair checks',flush=True)
        if k=='steel':continue
        keyed=k!='plain'
        twin=k!='single'
        head=46.6 if k=='plain' else (52 if twin else 22)
        r=3.95 if keyed else 4.
        axle=D79 if keyed else D8
        closure(items,bodies,axle,head,r)
        near(shape(items,axle),[8.75 if keyed else 8.8,15.2,head+47.])
        shaft=bodies[axle]
        fit(shaft,bodies[YOKE],.29 if keyed else .24)
        if keyed:
            for side in ['Front','Rear'] if twin else ['Front']:
                ring=bodies[side+' W 608-2RS1']
                fit(shaft,ring,.045)
                for offset in range(0,90,2): fit(shaft,ring.translate((0,0,-offset)),.045)
                rotor=next(n for n in bodies if n.startswith(side+' sunflower'))
                # The outer race deliberately sits on the floor, axial gap = 0.
                # Check the cylindrical wall separately over the middle 4 mm.
                near(bodies[rotor].min_gap(ring,.5),0.)
                z0=ring.bounding_box()[2]
                probe=md.Manifold.cylinder(4.,11.,quality=256).translate((0,0,z0+1.5))
                fit(bodies[rotor],probe,.074)
                near(bodies[rotor].min_gap(probe,.3),.075,.001)
                near(shape(items,side+' W 608-2RS1'),[22.,22.,7.],.01)
            for n in ['Middle 608 support','Rear 608 support'] if twin else ['Rear 608 support']:
                fit(bodies[n],shaft,.24)
            near(shape(items,'608 nose cap')[2],14 if twin else 8)
            near(shape(items,'Rear 608 support')[2],15)
            if twin:near(shape(items,'Middle 608 support')[2],17)
        else:
            near(shape(items,'Middle thrust sleeve')[2],11.6)
            near(shape(items,'Rear thrust sleeve')[2],7.8)
            for n in ['Front sunflower 12 CCW','Rear sunflower 14 CW']:
                fit(shaft,bodies[n],.249)
        if twin:
            f=bodies['Front sunflower 12 CCW']
            r=bodies['Rear sunflower 14 CW']
            # Opposite rotations, 72 samples per revolution.
            for angle in range(0,360,5):
                ff=f.rotate((0,0,angle))
                rr=r.rotate((0,0,-angle))
                fit(ff,rr,9.99 if keyed else 11.99)
                fit(rr,bodies[YOKE],7.99)
                if keyed:
                    fit(ff,bodies['Middle 608 support'],.79)
                    fit(rr,bodies['Rear 608 support'],.79)
                    fit(ff,bodies['608 nose cap'],1.34)
                else:
                    fit(ff,bodies['Middle thrust sleeve'],.199)
                    fit(rr,bodies['Rear thrust sleeve'],.199)
                    fit(ff,bodies['Plain nose cap'],.199)
    a=kit['keyed']['report']
    b=kit['steel']['report']
    assert a['shaft_deflection_mm']>30*b['shaft_deflection_mm']
    near(b['clearance_margin_mm']-a['clearance_margin_mm'],.55+(.5*153+.5*180)*.1/6.4)
    for k in types:
        r=kit[k]['report']
        print(k, {n:r[n] for n in ['clearance_margin_mm','shaft_deflection_mm','shaft_stress_mpa','stock_mount_margin_mm']})
    print('PASS. Geometric checks only. Test physical fit and retention.')
if __name__=='__main__':
    p=argparse.ArgumentParser()
    p.add_argument('--out',type=Path)
    run(p.parse_args().out)
