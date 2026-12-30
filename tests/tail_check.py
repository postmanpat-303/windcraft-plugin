"""Replay the tail and 24.3 mm pole closeup on the actual plain twin.

Run with python -B tail_check.py. The head is already fitted with its D8
shaft, both rotors, sleeves and axle key. No files are generated.
"""
import json
import math
import sys
from collections import Counter, defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(HERE / "work/deps"))
import manifold3d as md
import numpy as np

YOKE, TAIL = "Swivel yoke", "Leaf tail"
LOW, HIGH = "Lower tail key", "Upper tail key"
MAST, POLE = "Mast and 24.3mm socket", "24.3mm pole sample 6mm cross hole"
SWIVEL, SOCKET = "Swivel key", "Socket key"
FRONT, REAR = "Front sunflower 12 CCW", "Rear sunflower 14 CW"
HEAD = [YOKE, FRONT, REAR, "D8 printed axle", "Axle key", "Rear thrust sleeve",
        "Middle thrust sleeve", "Plain nose cap"]
kit = json.loads((HERE / "assembly/plain.json").read_text("utf8"))
data = {p["name"]: p["mesh"] for p in kit["parts"]}
assert kit["settings"]["pole_mm"] == 24.3 and kit["settings"]["gap"] == 12.
assert set(data) == set(HEAD + [TAIL, LOW, HIGH, MAST, SWIVEL, SOCKET, POLE])
count = Counter()
mins = defaultdict(lambda: math.inf)


def solid(name, vertices=None):
    p = data[name]
    v = np.asarray(p["vertices"] if vertices is None else vertices, dtype=np.float64)
    m = md.Manifold(md.Mesh64(v, np.asarray(p["triangles"], dtype=np.uint64)))
    assert m.status() == md.Error.NoError and m.volume() > 0, (name, m.status())
    return m


body = {n: solid(n) for n in data}


def near(actual, expected):
    assert np.allclose(actual, expected, rtol=0., atol=1e-5), (actual, expected)


def clear(a, b, where, minimum=.01, label=None):
    """Exclude distant pairs by bounds, then measure mesh gaps and contacts."""
    count["pairs"] += 1
    ba, bb = a.bounding_box(), b.bounding_box()
    bound = max(0., *(max(ba[i] - bb[i+3], bb[i] - ba[i+3]) for i in range(3)))
    # Keep search radii close to the feature being measured. Broad queries
    # against the complete rear rotor can include millions of triangle pairs.
    search = {"swivel Mast and 24.3mm socket / D8 printed axle": 6.,
              "swivel Mast and 24.3mm socket / Axle key": 15.,
              "full sweep Mast and 24.3mm socket / Rear sunflower 14 CW": 12.}
    limit = search.get(label, minimum + (.9 if label else .1))
    if label and label in mins:
        limit = max(minimum+.01, min(limit, mins[label]+.01))
    if bound > limit:
        count["bounds"] += 1
        return
    count["distances"] += 1
    gap = a.min_gap(b, limit)
    if gap < 1e-6:
        count["contact_booleans"] += 1
        overlap = a ^ b
        assert overlap.status() == md.Error.NoError, where
        assert abs(overlap.volume()) < .00001, (where, "collision mm3", overlap.volume())
    assert gap >= minimum-1e-5, (where, gap, minimum)
    if label and gap < limit - 1e-8:
        mins[label] = min(mins[label], gap)


def insert(name, held, direction, travel, watch):
    # A rising mast relative to a fixed head is equivalent to lowering the head.
    for remaining in np.arange(travel, -.01, -.5):
        count["linear_poses"] += 1
        motion = tuple(float(-remaining * d) for d in direction)
        moving = body[name].translate(motion)
        for fixed in held:
            floor = watch.get(fixed, .01)
            label = name + " / " + fixed if fixed in watch else None
            clear(moving, body[fixed], (name, fixed, remaining), floor, label)
    held.append(name)
    print(name, "inserted", flush=True)


