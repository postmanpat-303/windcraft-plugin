//! Flat replacement vanes. Points are unclosed outlines in assembly (Y, Z)
//! millimetres. Keep the two key slots first, before any decorative cutouts,
//! so the native sketches and the print mesh use exactly the same profile.

use crate::mount::{TAIL_KEY_CENTRES, TAIL_KEY_HALF_SIZE};
use crate::Mesh;

mod stencil;
#[cfg(test)]
mod tests;

type P = [f64; 2];
pub type Loops = Vec<Vec<P>>;

// Keep each fixed design's printable outline and original CAD features together.
pub(crate) struct CommunityVane {
    pub name: &'static str,
    pub colour: &'static str,
    outline: &'static str,
    pub features: &'static str,
}

pub(crate) fn community(id: &str) -> Option<CommunityVane> {
    Some(match id {
        "smiley" => CommunityVane {
            name: "Acid Smiley",
            colour: "gold",
            outline: include_str!("vanes/smiley.json"),
            features: include_str!("vane_native/smiley.json"),
        },
        "shamrock" => CommunityVane {
            name: "Shamrock",
            colour: "green",
            outline: include_str!("vanes/shamrock.json"),
            features: include_str!("vane_native/shamrock.json"),
        },
        "fart" => CommunityVane {
            name: "Fart Tail",
            colour: "gold",
            outline: include_str!("vanes/fart.json"),
            features: include_str!("vane_native/fart.json"),
        },
        _ => return None,
    })
}

fn slot(z: f64) -> Vec<P> {
    let [dy, dz] = TAIL_KEY_HALF_SIZE;
    vec![
        [46.0 - dy, z - dz],
        [46.0 - dy, z + dz],
        [46.0 + dy, z + dz],
        [46.0 + dy, z - dz],
    ]
}

// Cubic outline segments share their endpoints, including where the neck
// leaves the 31 mm high tongue and returns to it.
fn curve(path: &mut Vec<P>, a: P, b: P, end: P, steps: usize) {
    let start = path[path.len() - 1];
    for i in 1..=steps {
        let t = i as f64 / steps as f64;
        let s = 1.0 - t;
        path.push(std::array::from_fn(|j| {
            s * s * s * start[j]
                + 3.0 * s * s * t * a[j]
                + 3.0 * s * t * t * b[j]
                + t * t * t * end[j]
        }));
    }
}

fn round(p: &mut Vec<P>) {
    // Sweep from the lower tangent to the leftmost point of a 120 mm disc.
    let point = |angle: f64| {
        let (s, c) = angle.to_radians().sin_cos();
        [141.0 + 60.0 * c, 60.0 * s]
    };
    curve(p, [81., -54.], [97., -46.7], point(-112.5), 18);
    p.extend((1..=78).map(|i| point(-112.5 + 3.75 * i as f64)));
    curve(p, [81., -15.], [70., -23.], [56., -23.], 16);
}

fn shield(p: &mut Vec<P>) {
    curve(p, [88., -54.], [105., -43.], [136., -59.], 20);
    curve(p, [139., -60.5], [141., -60.5], [144., -59.], 6);
    curve(p, [175., -43.], [202., -20.], [202., 15.], 30);
    p.push([202., 43.]);
    curve(p, [202., 47.], [200., 49.], [196., 49.], 8);
    curve(p, [169., 49.], [159., 52.], [144., 59.], 16);
    curve(p, [141., 60.5], [139., 60.5], [136., 59.], 6);
    curve(p, [121., 52.], [111., 49.], [84., 49.], 16);
    curve(p, [80., 49.], [78., 47.], [78., 43.], 8);
    p.push([78., -2.]);
    curve(p, [78., -16.], [70., -23.], [56., -23.], 16);
}

fn pennant(p: &mut Vec<P>) {
    // Flared swallowtail with a round-ended notch and softened tips.
    curve(p, [101., -54.], [153., -44.], [196., -52.], 22);
    curve(p, [202., -53.1], [205., -49.], [202., -43.], 10);
    p.push([183., -5.]);
    curve(p, [181., -1.], [181., 1.], [183., 5.], 8);
    p.push([202., 43.]);
    curve(p, [205., 49.], [202., 53.1], [196., 52.], 10);
    curve(p, [155., 44.4], [124., 64.], [87., 55.], 24);
    curve(p, [80., 53.3], [76., 49.], [76., 42.], 10);
    p.push([76., -3.]);
    curve(p, [76., -15.], [68., -23.], [56., -23.], 16);
}

/// Return the CCW perimeter and CW cutouts of a named vane. Lettering is
/// available on round, shield and pennant blanks. Community art stays fixed.
pub fn profile(id: &str, text: &str) -> Result<Loops, String> {
    if let Some(vane) = community(id) {
        return serde_json::from_str(vane.outline)
            .map_err(|e| format!("Invalid {id} outline. {e}"));
    }
    let mut outline = vec![[40.35, -54.0], [56.0, -54.0]];
    let centre = match id {
        "round" => {
            round(&mut outline);
            [141.0, 0.0]
        }
        "shield" => {
            shield(&mut outline);
            [140.0, 4.0]
        }
        "pennant" => {
            pennant(&mut outline);
            [130.0, 0.0]
        }
        _ => return Err("Unknown vane shape.".into()),
    };
    outline.push([40.35, -23.0]);
    let mut loops = vec![outline];
    loops.extend(TAIL_KEY_CENTRES.map(slot));
    stencil::cut(&mut loops, centre, text)?;
    Ok(loops)
}

fn twice_area(ring: &[P]) -> f64 {
    ring.iter()
        .zip(ring.iter().cycle().skip(1))
        .map(|(a, b)| a[0] * b[1] - a[1] * b[0])
        .sum()
}

