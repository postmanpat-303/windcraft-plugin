"""Exercise WindCraft 2.4 axle choices and real 2.3 documents in disposable CLI profiles.

Run python -B tests/axle_defaults.py --reviewed <reviewed-2.7.0-zip-sha256>.
Both release ZIPs default to dist/. No installed plugins or user designs are needed.
"""
import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import xml.etree.ElementTree as ET
import zipfile

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'tools'))
import host

OLD_SHA = 'd2ff7394d56f614b1b3a648554dfec11e1739fc12f2ba2d07a4f48ebb420f333'
INSPECT = ('document.inspect', dict(timeline='summary', bodies=False, measure=False))
CORE = '{http://schemas.microsoft.com/3dmanufacturing/core/2015/02}'
PLAIN = 'D8 printed axle'
KEYED = 'D7.9 printed axle'
STEEL = 'M8x100 axle bolt DIN 931'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def install(archive, reviewed, version):
    """Pin the package before checking it. Approve only a private write folder."""
    archive = archive.resolve()
    if sha(archive) != reviewed:
        raise ValueError(f'Unreviewed WindCraft {version} archive: {archive}')
    host.WORK.mkdir(exist_ok=True)
    h = host.Host()
    subprocess.run([*h.cli, 'plugin', 'check', str(archive)], cwd=h.home, env=h.env,
                   check=True, stdout=subprocess.DEVNULL)
    p = h.cmd([('plugin.install', dict(path=str(archive), dry_run=True))])[0]
    assert (p['id'], p['version'], p['archive']) == ('windcraft', version, reviewed)
    assert p['capabilities'] == ['commands@0.2', 'dialog@0.1', 'storage@0.1', 'user-storage@0.1']
    entries = ['windcraft.air', 'windcraft.plates', 'windcraft.report', 'windcraft.folder']
    commands = ['storage.get', 'storage.set', 'document.inspect',
                'document.metadata.set', 'timeline.add', 'timeline.delete', 'view.fit']
    if version != '2.3.0':
        entries.insert(2, 'windcraft.share')
        commands.extend(['model.mesh','appearance.list','model.body_features','timeline.inspect'])
    assert p['entries'] == entries and p['commands'] == sorted(commands)
    assert p['permissions'] == dict(clock=False, command_groups=[], input_folder=False, net=False,
                                    files=[dict(name='plates', read=False, write=True)])
    assert not p.get('warnings')
    with zipfile.ZipFile(archive) as z:
        entries = json.loads(z.read('plugin.json'))['runtime']['entries']
    fields = {e['name']: e['input_schema']['properties'] for e in entries}
    old = version == '2.3.0'
    assert fields['air']['bearing']['default'] is old
    assert fields['air']['gap']['default'] == (10 if old else 12)
    if old:
        assert 'keyed' not in fields['air']
    else:
        assert fields['air']['keyed']['default'] is False
        assert 'axle' in {v['const'] for v in fields['plates']['scope']['oneOf']}
    h.approval = p['approval']
    approve = {k: p['limits'][k] for k in ('fuel', 'memory_mib')}
    if not old:
        h.folder = h.home / 'plates'
        h.folder.mkdir()
        approve['folders'] = [dict(name='plates', path=str(h.folder), read=False, write=True)]
    installed = h.cmd([('plugin.install', dict(path=str(archive), approval=h.approval,
                                                archive=reviewed, approve=approve))])[0]
    assert installed['installed'] and installed['id'] == 'windcraft'
    if not old:
        folder = h.cmd([h.entry(dict(root=str(h.folder)), 'folder')])[0]['result']
        assert Path(folder['root']) == Path(folder['destination']) == h.folder
    return h


def recipe(axle, gap):
    flags = {PLAIN: 9, STEEL: 11, KEYED: 27}[axle]
    return f'WC2/sunflower/match/{flags}/180/85/12/14/52/55/1/12/{gap}/0/pole/leaf/sunrise'


def check_report(report, axle, gap):
    settings = report['settings']
    bearing = axle != PLAIN
    assert settings['bearing'] is bearing and settings.get('keyed', False) is (axle == KEYED)
    assert settings['gap'] == gap and settings['construction'] == 'air'
    assert report['code'] == recipe(axle, gap), report['code']
    assert report['report']['bore_mm'] == (22.15 if bearing else 8.5)
    parts = set(report['parts'])
    assert parts & {PLAIN, KEYED, STEEL} == {axle}, parts
    assert ('Axle key' in parts) == (axle != STEEL)
    assert ('Rear 608 support' in parts) == bearing
    assert ('Middle thrust sleeve' in parts) == (not bearing)
    shopping = report['shopping']
    assert len(shopping) == {PLAIN: 1, KEYED: 2, STEEL: 5}[axle], shopping
    assert any('round pole, 20 mm outside diameter' in item for item in shopping)
    assert any('2 × 608' in item for item in shopping) == bearing
    assert sum('M8' in item for item in shopping) == (3 if axle == STEEL else 0)
    if axle == PLAIN:
        assert report['hardware'] == ['20mm pole sample 6mm cross hole']
        assert 'printed axle' in ' '.join(report['workshop']).lower()
    elif axle == STEEL:
        assert {'Front W 608-2RS1', 'Rear W 608-2RS1', STEEL,
                'M8 washer ISO 7089', 'M8 locknut DIN 985'} <= set(report['hardware'])


