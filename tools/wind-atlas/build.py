"""Rebuild WindCraft's offline 10 m wind atlas from pinned public inputs."""

import argparse
from collections import defaultdict
from hashlib import sha256
import json
import math
from pathlib import Path
import time
from urllib.request import urlopen

from numcodecs import blosc
import numpy as np
import shapefile
import shapely
from shapely.geometry import shape

import places


HERE = Path(__file__).resolve().parent
OUTPUT = HERE.parents[1] / "lab" / "wind-averages.json"
POWER = "https://nasa-power.s3.amazonaws.com/merra2/spatial/power_merra2_climatology_spatial_lst.zarr/"
EARTH = "https://naturalearth.s3.amazonaws.com/5.1.2/10m_cultural/ne_10m_admin_"
BOUNDARIES = {"ne0.zip": EARTH + "0_countries.zip", "ne1.zip": EARTH + "1_states_provinces.zip"}
PERIOD = "2001–2020"
MONTHS = "ANN JAN FEB MAR APR MAY JUN JUL AUG SEP OCT NOV DEC".split()


def require(condition, message):
    if not condition:
        raise ValueError(message)


def download(url):
    for delay in (1, 3, None):
        try:
            with urlopen(url, timeout=60) as response:
                return response.read()
        except OSError:
            if delay is None:
                raise
            time.sleep(delay)


def prepare(cache, offline):
    for line in (HERE / "inputs.sha256").read_text(encoding="ascii").splitlines():
        digest, key = line.split()
        path = cache / key
        if not path.exists():
            require(not offline, f"Missing cached input {key}")
            data = download(BOUNDARIES.get(key, POWER + key))
            require(sha256(data).hexdigest() == digest, f"Upstream data changed for {key}")
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
        require(sha256(path.read_bytes()).hexdigest() == digest, f"Cached data changed for {key}")


def grid(cache):
    def metadata(key):
        return json.loads((cache / key).read_bytes())

    def chunk(name, key="0"):
        config = metadata(name + "/.zarray")
        raw = blosc.decompress((cache / name / key).read_bytes())
        return np.frombuffer(raw, dtype=config["dtype"]).reshape(config["chunks"])

    attrs = metadata(".zattrs")
    require(attrs["time_coverage_start"].startswith("2001-01-01") and
            attrs["time_coverage_end"].startswith("2020-12-31"), "Unexpected climatology dates")
    require(metadata("WS10M/.zattrs")["units"] == "m/s", "Unexpected wind units")
    np.testing.assert_array_equal(chunk("time"), np.arange(1, 14))
    np.testing.assert_allclose(chunk("lon"), np.arange(-180, 180, 0.625), rtol=0, atol=1e-10)
    np.testing.assert_allclose(chunk("lat"), np.arange(-90, 90.5, 0.5), rtol=0, atol=1e-10)

    # Reverse POWER's fixed-scale filter in double precision. Slice 13 contains
    # the annual mean supplied by POWER. Preserve it independently of the months.
    filt, = metadata("WS10M/.zarray")["filters"]
    require(filt["id"] == "fixedscaleoffset", "Unexpected Zarr filter")
    packed = np.concatenate([chunk("WS10M", f"{i}.0.0") for i in [12, *range(12)]])
    wind = (packed.astype("float64") + filt["offset"] * filt["scale"]) / filt["scale"]
    require(wind.shape == (13, 361, 576) and (wind >= 0).all() and (wind <= 50).all(),
            "Missing or out-of-range grid cells")
    return wind


def verify_points(wind):
    # Independent monthly records check the period as well as the grid alignment.
    endpoint = "https://power.larc.nasa.gov/api/temporal/{}/point"
    for lon, lat in ((-6.26, 53.35), (-98.75, 38.5), (145, -38), (36.875, -1.5), (179.375, -17)):
        query = (f"?parameters=WS10M&community=RE&longitude={lon}&latitude={lat}"
                 "&format=JSON&start=2001&end=2020")
        expected = wind[:, round((lat + 90) / 0.5), round((lon + 180) / 0.625)]
        for kind in ("climatology", "monthly"):
            result = json.loads(download(endpoint.format(kind) + query))
            values = result["properties"]["parameter"]["WS10M"]
            if kind == "climatology":
                np.testing.assert_array_equal([values[m] for m in MONTHS], expected)
            else:
                years = [[values[f"{year}{month:02}"] for month in [13, *range(1, 13)]]
                         for year in range(2001, 2021)]
                np.testing.assert_allclose(np.mean(years, axis=0), expected, atol=0.005001, rtol=0)
        print(f"Verified all 13 values at {lat}, {lon}")


# Spherical Lambert cylindrical equal-area coordinates. The constant radius
# cancels when dividing by the total area. Natural Earth splits the date line.
def latitude(y):
    return np.rad2deg(np.sin(np.deg2rad(y)))


# POWER's first column straddles the date line. Split it into two half-width
# cells mapped to the same data column. Clip the two polar rows at the poles.
X = np.r_[-180, np.arange(-180, 180, 0.625) + 0.3125, 180]
Y = latitude(np.r_[-90, np.arange(-90, 90, 0.5) + 0.25, 90])


def polygon_parts(geometry):
    if geometry.geom_type == "Polygon":
        yield geometry
    elif hasattr(geometry, "geoms"):
        for item in geometry.geoms:
            yield from polygon_parts(item)


