"""Independent, read-only validator for WindCraft Snapmaker U1 projects.

Run python tests/u1_validate.py project.3mf --recipe WC2/... from WindCraft.
Use --no-brim to verify the default, or --brim for the optional 2 mm brim.
Tall or narrow mount parts retain their own brims unless --no-stabilize is set.
The optional native comparison invokes a local development build of mill.
A successful geometry check still needs an Orca slice and a physical trial.
"""
from __future__ import annotations

import argparse
from collections import Counter, defaultdict
from dataclasses import dataclass
import hashlib
import io
import itertools
import json
import math
import os
from pathlib import Path
import posixpath
import re
import subprocess
import sys
import xml.etree.ElementTree as ET
import zipfile

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'work/deps'))
os.environ.setdefault('OPENBLAS_NUM_THREADS', '1')
import numpy as np
from PIL import Image
from scipy.ndimage import maximum_filter
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components
from scipy.spatial import cKDTree
import shapely

MODEL = '3D/3dmodel.model'
META = 'Metadata/model_settings.config'
PROFILE = 'Metadata/project_settings.config'
PROD = '{http://schemas.microsoft.com/3dmanufacturing/production/2015/06}'
EPS = 1e-4
HARDWARE = re.compile(r'\b(?:bolt|washer|locknut|2rs1|pole sample|bearing hardware)\b', re.I)
ROTOR = re.compile(r'\b(?:rotor\b|(?:front|rear)\b.*\bC?CW|(?:front|rear)\s+\d+\s*$)', re.I)
# The standard Snapmaker Orca 2.4.3 PETG template contains these installed
# machine macros even in an unsliced file. Unrecognized macros need review.
U1_MACROS = {
    'before_layer_change_gcode': '3a8c566f7b1de0590ad39501874538497987b96c0d6f2914ebc02b64b331d3bf',
    'change_filament_gcode': 'cc6bb967f97c4076dee8c14778b4abd18e9a8e2f520e8dd7850651f5e9b9e6e7',
    'layer_change_gcode': 'e562f0e507b8968ee1bd0302f04ed2f8a4dff18d20dc6d131e4993c5d9d2c0ce',
    'machine_end_gcode': '485d67d1dfa8ec829b51d84877b1d028d388aa2ec540bd59e2a9c6eb7e3c3e21',
    'machine_pause_gcode': 'dd9965c086fc5fa6b3d9759ea204a568f355e53fdd4d495913857701f9887969',
    'machine_start_gcode': '2a967b961c2aa7a949e5e91a99ebe23f4b5685599f66c4a5ef44fcdfbe4e0f0d',
}


class InvalidProject(ValueError):
    """The exported project violates a checked U1 invariant."""


def require(condition, message):
    if not condition:
        raise InvalidProject(message)


def props(element):
    values = {}
    for entry in element.findall('metadata'):
        key = entry.attrib['key']
        require(key not in values, f'Duplicate metadata {key}')
        values[key] = entry.attrib['value']
    return values


def disabled(value):
    return value in (0, False, 'false', '0', '', None)


def check_options(config, *, stock=False):
    require(disabled(config.get('enable_support')), 'Supports enabled in a WindCraft project')
    require(disabled(config.get('raft_layers')), 'Raft enabled in a WindCraft project')
    for key, value in config.items():
        key = key.lower()
        if 'post_process' in key:
            require(not value or value == [''], 'Post-processing is enabled')
        if key.endswith('_gcode') and key != 'emit_machine_limits_to_gcode':
            for macro in value if isinstance(value, list) else [value]:
                if macro:
                    require(stock and isinstance(macro, str) and
                            hashlib.sha256(macro.encode()).hexdigest() == U1_MACROS.get(key),
                            f'Unexpected custom machine code in {key}')


