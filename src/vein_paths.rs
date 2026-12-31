//! A raised leaf midrib with alternating, swept side veins. The drawing is
//! in assembly YZ, looking at the +X face. Each returned ring is solid.
use crate::vanes::Loops;
use std::f64::consts::PI;

type P = [f64; 2];
type Edge = (P, P);
const NO_ROOM: &str = "Leave room beyond the keyed tongue for a leaf vein, or turn Leaf veins off.";

fn add(p: P, d: P, t: f64) -> P {
    [p[0] + t * d[0], p[1] + t * d[1]]
}

fn sub(p: P, q: P) -> P {
    [p[0] - q[0], p[1] - q[1]]
}

fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

fn unit(d: P) -> P {
    let n = dot(d, d).sqrt();
    [d[0] / n, d[1] / n]
}

fn normal(d: P) -> P {
    [-d[1], d[0]]
}

fn edges(r: &[P]) -> impl Iterator<Item = Edge> + '_ {
    r.iter().copied().zip(r.iter().copied().cycle().skip(1))
}

fn distance2(p: P, a: P, b: P) -> f64 {
    let v = sub(b, a);
    let s = sub(p, a);
    let d = add(s, v, -(dot(s, v) / dot(v, v).max(1e-14)).clamp(0., 1.));
    dot(d, d)
}

// Test the entire span. Sampling only the endpoints would miss narrow
// lettering strokes between neighbouring stations.
fn clear((a, b): Edge, (c, d): Edge, gap: f64) -> bool {
    if (0..2)
        .any(|k| a[k].max(b[k]) + gap < c[k].min(d[k]) || c[k].max(d[k]) + gap < a[k].min(b[k]))
    {
        return true;
    }
    let straddles = |a, b, c, d| {
        let n = normal(sub(b, a));
        dot(n, sub(c, a)) * dot(n, sub(d, a)) < 0.
    };
    !(straddles(a, b, c, d) && straddles(c, d, a, b))
        && distance2(a, c, d)
            .min(distance2(b, c, d))
            .min(distance2(c, a, b))
            .min(distance2(d, a, b))
            > gap * gap
}

fn inside(r: &[P], [x, y]: P) -> bool {
    edges(r)
        .filter(|&([a, b], [c, d])| (b > y) != (d > y) && x < a + (c - a) * (y - b) / (d - b))
        .count()
        % 2
        == 1
}

#[derive(Clone, Copy)]
struct Step {
    cost: f64,
    parent: usize,
}

