"""Verify offline imports of WindCraft's plain, single-plate Core 3MF files.

On Windows run python tests/slicer_imports.py path/to/plates
or python tests/slicer_imports.py part.3mf --apps snapmaker orca

Each CLI gets a fresh profile and a copy of the input. No slicing, printer
connection, project profile, or upload is requested. Binary STL exports let
us check the actual triangles in bed coordinates independent of CLI logs.
Detailed results stay in work/slicer-imports. Requires NumPy from tests/requirements.txt.
"""
from __future__ import annotations

import argparse
from array import array
import hashlib
import io
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET
import zipfile

ROOT = Path(__file__).resolve().parents[1]
WORK = ROOT / 'work/slicer-imports'
sys.path.insert(0, str(ROOT / 'work/deps'))
os.environ.setdefault('OPENBLAS_NUM_THREADS', '1')
import numpy as np

APPS = {
    'snapmaker': 'Snapmaker_Orca/snapmaker-orca.exe',
    'orca': 'OrcaSlicer/orca-slicer.exe',
    'bambu': 'Bambu Studio/bambu-studio.exe',
    'anycubic': 'AnycubicSlicerNext/AnycubicSlicerNext.exe',
}
MODEL = '3D/3dmodel.model'
CORE = '{http://schemas.microsoft.com/3dmanufacturing/core/2015/02}'
IDENTITY = '1 0 0 0 1 0 0 0 1 0 0 0'
TOLERANCE_MM = 0.001
STL_FACE = np.dtype([('normal', '<f4', (3,)), ('points', '<f4', (3, 3)), ('attr', '<u2')])


def version(exe):
    import winreg
    key = r'SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall' + '\\' + exe.parent.name
    for view in (winreg.KEY_WOW64_32KEY, winreg.KEY_WOW64_64KEY):
        try:
            with winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, key, 0, winreg.KEY_READ | view) as app:
                return winreg.QueryValueEx(app, 'DisplayVersion')[0]
        except OSError:
            pass
    return 'unknown'


def source_meshes(data):
    """Read only WindCraft's direct mesh objects, applying each Core build transform."""
    meshes, items = {}, []
    vertices, faces = array('d'), array('I')
    with zipfile.ZipFile(io.BytesIO(data)) as package:
        if sorted(package.namelist()) != sorted([MODEL, '_rels/.rels', '[Content_Types].xml']):
            raise ValueError('Expected a plain WindCraft Core 3MF without project files')
        with package.open(MODEL) as model:
            for _, element in ET.iterparse(model):
                tag, attrs = element.tag, element.attrib
                if tag == CORE + 'vertex':
                    vertices.extend((float(attrs['x']), float(attrs['y']), float(attrs['z'])))
                elif tag == CORE + 'triangle':
                    faces.extend((int(attrs['v1']), int(attrs['v2']), int(attrs['v3'])))
                elif tag == CORE + 'object':
                    name = attrs.get('name', attrs['id'])
                    if not vertices or not faces or attrs['id'] in meshes or re.search(r'[/\\]', name):
                        raise ValueError(f'Expected a unique direct mesh with a safe name: {name!r}')
                    v = np.frombuffer(vertices, dtype=np.float64).reshape(-1, 3)
                    f = np.frombuffer(faces, dtype=np.uint32).reshape(-1, 3)
                    meshes[attrs['id']] = (name, v, f)
                    vertices, faces = array('d'), array('I')
                elif tag == CORE + 'item':
                    matrix = np.array(attrs.get('transform', IDENTITY).split(), dtype=float).reshape(4, 3)
                    items.append((attrs['objectid'], matrix))
                elif tag == CORE + 'model' and attrs.get('unit', 'millimeter') != 'millimeter':
                    raise ValueError('Expected millimeter units')
                element.clear()
    if not items or sorted(meshes) != sorted(oid for oid, _ in items):
        raise ValueError('Expected exactly one build item per direct mesh')
    transformed = []
    for oid, matrix in items:
        name, v, f = meshes[oid]
        points = v @ matrix[:3] + matrix[3]
        if not np.isfinite(points).all():
            raise ValueError(f'Non-finite coordinates in {name}')
        transformed.append((name, points[f]))
    return transformed


def dimensions(points):
    return np.ptp(points.reshape(-1, 3), axis=0).round(6).tolist()


def verify_exports(folder, meshes):
    # Some forks omit the .stl extension after names like 'Leaf tail'
    # and 'Mast and 20mm socket'. Require indexed binary meshes and
    # validate length, triangle count and every coordinate as usual.
    exports = [p for p in (folder / 'stl').glob('obj_*') if p.is_file()]
    if len(exports) != len(meshes):
        raise ValueError(f'Expected {len(meshes)} objects, got {len(exports)}')
    result = []
    for i, (name, expected) in enumerate(meshes, 1):
        matches = [p for p in exports if p.name.startswith(f'obj_{i}_')]
        if len(matches) != 1:
            raise ValueError(f'Missing or duplicate STL for object {i} ({name})')
        path = matches[0]
        with path.open('rb') as stl:
            stl.seek(80)
            count = int.from_bytes(stl.read(4), 'little')
            if count != len(expected) or path.stat().st_size != 84 + 50 * count:
                raise ValueError(f'{name}: expected {len(expected)} binary STL triangles, got {count}')
            actual = np.fromfile(stl, dtype=STL_FACE, count=count)['points']
        # These four CLIs preserve face order. Comparing every corner also
        # verifies winding, layout and scale without relying on bounding boxes.
        error = float(np.max(np.abs(actual - expected)))
        if not error <= TOLERANCE_MM:
            raise ValueError(f'{name}: geometry or face order changed (max delta {error:g} mm)')
        result.append(dict(name=name, file=path.name, triangles=count,
                           dimensions_mm=dimensions(actual.astype(float)), max_delta_mm=error))
    return result


