"""Verify every video frame and navigation point. No media or external traffic required."""
import json,re,sys,subprocess,hashlib
from pathlib import Path
src=Path(__file__).parent
exe=Path(sys.argv[1])
for k in sys.argv[2:]:
    movie=src/(k+'.mp4')
    doc=json.loads((src/(k+'-shots.json')).read_text())
    r=subprocess.run([exe,'-nostdin','-hide_banner','-xerror','-i',movie,'-an','-map','0:v:0','-progress','pipe:1','-nostats','-f','null','-'],capture_output=True,check=True)
    s=r.stderr.decode('utf-8','replace').split('Stream mapping:',1)[0]
    info=r.stdout.decode()
    assert 'Video: h264' in s and '1920x1080' in s and 'yuv420p' in s and '30 fps' in s,s[:2000]
    assert 'Audio:' not in s and re.search(r'progress=end',info),info[-300:]
    chapters=re.findall(r'Chapter #0:\d+: start ([\d.]+), end ([\d.]+)',s)
    assert len(chapters)==len(doc['timeline']),(chapters,s[:800])
    for (a,b),c in zip(chapters,doc['timeline']):
        assert abs(float(a)-c['start'])<.002 and abs(float(b)-c['start']-c['time'])<.002,(a,b,c)
    assert int(re.findall(r'^frame=(\d+)',info,re.M)[-1])==doc['n']
    raw=movie.read_bytes()
    assert 0<raw.find(b'moov')<raw.find(b'mdat')
    t=next(c for c in doc['timeline'] if c['id']=={'plain':'middle','steel':'nut','keyed':'key','mount':'spindle'}[k])
    subprocess.run([exe,'-loglevel','error','-nostdin','-y','-ss',str(t['start']+.68*t['time']),'-i',movie,'-vf','scale=896:504','-frames:v','1',src/(k+'-decode.png')],capture_output=True,check=True)
    print(k,'OK',doc['n'],len(chapters),'chapters',doc['total'],hashlib.sha256(raw).hexdigest(),flush=True)
