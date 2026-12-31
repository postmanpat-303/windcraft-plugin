"""Offline geometry, atlas structure and coverage checks."""

import json
import math
import unittest

import numpy as np
from shapely import MultiPolygon, box

import build
from places import order


class Coverage(unittest.TestCase):
    def setUp(self):
        self.wind = np.zeros((13, 361, 576))

    def mean(self, area):
        totals = build.measure(area, self.wind)
        return totals[0] / totals[-1]

    def test_partial_cells_and_small_islands(self):
        self.wind[0, :, 288] = 9
        self.assertAlmostEqual(self.mean(box(0.1875, -0.125, 0.5625, 0.125)), 3)
        self.assertAlmostEqual(self.mean(box(0.101, 0.19, 0.1011, 0.1901)), 9)

    def test_both_sides_of_date_line_share_a_cell(self):
        self.wind[0, :, 0] = 8
        island = MultiPolygon([box(-180, 0, -179.5, 1), box(179.5, 0, 180, 1)])
        self.assertAlmostEqual(self.mean(island), 5)

    def test_polar_cap_uses_surface_area(self):
        self.wind[0, -1, :] = 1
        expected = (1 - math.sin(math.radians(89.75))) / (1 - math.sin(math.radians(89.5)))
        self.assertAlmostEqual(self.mean(box(0, 89.5, 0.2, 90)), expected)

    def test_hole_in_large_polygon(self):
        self.wind[0, 180, 288] = 8
        ring = box(-10, -10, 10, 10).difference(box(-1, -1, 1, 1))
        self.assertEqual(self.mean(ring), 0)


class Atlas(unittest.TestCase):
    def test_output(self):
        atlas = json.loads(build.OUTPUT.read_bytes())
        self.assertEqual(atlas["period"], "2001–2020")
        areas = atlas["countries"]
        countries = {c["code"]: c for c in areas}
        self.assertEqual(len(countries), 258)
        self.assertEqual(sum(len(c["regions"]) for c in areas), 4545)
        for group in [areas, *(c["regions"] for c in areas)]:
            names = [order(r["name"]) for r in group]
            self.assertEqual(names, sorted(set(names)))
            for entry in group:
                self.assertTrue(entry["name"].strip())
                wind = entry["wind"]
                self.assertEqual(len(wind), 13)
                self.assertTrue(all(0 < v <= 50 and round(v, 2) == v for v in wind))
                self.assertLess(abs(wind[0] - sum(wind[1:]) / 12), 0.04)
        for code, count, names in [
            ("IRL", 26, {"Dublin", "Cork", "Tipperary", "Galway"}),
            ("USA", 51, {"Washington", "District of Columbia", "Alaska", "Hawaii"}),
            ("GBR", 237, {"Scotland", "Wales", "England", "Northern Ireland", "Greater London"}),
            ("AUS", 11, {"Victoria", "Tasmania"}),
            ("NZL", 24, {"Auckland", "Wellington"}),
        ]:
            regions = {r["name"] for r in countries[code]["regions"]}
            self.assertEqual(len(regions), count)
            self.assertTrue(names <= regions)
        self.assertEqual(countries["IRL"]["wind"][:3], [5.76, 6.76, 6.49])
        self.assertEqual(countries["IRL"]["wind"][-1], 6.57)


if __name__ == "__main__":
    unittest.main()
