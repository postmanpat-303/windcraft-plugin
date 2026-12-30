"""Run isolated offline slices of WindCraft's Core 3MF plate sets on Windows.

Usage: python -B tests/portable_slices.py path/to/trials
Requires installed stock presets and the same NumPy dependency as slicer_imports.
Only QA data under work/slicer-slices is written. Never submits a print job.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time
import xml.etree.ElementTree as ET
import zipfile

from slicer_imports import APPS, ROOT, launch, source_meshes, version

WORK = ROOT / 'work/slicer-slices'
TARGETS = {
    'bambu': ('BBL', 'Bambu Lab A1 0.4 nozzle', 'Generic PETG @BBL A1', 256),
    'anycubic': ('Anycubic', 'Anycubic Kobra S1 0.4 nozzle',
                 'Generic PETG @Anycubic Kobra S1 0.4 nozzle', 250),
    'orca': ('Creality', 'Creality K1 (0.4 nozzle)', 'Creality Generic PETG', 220),
}


def require(condition, detail):
    if not condition:
        raise ValueError(detail)


def resolve(directory, name):
    """Expand installed system preset references only."""
    data = json.loads((directory / (name + '.json')).read_text(encoding='utf-8-sig'))
    parent = data.pop('inherits', '')
    result = resolve(directory, parent) if parent else {}
    for child in data.pop('include', []):
        result.update(resolve(directory, child))
    result.update(data)
    for key, value in result.items():
        if 'post_process' in key:
            require(not value or value == [''], f'Unexpected post-processor in {name}')
    return result


def setup(app, folder):
    vendor, machine, filament, bed = TARGETS[app]
    exe = Path(os.environ['ProgramFiles']) / APPS[app]
    base = exe.parent / 'resources/profiles' / vendor
    printer = resolve(base / 'machine', machine)
    material = resolve(base / 'filament', filament)
    process = resolve(base / 'process', printer['default_print_profile'])
    process.update(enable_support='0', brim_type='no_brim')
    require(process['name'].startswith('0.20mm Standard'), process['name'])
    require('PETG' in material['filament_type'], material.get('filament_type'))
    require(machine in material.get('compatible_printers', [machine]), machine)
    require(set(printer['printable_area']) == {'0x0', f'0x{bed}', f'{bed}x0', f'{bed}x{bed}'},
            printer['printable_area'])
    profiles = {'machine': printer, 'filament': material, 'process': process}
    for key, value in profiles.items():
        (folder / f'{key}.json').write_text(json.dumps(value, indent=2), encoding='utf-8')
    return exe, {key: value['name'] for key, value in profiles.items()}


def run_job(app, folder, data, timeout=100):
    exe, profiles = setup(app, folder)
    (folder / 'input.3mf').write_bytes(data)
    args = ['--curr-bed-type', 'Textured PEI Plate', '--arrange', '0',
            '--load-settings', 'machine.json;process.json', '--load-filaments', 'filament.json',
            '--slice', '1', '--debug', '3', '--export-3mf', 'output.3mf', 'input.3mf']
    launch(exe, folder, args, folder / 'slice.log', timeout)
    return dict(profiles=profiles, version=version(exe))


def arc_extrema(x, y, nx, ny, i, j, clockwise):
    """Include all cardinal points swept by a relative I/J extrusion arc."""
    cx, cy = x + i, y + j
    r = math.hypot(i, j)
    start = math.atan2(-j, -i)
    end = math.atan2(ny - cy, nx - cx)
    sign = -1 if clockwise else 1
    sweep = (sign * (end - start)) % math.tau or math.tau
    for k, point in enumerate(((cx + r, cy), (cx, cy + r), (cx - r, cy), (cx, cy - r))):
        if (sign * (k * math.pi / 2 - start)) % math.tau <= sweep:
            yield point


def trace(gcode):
    """Read model extrusion centerlines only, excluding startup/purge/parking moves."""
    active = None
    counts = {}
    features = set()
    xmin = ymin = math.inf
    xmax = ymax = -math.inf
    x = y = None
    param = re.compile(r'([XYIJE])(-?[0-9.]+)')
    for line in gcode.splitlines():
        # A Bambu multi-object toolpath can announce the next OBJECT_ID
        # before closing the previous object, then resume after a wipe.
        if line.startswith(('; OBJECT_ID: ', '; start printing object, unique label id: ',
                            'EXCLUDE_OBJECT_START NAME=')):
            active = line.rsplit(' ', 1)[-1].removeprefix('NAME=')
        elif line.startswith(('EXCLUDE_OBJECT_END', '; stop printing object')):
            active = None
        elif line.startswith(('; FEATURE:', ';TYPE:')):
            feature = line.split(':', 1)[1].strip()
            features.add(feature)
            if feature == 'Custom':
                active = None
        elif active and line.startswith(('G91', 'M82')):
            raise ValueError(f'Unexpected model positioning mode {line}')
        elif line.startswith(('G0 ', 'G1 ', 'G2 ', 'G3 ')):
            fields = {k: float(v) for k, v in param.findall(line.split(';', 1)[0])}
            nx, ny = fields.get('X', x), fields.get('Y', y)
            if active and fields.get('E', 0) > 0 and ('X' in fields or 'Y' in fields):
                counts[active] = counts.get(active, 0) + 1
                xmin, xmax = min(xmin, x, nx), max(xmax, x, nx)
                ymin, ymax = min(ymin, y, ny), max(ymax, y, ny)
                if line[1] in '23':
                    require('I' in fields or 'J' in fields, 'Expected I/J arc')
                    for ax, ay in arc_extrema(x, y, nx, ny, fields.get('I', 0),
                                              fields.get('J', 0), line[1] == '2'):
                        xmin, xmax = min(xmin, ax), max(xmax, ax)
                        ymin, ymax = min(ymin, ay), max(ymax, ay)
            x, y = nx, ny
    require(counts and 'Outer wall' in features, 'Missing object extrusions')
    require(not any(re.search('support|brim|raft', f, re.I) for f in features), features)
    return counts, sorted(features), [xmin, ymin, xmax, ymax]


def margin(bbox, bed):
    x0, y0, x1, y1 = bbox
    require(0 <= x0 < x1 <= bed and 0 <= y0 < y1 <= bed, f'Outside {bed} mm plate: {bbox}')
    return round(min(x0, y0, bed - x1, bed - y1), 4)


def verify(app, folder, meshes):
    bed = TARGETS[app][3]
    with zipfile.ZipFile(folder / 'output.3mf') as job:
        require([p for p in job.namelist() if p.endswith('.gcode')] == ['Metadata/plate_1.gcode'],
                'Expected one sliced plate')
        settings = json.loads(job.read('Metadata/project_settings.config'))
        info = ET.fromstring(job.read('Metadata/slice_info.config'))
        plate = json.loads(job.read('Metadata/plate_1.json'))
        gcode = job.read('Metadata/plate_1.gcode').decode(errors='replace')
    metadata = {p.get('key'): p.get('value') for p in info.iter('metadata')}
    require(metadata['outside'] == 'false' and metadata['support_used'] == 'false', metadata)
    require(float(metadata['weight']) > 0 and int(metadata['prediction']) > 0, metadata)
    require(settings['enable_support'] == '0' and settings['brim_type'] == 'no_brim', 'Support/brim')
    require(not settings.get('post_process'), 'Unexpected post-processor in generated project')
    require(settings['filament_type'] == ['PETG'] and settings['nozzle_diameter'] == ['0.4']
            and float(settings['layer_height']) == 0.2, 'Unexpected material, nozzle or layer height')
    require(settings['use_relative_e_distances'] == '1', 'Expected relative extrusions')
    printer = json.loads((folder / 'machine.json').read_text(encoding='utf-8'))
    require(settings['printer_model'] == printer['printer_model']
            and settings['printable_area'] == printer['printable_area'], 'Wrong printer/bed')
    names = [name for name, _ in meshes]
    require(sorted(obj['name'] for obj in plate['bbox_objects']) == sorted(names), 'Object list changed')
    counts, features, bounds = trace(gcode)
    require(len(counts) == len(names), f'Expected {names}, got toolpaths {counts}')
    source = [float(min(t[:, :, d].min() for _, t in meshes)) for d in (0, 1)]
    source.extend(float(max(t[:, :, d].max() for _, t in meshes)) for d in (0, 1))
    require(all(abs(a - b) <= 1 for a, b in zip(source, bounds)),
            f'Model paths differ from source extents by over 1 mm: {source}, {bounds}')
    top = float(re.search(r'^; max_z_height: ([0-9.]+)', gcode, re.M).group(1))
    require(top <= float(settings['printable_height'])
            and abs(top - max(t[:, :, 2].max() for _, t in meshes)) <= 0.21, 'Unexpected Z height')
    return dict(objects=names, triangles=sum(len(t) for _, t in meshes), object_extrusions=counts,
                features=features, outside=False, support_used=False, brim_type=settings['brim_type'],
                model_height_mm=top, bed_width_mm=bed, source_bbox_mm=source,
                source_margin_mm=margin(source, bed), first_layer_margin_mm=margin(plate['bbox_all'], bed),
                extrusion_centerline_bbox_mm=[round(v, 4) for v in bounds],
                extrusion_centerline_margin_mm=margin(bounds, bed),
                estimated_seconds=int(metadata['prediction']), estimated_grams=float(metadata['weight']),
                warnings=[w.attrib for w in info.iter('warning')])


def check_plate(app, path, run, index, timeout, record):
    data = path.read_bytes()
    meshes = source_meshes(data)
    record['sha256'] = hashlib.sha256(data).hexdigest()
    for attempt in (1, 2):
        folder = run / f'{app}-{index:02}-{attempt}'
        folder.mkdir()
        record.update(folder=folder.name, attempts=attempt)
        try:
            record.update(run_job(app, folder, data, timeout))
        except subprocess.CalledProcessError as exc:
            # One retry for the same intermittent Bambu startup issue as the
            # import tests. Never retry a validation or geometry failure.
            if (app != 'bambu' or attempt != 1 or exc.returncode not in (0xC0000005, 0xC0000409)
                    or (folder / 'result.json').exists() or (folder / 'output.3mf').exists()):
                raise
            record['first_exit'] = hex(exc.returncode)
            print(f'Bambu exited {hex(exc.returncode)} without output. Retrying once.', flush=True)
            continue
        record.update(verify(app, folder, meshes))
        return


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('trials', type=Path, help='Directory with bambu/, anycubic/, orca/ subfolders')
    parser.add_argument('--apps', nargs='+', choices=TARGETS, default=list(TARGETS))
    parser.add_argument('--timeout', type=int, default=100, help='Seconds per CLI launch')
    options = parser.parse_args()
    if os.name != 'nt' or options.timeout < 1:
        parser.error('Requires Windows and a positive timeout')
    files = {app: sorted((options.trials / app).rglob('*.3mf')) for app in options.apps}
    for app, paths in files.items():
        if not paths:
            parser.error(f'No input 3MF found for {app}')
    WORK.mkdir(exist_ok=True, parents=True)
    run = Path(tempfile.mkdtemp(prefix='run-', dir=WORK))
    report = run / 'report.json'
    print(f'Report {report}', flush=True)
    records = []
    for app, paths in files.items():
        for i, path in enumerate(paths, 1):
            start = time.monotonic()
            record = dict(app=app, source=str(path.resolve()))
            records.append(record)
            try:
                check_plate(app, path, run, i, options.timeout, record)
                print(f'{app} {path.name} PASS, {len(record["objects"])} objects, '
                      f'{record["extrusion_centerline_margin_mm"]} mm toolpath centerline clearance',
                      flush=True)
            except (OSError, ValueError, KeyError, IndexError, OverflowError, ET.ParseError,
                    zipfile.BadZipFile, subprocess.SubprocessError) as exc:
                record['error'] = str(exc)
                print(f'{app} {path.name} FAIL {exc}', flush=True)
            record['elapsed_seconds'] = round(time.monotonic() - start, 3)
            report.write_text(json.dumps(records, indent=2), encoding='utf-8')
        passed = [r for r in records if r['app'] == app and 'error' not in r]
        warnings = sorted({w['msg'] for r in passed for w in r['warnings']})
        print(f'{app} passed {len(passed)}/{len(paths)}. Slicer warnings: {warnings}', flush=True)
    return int(any('error' in record for record in records))


if __name__ == '__main__':
    sys.exit(main())
