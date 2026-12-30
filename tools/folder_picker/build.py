"""Build the two Windows shortcuts with the system .NET Framework compiler.
No permission prompts, live plugin access or changes to policy during a build.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
import zipfile

HERE = Path(__file__).resolve().parent
VERSION = '2.4.1'
ARCHIVE = f'WindCraft-{VERSION}.zip'
PICKER = 'Change WindCraft folder.exe'
LAUNCH = 'Open latest in Snapmaker Orca.exe'
CLI_078 = 'ef5d994052c1a6a9fea3d7c41a7c3d269ecd4bb75a584b8887fd353b463f24c8'


def sha(path):
    with open(path, 'rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def compile_exe(output, archive, approval, cli_sha, extra=None, latest=False):
    for pin in (archive, approval, cli_sha):
        if not re.fullmatch('[a-fA-F0-9]{64}', pin):
            raise ValueError('Each hash must contain exactly 64 hex digits.')
    output.parent.mkdir(exist_ok=True, parents=True)
    csc = Path(os.environ['SystemRoot'])/'Microsoft.NET/Framework64/v4.0.30319/csc.exe'
    roslyn = sorted(p for key in ('ProgramFiles','ProgramFiles(x86)') if key in os.environ
                    for p in Path(os.environ[key]).glob(
                        'Microsoft Visual Studio/*/*/MSBuild/Current/Bin/Roslyn/csc.exe'))
    if roslyn:
        csc = roslyn[-1]
    with tempfile.TemporaryDirectory(dir=output.parent) as temp:
        t = Path(temp)
        source = t/'Build.cs'
        source.write_text(f'''using System.Reflection;
[assembly: AssemblyTitle("{output.stem}")]
[assembly: AssemblyVersion("{VERSION}.0")]
[assembly: AssemblyProduct("WindCraft")]
internal static class Build {{
    public const string ZipName = "{ARCHIVE}";
    public const string Version = "{VERSION}";
    public const string Archive = "{archive.lower()}";
    public const string Approval = "{approval.lower()}";
    public const string Cli = "{cli_sha.lower()}";
}}''', encoding='utf-8')
        args = [str(csc), '/nologo', '/optimize+', '/warnaserror+', '/codepage:65001',
                '/platform:x64', '/utf8output', '/target:exe' if extra else '/target:winexe',
                '/reference:System.Web.Extensions.dll,System.Drawing.dll,System.Windows.Forms.dll,System.IO.Compression.dll',
                '/win32manifest:'+str(HERE/'app.manifest'), '/out:'+str(output),
                str(source), str(HERE/'Store.cs'), str(HERE/'Desktop.cs')]
        if roslyn:
            args.extend(['/deterministic+', '/pathmap:'+str(t)+'=build'])
        if latest:
            args.append('/define:LATEST')
        if extra:
            args.extend(['/main:Tests', str(extra)])
        subprocess.run(args, cwd=t, env={**os.environ, 'TEMP':temp,'TMP':temp}, check=True)


def build(out, package, archive, approval, cli, cli_sha=CLI_078):
    if package.name != ARCHIVE or sha(package) != archive.lower():
        raise ValueError(f'Provide the exact reviewed {ARCHIVE}.')
    if cli.name.lower() != 'solidcraft-cli.exe' or sha(cli) != cli_sha.lower():
        raise ValueError('Provide the reviewed SolidCraft CLI.')
    with zipfile.ZipFile(package) as z:
        manifest = json.loads(z.read('plugin.json'))
    rt = manifest['runtime']
    scopes = rt['permissions']
    files = scopes.get('files')
    if (manifest['id'] != 'windcraft' or manifest['version'] != VERSION or
            not any(x['name'] == 'folder' for x in rt['entries']) or
            len(files) != 1 or files[0].get('name') != 'plates' or
            files[0].get('write') is not True or files[0].get('read', False) or
            any(value for k, value in scopes.items() if k != 'files') or
            rt['limits']['fuel'] != 10_000_000_000 or rt['limits']['memory_mib'] != 64):
        raise ValueError('Unexpected WindCraft package, permissions or limits.')
    for name in (PICKER, LAUNCH):
        compile_exe(out/name, archive, approval, cli_sha, latest=name==LAUNCH)
        print(name, sha(out/name))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--out', required=True, type=Path)
    parser.add_argument('--zip', required=True, type=Path)
    parser.add_argument('--archive', required=True)
    parser.add_argument('--approval', required=True)
    parser.add_argument('--cli', required=True, type=Path)
    parser.add_argument('--cli-sha', default=CLI_078)
    a = parser.parse_args()
    build(a.out.resolve(), a.zip.resolve(), a.archive, a.approval, a.cli.resolve(), a.cli_sha)
