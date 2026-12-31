//! Validate a replacement vane in assembly XYZ before making any plate files.
//! Keep the input triangles for printing. Recover YZ rings for the preview
//! and editable sketch, including cutouts and the two standard key slots.
use crate::mount::{TAIL_KEY_CENTRES, TAIL_KEY_HALF_SIZE};
use crate::{vanes::Loops, Mesh, Part};
use std::collections::BTreeMap;

type P = [f64; 2];
const HALF: f64 = 1.4;
const TAB: [P; 4] = [[40.35, -54.], [56., -54.], [56., -23.], [40.35, -23.]];
// model.mesh may round to five decimals. Never round the printable mesh.
pub(crate) const EPS: f64 = 0.00002;
const FLAT: &str =
    "Use a flat YZ sketch extruded straight along X. Keep raised artwork in separate bodies.";
const SHELL: &str = "Make each piece one closed solid with consistent triangle winding.";
const PROFILE: &str =
    "Remove crossing, touching or doubled-back edges from the outline and cutouts.";
const TONGUE: &str = "Keep the original WindCraft tongue from Y 40.35 to 56 mm, Z -54 to -23 mm.";
const CORE: &str =
    "Include exactly one 2.8 mm WindCraft vane centred on X = 0, in its assembled position.";
const SLOTS: &str = "Restore the two 2.9 × 4.9 mm through slots at Y 46 mm, Z -47 and -30 mm.";

pub(crate) fn near(a: P, b: P) -> bool {
    (a[0] - b[0]).abs() <= EPS && (a[1] - b[1]).abs() <= EPS
}

fn turn(a: P, b: P, c: P) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

fn edges(r: &[P]) -> impl Iterator<Item = (P, P)> + '_ {
    r.iter().copied().zip(r.iter().copied().cycle().skip(1))
}

pub(crate) fn twice_area(r: &[P]) -> f64 {
    edges(r).map(|(a, b)| turn(r[0], a, b)).sum()
}

fn contains(r: &[P], p: P) -> bool {
    edges(r).fold(false, |inside, (a, b)| {
        inside ^ ((a[1] > p[1]) != (b[1] > p[1]) && (turn(a, b, p) > 0.) == (b[1] > a[1]))
    })
}

fn material(rings: &Loops, p: P) -> bool {
    contains(&rings[0], p) && !rings[1..].iter().any(|r| contains(r, p))
}

// A directed triangle edge maps to its third vertex. Around each vertex
// that map must form one complete fan, even if every edge appears twice.
type Links = BTreeMap<(usize, usize), usize>;

pub(crate) fn topology(m: &Mesh) -> Result<Links, &'static str> {
    let n = m.vertices.len();
    let mut links = Links::new();
    let mut fan = vec![(0, 0usize); n];
    for tri in &m.triangles {
        let [a, b, c] = tri.map(|i| i as usize);
        if a >= n || b >= n || c >= n || a == b || b == c || c == a {
            return Err(SHELL);
        }
        for (u, v, w) in [(a, b, c), (b, c, a), (c, a, b)] {
            if links.insert((u, v), w).is_some() {
                return Err(SHELL);
            }
            fan[u].0 = v;
            fan[u].1 += 1;
        }
    }
    for (u, &(first, count)) in fan.iter().enumerate() {
        let mut v = first;
        if count < 3 {
            return Err(SHELL);
        }
        for i in 1..=count {
            v = *links.get(&(u, v)).ok_or(SHELL)?;
            if (v == first) != (i == count) {
                return Err(SHELL);
            }
        }
    }
    // A disconnected closed shell can still pass every local fan check.
    let mut stack = vec![0];
    let mut seen = vec![false; n];
    while let Some(u) = stack.pop() {
        if !seen[u] {
            seen[u] = true;
            let (mut v, count) = fan[u];
            for _ in 0..count {
                stack.push(v);
                v = links[&(u, v)];
            }
        }
    }
    if seen.contains(&false) {
        return Err(SHELL);
    }
    Ok(links)
}

