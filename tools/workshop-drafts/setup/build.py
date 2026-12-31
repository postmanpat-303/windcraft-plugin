"""Reproduce the Windows wizard. Build the unchanged extension first.
No downloads and no writes to the browser or installed WindCraft."""
import argparse
from hashlib import sha256
import os
from pathlib import Path
import subprocess
import tempfile
import zipfile

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
VERSION = '1.1.0'
TITLE = f'WindCraft-Workshop-Setup-{VERSION}.exe'
ZIP = f'WindCraft-Workshop-drafts-{VERSION}.zip'
PIN = '4ac31c854f8b77155ba3faf8387e856d42002b764b06e570216e436f90c67ee6'


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def build(out, package, tests=False):
    if digest(package) != PIN:
        raise ValueError(f'Provide the exact published {ZIP}. No installer was made.')
    with zipfile.ZipFile(package) as z:
        if z.testzip() or sorted(z.namelist()) != ['LICENSE', 'manifest.json', 'open.js', 'windcraft.js']:
            raise ValueError('Unexpected helper payload.')
    compilers = sorted(p for env in ['ProgramFiles', 'ProgramFiles(x86)'] if env in os.environ
                       for p in Path(os.environ[env]).glob('Microsoft Visual Studio/*/*/MSBuild/Current/Bin/Roslyn/csc.exe'))
    if not compilers:
        raise RuntimeError('Use the Roslyn compiler included with Visual Studio Build Tools.')
    out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=out) as d:
        scratch = Path(d)
        env = {**os.environ, 'TEMP': d, 'TMP': d}
        def compile_cs(filename, sources, *flags, gui=False):
            args = [str(compilers[-1]), '/nologo', '/deterministic+', '/langversion:5',
                    '/platform:anycpu', '/warnaserror+', '/optimize+', '/utf8output', '/codepage:65001',
                    '/target:winexe' if gui else '/target:exe', '/pathmap:'+str(HERE)+'=Setup',
                    '/reference:System.Drawing.dll,System.Windows.Forms.dll,System.IO.Compression.dll,System.IO.Compression.FileSystem.dll',
                    '/out:'+str(filename), *flags, *[str(HERE/s) for s in sources]]
            subprocess.run(args, cwd=d, env=env, check=True)
        icon = scratch/'Workshop.ico'
        compile_cs(scratch/'Icon.exe', ['Illustrations.cs', 'Icon.cs'])
        subprocess.run([scratch/'Icon.exe', icon], cwd=d, env=env, check=True)
        archive = '/resource:'+str(package)+',Workshop.zip'
        args = [archive, '/resource:'+str(REPO/'windcraft/tiles/vane-smiley.png')+',Smiley.png',
                '/win32icon:'+str(icon), '/win32manifest:'+str(HERE/'app.manifest')]
        sources = ['Wizard.cs', 'Payload.cs', 'Illustrations.cs']
        compile_cs(out/TITLE, sources, *args, gui=True)
        if tests:
            test = out/'qa'
            test.mkdir(exist_ok=True)
            compile_cs(test/'WizardTests.exe', sources+['tests/WizardTests.cs'], *args, '/main:WizardTests')
            compile_cs(test/'PayloadTests.exe', ['Payload.cs', 'tests/PayloadTests.cs'], archive)
            subprocess.run([test/'WizardTests.exe', test/'screens'], cwd=test, env=env, check=True)
            subprocess.run([test/'PayloadTests.exe'], cwd=test, env=env, check=True)
    if (out/TITLE).read_bytes().count(package.read_bytes()) != 1:
        raise RuntimeError('Embedded release mismatch')
    print(digest(out/TITLE), TITLE)
    (out/'SHA256SUMS.txt').write_bytes((digest(out/TITLE)+'  '+TITLE+'\n').encode())


if __name__ == '__main__':
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument('--out', type=Path, default=REPO/'dist/setup')
    args.add_argument('--zip', type=Path, default=HERE.parent/'out'/ZIP)
    args.add_argument('--test', action='store_true')
    a = args.parse_args()
    build(a.out.resolve(), a.zip.resolve(), a.test)
