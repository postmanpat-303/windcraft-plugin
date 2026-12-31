//! Recover an editable WindCraft leaf relief from a reopened standalone vane.
//! The caller still validates the flat body, keys and any separate decorations.
use crate::{
    live_shape::{check_relief, clean, near, prism, topology, twice_area, EPS},
    vanes::Loops,
    Mesh, Part,
};
use std::collections::BTreeMap;

const FACE: f64 = 1.4;
const TOP: f64 = 2.;
const GUIDE: &str = "Check the raised artwork. Suppress WindCraft / Leaf veins and retry with the plain 2.8 mm vane.";

/// Replace just the joined vane mesh, and only after checking the whole step.
/// Ordinary vanes and loose 0.6 mm decorations do not enter this path.
pub(crate) fn extract(parts: &mut [Part]) -> Result<Loops, String> {
    let mut candidates = parts.iter_mut().filter(|p| {
        let (lo, hi) = p.mesh.bbox();
        (lo[0] + FACE).abs() <= EPS && (hi[0] - TOP).abs() <= EPS
    });
    let Some(part) = candidates.next() else {
        return Ok(vec![]);
    };
    if candidates.next().is_some() || part.hardware {
        return Err(GUIDE.into());
    }
    let (flat, paths) = peel(&part.mesh).map_err(|_| GUIDE)?;
    part.mesh = flat;
    Ok(paths)
}

