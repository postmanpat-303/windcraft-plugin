//! Annular bearing seat and welded vane roots.
use super::{sheet::Pair, Rotor, HEIGHT, HUB, MID, ROOT_FRACTION};
use crate::Mesh;
use std::f64::consts::TAU;

fn point(m: &mut Mesh, radius: f64, angle: f64, z: f64) -> u32 {
    let (sin, cos) = angle.sin_cos();
    let id = m.vertices.len() as u32;
    m.vertices.push([radius * cos, radius * sin, z]);
    id
}

fn wall(m: &mut Mesh, a: u32, b: u32, c: u32, d: u32) {
    m.triangles.push([a, b, c]);
    m.triangles.push([a, c, d]);
}

/// Join rings with different angular subdivisions. The bore is finely and
/// uniformly sampled regardless of blade count, note the hub OD need not be.
fn cap(m: &mut Mesh, outer: &[(f64, u32)], inner: &[(f64, u32)], front: bool) {
    let (mut i, mut j) = (0, 0);
    while i < outer.len() || j < inner.len() {
        let a = inner[j % inner.len()].1;
        let b = outer[i % outer.len()].1;
        let next_a = inner.get(j + 1).map_or(inner[0].0 + TAU, |p| p.0);
        let next_b = outer.get(i + 1).map_or(outer[0].0 + TAU, |p| p.0);
        let c = if j == inner.len() || (i < outer.len() && next_b <= next_a + 1e-12) {
            i += 1;
            outer[i % outer.len()].1
        } else {
            j += 1;
            inner[j % inner.len()].1
        };
        m.triangles.push(if front { [a, b, c] } else { [a, c, b] });
    }
}

pub(super) fn attach(p: &Rotor, m: &mut Mesh, roots: &[Vec<Pair>]) {
    attach_inner(p, m, roots, false)
}

/// Air vanes share their bed edge with the bottom ring. The fold line can
/// land anywhere on the root, so read the actual angular subdivisions.
pub(super) fn attach_air(p: &Rotor, m: &mut Mesh, roots: &[Vec<Pair>]) {
    attach_inner(p, m, roots, true)
}

fn attach_inner(p: &Rotor, m: &mut Mesh, roots: &[Vec<Pair>], air: bool) {
    let sector = p.sector();
    let arc = sector * ROOT_FRACTION;
    let gap = sector - arc;
    let gap_steps = (gap / 5.0_f64.to_radians()).ceil() as usize;
    let mut ring = Vec::new();
    let mut base = Vec::new();
    let mut front = Vec::new();
    for (k, root) in roots.iter().enumerate() {
        let start = k as f64 * sector - 0.5 * arc;
        for (i, &pair) in root.iter().enumerate() {
            let angle = if air {
                let [x, y, _] = m.vertices[pair.0 as usize];
                let delta = y.atan2(x) - start;
                start + delta - TAU * (delta / TAU).round()
            } else {
                start + arc * i as f64 / (root.len() - 1) as f64
            };
            ring.push((angle, pair, i + 1 < root.len()));
        }
        for i in 1..gap_steps {
            let a = start + arc + gap * i as f64 / gap_steps as f64;
            let lo = point(m, HUB, a, if air { 0. } else { MID - p.root_wall() * 0.5 });
            let hi = point(m, HUB, a, if air { 2.2 } else { MID + p.root_wall() * 0.5 });
            ring.push((a, Pair(lo, hi), false));
        }
    }
    for &(a, pair, _) in &ring {
        base.push((
            a,
            if air && m.vertices[pair.0 as usize][2] == 0. {
                pair.0
            } else {
                point(m, HUB, a, 0.0)
            },
        ));
        front.push((a, point(m, HUB, a, HEIGHT)));
    }
    for i in 0..ring.len() {
        let j = (i + 1) % ring.len();
        let (_, Pair(a, b), in_root) = ring[i];
        let Pair(c, d) = ring[j].1;
        // Avoid zero-area faces when the root grows straight off the plate.
        if base[j].1 != c {
            m.triangles.push([base[i].1, base[j].1, c]);
        }
        if base[i].1 != a {
            m.triangles.push([base[i].1, c, a]);
        }
        if !in_root {
            wall(m, a, c, d, b);
        }
        wall(m, b, d, front[j].1, front[i].1);
    }

    let radius = (if p.bearing { 11.0 } else { 4.0 }) + p.fit * 0.5;
    let seat = if p.bearing {
        vec![(9.75, 0.0), (9.75, 7.0), (radius, 7.0)]
    } else {
        vec![(radius + 0.4, 0.0), (radius, 0.4)]
    };
    let n = 120_usize.div_ceil(p.count) * p.count;
    // Circumscribe the cylindrical fit so the flats of the tessellated
    // pocket do not intrude into a nominal zero-allowance bearing.
    let apothem = (std::f64::consts::PI / n as f64).cos();
    let mut previous: Vec<(f64, u32)> = Vec::new();
    for (r, z) in seat
        .into_iter()
        .chain([(radius, HEIGHT - 0.4), (radius + 0.4, HEIGHT)])
    {
        let r = r / apothem + 0.00005;
        let current: Vec<_> = (0..n)
            .map(|i| {
                let a = ring[0].0 + i as f64 * TAU / n as f64;
                (a, point(m, r, a, z))
            })
            .collect();
        if previous.is_empty() {
            cap(m, &base, &current, false);
        } else {
            for i in 0..n {
                let j = (i + 1) % n;
                wall(m, previous[i].1, current[i].1, current[j].1, previous[j].1);
            }
        }
        previous = current;
    }
    cap(m, &front, &previous, true);
}
