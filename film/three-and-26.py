"""WindCraft • one breeze, two jobs.

Generate the animated objects from a clean Blender file. The stock wind
turbine is an original illustration. Sun Garden is the real 180 mm kit
in film/model-data.txt. Dimensions of each object are scaled separately.
Run with: blender --background --factory-startup --python film/three-and-26.py -- --output work/compare
"""
import argparse, base64, json, math, sys, zlib
from pathlib import Path
import bpy
from mathutils import Vector
from math import cos, sin, sqrt, pi, tau, radians

def options():
    p = argparse.ArgumentParser()
    p.add_argument('--output', type=Path, default=Path('work/compare'))
    p.add_argument('--frames', default='0', help='zero-based list or start:end, end excluded')
    p.add_argument('--width',type=int, default=1920)
    p.add_argument('--samples',type=int,default=16)
    p.add_argument('--cpu',action='store_true')
    p.add_argument('--save',action='store_true')
    return p.parse_args(sys.argv[sys.argv.index('--')+1:] if '--' in sys.argv else [])

a=options()
out=a.output.resolve()
out.mkdir(parents=True,exist_ok=True)
here=Path(__file__).resolve().parent
FPS=30
COUNT=FPS*8
s=bpy.data.scenes.new('WindCraft | One breeze')
bpy.context.window.scene=s
s.render.engine='CYCLES'
s.render.film_transparent=True
s.render.resolution_x=a.width
s.render.resolution_y=round(a.width*9/16)
s.render.resolution_percentage=100
s.render.image_settings.file_format='PNG'
s.render.image_settings.color_mode='RGBA'
s.render.image_settings.compression=11
s.render.fps=FPS
s.render.use_persistent_data=True
s.render.use_motion_blur=True
s.render.motion_blur_shutter=.25
s.frame_start=1
s.frame_end=COUNT
s.cycles.samples=a.samples
s.cycles.max_bounces=4
s.cycles.diffuse_bounces=2
s.cycles.glossy_bounces=2
s.cycles.use_denoising=True
s.cycles.use_adaptive_sampling=True
s.cycles.adaptive_threshold=.055
s.cycles.adaptive_min_samples=4
s.cycles.use_animated_seed=False
s.cycles.seed=514
s.cycles.blur_glossy=.6
s.cycles.sample_clamp_indirect=4.0
s.cycles.pixel_filter_type='BLACKMAN_HARRIS'
s.cycles.filter_width=1.38
s.view_settings.view_transform='Khronos PBR Neutral'
s.view_settings.exposure=-.25
gpu=False
if not a.cpu:
    pref=bpy.context.preferences.addons['cycles'].preferences
    try:
        pref.compute_device_type='OPTIX'
        pref.refresh_devices()
        for d in pref.devices:
            d.use=(d.type=='OPTIX')
            if d.use:
                gpu=True
                print('Renderer',d.name,flush=True)
    except TypeError:
        pass
s.cycles.device='GPU' if gpu else 'CPU'
if gpu:s.cycles.denoiser='OPTIX'
else:
    s.render.threads_mode='FIXED'
    s.render.threads=8

def rgb(code):
    vals=[int(code.lstrip('#')[i:i+2],16)/255 for i in [0,2,4]]
    return tuple(x/12.92 if x<.04045 else ((x+.055)/1.055)**2.4 for x in vals)
def mat(name,c,rough=.37,metal=.025):
    m=bpy.data.materials.new(name)
    if bpy.app.version<(5,0,0):m.use_nodes=True
    v=m.node_tree.nodes.get('Principled BSDF').inputs
    v['Base Color'].default_value=rgb(c)+(1,)
    m.diffuse_color=rgb(c)+(1,)
    v['Roughness'].default_value=rough
    v['Metallic'].default_value=metal
    return m
def add(label,data=None,parent=None):
    o=bpy.data.objects.new(label,data)
    s.collection.objects.link(o)
    o.parent=parent
    return o
def mesh(name,verts,faces,material,parent=None,smooth=True):
    geo=bpy.data.meshes.new(name)
    geo.from_pydata(verts,[],faces)
    geo.update()
    geo.materials.append(material)
    if smooth:
        geo.shade_smooth()
        geo.set_sharp_from_angle(angle=radians(35))
    return add(name,geo,parent)