def cells(g):
    """Yield grid rows, columns and actual overlap areas for one projected shape."""
    west, south, east, north = g.bounds
    left, right = X.searchsorted(west, "right") - 1, X.searchsorted(east)
    bottom, top = Y.searchsorted(south, "right") - 1, Y.searchsorted(north)
    width, height = right - left, top - bottom
    if width == height == 1:
        yield bottom, left, g.area
        return

    # Split large polygons along grid lines so detailed coastlines are compared
    # only with nearby cells. Each half still has the original holes and islands.
    if width * height > 256:
        if width >= height:
            mid = X[(left + right) // 2]
            halves = (shapely.box(west, south, mid, north), shapely.box(mid, south, east, north))
        else:
            mid = Y[(bottom + top) // 2]
            halves = (shapely.box(west, south, east, mid), shapely.box(west, mid, east, north))
        for half in shapely.intersection(g, halves):
            if half.area > 0:
                yield from cells(half)
        return

    rows, cols = np.mgrid[bottom:top, left:right]
    boxes = shapely.box(X[cols], Y[rows], X[cols + 1], Y[rows + 1])
    shapely.prepare(g)
    inside = shapely.covers(g, boxes)
    partial = ~inside & shapely.intersects(g, boxes)
    areas = np.zeros(rows.shape)
    areas[inside] = shapely.area(boxes[inside])
    areas[partial] = shapely.area(shapely.intersection(g, boxes[partial]))
    mask = areas > 0
    yield rows[mask], cols[mask], areas[mask]


def measure(geometry, wind):
    if not geometry.is_valid:
        geometry = shapely.make_valid(geometry)
    # Densify long shape edges before the nonlinear latitude transformation.
    projected = shapely.transform(shapely.segmentize(geometry, 0.05),
                                  lambda x, y: (x, latitude(y)), interleaved=False)
    if not projected.is_valid:
        projected = shapely.make_valid(projected)
    total = np.zeros(14)
    for part in polygon_parts(projected):
        for rows, cols, areas in cells(part):
            values = wind[:, rows, cols % wind.shape[2]]
            total[:13] += (values * areas).reshape(13, -1).sum(axis=1)
            total[-1] += np.sum(areas)
    require(total[-1] > 0 and math.isclose(total[-1], projected.area, rel_tol=1e-8),
            f"Grid did not cover polygon at {geometry.bounds}")
    return total


def records(cache, level, wind):
    fields = (["ADM0_A3", "ISO_A3", "NAME_EN"] if level == 0 else
              ["adm0_a3", "adm1_code", "iso_3166_2", "name_en", "name", "type_en",
               "region", "geonunit", "gn_name"])
    with shapefile.Reader(str(cache / f"ne{level}.zip")) as reader:
        for record in reader.iterShapeRecords(fields=fields):
            info = {k.lower(): v.strip() for k, v in record.record.as_dict().items()}
            yield info, measure(shape(record.shape.__geo_interface__), wind)


def means(totals):
    values = (totals[:13] / totals[-1]).round(2).tolist()
    require(abs(values[0] - np.mean(values[1:])) < 0.04, "Inconsistent annual and monthly means")
    return values


def atlas(countries, subdivisions):
    groups = defaultdict(list)
    for info, totals in subdivisions:
        groups[info["adm0_a3"]].append((info, totals))
    items = []
    for info, totals in countries:
        key = info["adm0_a3"]
        rows = groups.pop(key, [])
        if len(rows) > 1:
            # The two Natural Earth layers cover different extents on a few
            # islands and in Cyprus. Never substitute one layer for the other.
            combined = sum(v for _, v in rows)
            partial = {"ALD", "CYP", "FSM", "TON", "UMI", "WLF"}
            aligned = math.isclose(totals[-1], combined[-1], rel_tol=0.01)
            require(aligned == (key not in partial), f"{key} coverage mismatch")
        regions = places.group(key, rows)
        items.append({
            "name": places.country_name(info),
            "code": key if info["iso_a3"] == "-99" else info["iso_a3"],
            "wind": means(totals),
            "regions": [{"name": name, "wind": means(regions[name])}
                        for name in sorted(regions, key=places.order)]
        })
    require(not groups, "Unmatched administrative regions")
    require(len({c["code"] for c in items}) == len({c["name"] for c in items}) == len(items) == 258,
            "Duplicate or missing countries")
    return {"period": PERIOD, "countries": sorted(items, key=lambda c: places.order(c["name"]))}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cache", type=Path, required=True, help="directory for downloaded source files")
    parser.add_argument("--check", action="store_true", help="compare against the committed JSON without writing")
    network = parser.add_mutually_exclusive_group()
    network.add_argument("--offline", action="store_true", help="require cached files and make no requests")
    network.add_argument("--verify-api", action="store_true", help="also check five sites via NASA POWER")
    args = parser.parse_args()
    prepare(args.cache, args.offline)
    wind = grid(args.cache)
    if args.verify_api:
        verify_points(wind)
    result = atlas(records(args.cache, 0, wind), records(args.cache, 1, wind))
    data = (json.dumps(result, ensure_ascii=False, separators=(",", ":"), allow_nan=False) + "\n").encode()
    if args.check:
        require(data == OUTPUT.read_bytes(), "Generated JSON differs from wind-averages.json")
    else:
        OUTPUT.write_bytes(data)
    countries = result["countries"]
    print(PERIOD, len(countries), "areas,", sum(len(c["regions"]) for c in countries),
          "regions,", len(data), "bytes,", sha256(data).hexdigest())


if __name__ == "__main__":
    main()
