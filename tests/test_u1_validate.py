"""In-memory mutation tests, with optional native export integration coverage.

After building the release mill and plates binaries, run the full integration
matrix in PowerShell with $env:WINDCRAFT_U1_MATRIX='1' before running unittest.
"""
import io
import itertools
import json
import os
import subprocess
import tempfile
from functools import lru_cache
from pathlib import Path
import unittest
from unittest.mock import patch
import xml.etree.ElementTree as ET
import zipfile

from u1_validate import InvalidProject, META, MODEL, PROFILE, ROOT, validate
import numpy as np
from PIL import Image, ImageDraw

T = '1 0 0 0 1 0 0 0 1 '
NAMES = ['Front sunflower 12 CCW', 'Socket key', 'Swivel yoke']


def png(im):
    fp = io.BytesIO()
    im.save(fp, format='PNG')
    return fp.getvalue()


@lru_cache(maxsize=2)
def previews(x, y):
    files = {}
    shapes = [
        [(1, [(30, 30), (38, 30), (30, 40)]), (2, [(x, y), (x + 8, y), (x, y + 10)])],
        [(3, [(76, 35), (76, 43), (66, 35)])],
    ]
    for i, plate in enumerate(shapes, 1):
        image = Image.new('RGBA', (512, 512))
        canvas = ImageDraw.Draw(image)
        for oid, triangle in plate:
            pts = [((a - .5) * 512 / 270, (271 - b) * 512 / 270) for a, b in triangle]
            canvas.polygon(pts, fill=(oid, 0, 0, 255))
        files[f'Metadata/pick_{i}.png'] = png(image)
        thumb = Image.new('RGBA', (512, 512), (255, 128, 0, 255))
        thumb.putalpha(image.getchannel('A'))
        files[f'Metadata/plate_{i}.png'] = png(thumb)
    return files


def package():
    # Plate 1 has two parts. Plate 2 exercises a nested reference and a rotation.
    project = {
        'printer_model': 'Snapmaker U1', 'printable_height': '270.05',
        'printable_area': ['0.5x1', '270.5x1', '270.5x271', '0.5x271'],
        'filament_colour': ['#ffcc00', '#f32f07', '#00753c', '#144e45'],
        'filament_type': ['PETG']*4, 'nozzle_diameter': [.4]*4,
        'post_process': [], 'enable_support': '0', 'brim_type':'outer_only',
        'brim_width': '2', 'brim_object_gap': '.1', 'prime_tower_brim_width': '0',
    }
    doc = ET.Element('model', unit='millimeter',
                     xmlns='http://schemas.microsoft.com/3dmanufacturing/core/2015/02')
    root = ET.SubElement(doc, 'resources')
    base = ET.SubElement(root, 'object', id='1')
    mesh = ET.SubElement(base, 'mesh')
    vertices = ET.SubElement(mesh, 'vertices')
    for x, y, z in [(0,0,0), (8,0,0), (0,10,0), (0,0,6)]:
        ET.SubElement(vertices, 'vertex', x=str(x), y=str(y), z=str(z))
    triangles = ET.SubElement(mesh, 'triangles')
    for a, b, c in [(0,2,1), (0,1,3), (0,3,2), (1,2,3)]:
        ET.SubElement(triangles, 'triangle', v1=str(a), v2=str(b), v3=str(c))
    for k in ('2','3'):
        group = ET.SubElement(ET.SubElement(root, 'object', id=k), 'components')
        ET.SubElement(group, 'component', objectid=str(int(k)-1), transform=T+'0 0 0')
    build = ET.SubElement(doc, 'build')
    cfg = ET.Element('config')

    def metadata(node, **kwargs):
        for key, value in kwargs.items():
            ET.SubElement(node, 'metadata', key=key, value=str(value))

    for i, (name, tr, slot) in enumerate(zip(NAMES, [T+'30 30 0', T+'75 30 0',
                                                    '0 1 0 -1 0 0 0 0 1 400 35 0'], [1,1,4]), 1):
        ET.SubElement(build, 'item', objectid=str(i), transform=tr)
        obj = ET.SubElement(cfg,'object',id=str(i))
        metadata(obj, name=name, extruder=slot)
        if i == 1:
            metadata(obj, brim_type='outer_only', brim_width='2')
        if i == 2:
            metadata(obj, brim_type='no_brim', brim_width='0')
        if i == 3:
            metadata(obj, brim_type='outer_only', brim_width='4', wall_loops=5, sparse_infill_density='35%')
        metadata(ET.SubElement(obj,'part',id='1'), name=name, extruder=slot)
    for i, members in enumerate(([1,2], [3]), 1):
        plate = ET.SubElement(cfg, 'plate')
        metadata(plate, plater_id=i, plater_name=f'Plate {i}', filament_maps='1 2 3 4',
                 pick_file=f'Metadata/pick_{i}.png', thumbnail_file=f'Metadata/plate_{i}.png')
        for oid in members:
            metadata(ET.SubElement(plate,'model_instance'), object_id=oid, instance_id=0, identify_id=oid)
    return {
        MODEL:doc, META:cfg, PROFILE:project, **previews(75, 30),
        '[Content_Types].xml':b'<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="model" ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/></Types>',
        '_rels/.rels':b'<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Target="/3D/3dmodel.model" Id="main" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/></Relationships>',
    }


