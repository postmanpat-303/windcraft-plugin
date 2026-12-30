"""SolidCraft integration tests using an isolated, temporary plugin directory.
Only executes this project's build after the dry run has confirmed its scope.
"""
import json,subprocess,sys,os,tempfile,shutil,hashlib,zipfile
from pathlib import Path
from manifest import ROOT,PACKAGE
WORK=ROOT/'work'
ZIP=ROOT/'dist/WindCraft-1.0.0.zip'
class Host:
    def __init__(self):
        self.home=Path(tempfile.mkdtemp(prefix='host-',dir=WORK))
        self.plugins=self.home/'plugins'
        self.plugins.mkdir()
        self.env=os.environ.copy()
        self.env.update(LOCALAPPDATA=str(self.home/'local'),APPDATA=str(self.home/'roaming'),
                        SOLIDCRAFT_SETTINGS_DIR=str(self.home/'settings'),SOLIDCRAFT_RECOVERY_DIR=str(self.home/'recovery'))
        self.cli=['solidcraft-cli','--plugins-dir',str(self.plugins),'--keep-plugin-approvals']
    def cmd(self,steps,source=None,out=(),succeed=True):
        args=[*self.cli,'run','-','--results']
        if source:args+=['--in',str(source)]
        steps=list(steps)
        for path in out:
            if Path(path).suffix.lower()=='.sc':
                steps.append(('file.save',{'path':str(Path(path).resolve())}))
            else:args+=['--out',str(path)]
        p=subprocess.run(args,input=json.dumps([{'command':i,'params':v} for i,v in steps]).encode(),capture_output=True,env=self.env,cwd=ROOT)
        if succeed and p.returncode!=0:raise ValueError((p.returncode,p.stdout[-1200:],p.stderr[-1200:]))
        if not succeed and p.returncode==0:raise ValueError('Expected the host to reject these steps')
        return json.loads(p.stdout)
    def inspect(self):
        plan=self.cmd([('plugin.install',{'path':str(ZIP),'dry_run':True})])[0]
        self.plan=plan
        return plan
    def install(self):
        plan=self.inspect()
        with zipfile.ZipFile(ZIP) as z:
            for n in z.namelist():
                assert (n in ['windcraft.wasm','windcraft.svg','plugin.json'] or (n.startswith('tiles/') and n.endswith('.png'))) and '..' not in n
                assert z.read(n)==(PACKAGE/n).read_bytes()
            manifest=json.loads(z.read('plugin.json'))
        assert plan['id']==manifest['id']=='windcraft'
        assert plan['archive']==hashlib.sha256(ZIP.read_bytes()).hexdigest()
        assert set(manifest['capabilities'])=={'commands@0.2','dialog@0.1','storage@0.1'}
        assert set(manifest['runtime']['commands'])=={'storage.get','storage.set','document.inspect','timeline.add','timeline.delete','view.fit'}
        assert not manifest['runtime'].get('permissions')
        self.approval=plan['approval']
        result=self.cmd([('plugin.install',{'path':str(ZIP),'approval':plan['approval'],'archive':plan['archive'],
                  'approve':{key:manifest['runtime']['limits'][key] for key in ('fuel','memory_mib')}})])[0]
        assert result['id']=='windcraft'
        assert (self.plugins/'windcraft'/'windcraft.wasm').is_file()
        return result
    def entry(self,params,entry='design',preview=False):
        return ('plugin.run',dict(path=str(self.plugins/'windcraft'),approval=self.approval,entry=entry,params=params,preview=preview))
if __name__=='__main__':
    h=Host()
    print('isolated dir',h.home)
    if 'install' in sys.argv:
        print(json.dumps(h.install(),indent=2)[:900])
        r=h.cmd([h.entry({})],out=[h.home/'test.sc'])
        print(r[0].keys(),r[0]['result']['code'])
    else:print(json.dumps(h.inspect(),indent=2)[:2200])
