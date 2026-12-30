"""Verify the Air mounting kit in a temporary directory, using the release fixtures."""
from pathlib import Path
import csv
import os
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]


def run():
    env = os.environ.copy()
    env["PYTHONPATH"] = str(ROOT / "work/deps") + os.pathsep + env.get("PYTHONPATH", "")
    env["PYTHONIOENCODING"] = "utf-8"
    with tempfile.TemporaryDirectory(dir=HERE) as name:
        folder = Path(name)
        shutil.copy2(HERE / "check.rs", folder)
        shutil.copy2(ROOT / "src/mount.rs", folder)
        shutil.copytree(ROOT / "src/mount", folder / "mount")
        exe = folder / ("check.exe" if os.name == "nt" else "check")

        def call(*args, summary=False):
            output = subprocess.run(
                args, env=env, cwd=folder, stdout=subprocess.PIPE if summary else None,
                check=True, text=True, encoding="utf-8"
            ).stdout
            if summary:
                print(*output.splitlines()[-2:], sep="\n", flush=True)

        call("rustc", "--edition", "2021", "-O", "check.rs", "-o", exe)
        call(exe, "--export", summary=True)
        (folder / "index.csv").rename(folder / "legacy.csv")
        call(exe, "--air", summary=True)
        call(sys.executable, "-B", HERE / "geometry.py", summary=True)
        call(sys.executable, "-B", HERE / "motion.py", summary=True)
        call(sys.executable, "-B", Path(__file__).resolve(), "--layers")


def layers():
    import geometry as g
    import numpy as np

    # Exact mesh coordinates at the centre of each 0.20 mm print layer.
    # Rotations about X keep the narrow axis of each bridge along print Y.
    rotations = {
        (0, 0, 1): (0, 0, 0),
        (0, 0, -1): (180, 0, 0),
        (1, 0, 0): (0, -90, 0),
        (0, 1, 0): (90, 0, 0),
        (0, -1, 0): (-90, 0, 0),
    }
    # Height of the flat underside above the bed, width of the slot.
    bridges = {
        "Swivel yoke": [(12.45, 2.9), (29.45, 2.9), (48., 4.4)],
        # A pair of new edges spans the 2.9 mm slot as the barrel widens.
        "D8 printed axle": [(.75, 2.9)],
    }
    g.collect()
    count = planes = islands = 0
    seen = set()
    for key, name in g.parts.items():
        mesh = g.mesh[key]
        if mesh.metadata["buy"]:
            continue
        count += 1
        up = mesh.metadata["up"]
        part = g.solid[key].rotate(rotations[tuple(up)])
        low, high = part.bounding_box()[2::3]
        # Permit downward faces only on the bed, on inclines no steeper
        # than 45 degrees from vertical or on the specified bridge roofs.
        height = mesh.vertices @ up - low
        downward = -(mesh.face_normals @ up)
        for i in np.flatnonzero(downward > np.sqrt(.5) + 1e-5):
            z = height[mesh.faces[i]]
            assert np.ptp(z) < 1e-6, (name, z, downward[i])
            assert z.max() < 1e-6 or any(
                abs(z[0] - h) < 1e-6 for h, _ in bridges.get(name, [])
            ), (name, z)

        previous = None
        for z in np.arange(.1, high - low - 1e-6, .2):
            area = part.slice(low + z)
            planes += 1
            assert area.area() > 0., (name, z)
            if previous is not None:
                for island in area.decompose():
                    islands += 1
                    assert (island ^ previous).area() > 1e-6, (name, z, island.bounds())
                # 45 degrees allows 0.2 mm sideways growth per layer.
                # Include 0.005 mm for polygonal offsets around corners.
                beyond = area - previous.offset(.205, quality=48)
                if beyond.area() > .001:
                    windows = [(h, w) for h, w in bridges.get(name, []) if z - .2 < h <= z]
                    assert len(windows) == 1, (name, z, beyond.area(), beyond.bounds())
                    h, width = windows[0]
                    seen.add((name, h))
                    for gap in beyond.decompose():
                        axis = 0 if name == "D8 printed axle" else 1
                        a, b = gap.bounds()[axis::2]
                        assert b - a <= width + 1e-5, (name, z, gap.bounds())
            previous = area
    assert seen == {(n, h) for n, items in bridges.items() for h, _ in items}
    print(f"PASS {count} printed meshes, {planes} planes, {islands} interlayer overlaps,"
          f" {len(seen)} intentional bridge levels")

    # Check new stake with original socket and vice versa at nominal insertion.
    old = {n: k for _, n, k in csv.reader(Path("legacy.csv").read_text().splitlines())}
    new = {n: k for k, n in g.parts.items()}
    for n in ["Ground stake", "Mast and 20mm socket"]:
        g.parts[old[n]] = n
        m = g.load(old[n])
        g.solid[old[n]] = g.md.Manifold(g.md.Mesh64(m.vertices, m.faces.astype(np.uint64)))
    for fixture, socket in [(old, new), (new, old)]:
        stake = g.solid[fixture["Ground stake"]]
        mast = g.solid[socket["Mast and 20mm socket"]]
        for z in np.arange(0., 41.1, .5):
            overlap = stake.translate((0., -z, 0.)) ^ mast
            assert overlap.status() == g.md.Error.NoError and abs(overlap.volume()) < 1e-6
    print("PASS 166 insertion checks with original and Air mast/stake pairs")


if __name__ == "__main__":
    layers() if "--layers" in sys.argv else run()