fn peel(m: &Mesh) -> Result<(Mesh, Loops), &'static str> {
    let n = m.vertices.len();
    if !(9..=8192).contains(&n)
        || !(14..=16384).contains(&m.triangles.len())
        || m.vertices.iter().any(|p| {
            p.iter().any(|v| !v.is_finite() || v.abs() > 10_000.)
                || ![-FACE, FACE, TOP].iter().any(|x| (p[0] - x).abs() <= EPS)
        })
    {
        return Err(GUIDE);
    }
    let links = topology(m)?;
    let yz = |i: usize| [m.vertices[i][1], m.vertices[i][2]];
    let high = |i: usize| m.vertices[i][0] > (FACE + TOP) / 2.;
    let mut rim = BTreeMap::new();
    let mut mate = vec![None; n];
    let mut flat = Mesh::default();

    // Remove only vertical rectangular walls joining +1.4 to +2.0. Their
    // diagonals identify the corresponding cap and face vertices without
    // a nearest-neighbour search or rounding any of the original YZ points.
    for &tri in &m.triangles {
        let [mut a, mut b, mut c] = tri.map(|i| i as usize);
        if high(a) == high(b) && high(b) == high(c) {
            flat.triangles.push(tri);
            continue;
        }
        if [a, b, c]
            .iter()
            .any(|&i| m.vertices[i][0] < 0. || yz(i)[0] <= 56. + EPS)
        {
            return Err(GUIDE);
        }
        if high(a) != high(b) {
            (a, b, c) = if high(b) == high(c) {
                (b, c, a)
            } else {
                (c, a, b)
            };
        }
        let across = links[&(b, a)];
        if (m.vertices[across][0] - m.vertices[a][0]).abs() > 2. * EPS || near(yz(a), yz(b)) {
            return Err(GUIDE);
        }
        let (u, v) = match (near(yz(a), yz(c)), near(yz(b), yz(c))) {
            (true, false) => (c, links[&(c, b)]),
            (false, true) => (links[&(a, c)], c),
            _ => return Err(GUIDE),
        };
        for (i, j) in [(a, u), (b, v)] {
            if high(i) == high(j)
                || !near(yz(i), yz(j))
                || mate[i].replace(j).is_some_and(|k| k != j)
                || mate[j].replace(i).is_some_and(|k| k != i)
            {
                return Err(GUIDE);
            }
        }
        // Opposite the outward wall edge is the positive cap's boundary.
        if high(a) && rim.insert(b, a).is_some() {
            return Err(GUIDE);
        }
    }
    drop(links);
    if rim.is_empty() {
        return Err(GUIDE);
    }

    // Lower the top triangles into the holes left in the front face.
    // Keep interior cap vertices, and weld each boundary vertex to its mate.
    let mut map = vec![0u32; n];
    for (i, &point) in m.vertices.iter().enumerate() {
        if high(i) && mate[i].is_some() {
            continue;
        }
        let mut p = point;
        if high(i) {
            p[0] = FACE;
        }
        map[i] = flat.vertices.len() as u32;
        flat.vertices.push(p);
    }
    for (i, other) in mate.iter().enumerate() {
        if let Some(j) = *other {
            if high(i) {
                map[i] = map[j];
            }
        }
    }
    for tri in &mut flat.triangles {
        *tri = tri.map(|i| map[i as usize]);
    }
    let (base, reverse) = prism(&flat, -FACE, FACE)?;
    let mut paths = Loops::new();
    while let Some(&first) = rim.keys().next() {
        let mut ring = Vec::new();
        let mut i = first;
        loop {
            ring.push(yz(i));
            i = rim.remove(&i).ok_or(GUIDE)?;
            if i == first {
                break;
            }
        }
        if reverse {
            ring.reverse();
        }
        let ring = clean(ring)?;
        if twice_area(&ring) <= 0. {
            return Err(GUIDE);
        }
        paths.push(ring);
    }
    // Even when the user turns veins off, refuse a step outside the base,
    // nested islands or an island that bridges a hole in the vane.
    check_relief(&base, &[], &paths).map_err(|_| GUIDE)?;
    let expected = (TOP - FACE) * paths.iter().map(|p| twice_area(p) * 0.5).sum::<f64>();
    let amount = (m.volume() - flat.volume()) * if reverse { -1. } else { 1. };
    if (expected - amount).abs() > 1e-5 + expected * 1e-4 {
        return Err(GUIDE);
    }
    Ok((flat, paths))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step() -> Part {
        let mut m = Mesh::default();
        for (x, r) in [(-FACE, 15.), (FACE, 15.), (FACE, 5.), (TOP, 5.)] {
            for (dy, z) in [(-r, -r), (r, -r), (r, r), (-r, r)] {
                m.vertices.push([x, 80. + dy, z]);
            }
        }
        m.triangles
            .extend([[0, 2, 1], [0, 3, 2], [12, 13, 14], [12, 14, 15]]);
        for base in [0, 4, 8] {
            for i in 0..4 {
                let (a, b) = (base + i, base + (i + 1) % 4);
                m.triangles.extend([[a, b, b + 4], [a, b + 4, a + 4]]);
            }
        }
        Part {
            name: "Vane".into(),
            mesh: m,
            hardware: false,
            color: "#A4B380".into(),
            print: [1., 0., 0.],
        }
    }

    #[test]
    fn step_becomes_a_closed_flat_base_and_a_ccw_footprint() {
        for reverse in [false, true] {
            let mut p = step();
            if reverse {
                for t in &mut p.mesh.triangles {
                    t.swap(1, 2);
                }
            }
            let mut parts = [p];
            let paths = extract(&mut parts).unwrap();
            assert_eq!(paths.len(), 1);
            assert_eq!(paths[0].len(), 4);
            assert_eq!(twice_area(&paths[0]), 200.);
            assert_eq!(parts[0].mesh.bbox(), ([-1.4, 65., -15.], [1.4, 95., 15.]));
            assert!((parts[0].mesh.volume().abs() - 2520.).abs() < 1e-8);
            assert!(extract(&mut parts).unwrap().is_empty());
        }
    }

    #[test]
    fn malformed_or_ambiguous_steps_do_not_change_any_part() {
        let mut shifted = step();
        shifted.mesh.vertices[12][1] += 0.2;
        let mut uneven = step();
        uneven.mesh.vertices[14][0] = 1.8;
        let mut invalid = step();
        invalid.mesh.triangles[0][0] = u32::MAX;
        let mut mixed = step();
        mixed.mesh.triangles[3].swap(1, 2);
        let mut open = step();
        open.mesh.triangles.pop();
        for mut parts in [
            vec![shifted],
            vec![uneven],
            vec![invalid],
            vec![mixed],
            vec![open],
            vec![step(), step()],
        ] {
            let old = parts.clone();
            assert!(extract(&mut parts).unwrap_err().contains("Suppress"));
            for (p, q) in parts.iter().zip(old) {
                assert_eq!(p.mesh.vertices, q.mesh.vertices);
                assert_eq!(p.mesh.triangles, q.mesh.triangles);
            }
        }
    }
}
