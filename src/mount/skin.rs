//! Surface patches used for the through slots and intersecting bore directions.
//! Neighbouring patches share boundary vertices. No CSG, overlapping solids or
//! triangle-soup repair is required in the slicer.

use crate::Mesh;
use std::collections::{btree_map::Entry, BTreeMap};
use std::f64::consts::TAU;

pub(super) type P = [f64; 3];
pub(super) type Ring = Vec<P>;

#[derive(Default)]
pub(super) struct Skin {
    mesh: Mesh,
    vertices: BTreeMap<[i64; 3], u32>,
    error: Option<String>,
}

fn sub(p: P, q: P) -> P {
    [p[0] - q[0], p[1] - q[1], p[2] - q[2]]
}

fn cross(a: P, b: P) -> P {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

impl Skin {
    fn index(&mut self, p: P) -> u32 {
        let key = p.map(|x| (x * 1.0e8).round() as i64);
        *self.vertices.entry(key).or_insert_with(|| {
            let n = self.mesh.vertices.len();
            self.mesh.vertices.push(p);
            n as u32
        })
    }

    fn tri(&mut self, a: P, b: P, c: P) {
        let t = [self.index(a), self.index(b), self.index(c)];
        self.mesh.triangles.push(t);
    }

    pub fn quad(&mut self, a: P, b: P, c: P, d: P) {
        self.tri(a, b, c);
        self.tri(a, c, d);
    }

    /// Keep all perimeter edges, even at collinear intermediate vertices.
    /// Restrict ears to strictly positive area to avoid T-junctions.
    pub fn face(&mut self, polygon: &[P]) {
        let mut p = polygon.to_vec();
        let mut normal = [0.0; 3];
        for i in 1..p.len() - 1 {
            let n = cross(sub(p[i], p[0]), sub(p[i + 1], p[0]));
            for j in 0..3 {
                normal[j] += n[j];
            }
        }
        let area = |a, b, c| dot(cross(sub(b, a), sub(c, a)), normal);
        while p.len() > 3 {
            let n = p.len();
            let Some(i) = (0..n).find(|&i| {
                let [a, b, c] = [p[i], p[(i + 1) % n], p[(i + 2) % n]];
                area(a, b, c) > 1e-8
                    && !(3..n).any(|j| {
                        let q = p[(i + j) % n];
                        area(a, b, q) >= -1e-8 && area(b, c, q) >= -1e-8 && area(c, a, q) >= -1e-8
                    })
            }) else {
                self.error = Some(format!("Cannot triangulate panel at {:?}", p[0]));
                return;
            };
            self.tri(p[i], p[(i + 1) % n], p[(i + 2) % n]);
            p.remove((i + 1) % n);
        }
        self.tri(p[0], p[1], p[2]);
    }

    /// Open a panel along two visible seams to triangulate around its hole.
    /// Both loops have the same winding and begin at the first seam.
    pub fn frame(&mut self, outer: &[P], inner: &[P], o: usize, h: usize) {
        self.face(
            &outer[..=o]
                .iter()
                .chain(inner[..=h].iter().rev())
                .copied()
                .collect::<Ring>(),
        );
        let mut b = outer[o..].to_vec();
        b.extend([outer[0], inner[0]]);
        b.extend(inner[h..].iter().rev());
        self.face(&b);
    }

    pub fn band(&mut self, a: &[P], b: &[P], closed: bool) {
        debug_assert_eq!(a.len(), b.len());
        for i in 0..a.len() - usize::from(!closed) {
            let j = (i + 1) % a.len();
            self.quad(a[i], a[j], b[j], b[i]);
        }
    }

    pub fn cap(&mut self, ring: &[P], center: P) {
        for i in 0..ring.len() {
            self.tri(ring[i], ring[(i + 1) % ring.len()], center);
        }
    }

    /// Connect patches, check every edge and propagate winding through the
    /// shell. Each part must have exactly one connected, closed boundary.
    pub fn finish(self) -> Result<Mesh, String> {
        if let Some(message) = self.error {
            return Err(message);
        }
        let mut m = self.mesh;
        if m.triangles.is_empty() {
            return Err("Missing mounting surface".into());
        }
        let mut edges = BTreeMap::new();
        let mut links = vec![[(0, false); 3]; m.triangles.len()];
        for (f, t) in m.triangles.iter().enumerate() {
            let [a, b, c] = t.map(|i| m.vertices[i as usize]);
            let n = cross(sub(b, a), sub(c, a));
            let size = dot(n, n);
            if !size.is_finite() || size <= 1e-16 {
                return Err(format!("Degenerate mounting triangle {a:?} {b:?} {c:?}"));
            }
            for j in 0..3 {
                let (u, v) = (t[j], t[(j + 1) % 3]);
                let key = (u.min(v), u.max(v));
                match edges.entry(key) {
                    Entry::Vacant(slot) => {
                        slot.insert(Some((f, j, u < v)));
                    }
                    Entry::Occupied(mut slot) => {
                        let (g, k, forward) = slot
                            .get_mut()
                            .take()
                            .ok_or("Mounting edge shared by three faces")?;
                        let swap = forward == (u < v);
                        links[g][k] = (f, swap);
                        links[f][j] = (g, swap);
                    }
                }
            }
        }
        if let Some(((a, b), _)) = edges.iter().find(|(_, incident)| incident.is_some()) {
            return Err(format!(
                "Unpaired mounting edge {:?} to {:?}",
                m.vertices[*a as usize], m.vertices[*b as usize]
            ));
        }
        let mut visited = vec![None; links.len()];
        let mut stack = vec![0];
        visited[0] = Some(false);
        let mut volume = 0.0;
        while let Some(i) = stack.pop() {
            let flip = visited[i] == Some(true);
            let t = &mut m.triangles[i];
            if flip {
                t.swap(0, 1);
            }
            let [a, b, c] = t.map(|j| m.vertices[j as usize]);
            volume += dot(a, cross(b, c));
            for (j, swap) in links[i] {
                let want = flip != swap;
                match visited[j] {
                    Some(f) if f != want => return Err("Inconsistent mounting surface".into()),
                    Some(_) => (),
                    None => {
                        visited[j] = Some(want);
                        stack.push(j);
                    }
                }
            }
        }
        if visited.contains(&None) || volume.abs() < 1e-6 {
            return Err("Disconnected or empty mounting part".into());
        }
        if volume < 0.0 {
            for t in &mut m.triangles {
                t.swap(0, 1);
            }
        }
        Ok(m)
    }
}

pub(super) fn circle(r: f64, n: usize, map: impl Fn(f64, f64) -> P) -> Ring {
    (0..n)
        .map(|i| {
            let a = TAU * (i as f64 / n as f64 - 0.375);
            map(r * a.cos(), r * a.sin())
        })
        .collect()
}

/// Horizontal through-hole. Keep the circular underside and flanks for
/// alignment. Two 45 degree tangents replace only the upper quadrant. The
/// circle starts at -135 degrees so frame() still finds its opposite seam
/// at index n/2. Keep the same section at both ends of a chamfer.
pub(super) fn cross_bore(r: f64, n: usize, air: bool, map: impl Fn(f64, f64) -> P) -> Ring {
    let mut rim = circle(r, n, &map);
    if air {
        debug_assert_eq!(n % 4, 0);
        rim.splice(
            n / 2 + 1..3 * n / 4,
            [map(0., r * std::f64::consts::SQRT_2)],
        );
    }
    rim
}

/// Rotate a profile about local Z. Negative radii are hexagon apothems
/// (only used in the non-printing bolt and locknut reference meshes).
pub(super) fn turn(profile: &[(f64, f64)]) -> Result<Mesh, String> {
    let mut s = Skin::default();
    let ring = |r: f64, z: f64| {
        (0..72)
            .map(|i| {
                let a = TAU * i as f64 / 72.0;
                let rr = if r >= 0.0 {
                    r
                } else {
                    -r / ((i % 12) as f64 * TAU / 72.0 - TAU / 12.0).cos()
                };
                [rr * a.cos(), rr * a.sin(), z]
            })
            .collect::<Ring>()
    };
    for pair in profile.windows(2) {
        let (r, z) = pair[0];
        let (r2, z2) = pair[1];
        if r == 0.0 {
            s.cap(&ring(r2, z2), [0.0, 0.0, z]);
        } else if r2 == 0.0 {
            s.cap(&ring(r, z), [0.0, 0.0, z2]);
        } else {
            s.band(&ring(r, z), &ring(r2, z2), true);
        }
    }
    s.finish()
}

pub(super) fn map_mesh(mut m: Mesh, f: impl Fn(P) -> P) -> Mesh {
    for p in &mut m.vertices {
        *p = f(*p);
    }
    m
}