// Both caps must face outwards (or both inwards for a wholly reversed
// shell). Interior cap tessellation can differ. The two triangles spanning
// each rim segment must form a full-height rectangular wall.
pub(crate) fn prism(m: &Mesh, lo: f64, hi: f64) -> Result<(Loops, bool), &'static str> {
    let side = |i: usize| m.vertices[i][0] > (lo + hi) / 2.;
    let yz = |i: usize| [m.vertices[i][1], m.vertices[i][2]];
    if hi - lo <= 2. * EPS
        || m.vertices
            .iter()
            .any(|p| p[0] > lo + EPS && p[0] < hi - EPS)
    {
        return Err(FLAT);
    }
    let links = topology(m)?;
    let mut rim = BTreeMap::new();
    let mut reverse = None;
    for tri in &m.triangles {
        let [mut a, mut b, mut c] = tri.map(|i| i as usize);
        if side(a) == side(b) && side(a) == side(c) {
            let area = turn(yz(a), yz(b), yz(c));
            let inward = (area > 0.) != side(a);
            if area.abs() < 1e-10 || reverse.replace(inward).is_some_and(|s| s != inward) {
                return Err(SHELL);
            }
            continue;
        }
        if side(a) != side(b) {
            (a, b, c) = if side(b) == side(c) {
                (b, c, a)
            } else {
                (c, a, b)
            };
        }
        if side(links[&(b, a)]) != side(a) || near(yz(a), yz(b)) {
            return Err(FLAT);
        }
        let (other, expected) = if near(yz(a), yz(c)) {
            (links[&(c, b)], b)
        } else if near(yz(b), yz(c)) {
            (links[&(a, c)], a)
        } else {
            return Err(FLAT);
        };
        if side(other) != side(c) || !near(yz(other), yz(expected)) {
            return Err(FLAT);
        }
        // Reverse the wall edge to follow the positive-X cap.
        if side(a) && rim.insert(b, a).is_some() {
            return Err(PROFILE);
        }
    }
    let reverse = reverse.ok_or(FLAT)?;
    let mut rings = Loops::new();
    while let Some(&first) = rim.keys().next() {
        let mut r = Vec::new();
        let mut i = first;
        loop {
            r.push(yz(i));
            i = rim.remove(&i).ok_or(PROFILE)?;
            if i == first {
                break;
            }
        }
        if reverse {
            r.reverse();
        }
        rings.push(clean(r)?);
    }
    let outer = rings
        .iter()
        .position(|r| twice_area(r) > 0.)
        .ok_or(PROFILE)?;
    rings.swap(0, outer);
    if rings[1..].iter().any(|r| twice_area(r) > 0.) {
        return Err(SHELL);
    }
    Ok((rings, reverse))
}

pub(crate) fn clean(r: Vec<P>) -> Result<Vec<P>, &'static str> {
    let mut out = Vec::new();
    for i in 0..r.len() {
        let [a, b, c] = [i, i + 1, i + 2].map(|j| r[j % r.len()]);
        if turn(a, b, c).abs() <= 1e-10 {
            if (b[0] - a[0]) * (c[0] - b[0]) + (b[1] - a[1]) * (c[1] - b[1]) <= 0. {
                return Err(PROFILE);
            }
        } else {
            out.push(b);
        }
    }
    if out.len() < 3 || twice_area(&out).abs() < 1e-8 {
        return Err(PROFILE);
    }
    Ok(out)
}