def check_profile(cfg):
    check_options(cfg, stock=True)
    require(cfg.get('printer_model', 'Snapmaker U1') == 'Snapmaker U1' and
            'snapmaker u1' in cfg.get('printer_settings_id', cfg.get('printer_model', '')).lower(),
            'Wrong printer profile')
    require('enable_support' in cfg, 'Missing support setting')
    colors = cfg['filament_colour']
    slots = len(colors)
    require(0 < slots <= 4 and all(re.fullmatch(r'#[a-fA-F0-9]{6}(?:[a-fA-F0-9]{2})?', c)
                                   for c in colors), 'Invalid U1 filament colors or slot count')
    for key in ('filament_settings_id', 'filament_type'):
        if key in cfg:
            require(len(cfg[key]) == slots and all(cfg[key]), f'Missing {key} for a filament slot')
    if 'nozzle_diameter' in cfg:
        require(all(abs(float(d) - .4) < EPS for d in cfg['nozzle_diameter']),
                'WindCraft U1 profiles target 0.4 mm nozzles')
    bounds = cfg.get('printable_area', ['0.5x1', '270.5x1', '270.5x271', '0.5x271'])
    points = np.array([[float(v) for v in pair.split('x')] for pair in bounds])
    require(points.shape == (4, 2) and np.isfinite(points).all(), 'Bad build area')
    lo, hi = points.min(0), points.max(0)
    require(np.max(np.abs(hi - lo - 270)) < EPS and
            abs(shapely.Polygon(points).area - 270 ** 2) < EPS and
            np.max(np.abs(lo)) <= 1 + EPS, 'Unexpected U1 build area')
    max_z = float(cfg.get('printable_height', 270.05))
    require(0 < max_z <= 270.05 + EPS, 'Unexpected U1 build height')
    return lo, hi, max_z, slots


def transform(raw):
    """3MF uses a row-vector linear transform plus XYZ translation."""
    if raw is None:
        return np.eye(4)
    t = np.array([float(i) for i in raw.split()])
    require(t.shape == (12,) and np.isfinite(t).all(), 'Malformed 3MF transform')
    matrix = np.eye(4)
    matrix[:, :3] = t.reshape((4, 3))
    r = matrix[:3, :3]
    require(np.max(np.abs(r.T @ r - np.eye(3))) < 1e-5 and np.linalg.det(r) > .99999,
            'Scaled, skewed or mirrored transform')
    return matrix


def mesh_arrays(node, label):
    vertices = np.array([[float(v.attrib[k]) for k in ('x', 'y', 'z')]
                         for v in node.findall('{*}vertices/{*}vertex')])
    faces = np.array([[int(f.attrib[k]) for k in ('v1', 'v2', 'v3')]
                      for f in node.findall('{*}triangles/{*}triangle')], dtype=np.int64)
    require(len(vertices) >= 4 and len(faces) >= 4 and np.isfinite(vertices).all(),
            f'Empty or non-finite mesh for {label}')
    require(faces.min() >= 0 and faces.max() < len(vertices) and
            len(np.unique(faces)) == len(vertices), f'Invalid vertex references for {label}')
    a, b, c = vertices[faces].transpose(1, 0, 2)
    require(np.min(np.linalg.norm(np.cross(b - a, c - a), axis=1)) > 1e-10,
            f'Degenerate triangles for {label}')
    require(np.sum(a * np.cross(b, c)) > 0, f'Nonpositive mesh volume for {label}')
    edges = np.vstack([faces[:, [0, 1]], faces[:, [1, 2]], faces[:, [2, 0]]])
    forward = np.sort(edges[:, 0] * len(vertices) + edges[:, 1])
    reverse = np.sort(edges[:, 1] * len(vertices) + edges[:, 0])
    require(np.array_equal(forward, reverse) and np.all(np.diff(forward) > 0),
            f'Open, duplicated or inconsistently wound mesh for {label}')
    graph = coo_matrix((np.ones(len(edges), dtype=bool), edges.T),
                       shape=(len(vertices), len(vertices)))
    require(connected_components(graph, directed=False, return_labels=False) == 1,
            f'Detached mesh shells for {label}')
    return vertices, faces


def xml(zf, name):
    payload = zf.read(name)
    require(b'<!DOCTYPE' not in payload and b'<!ENTITY' not in payload, 'Unexpected XML declarations')
    return ET.fromstring(payload)


def part_path(parent, raw):
    require(raw and '..' not in raw.split('/') and '\\' not in raw and ':' not in raw,
            f'Unsafe model path {raw!r}')
    return posixpath.normpath(posixpath.join(posixpath.dirname(parent), raw)).lstrip('/')