def model_names(path, native, code):
    with zipfile.ZipFile(path) as z:
        assert z.testzip() is None
        model = ET.fromstring(z.read('3D/3dmodel.model'))
        assert model.findtext(f"{CORE}metadata[@name='Description']").endswith(code)
        if native:
            cfg = ET.fromstring(z.read('Metadata/model_settings.config'))
            names = [e.attrib['value'] for e in cfg.findall("./object/metadata[@key='name']")]
            assert 'Metadata/project_settings.config' in z.namelist()
        else:
            assert set(z.namelist()) == {'[Content_Types].xml', '_rels/.rels', '3D/3dmodel.model'}
            names = [e.attrib['name'] for e in model.findall(f'{CORE}resources/{CORE}object')]
        assert len(names) == len(model.findall(f'{CORE}build/{CORE}item')) > 0
        return names


def check_export(h, result, options, report, axle):
    native = options.get('slicer', 'u1') == 'u1'
    assert result['slicer'] == options.get('slicer', 'u1')
    assert result['code'] == report['code'] and Path(result['destination']) == h.folder
    files = [h.folder / name for name in result['files']]
    assert len(files) == (1 if native else len(result['plates']))
    names = [n for path in files for n in model_names(path, native, report['code'])]
    assert len(names) == result['parts']
    assert not set(names).intersection(report['hardware'])
    sheet = (h.folder / result['workshop']).read_text(encoding='utf-8')
    assert report['code'] in sheet
    purchases = sheet.split('WHAT YOU WILL NEED', 1)[1].split('\n\n', 1)[0].splitlines()[1:]
    assert purchases == ['[ ] ' + item for item in report['shopping']], purchases
    if options.get('scope') == 'axle':
        expected = [axle, 'Axle key']
        if options.get('spares', True):
            expected.append('Spare / Axle key' if native else 'Spare - Axle key')
        assert Counter(names) == Counter(expected), names
    else:
        printable = set(report['parts']) - set(report['hardware'])
        assert printable <= set(names), printable - set(names)
        assert set(names) & {PLAIN, KEYED} == ({axle} if axle != STEEL else set())
        assert ('Axle key' in names) == (axle != STEEL)
        assert ('608 fit samples' if axle != PLAIN else 'Axle fit samples') in result['plates'][0]
    print(result['slicer'], options.get('scope', 'all'), axle, len(names), 'objects', flush=True)


def build(h, name, params, axle, gap, source=None):
    path = h.home / (name + '.sc')
    reply = h.cmd([h.entry(params, 'air')], source=source, out=[path])[0]['result']
    check_report(reply, axle, gap)
    if 'wind' in params:
        assert reply['settings']['wind'] == params['wind']
    return path


def reopen(h, path, axle, gap, *exports):
    before = sha(path)
    read = h.entry({}, 'report')
    commands = [read, INSPECT, *(h.entry(o, 'plates') for o in exports), INSPECT, read]
    first, state, *replies, after, last = h.cmd(commands, source=path)
    assert sha(path) == before and first['result'] == last['result']
    assert state['timeline'] == after['timeline'] and state['metadata'] == after['metadata']
    report = first['result']
    check_report(report, axle, gap)
    public = state['metadata']['org.windcraft.plates']
    for key in ('code', 'settings', 'parts', 'ids'):
        assert public[key] == report[key], key
    for reply, options in zip(replies, exports, strict=True):
        check_export(h, reply['result'], options, report, axle)
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--reviewed', required=True, help='Reviewed 2.7.0 primary ZIP SHA-256')
    parser.add_argument('--legacy-archive', type=Path, default=ROOT / 'dist/WindCraft-2.3.0.zip')
    args = parser.parse_args()
    if not __debug__:
        parser.error('Run with assertions enabled.')
    h = install(ROOT / 'dist/WindCraft-2.7.0.zip', args.reviewed.lower(), '2.7.0')
    print('Private test folder', h.home, flush=True)
    old = install(args.legacy_archive, OLD_SHA, '2.3.0')
    original = build(old, 'original-608', {}, STEEL, 10)
    digest = sha(original)
    previous = reopen(h, original, STEEL, 10, {})
    assert 'keyed' not in previous['settings']
    build(h, 'legacy-wind', {'wind': 7}, STEEL, 10, original)
    assert sha(original) == digest

    portable = dict(slicer='bambu', bed_bambu='a1')
    plain = build(h, 'fresh', {}, PLAIN, 12)
    reopen(h, plain, PLAIN, 12, {}, portable, dict(scope='axle'))
    steel = build(h, 'opt-in', dict(bearing=True), STEEL, 12)
    reopen(h, steel, STEEL, 12, {})
    keyed = build(h, 'keyed', dict(bearing=True, keyed=True, gap=14), KEYED, 14)
    reopen(h, keyed, KEYED, 14, {}, dict(**portable, scope='axle', spares=False))
    build(h, 'keyed-wind', {'wind': 7}, KEYED, 14, keyed)
    for axle, gap in [(STEEL, 10), (PLAIN, 12), (KEYED, 14)]:
        load = dict(mode='code', code=recipe(axle, gap))
        path = build(h, f'code-{axle.split()[0]}', load, axle, gap)
        reopen(h, path, axle, gap, portable)
    print('PASS fresh, M8, keyed, 2.3 compatibility, sparse edits, WC2, U1 and portable exports.')


if __name__ == '__main__':
    main()