// Sweep projected boundary segments, including holes. Opposite decorations
// may share the same footprint. Otherwise only adjacent edges may touch.
fn check_edges(shapes: &[Loops], sides: &[i8]) -> Result<(), &'static str> {
    let mut segments = Vec::new();
    for (part, rings) in shapes.iter().enumerate() {
        for (ring, r) in rings.iter().enumerate() {
            for (i, (a, b)) in edges(r).enumerate() {
                let (a, b) = if a[0] <= b[0] { (a, b) } else { (b, a) };
                segments.push((part, ring, i, a, b));
            }
        }
    }
    segments.sort_unstable_by(|a, b| a.3[0].total_cmp(&b.3[0]));
    let mut budget = 4_000_000;
    for (k, &(p, r, i, a, b)) in segments.iter().enumerate() {
        for &(q, s, j, c, d) in &segments[k + 1..] {
            if c[0] > b[0] + EPS {
                break;
            }
            // Bound even adversarial profiles with thousands of parallel edges.
            budget -= 1;
            if budget == 0 {
                return Err("Simplify the vane outline and its cutouts, then try again.");
            }
            if sides[p] * sides[q] < 0
                || a[1].max(b[1]) + EPS < c[1].min(d[1])
                || c[1].max(d[1]) + EPS < a[1].min(b[1])
            {
                continue;
            }
            if p == q && r == s {
                let n = shapes[p][r].len();
                if i.abs_diff(j) == 1 || i.abs_diff(j) == n - 1 {
                    continue;
                }
            }
            let separated = |u: P, v: P, x: P, y: P| {
                let t = EPS * ((v[0] - u[0]).abs() + (v[1] - u[1]).abs());
                let (x, y) = (turn(u, v, x), turn(u, v, y));
                x.min(y) > t || x.max(y) < -t
            };
            if !separated(a, b, c, d) && !separated(c, d, a, b) {
                return Err(if p == q {
                    PROFILE
                } else {
                    "Leave space between artwork edges, cutouts and the vane perimeter."
                });
            }
        }
    }
    Ok(())
}

// The sketch writer expects the four tongue corners in order. A mesh may
// omit either Y=56 vertex if the adjoining section continues in a straight line.
fn mount(rings: &mut Loops) -> Result<(), &'static str> {
    let rim = &mut rings[0];
    let start = rim.iter().position(|&p| near(p, TAB[0])).ok_or(TONGUE)?;
    rim.rotate_left(start);
    let n = rim.len();
    if n < 4
        || !near(rim[n - 1], TAB[3])
        || (rim[1][1] - TAB[1][1]).abs() > EPS
        || (rim[n - 2][1] - TAB[2][1]).abs() > EPS
        || rim[1..n - 1].iter().any(|p| p[0] < 56. - EPS)
        || !rim.iter().any(|p| p[0] > 56. + EPS)
    {
        return Err(TONGUE);
    }
    rim[0] = TAB[0];
    rim[n - 1] = TAB[3];
    if near(rim[n - 2], TAB[2]) {
        rim[n - 2] = TAB[2];
    } else {
        rim.insert(n - 1, TAB[2]);
    }
    if near(rim[1], TAB[1]) {
        rim[1] = TAB[1];
    } else {
        rim.insert(1, TAB[1]);
    }
    let [dy, dz] = TAIL_KEY_HALF_SIZE;
    for (k, z) in TAIL_KEY_CENTRES.into_iter().enumerate() {
        let target = [
            [46. - dy, z - dz],
            [46. - dy, z + dz],
            [46. + dy, z + dz],
            [46. + dy, z - dz],
        ];
        let i = rings
            .iter()
            .enumerate()
            .skip(k + 1)
            .find(|(_, r)| r.len() == 4 && r.iter().any(|&p| near(p, target[0])))
            .map(|(i, _)| i)
            .ok_or(SLOTS)?;
        let slot = &mut rings[i];
        let first = slot.iter().position(|&p| near(p, target[0])).ok_or(SLOTS)?;
        slot.rotate_left(first);
        if !slot.iter().zip(target).all(|(&a, b)| near(a, b)) {
            return Err(SLOTS);
        }
        slot.copy_from_slice(&target);
        rings.swap(i, k + 1);
    }
    if rings[3..].iter().flatten().any(|p| p[0] <= 56. + EPS) {
        return Err(TONGUE);
    }
    Ok(())
}