def check_package(zf):
    names = zf.namelist()
    require(len(set(n.lower() for n in names)) == len(names), 'Duplicate package entries')
    require(sum(i.file_size for i in zf.infolist()) < 512 * 1024**2, 'Unusually large project')
    for name in names:
        require(not name.startswith('/') and '..' not in name.split('/') and '\\' not in name
                and ':' not in name, f'Unsafe archive name {name!r}')
        require(not re.search(r'(?:\.gcode(?:\.|$)|\.bgcode$|custom_gcode|slice_info\.config)', name, re.I),
                f'Embedded toolpaths or slice data in {name}')
    require(zf.testzip() is None, 'Invalid archive CRC')
    require({MODEL, META, PROFILE, '[Content_Types].xml', '_rels/.rels'}.issubset(names),
            'Missing native 3MF project records')
    types = xml(zf, '[Content_Types].xml')
    require(any(d.get('Extension') == 'model' and d.get('ContentType') ==
                'application/vnd.ms-package.3dmanufacturing-3dmodel+xml'
                for d in types.findall('{*}Default')), 'Missing model content type')
    relationships = defaultdict(set)
    for name in names:
        if not name.endswith('.rels'):
            continue
        parent = posixpath.join(posixpath.dirname(posixpath.dirname(name)),
                                posixpath.basename(name)[:-5])
        ids = set()
        for link in xml(zf, name):
            rid = link.attrib['Id']
            require(rid not in ids, f'Duplicate relationship {rid}')
            ids.add(rid)
            require(link.get('TargetMode', 'Internal') == 'Internal', 'External relationship in project')
            target = part_path(parent, link.attrib['Target'])
            require(target in names, f'Missing relationship target {target}')
            if link.get('Type', '').endswith('/3dmodel'):
                relationships[parent].add(target)
    require(MODEL in relationships[''], 'Missing primary model relationship')
    return relationships


class Resources:
    def __init__(self, zf, links):
        self.zf, self.links = zf, links
        self.models, self.objects, self.meshes = {}, {}, {}
        self.used = set()
        self.load(MODEL)

    def load(self, path):
        if path in self.models:
            return
        model = xml(self.zf, path)
        require(model.get('unit', 'millimeter') == 'millimeter', f'Non-mm geometry in {path}')
        self.models[path] = model
        for obj in model.findall('{*}resources/{*}object'):
            key = path, obj.attrib['id']
            require(key not in self.objects and int(key[1]) > 0, f'Duplicate or invalid object {key}')
            require(obj.get('type', 'model') == 'model', f'Unexpected resource type {key}')
            self.objects[key] = obj

    def leaves(self, path, oid, matrix, ancestors=()):
        """Resolve component trees in the primary model and in linked production parts."""
        self.load(path)
        key = path, oid
        require(key not in ancestors and len(ancestors) < 32, 'Cyclic or too-deep component graph')
        require(key in self.objects, f'Missing 3MF object {key}')
        self.used.add(key)
        obj = self.objects[key]
        subs = obj.findall('{*}components/{*}component')
        meshes = obj.findall('{*}mesh')
        require((len(meshes) == 1 and not subs) or (subs and not meshes),
                f'Invalid mesh/component structure {key}')
        if meshes:
            if key not in self.meshes:
                self.meshes[key] = mesh_arrays(meshes[0], key)
            v, f = self.meshes[key]
            yield oid, v @ matrix[:3, :3] + matrix[3, :3], f
        for component in subs:
            subfile = component.get(PROD + 'path')
            target = part_path(path, subfile) if subfile else path
            require(target == path or target in self.links[path], f'Unlinked component {target}')
            yield from self.leaves(target, component.attrib['objectid'],
                                   transform(component.get('transform')) @ matrix, ancestors + (key,))


@dataclass
class Print:
    name: str
    slot: int
    plate: int
    vertices: np.ndarray
    faces: np.ndarray
    brim: float
    clearance: float

    @property
    def box(self):
        return shapely.box(*self.vertices[:, :2].min(0), *self.vertices[:, :2].max(0))

    def footprint(self):
        triangles = self.vertices[self.faces, :2]
        rings = shapely.polygons(triangles)
        return shapely.union_all(rings[shapely.area(rings) > 1e-10])