def bevel(o,bw,n=3):
    md=o.modifiers.new('Round edges','BEVEL')
    md.width=bw
    md.segments=n
    md.harden_normals=True
    md.limit_method='ANGLE'
    md.angle_limit=radians(34)
    md=o.modifiers.new('Faces','WEIGHTED_NORMAL')
    md.keep_sharp=True
def lathe(name,rings,material,parent,axis='y',center=(0,0,0),n=96):
    # A closed solid, in ascending axial order. A ring is (distance, radius).
    verts=[]
    faces=[]
    for i,(ax,r) in enumerate(rings):
        for j in range(n):
            angle=tau*j/n
            x,y=r*cos(angle),r*sin(angle)
            verts.append((x,ax,-y) if axis=='y' else (x,y,ax))
            k=(j+1)%n
            if i:faces.append(((i-1)*n+j,(i-1)*n+k,i*n+k,i*n+j))
    faces.extend([tuple(reversed(range(n))),tuple(range((len(rings)-1)*n,len(rings)*n))])
    o=mesh(name,verts,faces,material,parent)
    o.location=center
    return o
def block(name,center,dims,material,parent,b=.01):
    x,y,z=(v/2 for v in dims)
    verts=[(-x,-y,-z),(x,-y,-z),(x,y,-z),(-x,y,-z),(-x,-y,z),(x,-y,z),(x,y,z),(-x,y,z)]
    faces=[(3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)]
    o=mesh(name,verts,faces,material,parent)
    o.location=center
    if b:bevel(o,b,4)
    return o

# Our 180 mm Sun garden assembly. Convert the manufacturer's Y-up,
# Z-towards-viewer convention into Blender coordinates, preserving handedness.
payload=json.loads(zlib.decompress(base64.b64decode((here/'model-data.txt').read_bytes())))
kit=payload['options']['plain']
assert kit['diameter']==180 and '/180/85/12/14/' in kit['code']
mm=4.17/90
garden=add('02  |  WindCraft Sun garden')
garden.location=(5.18,0,.91)
stem=add('WindCraft  |  Fixed mast')
stem.location=(5.18,0,.91)
assembly=add('Fixed axle',parent=garden)
assembly.location=(0,-22*mm,0)
parts={}
for tag,key in kit['links'].items():
    if tag=='gauge':continue
    part=payload['shapes'][key]
    verts=part['full']['p']
    faces=part['full']['f']
    assert len(faces)%3==0
    m=mat(part['name'],part['color'],.44 if tag in ('front','rear','tail') else .34)
    p=mesh(part['name'],[(x*mm,-z*mm,y*mm) for x,y,z in verts],
           [faces[i:i+3] for i in range(0,len(faces),3)],m,assembly)
    if tag in ('mast','pole','swivel','socket'):
        p.parent=stem
        p.location.y=-22*mm
    if tag in ('tail','nose','mast','axle','yoke'):
        bevel(p,mm*.095,2)
    parts[tag]=p
assert '12 CCW' in parts['front'].name and '14 CW' in parts['rear'].name

# Commercial turbine, from smooth, twisted airfoil sections with a
# circular root. Blades are exact instances of one surface, 120° apart.
porcelain=mat('Porcelain | turbine shell','#F1F6FE',.29,.17)
pearl=mat('Pearl | blade coating','#F6FAFF',.33,.08)
orange=mat('Vermilion | tip flash','#E74A29',.32,.08)
gasket=mat('Shadow | seams','#334B60',.43,.22)
silver=mat('Hot dip zinc','#ABC0CD',.33,.42)
steel=mat('Steel | root','#D2E0EC',.30,.26)
blue=mat('Blue | nacelle','#19618D',.38,.26)
beacon=mat('Amber | beacon','#FA7117',.18,.1)
turbine=add('01  |  Commercial wind turbine')
turbine.location=(-5.05,0,.91)
turbine.rotation_euler.z=radians(22)
housing=add('Nacelle | tilted shaft',parent=turbine)
housing.rotation_euler.x=radians(-4)
rotor=add('Three blade hub',parent=housing)
tower=lathe('Tapered steel tower',[(-7.3,.267),(-.16,.154)],porcelain,turbine,'z',(0,.52,0))
for i,z in enumerate([-.29,-.49,-2.62,-4.99]):
    r=.155+(-.16-z)*.0158
    lathe('Tower joint %d'%i,[(z,r+.002),(z+.012,r+.002)],silver,turbine,'z',(0,.52,0))
