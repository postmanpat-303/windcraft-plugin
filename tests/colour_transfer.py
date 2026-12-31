"""Verify the reviewed WindCraft and Save As ZIPs in a disposable SolidCraft profile.

Inspect mesh RGB values in persisted .sc files as well as both exporters.
Run from the root after building both ZIPs. See BUILDING.md for the hashes.
"""
import argparse
import json
import math
from pathlib import Path
import zipfile

import u1_locations as loc
from u1_validate import PROFILE

BASE = 'WC2/sunflower/match/9/180/85/12/14/52/55/1/12/12/0/pole/leaf/eclipse'
CUSTOM = BASE + '~39DAD3~7322B6/25.4'
RGB = ['#39DAD3', '#7322B6']


def read_design(path, code, colours, custom):
    with zipfile.ZipFile(path) as z:
        data = json.loads(z.read('document.json'))
        stored = json.loads(z.read('plugins/windcraft/data.json'))
    descriptor = data['metadata']['org.windcraft.plates']
    assert descriptor['code'] == stored['code'] == code
    assert descriptor['settings'] == stored['settings']
    assert descriptor['settings'].get('rotor_colours') == (colours if custom else None)
    meshes = [mesh for f in data['features'] for mesh in f.get('meshes', [])
              if mesh['name'].endswith('CW') and not f.get('suppressed')]
    assert len(meshes) == 1 + int(stored['settings']['double'])
    for colour, mesh, side in zip(colours[:len(meshes)], meshes, ['Front', 'Rear'][:len(meshes)], strict=True):
        assert mesh['name'].startswith(side + ' ')
        actual = '#' + ''.join(f'{round(c * 255):02X}' for c in mesh['color'])
        assert actual == colour, (mesh['name'], actual, colour)
    return stored


def check_estimates(a, b):
    # SolidCraft and Python parse a few JSON float values one ULP apart.
    # Allow for this only in the wind estimates. Recipe RGB must match exactly.
    if isinstance(a, dict):
        assert a.keys() == b.keys()
        for key in a:
            check_estimates(a[key], b[key])
    elif isinstance(a, list):
        for left, right in zip(a, b, strict=True):
            check_estimates(left, right)
    elif isinstance(a, float):
        assert math.isclose(a, b, rel_tol=1e-14)
    else:
        assert a == b


def run(h, first):
    def build(key, values, expected, pair=RGB, source=None, custom=True):
        path = h.home / (key + '.sc')
        before = loc.t.sha(source) if source else None
        h.cmd([h.entry(values, 'air')], source=source, out=[path])
        if source:
            assert loc.t.sha(source) == before
        saved = read_design(path, expected, pair, custom)
        report, state = h.cmd([h.entry({}, 'report'), loc.t.inspect], source=path)
        reopened = report['result']
        assert reopened.keys() == saved.keys()
        for field in sorted(saved):
            if field == 'report':
                check_estimates(reopened[field], saved[field])
            else:
                assert reopened[field] == saved[field], field
        assert state['metadata']['org.windcraft.plates']['code'] == expected
        print('PASS', key, expected, flush=True)
        return path

    def export(path, code, colours, custom=True):
        snapshot = loc.t.sha(path)
        destination = h.home / ('Export ' + path.stem)
        destination.mkdir()
        main, companion = h.cmd([h.entry({}, 'plates'), loc.export(destination)], source=path)
        assert loc.t.sha(path) == snapshot
        result = main['result']
        assert result['code'] == code
        files = [Path(p) for p in companion['files']]
        assert {p.suffix for p in files} == {'.3mf', '.txt'}
        for f in files:
            assert f.read_bytes() == (h.folder / result['workshop' if f.suffix == '.txt' else 'file']).read_bytes()
            if f.suffix == '.3mf':
                with zipfile.ZipFile(f) as z:
                    p = json.loads(z.read(PROFILE))
                    assert code in z.read('3D/3dmodel.model').decode('utf-8')
                    for field in ('filament_colour', 'default_filament_colour', 'extruder_colour', 'filament_multi_colors'):
                        assert p[field][:2] == colours
            else:
                sheet = f.read_text(encoding='utf-8')
                assert 'WHAT YOU WILL NEED' in sheet and code in sheet
                assert ('Studio colours' in sheet) == custom
                if custom:
                    assert 'Front ' + colours[0] in sheet and 'Rear ' + colours[1] in sheet
        print('PASS matching U1 and workshop list from Export plates and Save As', path.stem, flush=True)

    original = build('Studio', {'mode': 'code', 'code': first}, CUSTOM)
    export(original, CUSTOM, RGB)
    # Leaf starts with a midrib. Preserving that choice on Shamrock sets bit 5.
    changed = CUSTOM.replace('/9/180/', '/41/180/').replace('/12/14/', '/13/14/').replace('/leaf/', '/WV1-SHAMROCK/')
    edited = build('Changed blades and vane', dict(count=13, tail='community', community_vane='shamrock',
                   leaf_veins=True, studio_colours=True), changed, source=original)
    export(edited, changed, RGB)
    build('Changed wind only', {'wind': 7}, CUSTOM, source=original)
    build('Single', {'double': False}, CUSTOM.replace('/9/180/', '/8/180/'), source=original)
    named_code = BASE.replace('/eclipse', '/lagoon') + '/25.4'
    lagoon = ['#12A99A', '#164769']
    named = build('Back to a preset', dict(studio_colours=False, palette='lagoon'),
                  named_code, lagoon, original, False)
    export(named, named_code, lagoon, False)
    build('New named code', dict(mode='code', code=BASE), BASE, ['#F2EDDA', '#273146'], original, False)
    swapped = CUSTOM.replace('39DAD3~7322B6', '7322B6~39DAD3')
    build('Reversed', dict(mode='code', code=swapped), swapped, RGB[::-1], original)
    for wrong, message in [(BASE + '~00ABCD', 'both rotor colours'),
                           (BASE + '~00000Z~112233', '#RRGGBB')]:
        loc.reject(h, [h.entry(dict(mode='code', code=wrong), 'air')], message, source=original)
    read_design(original, CUSTOM, RGB, True)
    print('PASS bad codes rejected and original unchanged', flush=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--reviewed', required=True)
    parser.add_argument('--companion', required=True)
    parser.add_argument('--clipboard', type=Path, help='Captured custom WC2 code from the Studio test')
    opts = parser.parse_args()
    if not __debug__:
        parser.error('Run with assertions enabled.')
    recipe = opts.clipboard.read_text(encoding='utf-8').strip() if opts.clipboard else CUSTOM
    h = loc.setup(opts.reviewed, opts.companion)
    print('Private test folder', h.home, flush=True)
    run(h, recipe)