def check_brim_profile(cfg, requested, objects, legacy):
    """Audit the stored values too, even when Orca would ignore a stale width."""
    mode = cfg.get('brim_type')
    require(mode in ('outer_only', 'no_brim'), 'Unspecified brim size in project settings')
    enabled = mode == 'outer_only'
    rotors = any(ROTOR.search(props(obj).get('name', '')) for obj in objects.values())
    require(rotors or not enabled or legacy, 'Project without rotors has the rotor brim enabled')
    if requested is not None:
        require((requested and rotors) == enabled, 'Project brim setting differs from the requested option')
    # The original standalone, single-color 608 gauges had no rotors or tower
    # and retained inactive stock widths. Never relax an explicit option check.
    old_gauges = (legacy and not enabled and disabled(cfg.get('enable_prime_tower'))
                  and objects and all(re.fullmatch(r'.+ / [123] bumps? / 22\.\d+ mm',
                                                   props(obj).get('name', ''))
                                      for obj in objects.values()))
    if not old_gauges:
        width = 2 if enabled else 0
        require(abs(float(cfg['brim_width']) - width) < EPS,
                'Project needs a 2 mm outer brim when selected, otherwise a zero width')
        tower = width if legacy else 0
        require(abs(float(cfg['prime_tower_brim_width']) - tower) < EPS,
                f'Project needs a {tower} mm tower brim')
    return enabled


def read_print(name, slot, plate, v, f, cfg, profile, brim, stabilize, legacy):
    lo, hi, max_z, slots = profile
    require(name and not HARDWARE.search(name), f'Purchased hardware or empty object name {name!r}')
    require(1 <= slot <= slots, f'Invalid material slot {slot} for {name}')
    require(abs(v[:, 2].min()) < EPS and v[:, 2].max() <= max_z + EPS,
            f'{name} does not rest on the bed or exceeds build height')
    require(np.any(np.all(np.abs(v[f, 2]) < EPS, axis=1)), f'{name} has no flat face on the bed')
    mode = cfg.get('brim_type', 'no_brim')
    require(mode in ('outer_only', 'no_brim', 'outer_and_inner', 'inner_only'),
            f'Unspecified brim size for {name}')
    stored = float(cfg.get('brim_width', 0))
    width = stored if mode in ('outer_only', 'outer_and_inner') else 0
    gap = float(cfg.get('brim_object_gap', .1))
    require(width >= 0 and gap >= 0 and math.isfinite(width + gap), f'Invalid brim for {name}')
    n = name.casefold()
    tall = n.startswith('mast ') or n == 'ground stake'
    narrow = n in ('swivel yoke', 'middle 608 support', 'middle thrust sleeve')
    if ROTOR.search(name):
        require(mode == ('outer_only' if brim else 'no_brim')
                and abs(stored - (2 if brim else 0)) < EPS,
                f'{name} rotor brim disagrees with the project settings')
    elif tall or narrow:
        if not stabilize:
            require(mode == 'no_brim', f'{name} still has a stabilization brim')
        elif tall:
            require(mode == 'outer_only' and abs(width - 6) < EPS, f'{name} needs the tall-part brim')
        else:
            require(mode == 'outer_only' and abs(width - 4) < EPS, f'{name} needs the narrow-foot brim')
        require(int(cfg.get('wall_loops', 0)) >= 5 and
                float(str(cfg.get('sparse_infill_density', '0')).rstrip('%')) >= 35,
                f'{name} needs the mount wall and infill overrides')
    elif not legacy:
        require(mode == 'no_brim', f'Unexpected brim on {name}')
    clear = width + (gap if width else 0)
    margin = min((v[:, :2].min(0) - lo).min(), (hi - v[:, :2].max(0)).min()) - clear
    require(margin > EPS, f'{name} or its brim crosses plate {plate} edge ({margin:g} mm)')
    return Print(name, slot, plate, v, f, width, clear), margin


def placements(settings, zf, slots):
    plates = settings.findall('plate')
    require(len(plates) > 0, 'No plates in 3MF')
    objects, links, seen, ids = {}, {}, set(), set()
    for obj in settings.findall('object'):
        oid = obj.attrib['id']
        require(oid not in objects, f'Duplicate object settings {oid}')
        objects[oid] = obj
        check_options(props(obj))
    for node in plates:
        d = props(node)
        check_options(d)
        i = int(d['plater_id'])
        require(1 <= i <= len(plates) and i not in seen, f'Invalid plate number {i}')
        seen.add(i)
        for key in ('thumbnail_file', 'thumbnail_no_light_file', 'top_file', 'pick_file'):
            if d.get(key):
                require(d[key].lstrip('/') in zf.namelist(), f'Missing {key} for plate {i}')
        if 'filament_maps' in d:
            maps = list(map(int, d['filament_maps'].split()))
            require(len(maps) == slots and all(1 <= x <= 4 for x in maps),
                    f'Invalid physical filament map on plate {i}')
        instances = node.findall('model_instance')
        require(instances, f'Empty plate {i}')
        for instance in instances:
            m = props(instance)
            key = m['object_id'], int(m['instance_id'])
            require(key not in links and key[0] in objects, f'Invalid plate assignment for {key}')
            if 'identify_id' in m:
                require(m['identify_id'] not in ids, 'Duplicate instance identifier')
                ids.add(m['identify_id'])
            links[key] = i
    return objects, links, len(plates)