// Sweep along the fin in roughly 8 mm steps. A small vertical grid lets
// the rib flow above or below a cutout, penalising both bends and proximity
// to the rim. Only reachable stations compete for the next step.
fn midrib(rim: &[P], bounds: &[Edge], start: P) -> Option<Vec<P>> {
    let tip = rim.iter().map(|p| p[0]).fold(0., f64::max);
    let length = tip - start[0] - 6.;
    if !(13.0..=320.0).contains(&length) {
        return None;
    }
    let steps = ((length / 8.).round() as usize).clamp(2, 28);
    let pitch = length / steps as f64;
    let reach = (pitch * 0.6).round() as usize;
    let centre = steps * reach;
    let count = 2 * centre + 1;
    let point = |i: usize, k: usize| {
        [
            start[0] + i as f64 * pitch,
            start[1] + 2. * (k as f64 - centre as f64),
        ]
    };
    let empty = vec![
        Step {
            cost: f64::INFINITY,
            parent: centre
        };
        count
    ];
    let mut rows = vec![empty.clone()];
    rows[0][centre].cost = 0.;
    let mut best = centre;
    for i in 1..=steps {
        let x = point(i, 0)[0];
        let nearby: Vec<_> = bounds
            .iter()
            .copied()
            .filter(|(a, b)| a[0].min(b[0]) < x + 12. && a[0].max(b[0]) > x - pitch - 12.)
            .collect();
        let mut low = f64::INFINITY;
        let mut high = f64::NEG_INFINITY;
        for ([a, b], [c, d]) in edges(rim) {
            if (a > x) != (c > x) {
                let z = b + (d - b) * (x - a) / (c - a);
                low = low.min(z);
                high = high.max(z);
            }
        }
        let target = 0.45 * low + 0.55 * high;
        let previous = &rows[i - 1];
        let mut next = empty.clone();
        let mut cheapest = f64::INFINITY;
        let accessible = centre - i * reach..=centre + i * reach;
        for (k, dest) in accessible.clone().zip(&mut next[accessible]) {
            let p = point(i, k);
            if p[1] < low || p[1] > high {
                continue;
            }
            let space = nearby
                .iter()
                .fold(144_f64, |v, &(a, b)| v.min(distance2(p, a, b)))
                .sqrt();
            if space < 3.2 {
                continue;
            }
            let bias = (p[1] - target).powi(2) * 0.045 + (12. - space).powi(2) * 0.65;
            let neighbours = k.saturating_sub(reach)..=(k + reach).min(count - 1);
            for (j, from) in neighbours.clone().zip(&previous[neighbours]) {
                if !from.cost.is_finite() {
                    continue;
                }
                let slope = k as f64 - j as f64;
                let bend = slope - (j as f64 - from.parent as f64);
                let cost = from.cost + bias + 3. * slope * slope + 7. * bend * bend;
                if cost < dest.cost && nearby.iter().all(|&e| clear((point(i - 1, j), p), e, 3.1)) {
                    *dest = Step { cost, parent: j };
                }
            }
            if dest.cost < cheapest {
                best = k;
                cheapest = dest.cost;
            }
        }
        if !cheapest.is_finite() {
            break;
        }
        rows.push(next);
    }
    if rows.len() < 3 {
        return None;
    }
    let mut path = vec![[0.; 2]; rows.len()];
    for i in (0..rows.len()).rev() {
        path[i] = point(i, best);
        best = rows[i][best].parent;
    }
    // Smooth away the search grid, retaining the original obstacle clearance.
    for _ in 0..6 {
        let old = path.clone();
        for i in 1..old.len() - 1 {
            let p = [
                old[i][0],
                (old[i - 1][1] + 2. * old[i][1] + old[i + 1][1]) / 4.,
            ];
            if bounds
                .iter()
                .all(|&e| clear((path[i - 1], p), e, 3.) && clear((p, path[i + 1]), e, 3.))
            {
                path[i] = p;
            }
        }
    }
    Some(path)
}

// Semi-circular cap from the first side towards the tip and across.
fn cap(p: P, d: P, n: P, r: f64) -> [P; 3] {
    [0.25, 0.5, 0.75].map(|t| {
        let (s, c) = (t * PI).sin_cos();
        add(add(p, n, r * c), d, r * s)
    })
}

fn stem(path: &[P]) -> Vec<P> {
    let last = path.len() - 1;
    let dir = |i: usize| unit(sub(path[(i + 1).min(last)], path[i.saturating_sub(1)]));
    let radius = |i: usize| 1.22 - 0.52 * i as f64 / last as f64;
    let side = |i, sign| add(path[i], normal(dir(i)), sign * radius(i));
    let mut ring: Vec<_> = (0..=last).map(|i| side(i, -1.)).collect();
    let d = dir(last);
    ring.extend(cap(path[last], d, normal(d).map(|v| -v), radius(last)));
    ring.extend((0..=last).rev().map(|i| side(i, 1.)));
    let d = dir(0);
    ring.extend(cap(path[0], d.map(|v| -v), normal(d), radius(0)));
    ring
}

