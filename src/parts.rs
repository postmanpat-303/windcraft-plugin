use crate::settings::Settings;
use serde::Serialize;
use std::f64::consts::TAU;

pub type Point = [f64; 3];
#[derive(Clone, Debug, Default, Serialize)]
pub struct Mesh {
    pub vertices: Vec<Point>,
    pub triangles: Vec<[u32; 3]>,
}
#[derive(Clone, Debug, Serialize)]
pub struct Part {
    pub name: String,
    pub mesh: Mesh,
    pub color: String,
    pub hardware: bool,
    /// Outward normal of the *top* in printing orientation.
    pub print: Point,
}
pub fn cross(a: Point, b: Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn unit(v: Point) -> Point {
    let n = dot(v, v).sqrt();
    v.map(|x| x / n)
}
fn bounds(iter: impl Iterator<Item = Point>) -> (Point, Point) {
    let (mut a, mut b) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in iter {
        for i in 0..3 {
            a[i] = a[i].min(p[i]);
            b[i] = b[i].max(p[i]);
        }
    }
    (a, b)
}
impl Mesh {
    pub fn position(&mut self, angle: f64, z: f64) {
        let (s, c) = angle.to_radians().sin_cos();
        for p in &mut self.vertices {
            let [x, y, t] = *p;
            *p = [x * c - y * s, x * s + y * c, t + z];
        }
    }
    pub fn bbox(&self) -> (Point, Point) {
        bounds(self.vertices.iter().copied())
    }
    pub fn volume(&self) -> f64 {
        self.triangles
            .iter()
            .map(|tri| {
                let [a, b, c] = tri.map(|i| self.vertices[i as usize]);
                dot(a, cross(b, c))
            })
            .sum::<f64>()
            / 6.
    }
}
#[derive(Serialize, Clone, Debug)]
pub struct Placement {
    pub name: String,
    pub size: Point,
    pub plate: usize,
    pub basis: [Point; 3],
    pub offset: Point,
}
impl Placement {
    pub fn transform(&self, p: Point) -> Point {
        std::array::from_fn(|i| dot(p, self.basis[i]) + self.offset[i])
    }
    pub(crate) fn of(p: &Part) -> Self {
        let up = unit(p.print);
        let x = unit(cross(
            if up[1].abs() > 0.9 {
                [0., 0., 1.]
            } else {
                [0., 1., 0.]
            },
            up,
        ));
        let y = cross(up, x);
        let mut basis = [x, y, up];
        let (lo, hi) = bounds(p.mesh.vertices.iter().map(|&v| basis.map(|b| dot(v, b))));
        let mut size: Point = std::array::from_fn(|i| hi[i] - lo[i]);
        let mut offset = lo.map(|x| -x);
        if size[1] > size[0] + 0.00001 {
            basis = [y, x.map(|u| -u), up];
            offset = [-lo[1], hi[0], -lo[2]];
            size.swap(0, 1);
        }
        Self {
            name: p.name.clone(),
            size,
            plate: 0,
            basis,
            offset,
        }
    }
}
#[derive(Serialize, Clone, Debug)]
pub struct PrintPlan {
    pub plates: usize,
    pub bed: f64,
    pub margin: f64,
    pub items: Vec<Placement>,
    pub oversize: Vec<String>,
    pub labels: Vec<&'static str>,
}
const LABELS: [&str; 6] = [
    "Front rotor",
    "Rear rotor",
    "Frame and spacers",
    "Mast and stake",
    "Keys and axle",
    "Fit samples",
];
fn group(p: &Placement) -> usize {
    let n = p.name.as_str();
    if n.ends_with("CW") && n.starts_with("Front ") {
        0
    } else if n.ends_with("CW") && n.starts_with("Rear ") {
        1
    } else if n == "Ground stake" || (n.starts_with("Mast and ") && n.ends_with("mm socket")) {
        3
    } else if n.ends_with(" key") || n.ends_with(" printed axle") {
        4
    } else if n.starts_with("Fit ") {
        5
    } else {
        2
    }
}
impl PrintPlan {
    pub fn layout(parts: &[Part], s: &Settings) -> Self {
        let mut items: Vec<_> = parts
            .iter()
            .filter(|p| !p.hardware)
            .map(Placement::of)
            .collect();
        // Separate colours and slicer profiles. Keep tall, brimmed parts well
        // apart and keep precision keys away from the heavy rotor supports.
        // Keep the samples in bump order even though their rim markers give
        // them slightly different heights. Reserve equal shelf space for them.
        let fit_height = items
            .iter()
            .filter(|a| group(a) == 5)
            .map(|p| p.size[1])
            .fold(0., f64::max);
        items.sort_by(|a, b| {
            group(a).cmp(&group(b)).then_with(|| {
                if group(a) == 5 {
                    a.name.cmp(&b.name)
                } else {
                    b.size[1]
                        .total_cmp(&a.size[1])
                        .then_with(|| b.size[0].total_cmp(&a.size[0]))
                }
            })
        });
        let margin = s.margin;
        let area = s.bed - 2. * margin;
        let mut oversize = Vec::new();
        let mut shelves: Vec<Vec<[f64; 3]>> = Vec::new();
        let mut labels = Vec::new();
        for item in &mut items {
            let g = group(item);
            let gap = if g == 3 { 18. } else { 4. };
            let w = item.size[0];
            let h = if g == 5 { fit_height } else { item.size[1] };
            if g == 5 {
                item.offset[1] += (h - item.size[1]) * 0.5;
            }
            if w > area + 1e-6 || h > area + 1e-6 {
                oversize.push(format!(
                    "{} needs {:.1} mm including edge margins. Bed is {:.1} mm.",
                    item.name,
                    w + 2. * margin,
                    s.bed
                ));
            }
            let mut slot = None;
            for (p, rows) in shelves.iter_mut().enumerate() {
                if labels[p] != LABELS[g] {
                    continue;
                }
                if let Some(row) = rows
                    .iter_mut()
                    .find(|r| h <= r[2] + 1e-6 && r[0] + w <= area + 1e-6)
                {
                    slot = Some((p, row[0], row[1]));
                    row[0] += w + gap;
                    break;
                }
                let y = rows.last().map(|r| r[1] + r[2] + gap).unwrap_or(0.);
                if y + h <= area + 1e-6 && w <= area + 1e-6 {
                    rows.push([w + gap, y, h]);
                    slot = Some((p, 0., y));
                    break;
                }
            }
            let (p, x, y) = slot.unwrap_or_else(|| {
                labels.push(LABELS[g]);
                shelves.push(vec![[w + gap, 0., h]]);
                (shelves.len() - 1, 0., 0.)
            });
            item.plate = p + 1;
            item.offset[0] += margin + x;
            item.offset[1] += margin + y;
        }
        // Centre each group on its bed without altering part-to-part distances.
        for (i, rows) in shelves.iter().enumerate() {
            let gap = if labels[i] == LABELS[3] { 18. } else { 4. };
            let width = rows.iter().map(|r| r[0] - gap).fold(0., f64::max);
            let height = rows.last().map(|r| r[1] + r[2]).unwrap_or(0.);
            for item in items.iter_mut().filter(|p| p.plate == i + 1) {
                item.offset[0] += (area - width) * 0.5;
                item.offset[1] += (area - height) * 0.5;
            }
        }
        if let Some(i) = labels.iter().position(|&n| n == LABELS[3]) {
            if !items.iter().any(|p| p.name == "Ground stake") {
                labels[i] = "Mast";
            }
        }
        if let Some(i) = labels.iter().position(|&n| n == LABELS[4]) {
            if !items.iter().any(|p| p.name.ends_with(" printed axle")) {
                labels[i] = "Keys";
            }
        }
        Self {
            plates: shelves.len(),
            bed: s.bed,
            margin,
            items,
            oversize,
            labels,
        }
    }
    pub fn apply(&self, parts: &mut Vec<Part>, plate: usize) -> Result<(), String> {
        if plate > self.plates {
            return Err(format!(
                "There are {} plates. Choose 0 to see all of them.",
                self.plates
            ));
        }
        if let Some(msg) = self.oversize.first() {
            return Err(format!("{msg} Reduce the size or adjust the bed."));
        }
        parts.retain_mut(|p| {
            let Some(t) = self.items.iter().find(|t| t.name == p.name) else {
                return false;
            };
            if plate != 0 && t.plate != plate {
                return false;
            }
            let dx = if plate == 0 {
                (t.plate - 1) as f64 * (self.bed + 18.)
            } else {
                0.
            };
            for v in &mut p.mesh.vertices {
                *v = t.transform(*v);
                v[0] += dx;
            }
            p.print = [0., 0., 1.];
            true
        });
        Ok(())
    }
}
/// Full-height test hubs. Small lobes on the rim identify the offset even
/// when a slicer reorders the rings or the printed samples get mixed up.
pub fn samples(s: &Settings) -> Vec<Part> {
    let mut parts = Vec::new();
    let extra = s.bore_extra();
    for (i, allowance) in [extra - 0.1, extra, extra + 0.1].into_iter().enumerate() {
        let bore = (if s.bearing { 22. } else { 8. }) + allowance;
        let r = bore * 0.5;
        let mut contour = vec![(14.5, 0.), (14.5, 14.), (r + 0.4, 14.), (r, 13.6)];
        if s.bearing {
            contour.extend([(r, 7.), (9.75, 7.), (9.75, 0.)]);
        } else {
            contour.extend([(r, 0.4), (r + 0.4, 0.)]);
        }
        let mut mesh = Mesh::default();
        const N: usize = 144;
        for (k, &(rad, z)) in contour.iter().enumerate() {
            let rad = if k >= 2 {
                rad / (std::f64::consts::PI / N as f64).cos() + 0.00005
            } else {
                rad
            };
            for j in 0..N {
                let a = TAU * j as f64 / N as f64;
                let mark = if k <= 1 && (0..=i).any(|l| j.abs_diff(12 + 9 * l) <= 2) {
                    1.25
                } else {
                    0.
                };
                mesh.vertices
                    .push([(rad + mark) * a.cos(), (rad + mark) * a.sin(), z]);
                let idx = |row: usize, col: usize| ((row % contour.len()) * N + col % N) as u32;
                let (a, b, c, d) = (idx(k, j), idx(k, j + 1), idx(k + 1, j + 1), idx(k + 1, j));
                mesh.triangles.extend([[a, b, c], [a, c, d]]);
            }
        }
        parts.push(Part {
            name: format!("Fit {} - {:.3} mm", i + 1, bore),
            mesh,
            color: ["#F29B39", "#1AA58F", "#336993"][i].into(),
            hardware: false,
            print: [0., 0., 1.],
        });
    }
    parts
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coupons() {
        for bearing in [true, false] {
            let s = Settings {
                bearing,
                ..Settings::default()
            };
            let mut parts = samples(&s);
            for p in &parts {
                assert!(p.mesh.volume() > 3000.);
            }
            let plan = PrintPlan::layout(&parts, &s);
            assert_eq!(plan.plates, 1);
            plan.apply(&mut parts, 0).unwrap();
            for pair in parts.windows(2) {
                let (a, b) = (pair[0].mesh.bbox(), pair[1].mesh.bbox());
                assert!(a.1[0] + 3.999 <= b.0[0]);
                assert!(((a.0[1] + a.1[1]) - (b.0[1] + b.1[1])).abs() < 1e-6);
            }
            for p in &parts {
                let (lo, hi) = p.mesh.bbox();
                assert!(lo[0] >= 3. && hi[0] <= 253. && lo[2].abs() < 1e-8);
            }
        }
    }
}
