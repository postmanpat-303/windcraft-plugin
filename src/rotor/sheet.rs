//! Thicken an oriented XY triangulation along Z. Each station supplies a
//! different upper and lower height. Fill only unpaired boundary edges with
//! sidewalls. Blade roots are left open for the hub to share their vertices.
use super::{mix, smooth, Rotor, HUB};
use crate::Mesh;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(super) struct Pair(pub u32, pub u32);

#[derive(Default)]
pub(super) struct Sheet {
    mesh: Mesh,
    edges: BTreeSet<(Pair, Pair)>,
    lattice: Option<f64>,
}

impl Sheet {
    pub fn lattice(thickness: f64) -> Self {
        Self {
            lattice: Some(thickness),
            ..Self::default()
        }
    }

    /// Extrude a connected strip of the upper skin. Both long edges shift
    /// the same arc length, which bounds lateral growth on every layer.
    pub fn louvre(&mut self, p: &Rotor, rows: &[Vec<Pair>]) {
        let slope = p.pitch.to_radians().tan();
        let mut lift = BTreeMap::new();
        let mut ring = Vec::new();
        for side in [2, 3] {
            for j in 1..rows.len() - 1 {
                let i = if side == 2 { j } else { rows.len() - 1 - j };
                let id = rows[i][side].1;
                let [x, y, z] = self.mesh.vertices[id as usize];
                let r = x.hypot(y);
                let run = (0.32 * r * p.sector())
                    .min(10.2 / slope)
                    .min(1.7 + (r - HUB) * 0.46);
                let angle = y.atan2(x) + run / r;
                lift.insert(id, self.mesh.vertices.len() as u32);
                self.mesh
                    .vertices
                    .push([r * angle.cos(), r * angle.sin(), z + slope * run]);
                ring.push(id);
            }
        }
        for tri in &mut self.mesh.triangles {
            if tri.iter().all(|i| lift.contains_key(i)) {
                *tri = tri.map(|i| lift[&i]);
            }
        }
        for (i, &a) in ring.iter().enumerate() {
            let b = ring[(i + 1) % ring.len()];
            self.mesh
                .triangles
                .extend([[a, b, lift[&b]], [a, lift[&b], lift[&a]]]);
        }
    }

    pub fn pair(&mut self, r: f64, angle: f64, z: f64, half_wall: f64) -> Pair {
        let (z, half_wall) = if let Some(t) = self.lattice {
            let half = 0.5 * mix(1.9, t, smooth((r - HUB) / 9.));
            (half, half)
        } else {
            (z, half_wall)
        };
        let (sin, cos) = angle.sin_cos();
        let i = self.mesh.vertices.len() as u32;
        self.mesh.vertices.push([r * cos, r * sin, z - half_wall]);
        self.mesh.vertices.push([r * cos, r * sin, z + half_wall]);
        Pair(i, i + 1)
    }

    fn area(&self, a: Pair, b: Pair, c: Pair) -> f64 {
        let v = &self.mesh.vertices;
        let [x, y, _] = v[a.0 as usize];
        let [u, w, _] = v[b.0 as usize];
        let [s, t, _] = v[c.0 as usize];
        (u - x) * (t - y) - (w - y) * (s - x)
    }

    fn face(&mut self, a: Pair, b: Pair, c: Pair) -> Result<(), String> {
        self.mesh.triangles.push([a.1, b.1, c.1]);
        self.mesh.triangles.push([a.0, c.0, b.0]);
        for (i, j) in [(a, b), (b, c), (c, a)] {
            if !self.edges.remove(&(j, i)) && !self.edges.insert((i, j)) {
                return Err("Repeated directed edge in rotor surface".into());
            }
        }
        Ok(())
    }

    pub fn triangle(&mut self, a: Pair, b: Pair, c: Pair) -> Result<(), String> {
        if self.area(a, b, c) <= 1e-8 {
            return Err(format!("Folded rotor triangle at vertex {}", a.0));
        }
        self.face(a, b, c)
    }

    /// Split a swept cell across the diagonal with the larger minimum
    /// projected triangle. A negative signed area would fold the skin.
    pub fn quad(&mut self, a: Pair, b: Pair, c: Pair, d: Pair) -> Result<(), String> {
        let ac = self.area(a, b, c).min(self.area(a, c, d));
        let bd = self.area(a, b, d).min(self.area(b, c, d));
        if ac.max(bd) <= 1e-8 {
            return Err(format!("Folded rotor cell at vertex {} ({ac}, {bd})", a.0));
        }
        if ac > bd * 1.00001 {
            self.face(a, b, c)?;
            self.face(a, c, d)
        } else {
            self.face(a, b, d)?;
            self.face(b, c, d)
        }
    }

    pub fn close(mut self, roots: &[Vec<Pair>]) -> Result<Mesh, String> {
        for root in roots {
            for segment in root.windows(2) {
                if !self.edges.remove(&(segment[1], segment[0])) {
                    return Err("Missing rotor root seam".into());
                }
            }
        }
        for (Pair(a, b), Pair(c, d)) in self.edges {
            self.mesh.triangles.push([a, c, d]);
            self.mesh.triangles.push([a, d, b]);
        }
        Ok(self.mesh)
    }
}
