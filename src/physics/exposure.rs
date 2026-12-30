//! Windward visibility of the two Air lattices. A louvre can cover another
//! strip of the web below it. The upper faces of each of those two sheets
//! have disjoint XY interiors within the sheet, apart from the shared seam.
use super::{Mesh, Rotor, HUB};

type Point = [f64; 2];
#[derive(Clone, Copy)]
struct Face {
    tri: [Point; 3],
    min: Point,
    max: Point,
}

fn edge(a: Point, b: Point, p: Point) -> f64 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

impl Face {
    fn new(v: [[f64; 3]; 3]) -> Self {
        let tri = v.map(|[x, y, _]| [x, y]);
        let min = std::array::from_fn(|i| tri[0][i].min(tri[1][i]).min(tri[2][i]));
        let max = std::array::from_fn(|i| tri[0][i].max(tri[1][i]).max(tri[2][i]));
        Self { tri, min, max }
    }
    // Clip one counterclockwise triangle against another. Areas here are
    // doubled, like the axial component of the face's normal in disc().
    fn covered(&self, other: &Face) -> f64 {
        if (0..2).any(|i| self.min[i] >= other.max[i] || self.max[i] <= other.min[i]) {
            return 0.;
        }
        let mut polygon = [[0.; 2]; 8];
        polygon[..3].copy_from_slice(&self.tri);
        let mut n = 3;
        for i in 0..3 {
            let a = other.tri[i];
            let b = other.tri[(i + 1) % 3];
            let input = polygon;
            let mut last = input[n - 1];
            let mut d = edge(a, b, last);
            let mut m = 0;
            for &p in &input[..n] {
                let t = edge(a, b, p);
                if (d >= 0.) != (t >= 0.) {
                    let k = d / (d - t);
                    polygon[m] = [
                        last[0] + k * (p[0] - last[0]),
                        last[1] + k * (p[1] - last[1]),
                    ];
                    m += 1;
                }
                if t >= 0. {
                    polygon[m] = p;
                    m += 1;
                }
                d = t;
                last = p;
            }
            n = m;
            if n < 3 {
                return 0.;
            }
        }
        (2..n)
            .map(|i| edge(polygon[0], polygon[i - 1], polygon[i]))
            .sum::<f64>()
            .max(0.)
    }
}
const BINS: usize = 24;
fn bin(x: f64) -> usize {
    (((x + 120.) / 10.) as usize).min(BINS - 1)
}

pub(super) struct Shadow {
    faces: Vec<Face>,
    // A lower triangle searches each bin it spans, counting a candidate
    // only in the first bin common to both bounding boxes.
    index: [Vec<usize>; BINS],
}
impl Shadow {
    pub fn from_mesh(spec: &Rotor, mesh: &Mesh) -> Option<Self> {
        if spec.pitch < 50. || !matches!(spec.style.as_str(), "web" | "snowflake") {
            return None;
        }
        let mut shadow = Self {
            faces: Vec::new(),
            index: std::array::from_fn(|_| vec![]),
        };
        for f in &mesh.triangles {
            let pts = f.map(|k| mesh.vertices[k as usize]);
            if !pts
                .iter()
                .any(|&[x, y, z]| z > 1.91 && x * x + y * y > (HUB + 1e-6).powi(2))
            {
                continue;
            }
            let face = Face::new(pts);
            if edge(face.tri[0], face.tri[1], face.tri[2]) <= 1e-12 {
                continue;
            }
            for i in bin(face.min[0])..=bin(face.max[0]) {
                shadow.index[i].push(shadow.faces.len());
            }
            shadow.faces.push(face);
        }
        Some(shadow)
    }
    pub fn visible(&self, base: [[f64; 3]; 3], area: f64) -> f64 {
        // All lattice roots start at 1.90 mm and taper to the chosen skin.
        if base.iter().any(|p| p[2] > 1.91) {
            return 1.;
        }
        let lower = Face::new(base);
        let mut blocked = 0.;
        let first = bin(lower.min[0]);
        for i in first..=bin(lower.max[0]) {
            for &idx in &self.index[i] {
                let upper = &self.faces[idx];
                if i == first || bin(upper.min[0]) == i {
                    blocked += lower.covered(upper);
                }
            }
        }
        (1. - blocked / area).clamp(0., 1.)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn air_projection_clips_only_the_hidden_part() {
        let a = Face::new([[0., 0., 1.], [2., 0., 1.], [0., 2., 1.]]);
        let b = Face::new([[1., 0., 1.], [3., 0., 1.], [1., 2., 1.]]);
        let c = Face::new([[2., 2., 1.], [0., 2., 1.], [2., 0., 1.]]);
        for (f, g, area) in [(&a, &b, 1.), (&b, &a, 1.), (&a, &a, 4.), (&a, &c, 0.)] {
            assert!((f.covered(g) - area).abs() < 1e-9);
        }
    }
}