def launch(exe, folder, args, log, timeout):
    env = os.environ.copy()
    user = folder / 'profile'
    env.update(HOME=str(user), USERPROFILE=str(user), HOMEPATH=str(user)[2:])
    for key in ('APPDATA', 'LOCALAPPDATA', 'TMP', 'TEMP', 'XDG_CONFIG_HOME',
                'XDG_DATA_HOME', 'XDG_CACHE_HOME'):
        (user / key).mkdir(parents=True)
        env[key] = str(user / key)
    startup = subprocess.STARTUPINFO()
    startup.dwFlags |= subprocess.STARTF_USESHOWWINDOW
    startup.wShowWindow = subprocess.SW_HIDE
    with log.open('ab') as stream:
        subprocess.run([exe, *args], cwd=folder, env=env, stdin=subprocess.DEVNULL,
                       stdout=stream, stderr=subprocess.STDOUT, timeout=timeout,
                       startupinfo=startup, creationflags=subprocess.CREATE_NO_WINDOW, check=True)
    status = folder / 'result.json'
    if status.exists():
        result = json.loads(status.read_text(encoding='utf-8-sig'))
        if result.get('return_code') != 0:
            raise ValueError(result.get('error_string', 'Slicer returned a failure'))


def run_cli(exe, log, timeout, record, data=None, meshes=None):
    # Bambu Studio occasionally exits with a Windows exception before it
    # writes any output. Retry that case once, keeping the incident visible.
    for attempt in (1, 2):
        record['attempts'] = attempt
        with tempfile.TemporaryDirectory(dir=log.parent) as folder:
            work = Path(folder)
            args = ['--help']
            if data is not None:
                (work / 'input.3mf').write_bytes(data)
                args = ['--arrange', '0', '--info', '--export-stl', 'input.3mf']
            try:
                launch(exe, work, args, log, timeout)
            except subprocess.CalledProcessError as exc:
                if (exe.name != 'bambu-studio.exe' or attempt != 1
                        or exc.returncode not in (0xC0000005, 0xC0000409)
                        or (work / 'result.json').exists() or (work / 'stl').exists()):
                    raise
                record['first_exit'] = hex(exc.returncode)
                print(f'{exe.name} exited {hex(exc.returncode)} without output. Retrying once.', flush=True)
                continue
            if meshes is not None:
                record['objects'] = verify_exports(work, meshes)
            return


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('source', type=Path, help='plain file or directory, searched recursively')
    parser.add_argument('--apps', choices=APPS, nargs='+', default=list(APPS))
    parser.add_argument('--timeout', type=int, default=90, help='seconds per application per file')
    options = parser.parse_args()
    if os.name != 'nt' or options.timeout < 1:
        parser.error('Requires Windows and a positive timeout')
    source = options.source.resolve()
    files = sorted(source.rglob('*.3mf')) if source.is_dir() else [source]
    if not files or any(not p.is_file() or p.suffix.lower() != '.3mf' for p in files):
        parser.error('No .3mf input found')
    WORK.mkdir(exist_ok=True, parents=True)
    run = Path(tempfile.mkdtemp(prefix='run-', dir=WORK))
    report = dict(tolerance_mm=TOLERANCE_MM, apps={}, files=[])
    print(f'Report {run / "report.json"}', flush=True)
    ready = {}
    for key in dict.fromkeys(options.apps):
        exe = Path(os.environ['ProgramFiles']) / APPS[key]
        app = report['apps'][key] = dict(executable=str(exe), version=version(exe), passed=0)
        try:
            if not exe.is_file():
                raise FileNotFoundError(exe)
            app['help'] = {}
            run_cli(exe, run / f'{key}-help.log', min(options.timeout, 20), app['help'])
            ready[key] = exe
        except (OSError, ValueError, subprocess.SubprocessError) as exc:
            app['error'] = str(exc)
            print(f'{key} unavailable: {exc}', flush=True)
    for index, path in enumerate(files, 1):
        case = dict(path=str(path), results={})
        report['files'].append(case)
        try:
            data = path.read_bytes()
            case['sha256'] = hashlib.sha256(data).hexdigest()
            meshes = source_meshes(data)
            case['objects'] = [dict(name=name, triangles=len(t), dimensions_mm=dimensions(t)) for name, t in meshes]
        except (OSError, ValueError, KeyError, IndexError, OverflowError, ET.ParseError, zipfile.BadZipFile) as exc:
            case['error'] = str(exc)
            print(f'{path.name} source error: {exc}', flush=True)
            continue
        for key, exe in ready.items():
            log = run / f'{index:04}-{key}.log'
            record = case['results'][key] = dict(log=log.name)
            try:
                run_cli(exe, log, options.timeout, record, data, meshes)
                objects = record['objects']
                report['apps'][key]['passed'] += 1
                print(f'{path.name} {key} PASS ({len(objects)} objects, '
                      f'{sum(o["triangles"] for o in objects)} triangles)', flush=True)
            except (OSError, ValueError, subprocess.SubprocessError) as exc:
                record['error'] = str(exc)
                print(f'{path.name} {key} FAIL {exc}', flush=True)
    (run / 'report.json').write_text(json.dumps(report, indent=2), encoding='utf-8')
    for key, app in report['apps'].items():
        print(f'{key} {app["version"]} passed {app["passed"]}/{len(files)}')
    return int(any(app['passed'] != len(files) for app in report['apps'].values()))


if __name__ == '__main__':
    sys.exit(main())