lathe('Yaw bearing',[(-.296,.167),(-.193,.177)],steel,turbine,'z',(0,.52,0))
lathe('Yaw bearing seam',[(-.296,.168),(-.274,.168)],gasket,turbine,'z',(0,.52,0))
block('Nacelle',(0,.695,-.009),(.405,1.08,.373),porcelain,housing,.071)
block('Service panel',(0,1.21,.003),(.377,.116,.32),silver,housing,.043)
block('Service door',(0,1.261,.003),(.325,.021,.254),porcelain,housing,.007)
for sign in (-1,1):
    block('Nacelle stripe',(sign*.203,.724,-.065),(.007,.78,.035),blue,housing,.003)
    for k in range(7):
        block('Air vent',(sign*.204,.804+.035*k,.055),(.009,.015,.083),gasket,housing,.002)
block('Roof air intake',(0,.87,.185),(.244,.46,.085),steel,housing,.018)
for x in (-.082,.082):
    lathe('Sensor pole',[(.166,.010),(.30,.007)],silver,housing,'z',(x,1.09,0),24)
lathe('Beacon',[(.282,.023),(.308,.022),(.32,.016)],beacon,housing,'z',(.082,1.09,0),24)
lathe('Main bearing',[(.091,.163),(.18,.186),(.25,.18)],gasket,housing)
lathe('Spinner | blue seam',[(.127,.211),(.16,.211)],blue,housing)
lathe('Spinner | rim',[(.097,.217),(.135,.214)],steel,housing)
lathe('Hub cover',[(-.395,.015),(-.378,.07),(-.327,.13),(-.268,.167),(-.198,.195),(-.117,.213),(-.064,.219),(.09,.222),(.116,.218)],porcelain,rotor)
lathe('Nose seam',[(-.213,.1905),(-.207,.1935)],silver,rotor)

def blade():
    # r, chord, thickness/chord, twist, camber-line sweep.
    stations=[
        (.16,.180,1,16,0),(.30,.184,1,16,0),(.38,.193,.86,15,.004),
        (.51,.250,.59,14,.019),(.74,.348,.35,12,.052),(.92,.372,.285,10.6,.063),
        (1.2,.356,.24,8,.057),(1.6,.315,.225,6,.037),
        (2,.285,.20,4,.013),(2.6,.231,.186,2.4,-.01),
        (3,.197,.18,1.15,-.023),(3.5,.153,.174,.50,-.037),
        (3.85,.120,.154,-.6,-.057),(4.026,.091,.14,-1.1,-.078),
        (4.132,.056,.14,-1.5,-.102),(4.17,.007,.16,-1.8,-.123)]
    # Piecewise cubic interpolation with centred slopes.
    def sample(r):
        for i,row in enumerate(stations[:-1]):
            b=stations[i+1]
            if r>b[0]+1e-8:continue
            a=stations[max(0,i-1)];d=stations[min(i+2,len(stations)-1)]
            h=b[0]-row[0]
            t=(r-row[0])/h
            return [(1-t)**2*((1+2*t)*row[k]+t*h*(b[k]-a[k])/(b[0]-a[0]))+
                    t*t*((3-2*t)*b[k]-(1-t)*h*(d[k]-row[k])/(d[0]-row[0]))
                    for k in range(1,5)]
    n=48
    verts=[];faces=[];zones=[]
    for i,r in enumerate(sorted(set([.16+k*.04 for k in range(100)]+[4.145,4.157,4.165,4.17]))):
        c,th,angle,dx=sample(r);angle=radians(angle)
        blend=max(0,min(1,(r-.33)/.31))
        for j in range(n):
            phi=tau*j/n
            u=.5*(1+cos(phi))
            # The leading edge faces the rotation. Sweep, coning and twist
            # change smoothly from the cylindrical flange to the thin tip.
            a=1-u
            half=5*th*(.2969*sqrt(a)-.1260*a-.3516*a*a+.2843*a**3-.1036*a**4)
            foil=(1 if j<n/2 else -1)*half-.03*4*u*(1-u)
            x=c*(u-.5)
            y=c*(blend*foil+(1-blend)*.5*th*sin(phi))
            verts.append((dx+x*cos(angle)+y*sin(angle),-.024*r-.006*r*r+y*cos(angle)-x*sin(angle),r))
            if i:
                k=(j+1)%n
                faces.append(((i-1)*n+j,(i-1)*n+k,i*n+k,i*n+j))
                zones.append(1 if (r>3.918 or 3.557<r<3.718) else 0)
    faces.extend([tuple(reversed(range(n))),tuple(range(len(verts)-n,len(verts)))])
    ob=mesh('01 | blade A',verts,faces,pearl,rotor)
    ob.data.materials.append(orange)
    for polygon,zone in zip(ob.data.polygons,zones+[0,1]):
        polygon.material_index=zone
    return ob
