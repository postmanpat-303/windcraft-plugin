"""Noninteractive Windows integration tests, isolated from the installed plugin and its settings.

python tests/folder_picker.py --zip <WindCraft-2.7.0.zip> --archive <sha256> --approval <approval> --cli <solidcraft-cli.exe>
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import zipfile

BASE=Path(__file__).resolve().parents[1]
TOOLS=BASE/'tools/folder_picker'
sys.path.insert(0,str(TOOLS))
import build


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--zip',type=Path,required=True)
    parser.add_argument('--archive',required=True)
    parser.add_argument('--approval',required=True)
    parser.add_argument('--cli',type=Path,required=True)
    parser.add_argument('--render',action='store_true',help='Render the hidden form offscreen to build/form.png')
    args=parser.parse_args()
    scratch=TOOLS/'build'
    scratch.mkdir(exist_ok=True)
    assert scratch.resolve().parent==TOOLS
    with tempfile.TemporaryDirectory(dir=scratch,prefix='qa-') as td:
        folder=Path(td).resolve()
        assert folder.parent==scratch
        tests(folder,args)


def tests(out,args):
    cli=args.cli.resolve()
    archive=args.archive.lower()
    approval=args.approval.lower()
    package=out/build.ARCHIVE
    shutil.copyfile(args.zip,package)
    build.build(out,package,archive,approval,cli)
    fixture=out/'Fixture.exe'
    build.compile_exe(fixture,archive,approval,build.CLI_078,extra=TOOLS/'Fixture.cs')
    profile=out/'private'
    profile.mkdir()
    for sub in ['local','roaming','plugins','settings','temp']:
        (profile/sub).mkdir()
    (profile/'windcraft-temporary-profile').touch()
    start=profile/"Aperture & Studio"
    selected=profile/"Zoë's & Wind 風"
    child=selected/"Blades & bearings"
    child.mkdir(parents=True)
    start.mkdir()
    (start/'leave alone.txt').write_text('existing unrelated file')
    env=dict(os.environ,LOCALAPPDATA=str(profile/'local'),APPDATA=str(profile/'roaming'),
             TEMP=str(profile/'temp'),TMP=str(profile/'temp'),SOLIDCRAFT_SETTINGS_DIR=str(profile/'settings'))

    def execute(command, stdin=None, succeed=True):
        proc=subprocess.run(command,cwd=profile,input=stdin,env=env,capture_output=True,timeout=140,
                            creationflags=subprocess.CREATE_NO_WINDOW)
        if succeed!=(proc.returncode==0):raise RuntimeError((command,proc.returncode,proc.stdout[-1600:],proc.stderr[-1600:]))
        return proc.stdout

    def request(*steps):
        return json.loads(execute([cli,'--plugins-dir',profile/'plugins','--keep-plugin-approvals','run','-','--results'],
                           json.dumps([dict(command=cmd,params=params) for cmd,params in steps]).encode()))

    def call(entry,**opts):
        return ('plugin.run',dict(path=str(profile/'plugins/windcraft'),entry=entry,approval=approval,params=opts))

    def status(expected, latest=None, valid=True, available=True):
        a,b=request(('plugin.grants',{}),call('folder'))
        root=Path(a['grants'][0]['folders'][0]['folder'])
        assert a['grants'][0]['package_hash']==approval and a['grants'][0]['status']=='current'
        assert a['grants'][0]['folders']==[dict(name='plates',folder=str(root),read=False,write=True)]
        if valid: assert b['result']==dict(root=str(root),destination=str(expected))
        for name in (build.PICKER,build.LAUNCH):
            report=json.loads(execute([out/name,'--check',profile,cli]))
            assert report==dict(archive=available,root=str(root),destination=str(expected),synced=valid,
                                latest=str(latest) if latest else None),report
        assert request(('plugin.grants',{}),call('folder'))[0]==a

    def check(name):
        print(execute([fixture,profile,cli,name]).decode(errors='replace').strip(),flush=True)

    def verify(file):
        with zipfile.ZipFile(file) as z:
            assert z.testzip() is None
            assert b'WindCraft recipe WC2/' in z.read('3D/3dmodel.model')
        return hashlib.sha256(file.read_bytes()).hexdigest()

    def save(dest,style):
        result=request(call('air',style=style),call('plates',destination=str(dest)))[1]['result']
        assert result['destination']==str(dest)
        assert (dest/result['workshop']).is_file()
        return dest/result['file']

    # An empty profile must fail. The check never creates an approval.
    assert 'error' in json.loads(execute([out/build.PICKER,'--check',profile,cli],succeed=False))
    assert request(('plugin.grants',{}))==[dict(grants=[])]
    policy=dict(fuel=10_000_000_000,memory_mib=64,folders=[dict(name='plates',path=str(start),read=False,write=True)])
    pkg=dict(path=str(package),approval=approval,archive=archive,approve=policy)
    plan=request(('plugin.install',dict(dry_run=True,**pkg)))[0]
    assert plan['approval']==approval and plan['archive']==archive and not plan['installed']
    assert plan['permissions']==dict(clock=False,command_groups=[],files=[dict(name='plates',read=False,write=True)],
                                     input_folder=False,net=False)
    assert request(('plugin.install',pkg))[0]['installed']
    status(start,valid=False)
    # Quick saves and the two shortcuts must agree before the user ever
    # confirms an absolute display path with Change WindCraft folder.
    for mode,suffix in [('approved',''),('subfolder','Web/Blue')]:
        params={'save_to':mode}
        if suffix: params['subfolder']=suffix
        result=request(call('air',style='web'),call('plates',**params))[1]['result']
        expected=start/suffix
        latest=expected/result['file']
        assert result['destination'] is None and result['subfolder']==suffix
        assert request(call('folder'))[0]['result']==dict(root='',destination='',subfolder=suffix)
        assert verify(latest) and (expected/result['workshop']).is_file()
        status(expected,latest,valid=False)
    check('rollback')
    status(expected,latest,valid=False)
    check('sync')
    check('same')
    root_latest=next(start.glob('WindCraft - *.3mf'))
    status(start,root_latest)
    check('reject')
    check('rollback')
    status(start,root_latest)
    original=save(start,'sunflower')
    before=verify(original)
    check('move')
    status(selected)
    assert verify(original)==before and (start/'leave alone.txt').read_text()=='existing unrelated file'
    another=save(selected,'fan')
    status(selected,another)
    nested=save(child,'sunflower')
    # Other files, a mismatched checksum, and malformed names must never replace a genuine latest save.
    (child/'WindCraft - 9999 - Unrelated - 17AA5623.3mf').write_bytes(b'wrong CRC')
    (child/'WindCraft - Unrelated.3mf').write_bytes(nested.read_bytes())
    status(child,nested)
    if args.render:
        check('draw')
        shutil.copyfile(profile/'form.png',TOOLS/'build/form.png')
    # A stale display path must never be treated as the approved folder.
    request(call('folder',root=str(start)))
    status(selected,valid=False)
    package.rename(out/'other.zip')
    check('sync')
    status(selected,another,available=False)
    # Restore a different actual grant in this temporary profile and test missing and invalid ZIPs.
    (out/'other.zip').rename(package)
    assert request(('plugin.install',dict(replace=True,dry_run=True,**pkg)))[0]['approval']==approval
    assert request(('plugin.install',dict(replace=True,**pkg)))[0]['installed']
    check('sync')
    package.rename(out/'other.zip')
    check('missing')
    package.write_bytes(b'damaged archive')
    check('missing')
    status(start,original,available=False)
    assert verify(original)==before
    print("Passing isolated grants, pilot exports, matcher, rollback and status checks.",flush=True)


if __name__=='__main__':
    main()