def archive(data):
    out = io.BytesIO()
    with zipfile.ZipFile(out, 'w', compression=zipfile.ZIP_DEFLATED) as z:
        for name, value in data.items():
            if isinstance(value, ET.Element):
                value = ET.tostring(value)
            if isinstance(value, dict):
                value = json.dumps(value)
            z.writestr(name, value)
    out.seek(0)
    return out


def reference():
    """Native-shaped data in print coordinates, before plate translation."""
    mesh = dict(vertices=[[0,0,0], [8,0,0], [0,10,0], [0,0,6]],
                triangles=[[0,2,1], [0,1,3], [0,3,2], [1,2,3]])
    parts = [dict(mesh=mesh, name=name, hardware=False) for name in NAMES]
    parts.append(dict(mesh=mesh, name='Front W 608-2RS1', hardware=True))
    return dict(code='WC2/test', parts=parts), dict(parts=[])


class TestValidation(unittest.TestCase):
    def setUp(self):
        self.data = package()
        self.model = self.data[MODEL]
        self.cfg = self.data[META]
        self.profile = self.data[PROFILE]

    def reject(self, reason, **options):
        with self.assertRaisesRegex(InvalidProject, reason):
            validate(archive(self.data), **options)

    def part_brim(self, oid, width):
        obj = self.cfg.find(f"object[@id='{oid}']")
        obj.find("metadata[@key='brim_type']").set('value', 'outer_only' if width else 'no_brim')
        obj.find("metadata[@key='brim_width']").set('value', str(width))

    def default_brims(self):
        self.profile.update(brim_type='no_brim', brim_width='0')
        self.part_brim(1, 0)

    def test_components_and_xy_rotation(self):
        summary = validate(archive(self.data), expected=NAMES)
        self.assertEqual(summary['plates'], 2)
        self.assertEqual(summary['objects'], 3)
        self.assertEqual(summary['triangles'], 12)
        self.assertEqual(summary['slots'], [1,4])
        self.assertAlmostEqual(summary['min_edge_mm'], 26.9)

    def test_wrong_expected_parts(self):
        with self.assertRaisesRegex(InvalidProject, 'Expected part names'):
            validate(archive(self.data), expected=NAMES[:-1])

    def test_hidden_reference_part(self):
        self.model.find('build/item').set('printable','0')
        self.reject('Unprintable build item')

    def test_purchased_hardware(self):
        self.default_brims()
        self.cfg.find("object/metadata[@key='name']").set('value','M8 washer ISO 7089')
        self.reject('Purchased hardware')

    def test_broken_external_component(self):
        self.model.find('.//component').set(
            '{http://schemas.microsoft.com/3dmanufacturing/production/2015/06}path',
            '/3D/Objects/bad.model')
        self.reject('Unlinked component')

    def test_cyclic_component(self):
        self.model.find('.//component').set('objectid','3')
        self.reject('Cyclic')

    def test_missing_component(self):
        self.model.find('.//component').set('objectid','53')
        self.reject('Missing 3MF object')

    def test_detached_shell(self):
        vertices = self.model.find('.//vertices')
        triangles = self.model.find('.//triangles')
        for vertex in list(vertices):
            point = dict(vertex.attrib, x=str(float(vertex.attrib['x']) + 12))
            ET.SubElement(vertices, 'vertex', point)
        for face in list(triangles):
            indices = {k:str(int(v) + 4) for k,v in face.attrib.items()}
            ET.SubElement(triangles, 'triangle', indices)
        self.reject('Detached mesh')

    def test_hole_in_mesh(self):
        triangles = self.model.find('.//triangles')
        triangles.remove(triangles[1])
        self.reject('mesh')

    def test_bad_vertex(self):
        self.model.find('.//vertex').set('x','nan')
        self.reject('non-finite')

    def test_inverted_winding(self):
        self.model.find('.//triangle').attrib.update(v1='0',v2='1',v3='2')
        self.reject('wound')

    def test_mirrored(self):
        self.model.find('build/item').set('transform','-1 0 0 0 1 0 0 0 1 30 30 0')
        self.reject('mirrored')

    def test_scaled(self):
        self.model.find('.//component').set('transform','2 0 0 0 2 0 0 0 2 0 0 0')
        self.reject('Scaled')

    def test_repeated_plate(self):
        self.cfg.findall('plate')[1].find("metadata[@key='plater_id']").set('value','1')
        self.reject('plate number')

    def test_orphan_assembly(self):
        assembly = ET.SubElement(self.cfg, 'assemble')
        ET.SubElement(assembly, 'assemble_item',object_id='7',instance_id='0')
        self.reject('instance mismatch')

    def test_misplaced_plate(self):
        self.model.findall('build/item')[2].set('transform', T+'45 45 0')
        self.reject('plate 2 edge')

    def test_floating(self):
        self.model.find('build/item').set('transform', T+'30 30 .15')
        self.reject('rest on the bed')

    def test_brim_touches_edge(self):
        self.model.find('build/item').set('transform', T+'2.6 30 0')
        self.reject('edge')

    def test_actual_overlap(self):
        self.model.findall('build/item')[1].set('transform', T+'32 32 0')
        self.reject('overlap')

    def test_brim_overlap(self):
        self.model.findall('build/item')[1].set('transform', T+'39 30 0')
        self.reject('overlap')

    def test_bounding_boxes_overlap_but_triangles_do_not(self):
        self.model.findall('build/item')[1].set('transform', T+'37 39 0')
        self.data.update(previews(37, 39))
        self.assertGreater(validate(archive(self.data))['min_gap_lower_bound_mm'], 0)

    def test_support_at_part_level(self):
        ET.SubElement(self.cfg.find('object/part'), 'metadata', key='enable_support',value='1')
        self.reject('Supports enabled')

    def test_slot_out_of_range(self):
        for node in self.cfg.findall("object[@id='2']//metadata[@key='extruder']"):
            node.set('value', '5')
        self.reject('material slot')

    def test_mismatched_volume_slot(self):
        self.cfg.find("object/part/metadata[@key='extruder']").set('value','2')
        self.reject('Inconsistent slot')

    def test_bad_machine(self):
        self.profile['printer_model']='An unrelated printer'
        self.reject('Wrong printer')

    def test_bad_bed(self):
        self.profile['printable_area'][1]='275.5x1'
        self.reject('build area')

    def test_tower_brim(self):
        for node in self.cfg.findall("object[@id='2']//metadata[@key='extruder']"):
            node.set('value','2')
        self.profile.update(enable_prime_tower='1',prime_tower_brim_width='5')
        self.reject('tower brim')

    def test_default_no_rotor_brim_with_yoke_stability(self):
        self.default_brims()
        result = validate(archive(self.data), brim=False)
        self.assertEqual((result['plates'], result['brim_mm'], result['stabilized_parts']), (2, 0, 1))
        self.reject('requested option', brim=True)

    def test_optional_rotor_brim_and_stability(self):
        result = validate(archive(self.data), brim=True, stabilize=True)
        self.assertEqual((result['brim_mm'], result['stabilized_parts']), (2, 1))
        self.reject('requested option', brim=False)
        self.reject('still has a stabilization brim', stabilize=False)

    def test_no_brims_at_all(self):
        self.default_brims()
        self.part_brim(3, 0)
        result = validate(archive(self.data), brim=False, stabilize=False)
        self.assertEqual((result['brim_mm'], result['stabilized_parts']), (0, 0))
        self.reject('narrow-foot brim', stabilize=True)

    def test_rotor_only_brim(self):
        self.part_brim(3, 0)
        result = validate(archive(self.data), brim=True, stabilize=False)
        self.assertEqual((result['brim_mm'], result['stabilized_parts']), (2, 0))

    def test_brim_option_ignored_in_non_rotor_scope(self):
        self.cfg.find("object/metadata[@key='name']").set('value', 'Leaf tail')
        self.default_brims()
        self.assertEqual(validate(archive(self.data), brim=True)['brim_mm'], 0)
        self.profile.update(brim_type='outer_only', brim_width='2')
        self.reject('without rotors', brim=True)

    def test_off_with_stale_global_width(self):
        self.default_brims()
        self.profile['brim_width'] = '2'
        self.reject('zero width', brim=False)

    def test_off_with_stale_object_width(self):
        self.default_brims()
        self.cfg.find("object/metadata[@key='brim_width']").set('value', '2')
        self.reject('zero brim width', brim=False)

    def test_missing_explicit_zero(self):
        obj = self.cfg.find("object[@id='2']")
        obj.remove(obj.find("metadata[@key='brim_width']"))
        self.reject('zero brim width')

    def test_wrong_rotor_override_on(self):
        self.default_brims()
        self.part_brim(1, 2)
        self.reject('rotor brim disagrees', brim=False)

    def test_wrong_rotor_override_off(self):
        self.part_brim(1, 0)
        self.reject('rotor brim disagrees', brim=True)

    def test_no_tower_brim_when_rotor_option_on(self):
        self.profile['prime_tower_brim_width'] = '2'
        self.reject('tower brim', brim=True)

    def test_no_tower_brim_when_option_off(self):
        self.default_brims()
        self.profile['prime_tower_brim_width'] = '2'
        self.reject('tower brim', brim=False)

    def test_plate_level_tower_override(self):
        for node in self.cfg.findall("object[@id='2']//metadata[@key='extruder']"):
            node.set('value', '2')
        self.profile.update(enable_prime_tower='1', wipe_tower_x=['48']*2, wipe_tower_y=['199']*2)
        ET.SubElement(self.cfg.find('plate'), 'metadata', key='prime_tower_brim_width', value='2')
        self.reject('tower brim override', brim=True)

    def test_inactive_tower_override_on_later_plate(self):
        plate = self.cfg.findall('plate')[1]
        ET.SubElement(plate, 'metadata', key='prime_tower_brim_width', value='2')
        self.reject('tower brim override on plate 2', brim=True)

    def test_legacy_widths_only_when_optional_state_inferred(self):
        desc = ET.SubElement(self.model, 'metadata', name='Description')
        desc.text = 'WindCraft Air recipe WC2/legacy'
        self.profile['prime_tower_brim_width'] = '2'
        self.assertEqual(validate(archive(self.data))['brim_mm'], 2)
        self.reject('tower brim', brim=True)

    def test_automatic_brim(self):
        self.profile['brim_type']='auto_brim'
        self.reject('Unspecified brim size')

    def test_wrong_rotor_brim(self):
        self.profile['brim_width']='5'
        self.reject('2 mm outer brim')

    def test_yoke_foot(self):
        self.cfg.find("object[@id='3']/metadata[@key='brim_width']").set('value','2')
        self.reject('narrow-foot brim')

    def test_tall_mast(self):
        self.cfg.find("object[@id='3']/metadata[@key='name']").set('value','Mast and 20mm socket')
        self.reject('tall-part brim')

    def test_stock_macro_change(self):
        self.profile['machine_end_gcode']='; placeholder'
        self.reject('machine code')

    def test_postprocessing(self):
        self.profile['post_process']=['placeholder']
        self.reject('Post-processing')

    def test_toolpath(self):
        self.data['Metadata/plate_1.gcode']=b'; placeholder'
        self.reject('Embedded toolpaths')

    def test_missing_pick_metadata(self):
        plate = self.cfg.find('plate')
        plate.remove(plate.find("metadata[@key='pick_file']"))
        self.reject('pick file')

    def test_missing_pick_pixels(self):
        del self.data['Metadata/pick_1.png']
        self.reject('Missing pick_file')

    def test_pick_wrong_plate(self):
        self.cfg.find("plate/metadata[@key='pick_file']").set('value', 'Metadata/pick_2.png')
        self.reject('wrong pick file')

    def test_interpolated_pick_id(self):
        path = 'Metadata/pick_1.png'
        image = Image.open(io.BytesIO(self.data[path]))
        image.putpixel((20, 20), (1, 0, 0, 128))
        self.data[path] = png(image)
        self.reject('pick RGBA')

    def test_missing_pick_id(self):
        path = 'Metadata/pick_1.png'
        image = np.array(Image.open(io.BytesIO(self.data[path])))
        image[image[:, :, 0] == 2] = 0
        self.data[path] = png(Image.fromarray(image))
        self.reject('Wrong pick IDs')

    def test_misaligned_pick_ids(self):
        path = 'Metadata/pick_1.png'
        image = np.array(Image.open(io.BytesIO(self.data[path])))
        ids = image[:, :, 0]
        ids[ids != 0] = 3 - ids[ids != 0]
        self.data[path] = png(Image.fromarray(image))
        self.reject('does not cover')

    def test_wrong_pick_size(self):
        self.data['Metadata/pick_1.png'] = png(Image.new('RGBA', (256, 256)))
        self.reject('Invalid preview dimensions')

    def test_wrong_thumbnail(self):
        self.data['Metadata/plate_1.png'] = self.data['Metadata/plate_2.png']
        self.reject('Thumbnail and pick image disagree')

    def test_wrong_thumbnail_coverage(self):
        self.data['Metadata/plate_1.png'] = png(Image.new('RGBA', (256, 256)))
        self.reject('Thumbnail and pick image disagree')

    def test_native_color_mismatch(self):
        main, coupons = reference()
        main['parts'][0]['color'] = '#FFFFFF'
        with patch('u1_validate.native', return_value=(main, coupons)):
            with self.assertRaisesRegex(InvalidProject, 'palette color'):
                validate(archive(self.data), settings={})

    def test_wrong_embedded_recipe(self):
        desc = ET.SubElement(self.model, 'metadata', name='Description')
        desc.text = 'WindCraft recipe WC2/other-project'
        with patch('u1_validate.native', return_value=reference()):
            with self.assertRaisesRegex(InvalidProject, 'Embedded recipe'):
                validate(archive(self.data), settings={})

    def test_classic_recipe(self):
        with self.assertRaisesRegex(InvalidProject, 'WC2'):
            validate(archive(self.data),recipe='WC1/sunflower')

    def test_native_includes_buy_list_and_printable_geometry(self):
        with patch('u1_validate.native', return_value=reference()):
            result = validate(archive(self.data), settings={}, fits=0, spares=False)
        self.assertEqual(result['native_parts'], 3)

    def test_native_detects_missing_parts(self):
        main, coupons = reference()
        main['parts'].append(dict(name='Leaf tail', hardware=False, mesh={}))
        with patch('u1_validate.native', return_value=(main, coupons)):
            with self.assertRaisesRegex(InvalidProject, 'Missing'):
                validate(archive(self.data), settings={})

    def test_native_detects_changed_printed_shape(self):
        self.model.findall('.//vertex')[1].set('x','8.02')
        with patch('u1_validate.native', return_value=reference()):
            with self.assertRaisesRegex(InvalidProject, 'Mesh differs'):
                validate(archive(self.data), settings={})

    def test_native_detects_wrong_color_assignment(self):
        for node in self.cfg.findall("object[@id='2']//metadata[@key='extruder']"):
            node.set('value','2')
        with patch('u1_validate.native', return_value=reference()):
            with self.assertRaisesRegex(InvalidProject, 'filament assignment'):
                validate(archive(self.data), settings={})

    def test_native_detects_missing_requested_extras(self):
        with patch('u1_validate.native', return_value=reference()):
            with self.assertRaisesRegex(InvalidProject, 'fit sets'):
                validate(archive(self.data), settings={}, fits=1)
            with self.assertRaisesRegex(InvalidProject, 'spare key'):
                validate(archive(self.data), settings={}, spares=True)


