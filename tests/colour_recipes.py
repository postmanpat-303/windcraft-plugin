"""Pass real Studio WC2 codes to native mill and plates, without a SolidCraft profile.

Run python -B tests/colour_recipes.py after building work/air-core.wasm and
the release binaries, with the lab and tests/requirements.txt dependencies.
"""
import argparse
import io
import json
import os
from pathlib import Path
import subprocess
import tempfile
import xml.etree.ElementTree as ET
import zipfile

from u1_validate import MODEL, PROFILE, ROOT, validate

CORE = '{http://schemas.microsoft.com/3dmanufacturing/core/2015/02}'
NAMED = ['#F2EDDA', '#273146']
CUSTOM = ['#39DAD3', '#7322B6']
ROTORS = ['Front sunflower 12 CCW', 'Rear sunflower 14 CW']
# Pin the wire format independently of either engine, including the optional pole field.
CASES = [
    ('named', {}, 9, 'leaf/eclipse'),
    ('printed', dict(rotor_colours=CUSTOM), 9, 'leaf/eclipse~39DAD3~7322B6'),
    ('steel', dict(bearing=True, rotor_colours=CUSTOM[::-1]), 11, 'leaf/eclipse~7322B6~39DAD3'),
    ('keyed', dict(bearing=True, keyed=True, rotor_colours=CUSTOM), 27, 'leaf/eclipse~39DAD3~7322B6'),
    ('vane', dict(tail='community', community_vane='shamrock', leaf_veins=True,
                  rotor_colours=CUSTOM), 41, 'WV1-SHAMROCK/eclipse~39DAD3~7322B6'),
    ('pole', dict(pole_mm=24.35, palette='berry', rotor_colours=['#39dad3', '#7322b6']),
     9, 'leaf/berry~39DAD3~7322B6/24.35'),
    ('single', dict(double=False, rotor_colours=['#000000', '#FFFFFF']), 8, 'leaf/eclipse~000000~FFFFFF'),
]

# Use the Studio's normal WASM adapter and ZIP writer. Only the copied string
# crosses to the native recipe loader, never the Studio's preview preferences.
STUDIO = """
import assert from 'node:assert/strict';
import {readFileSync, writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {makeEngine} from './lab/engine.js';
import {bundleKit} from './lab/print.js';
const build = makeEngine(readFileSync(process.argv[1], 'base64'));
const cases = JSON.parse(readFileSync(0, 'utf8'));
const results = {};
for (const [label, input] of Object.entries(cases)) {
  const {code, settings, parts} = build(input);
  const loaded = build({construction:'air', mode:'code', code});
  assert.deepEqual(loaded.settings, settings, label);
  const fit = build({...loaded.settings, layout:'fit'});
  writeFileSync(join(process.argv[2], label+'.zip'), bundleKit(loaded, fit));
  results[label] = {code, settings, parts:parts.map(p => [p.name, p.color, p.hardware, p.v, p.f])};
}
console.log(JSON.stringify(results));
"""


def invoke(command, params):
    output = subprocess.run(command, cwd=ROOT, input=json.dumps(params).encode() + b'\n',
                            stdout=subprocess.PIPE, check=True, timeout=180)
    result = json.loads(output.stdout)
    assert 'error' not in result, result.get('error')
    return result


def check_studio(path, code, rotors, custom):
    found = {}
    with zipfile.ZipFile(path) as pack:
        assert json.loads(pack.read('WindCraft.json'))['code'] == code
        for filename in pack.namelist():
            if not filename.endswith('.3mf'):
                continue
            with zipfile.ZipFile(io.BytesIO(pack.read(filename))) as plate:
                resources = ET.fromstring(plate.read(MODEL)).find(CORE + 'resources')
            materials = {m.get('id'): [b.attrib['displaycolor'] for b in m.findall(CORE + 'base')]
                         for m in resources.findall(CORE + 'basematerials')}
            for obj in resources.findall(CORE + 'object'):
                name = obj.attrib['name']
                if name.endswith('CW'):
                    assert name not in found, name
                    found[name] = None
                if name in rotors and custom:
                    index = int(obj.attrib['pindex'])
                    assert index >= 0, name
                    found[name] = materials[obj.attrib['pid']][index]
                else:
                    assert 'pid' not in obj.attrib and 'pindex' not in obj.attrib, name
    expected = rotors if custom else dict.fromkeys(rotors)
    assert found == expected, (found, expected)


def run(folder, binaries, wasm):
    extension = '.exe' if os.name == 'nt' else ''
    mill, plates = (binaries / (name + extension) for name in ('mill', 'plates'))
    inputs = {key: {'construction': 'air', 'palette': 'eclipse', **values} for key, values, _, _ in CASES}
    studio = invoke(['node', '--input-type=module', '-e', STUDIO, wasm, folder], inputs)
    for key, values, flags, suffix in CASES:
        kit = studio[key]
        code = kit['code']
        assert code == f'WC2/sunflower/match/{flags}/180/85/12/14/52/55/1/12/12/0/pole/{suffix}', code
        request = dict(construction='air', mode='code', code=code)
        native = invoke([mill], request)
        assert native['code'] == code and native['settings'] == kit['settings'], key
        parts = [[p['name'], p['color'], p['hardware'], len(p['mesh']['vertices']), len(p['mesh']['triangles'])]
                 for p in native['parts']]
        assert parts == kit['parts'], key
        colours = [c.upper() for c in values.get('rotor_colours', NAMED)]
        count = 2 if values.get('double', True) else 1
        rotors = dict(zip(ROTORS[:count], colours[:count]))
        assembled = {p['name']: p['color'] for p in native['parts'] if p['name'].endswith('CW')}
        assert assembled == rotors, (key, assembled, rotors)
        check_studio(folder / f'{key}.zip', code, rotors, 'rotor_colours' in values)

        project, sheet = folder / f'{key}.3mf', folder / f'{key}.txt'
        result = invoke([plates, project, sheet], {'settings': request})
        assert result['code'] == code and code in sheet.read_text(encoding='utf-8').splitlines(), key
        # Also compare the actual printable meshes and per-part extruder assignments.
        summary = validate(project, recipe=code, mill=mill, fits=count, spares=True, brim=False)
        assert summary['embedded_recipe'] == code, key
        with zipfile.ZipFile(project) as archive:
            profile = json.loads(archive.read(PROFILE))
        vane = '#159657' if values.get('community_vane') == 'shamrock' else '#67AE91'
        for field in ('filament_colour', 'default_filament_colour', 'extruder_colour', 'filament_multi_colors'):
            assert profile[field] == colours + [vane, '#154C4A'], (key, field, profile[field])
        print(f"PASS {key} | {summary['plates']} plates | {code}", flush=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--bin-dir', type=Path, default=ROOT / 'target/release')
    parser.add_argument('--wasm', type=Path, default=ROOT / 'work/air-core.wasm')
    parser.add_argument('--output', type=Path, help='Keep generated test files in this folder')
    args = parser.parse_args()
    if args.output:
        args.output.mkdir(parents=True, exist_ok=True)
        run(args.output.resolve(), args.bin_dir.resolve(), args.wasm.resolve())
    else:
        with tempfile.TemporaryDirectory() as output:
            run(Path(output), args.bin_dir.resolve(), args.wasm.resolve())