first=blade()
for i in [0,1,2]:
    phi=i*tau/3
    part=add('01 | blade '+'ABC'[i],first.data,rotor) if i else first
    part.rotation_euler.y=phi
    for lower,upper,rad,m in [(.191,.226,.103,steel),(.226,.242,.097,gasket),(.242,.264,.098,porcelain)]:
        lathe('Pitch bearing',[(lower,rad),(upper,rad)],m,rotor,'z').rotation_euler.y=phi

# Soft skylight, low sun, grass bounce and a cool rim. The landscape and
# the captions are independent of these transparent, ray-traced frames.
s.world=bpy.data.worlds.new('Early summer')
if bpy.app.version<(5,0,0):s.world.use_nodes=True
sky=s.world.node_tree.nodes.get('Background')
sky.inputs['Color'].default_value=(.51,.68,.94,1)
sky.inputs['Strength'].default_value=.67
def light(name,kind,position,energy,tint,size=1):
    d=bpy.data.lights.new(name,kind)
    d.energy=energy
    d.color=tint
    if kind=='AREA':d.shape='DISK';d.size=size
    if kind=='SUN':d.angle=radians(size)
    o=add(name,d)
    o.location=position
    o.rotation_euler=(-Vector(position)).to_track_quat('-Z','Y').to_euler()
    return o
light('Sun','SUN',(-8,-7,11),3.0,(1,.91,.76),8.0)
light('Front','AREA',(2,-9,4),490,(1,1,.96),9.5)
light('Garden bounce','AREA',(11,-5,-.4),385,(1,.99,.84),7)
light('Edge','AREA',(6,5,8),1350,(1,.90,.70),6)
light('Meadow','AREA',(0,-3,-8),260,(.79,.96,.62),10)
cam=add('Garden and wind farm',bpy.data.cameras.new('Long lens comparison'))
cam.location=(0,-55,0)
cam.rotation_euler=(pi*.5,0,0)
cam.data.type='ORTHO'
cam.data.ortho_scale=20
s.camera=cam

# One cycle. The turbine makes one turn, each ring of the flower advances
# an integral number of petal pitches. Each resets with identical geometry.
# Speeds are gently varied for legibility and are not calibrated.
rotor.rotation_mode='XYZ'
for index in range(-1,COUNT+2):
    t=index/COUNT
    w=tau*t
    phase=t-.045*sin(w)-.004*sin(w*2)
    back=t-.037*(sin(w-.37)-sin(-.37))
    garden.rotation_euler.z=radians(-17+13*cos(w-1.11))
    rotor.rotation_euler.y=radians(-22)+tau*(t-.009*sin(w-.4))
    parts['front'].rotation_euler.y=radians(-8)-tau*6/12*phase
    parts['rear'].rotation_euler.y=radians(11)+tau*5/14*back
    for ob,axis in [(garden,2),(rotor,1),(parts['front'],1),(parts['rear'],1)]:
        ob.keyframe_insert('rotation_euler',index=axis,frame=index+1)
s.frame_set(1)
if a.save:
    bpy.ops.wm.save_as_mainfile(filepath=str(out/'WindCraft - 3 and 26.blend'),compress=True)
if ':' in a.frames:
    start,end=map(int,a.frames.split(':'))
    targets=range(start,end)
else:targets=[int(k) for k in a.frames.split(',')]
for index in targets:
    assert 0<=index<=COUNT
    target=out/('rotors-%04d.png'%index)
    if target.exists() and target.stat().st_size>10000 and len(targets)>8:continue
    print('FRAME',index,'of',COUNT,'in',out.name,flush=True)
    s.frame_set(index+1)
    s.render.filepath=str(target)
    bpy.ops.render.render(write_still=True,scene=s.name)
print('COMPLETE',a.frames,flush=True)
