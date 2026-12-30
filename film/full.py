from pathlib import Path
import math,json,subprocess as sp,sys
exe=Path(sys.argv[1])
folder=Path(__file__).parent
playlist=folder/'combine.txt'
playlist.write_text("ffconcat version 1.0\nfile plain.mp4\nfile mount.mp4\n",encoding='ascii')
raw=';FFMETADATA1\ntitle=WindCraft • Double sunflower • Complete assembly\nartist=WindCraft\n'
duration=0
for k,prefix in [('plain','A'),('mount','D')]:
    tracks=json.loads((folder/(k+'-shots.json')).read_text())
    for i,step in enumerate(tracks['timeline'],1):
        a,b=duration+step['start'],duration+step['start']+step['time']
        raw+=f"[CHAPTER]\nTIMEBASE=1/1000\nSTART={round(1000*a)}\nEND={round(1000*b)}\ntitle={prefix}{i:02d}. {step['heading']}\n"
    duration+=tracks['total']
cue=folder/'combine-chapters.txt'
cue.write_text(raw,encoding='utf8')
out=folder/'Full assembly.mp4'
def run(arg):
    return sp.run([exe,'-loglevel','error','-nostdin','-xerror','-y']+arg,check=True,stdout=sp.PIPE).stdout
run(['-f','concat','-safe','1','-i',playlist,'-f','ffmetadata','-i',cue,'-map','0:v:0','-c:v','copy','-map_metadata','1','-map_chapters','1','-movflags','+faststart',out])
def frames(p):
    data=run(['-i',p,'-an','-map','0:v:0','-f','framemd5','-']).decode()
    return [l.rsplit(',')[-1] for l in data.splitlines() if not l.startswith('#')]
expected=frames(folder/'plain.mp4')+frames(folder/'mount.mp4')
assert len(expected)==3627 and expected==frames(out)
ch=run(['-i',out,'-map_metadata','0','-f','ffmetadata','-'])
assert ch.count(b'[CHAPTER]')==24 and b'A01.' in ch and b'D11.' in ch
print(out, out.stat().st_size, 'bytes;',len(expected),'frames match, 24 chapters,',duration,'s')
