"""Replay the three axle closeups against the exported assembled meshes.

Run with python -B insertion_check.py. No files are generated. +Z points
toward the nose. The camera looking from the nose sees +Z rotation as CCW.
"""
import json
import math
import sys
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(HERE / "work/deps"))
import manifold3d as md
import numpy as np

FRONT, REAR = "Front sunflower 12 CCW", "Rear sunflower 14 CW"
FB, RB = "Front W 608-2RS1", "Rear W 608-2RS1"
YOKE, KEY = "Swivel yoke", "Axle key"
WASHER, NUT = "M8 washer ISO 7089", "M8 locknut DIN 985"
AXLES = {"plain": "D8 printed axle", "keyed": "D7.9 printed axle",
         "steel": "M8x100 axle bolt DIN 931"}
TOTAL = Counter()


def solid(mesh):
    part = md.Manifold(md.Mesh64(np.array(mesh["vertices"], np.float64),
                                 np.array(mesh["triangles"], np.uint64)))
    assert part.status() == md.Error.NoError and part.volume() > 0
    return part


def offsets(travel, step):
    # Include the exact initial and final poses, with extra samples at seating.
    return sorted({float(travel), *np.arange(0., travel, step), .5, .25, .1, .05},
                  reverse=True)


def run(kind):
    kit = json.loads((HERE / "assembly" / (kind + ".json")).read_text("utf8"))
    bodies = {p["name"]: solid(p["mesh"]) for p in kit["parts"]}
    assert len(bodies) == len(kit["parts"])
    axle = AXLES[kind]
    bearings = kind != "plain"
    cap, middle, rear = (("608 nose cap", "Middle 608 support", "Rear 608 support")
                         if bearings else
                         ("Plain nose cap", "Middle thrust sleeve", "Rear thrust sleeve"))
    gap = 10. if bearings else 12.
    assert kit["settings"]["gap"] == gap and kit["settings"]["pole_mm"] == 24.3
    assert kit["report"]["front"]["rotation"] == "CCW"
    assert kit["report"]["rear"]["rotation"] == "CW"
    tip = bodies[axle].bounding_box()[2]
    assert math.isclose(tip, -48. if kind == "steel" else -43.)
    stats = Counter()
    print(kind, flush=True)

    def clear(a, b, pose, floor=0., expected=None):
        stats["pairs"] += 1
        x, y = a.bounding_box(), b.bounding_box()
        lower = max(0., *(max(x[i] - y[i+3], y[i] - x[i+3]) for i in range(3)))
        if lower > max(.6, floor) and expected is None:
            stats["separated_by_bounds"] += 1
            return lower
        stats["mesh_gaps"] += 1
        distance = a.min_gap(b, max(.6, floor + .1, (expected or 0.) + .1))
        if distance < 1e-6:
            # A zero gap can mean intentional contact or a real obstruction.
            stats["contact_booleans"] += 1
            overlap = a ^ b
            assert overlap.status() == md.Error.NoError, (pose, overlap.status())
            assert abs(overlap.volume()) < 1.e-5, (pose, "collision mm3", overlap.volume())
        assert distance + 1.e-5 >= floor, (pose, "clearance", distance, floor)
        if expected is not None:
            assert abs(distance - expected) < .001, (pose, "seat", distance, expected)
        return distance

    # Each bearing is seated off the shaft, from the wide +Z face.
    if bearings:
        for rotor, ring in [(FRONT, FB), (REAR, RB)]:
            face = bodies[rotor].bounding_box()[5]
            assert abs(face - bodies[ring].bounding_box()[5]) < 1e-6
            for d in offsets(10., .25):
                stats["bearing_poses"] += 1
                clear(bodies[ring].translate((0., 0., d)), bodies[rotor],
                      (kind, "press", ring, d), min(d, .074), 0. if d == 0 else None)

    # Independent clearance limits include tolerances for the faceted bores.
    shaft_gaps = {YOKE: .29 if bearings else .24, middle: .24, rear: .24,
                  FRONT: .249, REAR: .249, FB: .045, RB: .045,
                  WASHER: .24, NUT: .095}
    seats = {(cap, axle): 0., (YOKE, rear): 0., (WASHER, YOKE): 0., (NUT, WASHER): 0.}
    if bearings:
        seats.update({(FB, cap): 0., (middle, FB): 0., (RB, middle): 0.,
                      (rear, RB): 0., (FRONT, cap): 1.35, (middle, FRONT): .8,
                      (rear, REAR): .8})
    else:
        seats.update({(FRONT, cap): .2, (middle, FRONT): .2,
                      (REAR, middle): .2, (rear, REAR): .2})
    fixed = [axle]
    stages = [(cap,), (FRONT, FB) if bearings else (FRONT,), (middle,),
              (REAR, RB) if bearings else (REAR,), (rear,), (YOKE,)]
    if kind == "steel":
        stages.extend([(WASHER,), (NUT,)])
    for group in stages:
        # Start every incoming part entirely behind the shaft tip by 2 mm.
        travel = max(bodies[n].bounding_box()[5] for n in group) - tip + 2.
        positions = offsets(travel, .125 if group == (NUT,) else 1.)
        stats["axial_moves"] += 1
        for d in positions:
            stats["axial_poses"] += 1
            for n in group:
                moving = bodies[n]
                if n == NUT:
                    # DIN 985 envelope only. Show a right-hand 1.25 mm lead
                    # once the nut enters the tip, with the final orientation exact.
                    lead = min(d, moving.bounding_box()[5] - tip)
                    moving = moving.rotate((0., 0., -360. * lead / 1.25))
                moving = moving.translate((0., 0., -d))
                for other in fixed:
                    expected = seats.get((n, other)) if d == 0. else None
                    floor = shaft_gaps.get(n, 0.) if other == axle else 0.
                    clear(moving, bodies[other], (kind, n, other, d), floor, expected)
        fixed.extend(group)
        print("  +Z", " + ".join(group), len(positions), "poses", flush=True)

    if kind != "steel":
        # Flexible insertion is covered by WindCraft/tests/axle_motion.py.
        # Use the relaxed key here, verifying both shaft and yoke at rest.
        for other in fixed:
            clear(bodies[KEY], bodies[other], (kind, KEY, other),
                  expected=.30 if other == YOKE else None)
        stats["locked_key_poses"] += 1
        fixed.append(KEY)
    else:
        assert abs(bodies[NUT].bounding_box()[2] - tip - 2.4) < 1e-6

    # Preserve the exported phase. The 608 reference is a single envelope,
    # not a model of motion between its inner and outer races.
    for angle in range(0, 360, 30):
        stats["counter_rotation_poses"] += 1
        front = bodies[FRONT].rotate((0., 0., float(angle)))
        back = bodies[REAR].rotate((0., 0., -float(angle)))
        clear(front, back, (kind, "rotors", angle), gap - .01)
        for name, rotor in [(FRONT, front), (REAR, back)]:
            for other in fixed:
                if other not in (FRONT, REAR):
                    clear(rotor, bodies[other], (kind, name, other, angle))
    print("  PASS", dict(stats), flush=True)
    TOTAL.update(stats)


if __name__ == "__main__":
    for label in ("plain", "keyed", "steel"):
        run(label)
    print("TOTAL", dict(TOTAL))
