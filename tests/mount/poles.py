"""Independent pole-fit checks. Run with python tests/mount/poles.py."""
from pathlib import Path
import csv
import os
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
DETAILED = {12, 12.7, 16, 19.05, 19.999, 20, 20.001, 20.5, 21, 21.5, 21.999,
            22, 22.001, 25.4, 28.575, 31.75, 32}


def run():
    diameters = sorted({i / 10 for i in range(120, 321)} | DETAILED)
    with tempfile.TemporaryDirectory(dir=HERE) as name:
        folder = Path(name)
        shutil.copy2(HERE / "check.rs", folder)
        shutil.copy2(ROOT / "src/mount.rs", folder)
        shutil.copytree(ROOT / "src/mount", folder / "mount")
        exe = folder / ("check.exe" if os.name == "nt" else "check")
        subprocess.run(["rustc", "--edition", "2021", "-O", "check.rs", "-o", exe],
                       cwd=folder, check=True)
        subprocess.run([exe, "--poles", *(f"{d:g}" for d in diameters)], cwd=folder, check=True)
        env = os.environ.copy()
        env["PYTHONPATH"] = str(ROOT / "work/deps") + os.pathsep + env.get("PYTHONPATH", "")
        subprocess.run([sys.executable, "-B", Path(__file__).resolve(), str(len(diameters))],
                       cwd=folder, check=True, env=env)


