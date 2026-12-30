"""Regenerate all mount fixtures directly from the release source, then test them."""
from pathlib import Path
import os,subprocess,sys,shutil,tempfile
HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[1]
folder=ROOT/'work/mount-qa'
folder.mkdir(exist_ok=True,parents=True)
os.chdir(folder)
shutil.copy2(HERE/'check.rs',folder)
shutil.copy2(ROOT/'src/mount.rs',folder)
shutil.copytree(ROOT/'src/mount',folder/'mount',dirs_exist_ok=True)
env=os.environ.copy()
env['PYTHONPATH']=str(ROOT/'work/deps')+os.pathsep+env.get('PYTHONPATH','')
exe=folder/('check.exe' if os.name=='nt' else 'check')
subprocess.run(['rustc','--edition','2021','-O','check.rs','-o',exe],check=True)
for name,cmd in [('fixtures',[exe,'--export']),('solids',[sys.executable,HERE/'geometry.py']),('motion',[sys.executable,HERE/'motion.py'])]:
    with open(name+'.log','w',encoding='utf8') as file:
        subprocess.run(cmd,check=True,env=env,stdout=file)
    print(*Path(name+'.log').read_text(encoding='utf8').splitlines()[-2:],sep='\n',flush=True)
