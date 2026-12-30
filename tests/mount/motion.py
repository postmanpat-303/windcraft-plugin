from geometry import *
from collections import Counter
import math
collect()
out=sets['stake-leaf-240-8-true-false']
M=lambda label:solid[out[label]]
base=lambda selector,label:solid[sets[selector+'-leaf-240-8-true-false'][label]]
pole=base('pole','20mm pole sample 6mm cross hole')
clamp=base('clamp','Clamp fixed jaw')
counter=Counter()
minimum={}
def check(label,a,b,keepaway=0):
    ga,gb=a.bounding_box(),b.bounding_box()
    v=a^b
    assert v.status()==md.Error.NoError,(label,v.status())
    vol=v.volume()
    counter[label]+=1
    if abs(vol)>5e-6:
        raise AssertionError((label,vol,v.bounding_box()))
    if keepaway>0:
        q=a.min_gap(b,keepaway+1)
        assert q+0.001>=keepaway,(label,q,keepaway)
        minimum[label]=min(minimum.get(label,100),q)
def sweep_yaw():
    swivel=M("Swivel yoke")
    for deg in np.arange(0,360,3):
        def yaw(name):
            return M(name).translate((0,0,22)).rotate((0,float(deg),0)).translate((0,0,-22))
        check("All yaw angles, mast to yoke",yaw("Mast and 20mm socket"),swivel)
        check("All yaw angles, clip to yoke",yaw("Swivel key"),swivel,.7)
        dx=.22*math.cos(math.radians(deg*11))
        dz=.22*math.sin(math.radians(deg*11))
        check("Offset journal",yaw("Mast and 20mm socket").translate((dx,-.25,dz)),swivel,.055)
        check("Offset clip",yaw("Swivel key").translate((dx,-.25,dz)),swivel,.50)
        check("All yaw angles, mast to tail",yaw("Mast and 20mm socket"),M("Leaf tail"),6)
        check("All yaw angles, lower key to tail",yaw("Swivel key"),M("Leaf tail"),6)
    for distance in np.arange(0,51,1.0):
        check("Mast insertion",M("Mast and 20mm socket").translate((0,-distance,0)),swivel)
        check("Axle insertion",M("D8 printed axle").translate((0,0,distance)),swivel,.2)
        check("Tail insertion",M("Leaf tail").translate((0,0,-distance)),swivel,.25)
        check("Stake insertion",M("Ground stake").translate((0,-distance,0)),M("Mast and 20mm socket"))
        check("Clamp insertion",solid[sets["clamp-leaf-240-8-true-false"]['Clamp fixed jaw']].translate((0,-distance,0)),M("Mast and 20mm socket"))
        check("20 mm pole insertion",pole.translate((0,-distance,0)),M("Mast and 20mm socket"),.26)
    print('Yaw and openings passed')
def key_test():
    for name,h,seats in [
        ('Axle key',4,['D8 printed axle','Swivel yoke']),
        ('Swivel key',5.8,['Mast and 20mm socket','Swivel yoke']),
        ('Lower tail key',10.5,['Swivel yoke','Leaf tail']),
        ('Upper tail key',10.5,['Swivel yoke','Leaf tail']),
        ('Socket key',14.7,['Mast and 20mm socket','Ground stake']),
    ]:
        key=mesh[out[name]]
        dim=2 if name in ['Swivel key','Socket key'] else 1
        verts=key.vertices.copy(); c=key.bounds[:,dim].mean()
        b=h+.25; end=min(h-.25,10-h); span=b+end
        # Nominal inward deflection needed for 0.125 per side slip.
        force=.625
        u=np.maximum(0,(end-verts[:,0])/span)
        shift=force*np.where(u>1.,1.+1.5*(u-1.),.5*u*u*(3-u))
        verts[:,dim]-=shift*np.sign(verts[:,dim]-c)
        closed=md.Manifold(md.Mesh64(verts,key.faces.astype(np.uint64)))
        assert closed.status()==md.Error.NoError
        assert np.min(np.abs(verts[verts[:,0]<-b+1e-5,dim]-c))>.1,(name,'pin slit closed')
        for d in np.arange(0,2*h+4,.4):
            for other in seats:
                check(name+' compressed into '+other,closed.translate((d,0,0)),M(other),.09)
            if name=='Socket key':
                check(name+' through drilled pole',closed.translate((d,0,0)),pole,.27)
                check(name+' through clamp',closed.translate((d,0,0)),clamp,.09)
        # Withdraw the relaxed key by enough to engage the shoulder.
        test_target=seats[0]
        if name=='Lower tail key' or name=='Upper tail key':test_target='Swivel yoke'
        assert (M(name).translate((2,0,0))^M(test_target)).volume()>.05,name+' barb does not catch'
        assert (M(name).translate((-2,0,0))^M(test_target)).volume()>.05,name+' stop does not catch'
        strain=1.5*1.3*force/span**2
        print(name,'span',span,'mm, estimated strain (smooth rectangular beam)',round(strain*100,3),'%')
def rotors():
    def cutter(bore,h,z):
        return md.Manifold.cylinder(h,bore,quality=180).translate((0,0,z))
    for bearing in [True,False]:
        for dbl in [True,False]:
            for gap in [8,10,18]:
                labels=sets['stake-leaf-240-%s-%s-%s'%(gap,str(dbl).lower(),str(bearing).lower())]
                for back in ([0,14+gap] if dbl else [0]):
                    rotor=cutter(120,14,back)
                    if bearing:
                        rotor=rotor-cutter(9.75,16,back-1)-cutter(11.04,8,back+7)
                    else:
                        rotor=rotor-cutter(4.175,16,back-1)
                    for name,i in labels.items():
                        limit=0
                        if name=='Swivel yoke':limit=7.95
                        if name=='Mast and 20mm socket':limit=8
                        if name in ['Rear thrust sleeve','Middle thrust sleeve','Plain nose cap']:limit=.19
                        if name=='D8 printed axle':limit=.15
                        if name in ['Rear 608 support','Middle 608 support']:limit=.78
                        check('Rotor envelope to '+name,rotor,solid[i],limit)
    print('Rotor envelope passed')
sweep_yaw();key_test();rotors()
for k,n in counter.items():
    if k in minimum: print(n,k,round(minimum[k],4),'minimum mm')
print('TOTAL',sum(counter.values()),'no collisions')