def verify(expected):
    import igl.copyleft.cgal as cgal
    import manifold3d as md
    import numpy as np
    import trimesh
    from collections import defaultdict
    from math import asin, cos, pi
    from shapely.geometry import LineString, box

    def solid(m):
        body = md.Manifold(md.Mesh64(m.vertices, m.faces.astype(np.uint64)))
        assert body.status() == md.Error.NoError
        return body

    def load(key):
        m = trimesh.load_mesh(f"out/{key}.obj", process=False)
        assert m.is_volume and m.is_watertight and m.is_winding_consistent and m.body_count == 1
        for dtype in (np.float32, np.float64):
            v = np.asarray(m.vertices, dtype=dtype)
            assert len(np.unique(v, axis=0)) == len(v)
            assert not cgal.remesh_self_intersections(
                v, m.faces, detect_only=True, first_only=True
            )[2].size, (key, dtype)
        return m

    groups = defaultdict(dict)
    for label, name, key in csv.reader(Path("index.csv").read_text().splitlines()):
        groups[label][name] = key
    assert len(groups) == expected
    minima = defaultdict(lambda: float("inf"))
    layers = insertions = 0
    wheel = md.Manifold.cylinder(14, 120, quality=360)
    for label, parts in groups.items():
        d = float(label)
        extra = min(max(d - 20, 0) * 14, 28)
        delta = (d - 20) / 2
        mast = load(parts[f"Mast and {label}mm socket"])
        key = load(parts["Socket key"])
        pole = load(parts[f"{label}mm pole sample 6mm cross hole"])
        m, k, p = map(solid, (mast, key, pole))
        assert abs(mast.extents[1] - (136 + extra)) < 1e-6
        assert abs(pole.extents[0] - d) < 1e-6
        assert abs(key.extents[0] - d - 15) < 1e-6
        assert abs(pole.bounds[1, 1] - mast.bounds[0, 1] - 41) < 1e-6
        for name, a, b, clearance in [
                ("pole to socket", p, m, .26), ("key to pole", k, p, .26),
                ("key to socket", k, m, .20), ("mast to wheel", m, wheel, 8.499),
                ("key to wheel", k, wheel, 8.499), ("pole to wheel", p, wheel, 8.499)]:
            gap = a.min_gap(b, 40.)
            assert gap >= clearance, (d, name, gap)
            minima[name] = min(minima[name], gap)
        # A true round pole can be slightly larger than its faceted reference.
        # Bound radial clearance using the longest chord of the bore.
        bore = d / 2 + .3
        fit = bore * cos((pi - 2 * asin(2.45 / bore)) / 48) - d / 2
        assert fit >= .27, (d, fit)
        minima["true radial clearance"] = min(minima["true radial clearance"], fit)
        below = mast.vertices[mast.faces, 1].max(axis=1) > mast.bounds[0, 1] + 1e-5
        assert np.min(mast.face_normals[below, 1]) >= -np.sqrt(.5) - 1e-5

        # Compare actual profile stations and bound wall thickness away
        # from intentional key openings. Coordinates here are depth, radius.
        waist = 13.5 + min(delta, 0)
        outside = [(84.5, 9), (89, waist), (94.4, waist), (95.25, waist - .75),
                   (96.5, waist - .75), (97.25, waist), (124, waist)]
        if extra > 0:
            outside.append((124 + .25 * (1.2 + extra), 13.5 + delta + .3 * (1 - extra / 28)))
        outside.extend([(125.2 + extra, 14.7 + delta), (141.5 + extra, 14.7 + delta),
                        (142.8 + extra, 16 + delta), (145 + extra, 16 + delta)])
        inside = [(91.5 + extra - 1.1 * delta, 0), (103 + extra, bore),
                  (141.2 + extra, bore), (143.9 + extra, 12.45 + delta),
                  (145 + extra, 13.45 + delta)]
        heights = -mast.vertices[:, 1]
        radii = np.hypot(mast.vertices[:, 0], mast.vertices[:, 2] + 22)
        for h, r in outside + inside:
            assert np.any((np.abs(heights - h) < 1e-6) & (np.abs(radii - r) < 1e-6)), (d, h, r)
        # The convex hull of each profile triangle sits within the
        # circumscribed surface. Allow its maximum inward chord error.
        loss = max(max(r, s) * (1 - cos((pi / 24 + abs(asin(2.45/r) - asin(2.45/s))) / 2))
                   for (_, r), (_, s) in zip(outside, outside[1:]))
        wall = LineString(outside).distance(LineString(inside)) - loss
        assert wall > 2.0, (d, wall)
        minima["wall lower bound"] = min(minima["wall lower bound"], wall)
        # All yaw angles, including when a polygon corner faces the blade.
        clearance = LineString(outside).distance(box(0., 22., 120., 60.))
        assert clearance >= 8.499, (d, clearance)
        for pull in [-2., 2.]:
            assert (k.translate((pull, 0, 0)) ^ m).volume() > .05
        if d not in DETAILED:
            continue

        # Compress each arm by 0.625 mm as in motion.py and then slide
        # the full key through both socket walls and the round cross-hole.
        v = key.vertices.copy()
        u = np.maximum(0, (10 - (d/2 + 4.7) - v[:, 0]) / 10.25)
        shift = .625 * np.where(u > 1., 1 + 1.5 * (u - 1), .5 * u * u * (3 - u))
        v[:, 2] -= shift * np.sign(v[:, 2] + 22)
        squeezed = solid(trimesh.Trimesh(v, key.faces, process=False))
        for distance in np.arange(0., d + 15., .5):
            path = squeezed.translate((distance, 0., 0.))
            assert path.min_gap(m, 1) > .09 and path.min_gap(p, 1) > .26, (d, distance)
            insertions += 1
        for distance in np.arange(0., 41.1, .5):
            assert p.translate((0., -distance, 0.)).min_gap(m, 1) > .26
            insertions += 1
        upright = m.rotate((90., 0., 0.))
        low, high = upright.bounding_box()[2::3]
        prior = None
        for level in np.arange(low + .1, high - 1e-6, .2):
            area = upright.slice(level)
            assert area.area() > 0.
            if prior is not None:
                for region in area.decompose():
                    assert (region ^ prior).area() > 1e-6, (d, level)
                assert (area - prior.offset(.205, quality=48)).area() < .001, (d, level)
            prior = area
            layers += 1
    for label, lower in minima.items():
        print(f"{label}: {lower:.5f} mm")
    print(f"PASS {expected} pole diameters, {3*expected} meshes, {len(DETAILED)} detailed cases,"
          f" {insertions} insertion checks, {layers} layer planes")


if __name__ == "__main__":
    if len(sys.argv) > 1:
        verify(int(sys.argv[1]))
    else:
        run()