def rgba(zf, path, sizes):
    with Image.open(io.BytesIO(zf.read(path))) as image:
        require(image.format == 'PNG' and image.mode == 'RGBA' and
                image.size[0] == image.size[1] and image.width in sizes,
                f'Invalid preview dimensions or format for {path}')
        return np.asarray(image)


def check_previews(settings, zf, prints, profile):
    """Orca reads the object selection image again when saving a sliced project."""
    lo, hi, _, _ = profile
    expected = set()
    for plate in settings.findall('plate'):
        info = props(plate)
        i = int(info['plater_id'])
        pick = f'Metadata/pick_{i}.png'
        expected.add(pick)
        require(info.get('pick_file', '').lstrip('/') == pick, f'Missing or wrong pick file on plate {i}')
        pixels = rgba(zf, pick, [512])
        ids, alpha = pixels[:, :, 0], pixels[:, :, 3]
        require(not pixels[:, :, 1:3].any() and np.array_equal(alpha == 255, ids != 0)
                and np.array_equal(alpha == 0, ids == 0), f'Invalid pick RGBA values on plate {i}')
        members = [props(p) for p in plate.findall('model_instance')]
        labels = {int(m['object_id']) for m in members}
        require(set(np.unique(ids)) == {0, *labels}, f'Wrong pick IDs on plate {i}')
        for m in members:
            oid = m['object_id']
            parts = prints[oid, int(m['instance_id'])]
            xy = np.vstack([p.vertices[:, :2] for p in parts])
            left, bottom = xy.min(0)
            right, top = xy.max(0)
            projected = np.array([left - lo[0], hi[1] - top, right - lo[0], hi[1] - bottom]) * 512 / 270
            y, x = np.nonzero(ids == int(oid))
            actual = [x.min(), y.min(), x.max() + 1, y.max() + 1]
            require(np.max(np.abs(projected - actual)) <= 2.5,
                    f'Pick ID {oid} does not cover its object on plate {i}')
        thumb = rgba(zf, info['thumbnail_file'].lstrip('/'), [256, 512])[:, :, 3]
        if len(thumb) == 256:
            # WindCraft downsamples four coverage samples per thumbnail pixel.
            coverage = alpha.reshape(256, 2, 256, 2).sum((1, 3), dtype=np.uint16)
            aligned = np.array_equal((coverage + 2) // 4, thumb)
        else:
            # The original 512 px thumbnails include a light 3–4 px outline.
            aligned = (np.all(thumb[alpha > 0] > 0)
                       and np.all(maximum_filter(alpha, size=9)[thumb > 0] > 0))
        require(aligned, f'Thumbnail and pick image disagree on plate {i}')
    require(expected == {p for p in zf.namelist() if p.startswith('Metadata/pick_')},
            'Extra pick images in project')


def read_project(zf, *, brim=None, stabilize=True):
    refs = check_package(zf)
    cfg = json.loads(zf.read(PROFILE))
    profile = check_profile(cfg)
    settings = xml(zf, META)
    objects, links, count = placements(settings, zf, profile[-1])
    tree = Resources(zf, refs)
    description = tree.models[MODEL].findtext("{*}metadata[@name='Description']", '')
    # Older static kits and the first WC2 prototype also set a 2 mm tower brim.
    # This compatibility path is intentionally unavailable for explicit checks.
    legacy = brim is None and (description.startswith('Snapmaker U1, four PETG slots.')
                               or 'WindCraft Air recipe WC2/' in description)
    brim = check_brim_profile(cfg, brim, objects, legacy)
    plate_options = {int(p['plater_id']): p for p in map(props, settings.findall('plate'))}
    rows, seen, by_instance = defaultdict(list), Counter(), defaultdict(list)
    cols = math.ceil(math.sqrt(count))
    min_edge, min_gap = math.inf, math.inf
    assembly = settings.findall('assemble/assemble_item')
    if assembly:
        keys = Counter((obj.attrib['object_id'], int(obj.attrib['instance_id'])) for obj in assembly)
        require(keys == Counter(links.keys()), 'Assembly / plate instance mismatch')
        for obj in assembly:
            transform(obj.get('transform'))
    for item in tree.models[MODEL].findall('{*}build/{*}item'):
        oid = item.attrib['objectid']
        key = oid, seen[oid]
        require(key in links, f'No plate assigned to {key}')
        require(item.get('printable', '1') in ('1', 'true'), f'Unprintable build item {key}')
        seen[oid] += 1
        plate = links.pop(key)
        # Native Snapmaker Orca uses a grid with 20% bed spacing.
        row, col = divmod(plate - 1, cols)
        offset = np.array([324 * col, -324 * row, 0.])
        meta = objects[oid]
        d = props(meta)
        parts = meta.findall('part')
        subs = list(tree.leaves(MODEL, oid, transform(item.get('transform'))))
        require(len(parts) == len(subs) or (not parts and len(subs) == 1),
                f'Part/volume count mismatch for {oid}')
        volume_data = {}
        for part in parts:
            sub_id = part.attrib['id']
            require(part.get('subtype', 'normal_part') == 'normal_part' and sub_id not in volume_data,
                    f'Invalid part type or duplicate volume in {oid}')
            volume_data[sub_id] = props(part)
            check_options(volume_data[sub_id])
        for sid, v, f in subs:
            part = volume_data.pop(sid, None)
            require(part is not None or not parts, f'Unbound volume {oid}:{sid}')
            part = part or {}
            name = d.get('name', part.get('name')) if len(subs) == 1 else part.get('name')
            require(name and not HARDWARE.search(part.get('name', '')), 'Purchased hardware or empty label')
            slot = int(d.get('extruder', part.get('extruder', 0)))
            if 'extruder' in part:
                require(int(part['extruder']) in (0, slot), f'Inconsistent slot for {name}')
            override = d | part
            effective = cfg | plate_options[plate] | override
            if not legacy:
                require(abs(float(effective['prime_tower_brim_width'])) < EPS,
                        f'Wrong tower brim override on plate {plate}')
                if effective.get('brim_type') == 'no_brim':
                    require('brim_width' in override and abs(float(override['brim_width'])) < EPS,
                            f'Missing explicit zero brim width for {name}')
            record, edge = read_print(name, slot, plate, v - offset, f, effective, profile,
                                      brim, stabilize, legacy)
            min_edge = min(min_edge, edge)
            rows[plate].append(record)
            by_instance[key].append(record)
    require(not links and set(objects) == set(seen), 'Unbuilt plate instances or extra object settings')
    require(tree.used == set(tree.objects), 'Unused model objects')
    require(set(tree.models) == {n for n in zf.namelist() if n.endswith('.model')},
            'Unlinked model parts in package')
    for plate, parts in rows.items():
        for a, b in itertools.combinations(parts, 2):
            allowance = a.clearance + b.clearance
            gap = a.box.distance(b.box) - allowance
            if gap <= EPS:
                # Check the real projections when rectangles overlap. This keeps
                # offset blades and nested concave parts from failing spuriously.
                gap = a.footprint().distance(b.footprint()) - allowance
            require(gap > EPS, f'Plate {plate} overlap between {a.name} and {b.name} including brims')
            min_gap = min(min_gap, gap)
        if len({p.slot for p in parts}) > 1 and not disabled(cfg.get('enable_prime_tower')):
            for axis in ['x', 'y']:
                positions = cfg['wipe_tower_' + axis]
                require(len(positions) >= count and 0 <= float(positions[plate-1]) <= 271,
                        f'Invalid prime tower position {axis} on plate {plate}')
    check_previews(settings, zf, by_instance, profile)
    ordered = [part for plate in sorted(rows) for part in rows[plate]]
    code = re.search(r'\bWC[0-9]+/\S+', description)
    return ordered, dict(plates=count, objects=len(ordered),
                         brim_mm=2 if brim else 0,
                         stabilized_parts=sum(p.brim >= 4 for p in ordered),
                         embedded_recipe=code.group() if code else None,
                         colors=cfg['filament_colour'],
                         triangles=sum(len(p.faces) for p in ordered),
                         slots=sorted({p.slot for p in ordered}),
                         min_edge_mm=round(float(min_edge), 4),
                         min_gap_lower_bound_mm=round(float(min_gap), 4) if math.isfinite(min_gap) else None)


def native(settings, layout, mill):
    exe = mill or ROOT / ('target/release/mill.exe' if os.name == 'nt' else 'target/release/mill')
    params = {'construction':'air', **settings, 'bed':270, 'margin':8, 'plate':0, 'hardware':False}
    require(params['construction'] == 'air', 'Only WC2 designs can use this exporter')
    if params.get('mode') == 'code':
        require(params.get('code', '').startswith('WC2/'), 'Expected a WindCraft WC2 recipe')
    # A rotor-only kit still needs print coordinates, not its animated assembly pose.
    if layout in ('rotors', 'axle'):
        layout = 'print'
    jobs = [dict(params, layout=mode) for mode in [layout, 'fit']]
    command = ''.join(json.dumps(obj, separators=(',', ':')) + '\n' for obj in jobs)
    proc = subprocess.run([str(exe)], input=command.encode(), stdout=subprocess.PIPE,
                          stderr=subprocess.PIPE, check=True, timeout=90)
    result = [json.loads(line) for line in proc.stdout.splitlines()]
    require(len(result) == len(jobs), 'Unexpected native mill output')
    for item in result:
        require('error' not in item, f'Native mill rejected the comparison: {item.get("error")}')
        require(item['code'].startswith('WC2/'), 'Native comparison requires WC2')
    return result


def same_geometry(part, source):
    """Match the actual mesh including triangles, up to XY translation and quarter turns."""
    vertices = np.asarray(source['mesh']['vertices'])
    faces = np.asarray(source['mesh']['triangles'])
    if part.vertices.shape != vertices.shape or part.faces.shape != faces.shape:
        return False

    def center(v):
        return v - (v.min(0) + v.max(0)) / 2

    def connectivity(f):
        triangles = np.sort(f, axis=1)
        return triangles[np.lexsort(triangles.T[::-1])]

    reference = cKDTree(center(vertices))
    p = center(part.vertices)
    for _ in range(4):
        distance, indices = reference.query(p, distance_upper_bound=EPS)
        if np.all(distance < EPS) and len(np.unique(indices)) == len(indices):
            if np.array_equal(connectivity(indices[part.faces]), connectivity(faces)):
                return True
        p = p[:, [1, 0, 2]] * [1, -1, 1]
    return False


def expected_slot(name):
    if name.startswith('Front ') or name.endswith((' key', ' nose cap',' printed axle')):
        return 1
    if name.startswith('Rear ') and name.endswith('CW'):
        return 2
    if name.endswith((' tail',' support',' sleeve')):
        return 3
    return 4


def compare_native(parts, settings, layout, mill, fits, spares, colors):
    main, coupons = native(settings, layout, mill)
    # U1 slot 3 supplies the vane, thrust sleeves and bearing supports.
    # The assembly shows the fittings in mint even for a custom-coloured vane.
    vane_color = next((p['color'] for p in main['parts'] if p['name'].endswith(' tail')), None)
    required = {p['name']:p for p in main['parts'] if not p['hardware']}
    if layout == 'rotors':
        required = {n:p for n,p in required.items() if n.endswith('CW')}
    if layout == 'axle':
        required = {n:p for n,p in required.items() if n == 'Axle key' or n.endswith(' printed axle')}
        require(len(required) == 2, 'The recipe needs a printed axle with one retaining key')
    if layout == 'fit':
        required = {}
    actual, extra, gauges = Counter(), Counter(), defaultdict(Counter)
    samples = {p['name']:p for p in coupons['parts'] if not p['hardware']}
    for part in parts:
        name = part.name
        spare = name.lower().startswith('spare / ')
        source = name[8:] if spare else name
        if source in required:
            require(same_geometry(part, required[source]), f'Mesh differs from the native recipe for {name}')
            require(part.slot == expected_slot(source), f'Unexpected filament assignment for {name}')
            color = required[source].get('color')
            if vane_color and source.endswith((' sleeve', ' support')):
                color = vane_color
            if color and (source.endswith('CW') or part.slot in (3, 4)):
                require(colors[part.slot - 1][:7].upper() == color.upper(),
                        f'Wrong palette color for {name}')
            if spare:
                require(source.endswith(' key'), f'Unexpected spare {source}')
                extra[source] += 1
            else:
                actual[source] += 1
        else:
            match = [n for n, s in samples.items() if same_geometry(part, s)]
            require(len(match) == 1, f'Unexpected part or incorrect fit dimensions for {name}')
            if name.startswith(('Front / ', 'Rear / ')):
                side = 'Front' if part.slot == 1 else 'Rear'
                require(name == f'{side} / {match[0]}', f'Mislabeled fit sample {name}')
            gauges[part.slot][match[0]] += 1
    require(actual == Counter(required.keys()),
            f'Wrong kit contents. Missing {list(set(required)-set(actual))}, duplicates {actual - Counter(required.keys())}')
    if spares is not None or extra:
        expected = Counter(n for n in required if n.endswith(' key')) if spares is not False else Counter()
        require(extra == expected, f'Unexpected spare key set {extra}')
    if fits is not None:
        require(len(gauges) == fits, f'Expected {fits} fit sets, found {len(gauges)}')
    available = {1, 2} if main.get('settings', {}).get('double', True) else {1}
    require(set(gauges).issubset(available), 'Fit samples must use a rotor filament slot')
    if layout == 'fit':
        require(gauges, 'Missing bore samples')
    for slot, names in gauges.items():
        require(names == Counter(samples.keys()), f'Incomplete fit set in slot {slot}')
    return dict(recipe=main['code'], native_parts=sum(actual.values()), fit_sets=len(gauges),
                spare_keys=sum(extra.values()))


def validate(path, *, expected=None, recipe=None, settings=None, layout='print', mill=None,
             fits=None, spares=None, brim=None, stabilize=True):
    """Return a JSON-ready result or raise InvalidProject. Accepts paths and seekable buffers."""
    require(not (recipe is not None and settings is not None), 'Use a recipe or a settings object')
    require(settings is None or isinstance(settings, dict), 'Settings must be a JSON object')
    if layout == 'all':
        layout = 'print'
    require(recipe is not None or settings is not None or (fits is None and spares is None),
            'Fit-set and spare checks require --settings or --recipe')
    try:
        with zipfile.ZipFile(path) as zf:
            rows, summary = read_project(zf, brim=brim, stabilize=stabilize)
        if expected is not None:
            require(isinstance(expected,(list,dict)), 'Expected names must be a list or count mapping')
            require(Counter(p.name for p in rows) == Counter(expected), 'Expected part names do not match')
        if recipe is not None:
            settings = {'mode':'code','code':recipe}
        if settings is not None:
            summary.update(compare_native(rows, settings, layout, mill, fits, spares, summary['colors']))
            require(summary['embedded_recipe'] in (None, summary['recipe']),
                    'Embedded recipe does not match the requested project')
        summary['names'] = [p.name for p in rows]
        return summary
    except InvalidProject:
        raise
    except (ValueError, KeyError, TypeError, IndexError, OverflowError, ET.ParseError, OSError,
            zipfile.BadZipFile) as exc:
        raise InvalidProject(f'Malformed project or invalid configuration: {exc}') from exc


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('projects', type=Path, nargs='+')
    group = parser.add_mutually_exclusive_group()
    group.add_argument('--recipe', help='WC2 design code for native mesh comparison')
    group.add_argument('--settings', type=json.loads, help='JSON WC2 settings for native comparison')
    parser.add_argument('--layout', '--scope', choices=('all', 'print', 'mount', 'fit', 'rotors', 'front', 'rear','axle'), default='print')
    parser.add_argument('--mill', type=Path, help='Path to a trusted local mill executable')
    parser.add_argument('--fits', type=int, help='Require this many complete fit sample sets')
    parser.add_argument('--spares', action=argparse.BooleanOptionalAction, default=None)
    parser.add_argument('--brim', action=argparse.BooleanOptionalAction, default=None,
                        help='Require the optional 2 mm brim or its default off state')
    parser.add_argument('--stabilize', action=argparse.BooleanOptionalAction, default=True,
                        help='Expect 4–6 mm brims on narrow and tall fittings (default on)')
    parser.add_argument('--expected', type=json.loads, help='JSON name list or name-to-count map')
    parser.add_argument('--json', action='store_true', help='Print one JSON result per file')
    options = vars(parser.parse_args())
    verbose = options.pop('json')
    failed = False
    for path in options.pop('projects'):
        try:
            result = validate(path, **options)
            if verbose:
                print(json.dumps(dict(path=str(path), **result)))
            else:
                print(f"PASS {path.name} | {result['plates']} plates | {result['objects']} parts | "
                      f"{result['min_edge_mm']} mm edge clearance after brims")
        except (OSError, InvalidProject, subprocess.SubprocessError) as exc:
            failed = True
            print(f'FAIL {path}: {exc}', file=sys.stderr)
    return int(failed)


if __name__ == '__main__':
    sys.exit(main())