/// Extrude a profile along X, with a planar bed face and open slots.
/// The mount module uses internal coordinates (X, Z, -Y).
pub fn mesh(loops: &Loops) -> Result<Mesh, String> {
    if loops.is_empty() || loops.iter().any(|r| r.len() < 3) {
        return Err("Missing vane outline.".into());
    }
    let count = loops.iter().map(Vec::len).sum::<usize>();
    let mut points = Vec::with_capacity(count);
    let mut holes = Vec::new();
    let mut expected = 0.0;
    for (i, ring) in loops.iter().enumerate() {
        let area = twice_area(ring);
        if !area.is_finite() || area.abs() < 1e-8 {
            return Err("Invalid vane outline.".into());
        }
        if i == 0 {
            expected = area.abs();
        } else {
            expected -= area.abs();
            holes.push(points.len());
        }
        // Keep material to the left of every perimeter segment.
        if (area > 0.0) == (i == 0) {
            points.extend_from_slice(ring);
        } else {
            points.extend(ring.iter().rev().copied());
        }
    }

    let faces = triangulate(&points, &holes, expected)?;
    let mut result = Mesh {
        vertices: Vec::with_capacity(2 * count),
        triangles: Vec::with_capacity(2 * (count + faces.len() / 3)),
    };
    for x in [-1.4, 1.4] {
        result
            .vertices
            .extend(points.iter().map(|&[y, z]| [x, z, -y]));
    }
    let n = count as u32;
    for face in faces.as_chunks::<3>().0 {
        let [a, b, c] = face.map(|i| i as u32);
        result.triangles.extend([[a, c, b], [a + n, b + n, c + n]]);
    }
    let mut first = 0;
    for ring in loops {
        let end = first + ring.len() as u32;
        for a in first..end {
            let b = if a + 1 == end { first } else { a + 1 };
            result.triangles.extend([[a, b, b + n], [a, b + n, a + n]]);
        }
        first = end;
    }
    Ok(result)
}

/// The raised surface is part of the one keyed solid. Retriangulate the front
/// around each footprint, sharing its boundary vertices with the new walls.
/// The bed face, mounting tab, apertures and outside walls stay unchanged.
pub(crate) fn embossed(loops: &Loops, paths: &Loops) -> Result<Mesh, String> {
    let mut m = mesh(loops)?;
    if paths.is_empty() {
        return Ok(m);
    }
    let n = m.vertices.len() / 2;
    m.triangles.retain(|t| t.iter().any(|&v| (v as usize) < n));
    let mut face: Vec<_> = m.vertices[n..].iter().map(|&[_, z, y]| [-y, z]).collect();
    let mut holes = Vec::new();
    let mut area = twice_area(&loops[0]).abs();
    let mut start = loops[0].len();
    for hole in &loops[1..] {
        holes.push(start);
        start += hole.len();
        area -= twice_area(hole).abs();
    }
    for rib in paths {
        if rib.len() < 3 || twice_area(rib) <= 1e-8 {
            return Err(
                "The vein profile needs more room. Turn Leaf veins off or simplify the outline."
                    .into(),
            );
        }
        holes.push(face.len());
        area -= twice_area(rib);
        face.extend_from_slice(rib);
    }
    let cap = triangulate(&face, &holes, area)?;
    m.vertices
        .extend(face[n..].iter().map(|&[y, z]| [1.4, z, -y]));
    for tri in cap.as_chunks::<3>().0 {
        m.triangles.push(tri.map(|i| (n + i) as u32));
    }
    let mut base = (2 * n) as u32;
    for rib in paths {
        let top = m.vertices.len() as u32;
        m.vertices.extend(rib.iter().map(|&[y, z]| [2.0, z, -y]));
        let count = rib.len() as u32;
        for i in 0..count {
            let j = (i + 1) % count;
            m.triangles
                .extend([[base + i, base + j, top + j], [base + i, top + j, top + i]]);
        }
        for tri in triangulate(rib, &[], twice_area(rib))?.as_chunks::<3>().0 {
            m.triangles.push(tri.map(|i| top + i as u32));
        }
        base += count;
    }
    Ok(m)
}

pub(crate) fn triangulate(
    points: &[P],
    holes: &[usize],
    expected: f64,
) -> Result<Vec<usize>, String> {
    // Aligned stencil corners can put an earcut seam exactly on a boundary.
    // Choose seams on a 0.0001 mm grid to keep collinear stroke edges
    // exactly aligned. Change the sweep direction if a seam drops a vertex.
    // All triangle areas and surface vertices use the original coordinates.
    'sweep: for (a, b) in [(8., -5.), (1., 0.), (7., 4.), (3., -10.)] {
        let coords: Vec<_> = points
            .iter()
            .flat_map(|p| {
                let [y, z] = p.map(|x| (x * 10_000.0).round());
                [a * y - b * z, a * z + b * y]
            })
            .collect();
        let Ok(indices) = earcutr::earcut(&coords, holes, 2) else {
            continue;
        };
        // A polygon with n vertices and h holes needs n + 2h - 2 triangles
        // when all wall edges are retained in its end cap.
        if indices.len() != 3 * (points.len() + 2 * holes.len() - 2) {
            continue;
        }
        let mut total = 0.0;
        for face in indices.as_chunks::<3>().0 {
            let [a, b, c] = face.map(|i| points[i]);
            let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            if area <= 1e-8 {
                continue 'sweep;
            }
            total += area;
        }
        if (total - expected).abs() < 1e-6 {
            return Ok(indices);
        }
    }
    Err("The vane outline or its cutouts could not be triangulated.".into())
}