def matrix_cases():
    """Include both kit modes, the full pattern library, and boundary dimensions."""
    for brim, stabilize in itertools.product((False, True), repeat=2):
        for scope in ('all', 'mount', 'fit', 'rotors'):
            yield dict(base='stake'), dict(scope=scope, brim=brim, stabilize=stabilize)
    for book in ('presets.json', 'air-presets.json'):
        for preset in json.loads((ROOT / book).read_text(encoding='utf-8')):
            for bearing in (True, False):
                yield dict(mode='preset', preset=preset['id'], bearing=bearing), {}
    for i, style in enumerate(('sunflower', 'spiral', 'optical', 'honeycomb', 'web',
                               'snowflake', 'rose', 'toroidal', 'fan')):
        for large in (True, False):
            yield dict(style=style, diameter=240 if large else 120, ratio=100 if large else 70,
                       count=20, rear_count=20, base='clamp', tail='arrow', clockwise=bool(i % 2),
                       pitch=62 if large else 50, sweep=100 if large else 0,
                       thickness=.8 if large else 1.4, fit=.15 if large else -.15), {}
    for pole, double, bearing in itertools.product((12, 19.05, 20, 25.4, 32), (True, False), (True, False)):
        for scope in ('all', 'mount'):
            yield dict(base='pole', pole_mm=pole, diameter=240, gap=18, double=double,
                       bearing=bearing), dict(scope=scope)
    for double, bearing, base in itertools.product((True, False), (True, False),
                                                   ('pole', 'clamp', 'stake', 'none')):
        for scope in ('all', 'rotors', 'front', 'rear', 'mount', 'fit'):
            if (scope == 'rear' and not double) or (scope == 'mount' and base == 'none'):
                continue
            yield dict(style='fan', rear_style='toroidal', diameter=238.25, count=5,
                       rear_count=19, base=base, double=double, bearing=bearing, tail='arrow',
                       gap=18, layout='assembly', hardware=True, bed=200, margin=15, plate=30), dict(
                           scope=scope, fits=not bearing, spares=not double)


