from pathlib import Path
import subprocess as sp,sys
folder=Path(__file__).parent
exe=Path(sys.argv[1])
# Assemble a silent sample from the 3D shots. Preserve the movement of each part.
clips=[('plain',10.05,3.8,1.9),('plain',15.0,4.0,2.),('plain',20.02,4,2.),('plain',46.45,5,2.),('plain',52.8,2,1.25),('mount',18.55,4.35,2.1),('mount',24.16,4.4,2),('plain',60.15,3.1,1)]
cmd=[exe,'-nostdin','-v','error','-y']
fx=[]
for i,(k,start,dur,speed) in enumerate(clips):
    cmd+=['-ss',str(start),'-t',str(dur),'-i',str(folder/(k+'.mp4'))]
    fx.append(f'[{i}:v]crop=1920:762:0:112,scale=672:268:flags=lanczos,setsar=1,setpts=(PTS-STARTPTS)/{speed},fps=15[v{i}]')
fx.append(''.join(f'[v{i}]' for i in range(len(clips)))+f'concat=n={len(clips)}:v=1:a=0,split[w][a];[w]palettegen=stats_mode=diff:max_colors=250[pal];[a][pal]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle')
dest=folder/'Assembly preview.gif'
sp.run(cmd+['-filter_complex',';'.join(fx),'-loop','0',str(dest)],check=True)
sp.run([exe,'-v','error','-xerror','-i',dest,'-f','null','-'],check=True)
print(dest,dest.stat().st_size)