def insert_key(name, held, h, length, y, z, seats):
    # Same split-key displacement field as WindCraft/tests/mount/motion.py.
    v = np.array(data[name]["vertices"], dtype=np.float64)
    dim = 1 if name in (LOW, HIGH) else 2
    near(np.ptp(v, axis=0), [length, 7.2, 2.4] if dim == 1 else [length, 2.4, 7.2])
    near((v.min(0) + v.max(0)) / 2., [-.15, y, z])
    b = h + .25
    end = min(h - .25, 10. - h)
    span = end + b
    near(v[:, 0].min(), -b - 2.7)
    near(v[:, 0].max(), b + 2.4)
    center = (y if dim == 1 else z)
    u = np.maximum(0., (end - v[:, 0]) / span)
    squeeze = .625 * np.where(u > 1., 1. + 1.5 * (u - 1.), .5 * u*u * (3.-u))
    squeeze *= np.sign(v[:, dim] - center)

    def flex(level):
        compressed = v.copy()
        compressed[:, dim] -= squeeze * level
        assert min(abs(compressed[compressed[:, 0] <= -b+1e-5, dim] - center)) > .1
        return solid(name, compressed)

    # Fully outside the positive-X mouth at the start. Close, slide, release.
    start = math.ceil(max(body[s].bounding_box()[3] for s in seats) - v[:, 0].min() + 2.)
    closed = flex(1.)
    poses = [(start, flex(i/5)) for i in range(5)]
    poses += [(float(x), closed) for x in np.linspace(start, 0., math.ceil(start/.4)+1)]
    poses += [(0., flex(i/5)) for i in range(4, -1, -1)]
    for offset, obj in poses:
        moving = obj.translate((offset, 0., 0.))
        count["key_poses"] += 1
        for other in held:
            label = name + " / " + other if other in seats else None
            floor = (.26 if other == POLE else .09) if other in seats else .01
            clear(moving, body[other], (name, other, offset), floor, label)
    for offset in (-2., 2.):
        clash = body[name].translate((offset, 0., 0.)) ^ body[seats[0]]
        assert clash.status() == md.Error.NoError and clash.volume() > .05, (name, offset)
        count["pull_stops"] += 1
    held.append(name)
    print(name, "length", length, "h", h, "flex span", span, "pinch", "YZ"[dim-1],
          len(poses), "poses", flush=True)


def sweep(head):
    # Inverse relative motion keeps the much larger head meshes fixed.
    # The swivel key is locked to the mast, not carried around by the yoke.
    # In addition to both actual wheels, check their full swept cylinders.
    discs = {n: md.Manifold.cylinder(14., r/math.cos(math.pi/180.), quality=180)
             .translate((0., 0., z)) for n, r, z in [(FRONT, 76.5, 26.), (REAR, 90., 0.)]}
    for n, disc in discs.items():
        assert abs((body[n] - disc).volume()) < .00001
    limits = {(MAST, YOKE): 0., (SWIVEL, YOKE): .70, (MAST, TAIL): 6.,
              (SWIVEL, TAIL): 6., (MAST, "D8 printed axle"): 4.,
              (MAST, "Axle key"): 4.}
    for angle in range(0, 360, 3):
        count["swivel_poses"] += 1
        for unit in (MAST, SWIVEL, POLE, SOCKET):
            part = body[unit].translate((0., 0., 22.)).rotate((0., -float(angle), 0.))
            part = part.translate((0., 0., -22.))
            for other in head:
                floor = limits.get((unit, other), .01)
                watched = (unit, other) in limits
                label = "swivel " + unit + " / " + other if watched else None
                clear(part, body[other], (angle, unit, other), floor, label)
            for other, disc in discs.items():
                label = "full sweep " + unit + " / " + other if unit == MAST else None
                clear(part, disc, (angle, unit, "spinning", other), 8.49, label)


def run():
    held = HEAD.copy()
    insert(TAIL, held, (0, 0, 1), 52., {YOKE: .25})
    insert_key(LOW, held, 10.5, 26.6, -47., -46., [YOKE, TAIL])
    insert_key(HIGH, held, 10.5, 26.6, -30., -46., [YOKE, TAIL])
    head = held.copy()
    insert(MAST, held, (0, 1, 0), 52., {YOKE: 0., TAIL: 6., REAR: 8.49})
    near(body[MAST].min_gap(body[YOKE], 1.), 0.)
    insert_key(SWIVEL, held, 5.8, 17.2, -18.6, -22., [MAST, YOKE])
    pole = body[POLE].bounding_box()
    near([pole[3] - pole[0], pole[4] - body[MAST].bounding_box()[1], pole[4] + 158.],
         [24.3, 41., 26.])
    insert(POLE, held, (0, 1, 0), 44., {MAST: .26})
    insert_key(SOCKET, held, 16.85, 39.3, -158., -22., [MAST, POLE])
    assert set(held) == set(body)
    sweep(head)
    for pair, distance in mins.items():
        print(pair, f"{distance:.4f} mm")
    print("PASS", dict(count))


if __name__ == "__main__":
    run()