/// Check both the generated and re-opened footprints against the actual
/// base and every separate detail on its front, including contained holes.
pub(crate) fn check_relief(core: &Loops, details: &[Loops], veins: &Loops) -> Result<(), String> {
    let msg = "Keep the veins inside the vane and clear of decorations, holes and the tab. Turn Leaf veins off to export a flat copy.";
    if veins.is_empty()
        || veins
            .iter()
            .any(|r| r.len() < 3 || r.iter().any(|p| p[0] < 56.0 - EPS))
    {
        return Err(msg.into());
    }
    let mut surface = vec![core.clone()];
    surface.extend_from_slice(details);
    for rib in veins {
        let island = vec![rib.clone()];
        if !material(core, rib[0])
            || core[1..].iter().any(|hole| material(&island, hole[0]))
            || surface[1..]
                .iter()
                .any(|r| material(r, rib[0]) || material(&island, r[0][0]))
        {
            return Err(msg.into());
        }
        surface.push(island);
    }
    check_edges(&surface, &vec![1; surface.len()]).map_err(|_| msg.to_string())
}

pub(crate) fn validate(parts: &mut [Part]) -> Result<Vec<Loops>, String> {
    if parts.is_empty() || parts.len() > 5 {
        return Err("Select one keyed vane and up to four flat decorations.".into());
    }
    let mut shapes = Vec::new();
    let mut sides = Vec::new();
    let mut reverse = Vec::new();
    let mut core = None;
    for (i, part) in parts.iter().enumerate() {
        // Live export intentionally supplies unnamed pieces. Refer to the
        // input order without including private CAD names in diagnostics.
        let piece = i + 1;
        let m = &part.mesh;
        if m.vertices.len() > 8192 || m.triangles.len() > 16384 {
            return Err(format!(
                "Simplify piece {piece} to fit the SolidCraft mesh limit."
            ));
        }
        if part.hardware
            || m.vertices.len() < 6
            || m.triangles.len() < 8
            || m.vertices
                .iter()
                .flatten()
                .any(|x| !x.is_finite() || x.abs() > 10_000.)
        {
            return Err(format!(
                "Make piece {piece} a solid vane or decoration in millimetres."
            ));
        }
        let (lo, hi) = m.bbox();
        let side = if (lo[0] + HALF).abs() <= EPS && (hi[0] - HALF).abs() <= EPS {
            if core.replace(i).is_some() {
                return Err("Two vanes are visible. Hide the original WindCraft tail and keep your replacement visible.".into());
            }
            0
        } else if (lo[0] - HALF).abs() <= EPS {
            1
        } else if (hi[0] + HALF).abs() <= EPS {
            -1
        } else {
            return Err(format!(
                "Piece {piece} must be the 2.8 mm vane or sit flush on X = ±1.4 mm."
            ));
        };
        if side != 0 && hi[0] - lo[0] < 0.2 - EPS {
            return Err(format!(
                "Detail {piece} is thinner than one 0.20 mm print layer. Increase its thickness."
            ));
        }
        let (mut rings, flip) =
            prism(m, lo[0], hi[0]).map_err(|e| format!("Check piece {piece}. {e}"))?;
        if side == 0 {
            mount(&mut rings)?;
        } else if lo[1] < 56. - EPS {
            return Err(format!(
                "Move piece {piece} past Y 56 mm to clear the tongue and yoke."
            ));
        }
        sides.push(side);
        reverse.push(flip);
        shapes.push(rings);
    }
    let core = core.ok_or(CORE)?;
    check_edges(&shapes, &sides)?;
    for (i, rings) in shapes.iter().enumerate() {
        if i == core {
            continue;
        }
        // With no boundary crossings, test a point on the decoration rim.
        // Check separately for a vane hole entirely covered by the detail.
        if !material(&shapes[core], rings[0][0])
            || shapes[core][1..]
                .iter()
                .any(|hole| material(rings, hole[0]))
        {
            return Err(format!(
                "Place all of piece {} over solid material on the vane.",
                i + 1
            ));
        }
        for j in 0..i {
            if sides[j] == sides[i]
                && (material(rings, shapes[j][0][0]) || material(&shapes[j], rings[0][0]))
            {
                return Err(format!(
                    "Separate pieces {} and {} on this side of the vane.",
                    j + 1,
                    i + 1
                ));
            }
        }
    }
    // Only commit when the entire set passed. Preserve assembly coordinates
    // and the relative order of decorations.
    for ((part, flip), side) in parts.iter_mut().zip(reverse).zip(sides) {
        if flip {
            for tri in &mut part.mesh.triangles {
                tri.swap(1, 2);
            }
        }
        part.print = [if side < 0 { -1. } else { 1. }, 0., 0.];
    }
    parts[..=core].rotate_right(1);
    shapes[..=core].rotate_right(1);
    Ok(shapes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vanes;

    fn piece(rings: Loops, low: f64, high: f64) -> Part {
        let mut mesh = vanes::mesh(&rings).unwrap();
        for p in &mut mesh.vertices {
            let [x, z, neg_y] = *p;
            *p = [if x < 0. { low } else { high }, -neg_y, z];
        }
        Part {
            name: "Test piece".into(),
            color: "#123456".into(),
            hardware: false,
            print: [0.; 3],
            mesh,
        }
    }

    fn circle_blank() -> Loops {
        vanes::profile("round", "").unwrap()
    }

    fn core() -> Part {
        piece(circle_blank(), -HALF, HALF)
    }

    fn square(radius: f64) -> Vec<P> {
        vec![
            [141. - radius, -radius],
            [141. + radius, -radius],
            [141. + radius, radius],
            [141. - radius, radius],
        ]
    }

    fn relief(radius: f64) -> Part {
        piece(vec![square(radius)], HALF, 2.)
    }

    #[test]
    fn stock_profiles_keep_native_mount_and_through_cuts() {
        for id in ["round", "pennant", "shield", "smiley", "shamrock", "fart"] {
            let r = vanes::profile(id, "A8").unwrap();
            let mut parts = [piece(r.clone(), -HALF, HALF)];
            let shape = validate(&mut parts).unwrap().remove(0);
            assert_eq!(shape.len(), r.len());
            assert!(shape[0].starts_with(&TAB[..2]) && shape[0].ends_with(&TAB[2..]));
            assert_eq!(shape[1..3], r[1..3]);
            assert!(shape.iter().all(|h| h.first() != h.last()));
            assert!((parts[0].mesh.volume() - vanes::mesh(&shape).unwrap().volume()).abs() < 1e-5);
        }
    }

    #[test]
    fn straight_rim_restores_tongue_corners_and_slot_order() {
        let mut r = circle_blank();
        r[0] = vec![TAB[0], [115., -54.], [115., -23.], TAB[3]];
        r.swap(1, 2);
        let mut parts = [piece(r, -HALF, HALF)];
        let boundaries = validate(&mut parts).unwrap();
        assert_eq!(
            boundaries[0][0],
            vec![TAB[0], TAB[1], [115., -54.], [115., -23.], TAB[2], TAB[3]]
        );
        assert_eq!(boundaries[0][1..3], circle_blank()[1..3]);
    }

    #[test]
    fn preserves_assembly_points_and_corrects_global_winding() {
        let mut front = piece(vec![square(20.), square(10.)], HALF, 2.);
        let back = piece(vec![square(20.), square(10.)], -2., -HALF);
        for t in &mut front.mesh.triangles {
            t.swap(0, 1);
        }
        let xyz = front.mesh.vertices.clone();
        let back_centre = piece(vec![square(5.)], -2., -HALF);
        let mut parts = [front, back, core(), relief(5.), back_centre];
        let shapes = validate(&mut parts).unwrap();
        assert_eq!(parts[1].mesh.vertices, xyz);
        assert!(parts.iter().all(|p| p.mesh.volume() > 0.));
        assert_eq!(
            shapes.iter().map(Vec::len).collect::<Vec<_>>(),
            [3, 2, 2, 1, 1]
        );
        assert_eq!(parts.map(|p| p.print[0]), [1., 1., -1., 1., -1.]);
    }

    #[test]
    fn rejects_changed_slots_tongue_and_extra_cuts_under_yoke() {
        let mut moved = circle_blank();
        moved[1][2][0] -= 0.05;
        let mut short = circle_blank();
        short[0][0][0] += 0.25;
        let mut cut = circle_blank();
        cut.push(vec![[50., -36.], [54., -36.], [54., -39.], [50., -39.]]);
        let mut filled = circle_blank();
        filled.remove(1);
        for shape in [moved, short, cut, filled] {
            assert!(validate(&mut [piece(shape, -HALF, HALF)]).is_err());
        }
        let on_yoke = piece(
            vec![vec![[48., -40.], [51., -40.], [51., -37.], [48., -37.]]],
            HALF,
            2.,
        );
        assert!(validate(&mut [core(), on_yoke]).is_err());
    }

    #[test]
    fn rejects_overhangs_enclosed_holes_and_same_side_overlaps() {
        let mut holed = circle_blank();
        holed.push(square(5.));
        assert!(validate(&mut [piece(holed, -HALF, HALF), relief(15.)]).is_err());
        assert!(validate(&mut [core(), relief(15.), relief(5.)]).is_err());
        assert!(validate(&mut [core(), relief(10.), relief(10.)]).is_err());
        assert!(validate(&mut [core(), relief(50.)]).is_err());
        let mut outside = relief(2.);
        for p in &mut outside.mesh.vertices {
            p[1] += 90.;
        }
        assert!(validate(&mut [core(), outside]).is_err());
        assert!(validate(&mut [core(), piece(vec![square(10.)], HALF + 0.1, 2.)]).is_err());
        assert!(validate(&mut [core(), core()]).is_err());
        assert!(validate(&mut [relief(10.)]).is_err());
    }

    #[test]
    fn rejects_spikes_and_bow_ties() {
        let spike = vec![[0., 0.], [2., 0.], [1., 0.], [1., 1.]];
        let crossed = vec![[0., 0.], [2., 1.], [0., 1.], [1., 0.]];
        assert!(clean(spike).is_err());
        assert!(check_edges(&[vec![crossed]], &[0]).is_err());
    }

    #[test]
    fn rejects_invalid_mesh_without_mutating_the_inputs() {
        let mut open = core();
        open.mesh.triangles.pop();
        let mut broken = core();
        broken.mesh.triangles[0][0] = u32::MAX;
        let mut mixed = core();
        mixed.mesh.triangles[0].swap(1, 2);
        let mut bevel = core();
        bevel.mesh.vertices[0][0] += 0.5;
        let mut skew = core();
        skew.mesh.vertices[10][1] += 0.3;
        let mut nan = core();
        nan.mesh.vertices[0][1] = f64::NAN;
        let mut islands = relief(2.);
        let n = islands.mesh.vertices.len() as u32;
        let other = relief(2.).mesh;
        islands
            .mesh
            .vertices
            .extend(other.vertices.iter().map(|&[x, y, z]| [x, y + 20., z]));
        islands
            .mesh
            .triangles
            .extend(other.triangles.iter().map(|t| t.map(|i| i + n)));
        assert!(validate(&mut [islands.clone(), core()]).is_err());
        // A pair of solids joined at only one vertex still has two
        // triangles per edge, but the shared vertex has two separate fans.
        let last = islands.mesh.vertices.len() as u32 - 1;
        islands.mesh.vertices.pop();
        for t in &mut islands.mesh.triangles {
            for index in t.iter_mut() {
                if *index == last {
                    *index = n - 1;
                }
            }
        }
        assert!(topology(&islands.mesh).is_err());
        for bad in [open, broken, mixed, bevel, skew, nan] {
            let mut parts = [relief(5.), bad];
            assert!(validate(&mut parts).is_err());
            assert_eq!(parts[0].print, [0.; 3]);
            assert_eq!(parts[0].mesh.vertices, relief(5.).mesh.vertices);
        }
    }
}