// Replace a short span of a stem edge with a tapering, round-ended fork.
// Both shoulders lie on that edge. There is no overlap or internal seam.
fn branch((a, b): Edge, side: f64, angle: f64, len: f64) -> Vec<P> {
    let u = unit(sub(b, a));
    let n = normal(u).map(|v| v * side);
    let p = add(a, sub(b, a), 0.5);
    let along = |theta: f64| add(u.map(|v| v * theta.cos()), n, theta.sin());
    let first = along(angle);
    let last = along(angle - 0.46);
    let delta = sub(last, first);
    let at = |t| add(add(p, first, len * t), delta, len * t * t / 2.);
    let cross = |t| normal(unit(add(first, delta, t))).map(|v| v * side);
    let flank = |sign: f64| {
        let shoulder = add(p, u, -sign * (0.90 / angle.sin() + 0.45));
        let mut points = vec![shoulder];
        for t in [0.10, 0.30, 0.53, 0.77, 1.] {
            points.push(add(at(t), cross(t), sign * (0.90 - 0.29 * t)));
        }
        points
    };
    let mut out = flank(1.);
    out.extend(cap(at(1.), last, cross(1.), 0.61));
    out.extend(flank(-1.).into_iter().rev());
    out
}

fn sprouts(ring: &mut Vec<P>, n: usize, side: f64, bounds: &[Edge]) {
    let count = (n / 3).clamp(1, 5);
    let mut sites: Vec<_> = (0..count)
        .map(|k| {
            let t = (k as f64 + if side > 0. { 0.64 } else { 0.41 }) / count as f64;
            let i = ((t * 0.84 * (n - 1) as f64) as usize).max(1);
            let edge = if side < 0. { i } else { n + 3 + n - 2 - i };
            (edge, t)
        })
        .collect();
    // Work backwards through the CCW contour so insertion never shifts
    // the index of the next attachment.
    sites.sort_unstable_by_key(|s| std::cmp::Reverse(s.0));
    for (index, t) in sites {
        let mut span = (ring[index], ring[index + 1]);
        if side > 0. {
            span = (span.1, span.0);
        }
        let angle = (67. - 16. * t + side * 3.).to_radians();
        let limit = (2.9 * (n - 1) as f64).min(44.) * (0.73 + 0.27 * (t * PI).sin());
        let mut len = limit;
        while len >= 7. {
            let mut sprout = branch(span, side, angle, len);
            let free = sprout.iter().all(|p| p[0] >= 58.)
                && sprout.windows(2).all(|w| {
                    let segment = (w[0], w[1]);
                    bounds.iter().all(|&e| clear(segment, e, 2.0))
                        && edges(ring)
                            .enumerate()
                            .all(|(j, e)| j == index || clear(segment, e, 0.8))
                });
            if free {
                if side > 0. {
                    sprout.reverse();
                }
                ring.splice(index + 1..index + 1, sprout);
                break;
            }
            len *= 0.81;
        }
    }
}

fn finish(ring: &[P]) -> Vec<P> {
    // At detours and long branch shoulders round the bend with a short
    // quadratic arc. Keep the already rounded tips intact.
    let mut rounded = Vec::new();
    for i in 0..ring.len() {
        let [a, b, c] = [i, i + 1, i + 2].map(|k| ring[k % ring.len()]);
        let u = sub(a, b);
        let v = sub(c, b);
        let len = dot(u, u).min(dot(v, v)).sqrt();
        if len > 2.4 && rounded.len() + ring.len() - i < 228 && dot(unit(u), unit(v)) > -0.95 {
            let r = (0.32 * len).min(2.);
            let left = add(b, unit(u), r);
            let right = add(b, unit(v), r);
            rounded.extend([left, add(add(b, unit(u), r / 4.), unit(v), r / 4.), right]);
        } else {
            rounded.push(b);
        }
    }
    // Drop straight stations after inserting all branch roots. Match the
    // triangulator's 0.0001 mm grid so narrow triangles cannot flip.
    for p in &mut rounded {
        *p = p.map(|x| (x * 10_000.).round() / 10_000.);
    }
    let mut out = Vec::new();
    for i in 0..rounded.len() {
        let [a, b, c] = [i, i + 1, i + 2].map(|k| rounded[k % rounded.len()]);
        if distance2(b, a, c) > 1e-6 {
            out.push(b);
        }
    }
    out
}

// Recheck after rounding, including nonadjacent edges of the same rib.
// In a very narrow neck a branch may bend back into the stem.
fn fits(ring: &[P], bounds: &[Edge]) -> bool {
    let area: f64 = edges(ring).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum();
    area > 0.
        && edges(ring).enumerate().all(|(i, e)| {
            e.0[0] > 56.
                && bounds.iter().all(|&b| clear(e, b, 1.3))
                && edges(ring)
                    .enumerate()
                    .skip(i + 2)
                    .all(|(j, o)| (i == 0 && j == ring.len() - 1) || clear(e, o, 0.2))
        })
}