@unittest.skipUnless(os.environ.get('WINDCRAFT_U1_MATRIX') == '1', 'Optional native exporter matrix')
class NativeExport(unittest.TestCase):
    def test_native_export(self):
        executable = ROOT / 'target/release' / ('plates.exe' if os.name == 'nt' else 'plates')
        work = ROOT / 'work/plate-check'
        work.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=work) as folder:
            path = Path(folder) / 'project.3mf'

            def export(params, options):
                request = json.dumps(dict(settings=params, options=options)).encode()
                return subprocess.run([str(executable), str(path)], input=request, capture_output=True,
                                      timeout=60)

            for params, opts in matrix_cases():
                with self.subTest(settings=params, options=opts):
                    params['construction'] = 'air'
                    proc = export(params, opts)
                    self.assertEqual(proc.returncode, 0, proc.stderr.decode())
                    info = json.loads(proc.stdout)
                    self.assertEqual(path.stat().st_size, info['bytes'])
                    self.assertLessEqual(info['bytes'], 1_048_576)
                    scope = opts.get('scope', 'all')
                    samples = scope == 'fit' or (scope == 'all' and opts.get('fits', True))
                    spares = scope in ('all', 'mount') and opts.get('spares', True)
                    double = params.get('double', True)
                    brim = opts.get('brim', False)
                    stabilize = opts.get('stabilize', True)
                    result = validate(path, settings=params, layout=scope,
                                      fits=(1 + int(double)) if samples else 0, spares=spares,
                                      brim=brim, stabilize=stabilize)
                    expect_brim = brim and scope not in ('fit', 'mount')
                    self.assertEqual(result['brim_mm'], 2 if expect_brim else 0)
                    has_mount = scope in ('all', 'mount') and params.get('base') != 'none'
                    self.assertEqual(result['stabilized_parts'] > 0, has_mount and stabilize)
                    with zipfile.ZipFile(path) as zf:
                        project = ET.fromstring(zf.read(MODEL))
                        description = project.findtext("{*}metadata[@name='Description']")
                        self.assertIn('WindCraft recipe ' + info['code'], description)
                        title = project.findtext("{*}metadata[@name='Title']")
                        self.assertIn('WindCraft / ', title)
                    self.assertEqual(result['objects'], info['objects'])
                    self.assertEqual(result['plates'], len(info['plates']))
                    self.assertEqual(result['embedded_recipe'], info['code'])
                    pole = params.get('pole_mm', 20)
                    suffix = [] if pole == 20 else [str(pole)]
                    self.assertEqual(info['code'].split('/')[17:], suffix)
                    if 'pole_mm' in params:
                        self.assertIn(f'Mast and {pole}mm socket', result['names'])
                    path.unlink()
            for params, options in [
                ({'construction': 'classic'}, {}),
                ({'construction': 'air', 'base': 'none'}, {'scope': 'mount'}),
                ({'construction': 'air', 'double': False}, {'scope': 'rear'}),
                ({'construction': 'air', 'pole_mm': 32.01}, {}),
                ({'construction': 'air', 'pole_mm': 11.99}, {}),
                ({'construction': 'air'}, {'name': '../folder'}),
            ]:
                with self.subTest(rejected=params, options=options):
                    proc = export(params, options)
                    self.assertNotEqual(proc.returncode, 0)
                    self.assertFalse(path.exists())


if __name__ == '__main__':
    unittest.main()