pub(crate) fn paths(loops: &Loops, avoid: &[Loops]) -> Result<Loops, String> {
    let outer = loops.first().ok_or(NO_ROOM)?;
    let rings: Vec<_> = loops
        .iter()
        .chain(avoid.iter().filter_map(|s| s.first()))
        .collect();
    let bounds: Vec<_> = rings.iter().flat_map(|r| edges(r)).collect();
    let path = [61., 72.]
        .into_iter()
        .flat_map(|y| [-38.5, -32.5, -44.5].map(|z| [y, z]))
        .filter(|&p| {
            inside(outer, p)
                && !rings[1..].iter().any(|r| inside(r, p))
                && bounds.iter().all(|&(a, b)| distance2(p, a, b) > 10.24)
        })
        .find_map(|p| midrib(outer, &bounds, p))
        .ok_or(NO_ROOM)?;
    let mut ring = stem(&path);
    sprouts(&mut ring, path.len(), 1., &bounds);
    sprouts(&mut ring, path.len(), -1., &bounds);
    let out = finish(&ring);
    if fits(&out, &bounds) {
        return Ok(vec![out]);
    }
    let simple = finish(&stem(&path));
    if !fits(&simple, &bounds) {
        return Err(NO_ROOM.into());
    }
    Ok(vec![simple])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vanes;

    fn verify(profile: &Loops, avoid: &[Loops]) {
        let artwork = paths(profile, avoid).unwrap();
        assert_eq!(artwork.len(), 1);
        let ring = &artwork[0];
        assert!((12..230).contains(&ring.len()));
        assert!(ring.iter().all(|&p| p[0] > 56. && inside(&profile[0], p)));
        let obstacles = profile.iter().skip(1).chain(avoid.iter().map(|s| &s[0]));
        for hole in obstacles {
            assert!(!inside(ring, hole[0]) && !inside(hole, ring[0]));
        }
        for i in 0..ring.len() {
            let [a, b, c] = [i, i + 1, i + 2].map(|j| ring[j % ring.len()]);
            assert!(dot(sub(a, b), sub(a, b)) > 0.04);
            assert!(dot(normal(sub(b, a)), sub(c, b)).abs() > 1e-8);
        }
        let area = edges(ring)
            .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
            .sum::<f64>()
            / 2.;
        let base = vanes::mesh(profile).unwrap();
        let raised = vanes::embossed(profile, &artwork).unwrap();
        crate::live_shape::check_relief(profile, avoid, &artwork).unwrap();
        crate::live_shape::topology(&raised).unwrap();
        assert_eq!(&raised.vertices[..base.vertices.len()], &base.vertices);
        assert_eq!(raised.bbox().0[0], -1.4);
        assert_eq!(raised.bbox().1[0], 2.0);
        assert!(area > 0. && (raised.volume() - base.volume() - 0.6 * area).abs() < 1e-6);
    }

    #[test]
    fn one_connected_rib_clears_the_tongue_and_existing_cutouts() {
        for id in ["round", "shield", "pennant"] {
            for text in ["", "S", "AB", "AIR", "WIND", "8888", "X  X"] {
                verify(&vanes::profile(id, text).unwrap(), &[]);
            }
        }
        for id in ["smiley", "shamrock", "fart"] {
            verify(&vanes::profile(id, "").unwrap(), &[]);
        }
    }

    #[test]
    fn preserves_the_whole_badge_area_including_its_hole() {
        let profile = vanes::profile("round", "").unwrap();
        let badge = vec![
            vec![[110., -37.], [169., -37.], [169., 37.], [110., 37.]],
            vec![[117., -30.], [117., 30.], [162., 30.], [162., -30.]],
        ];
        verify(&profile, &[badge]);
        assert!(paths(&profile, std::slice::from_ref(&profile)).is_err());
    }
}
