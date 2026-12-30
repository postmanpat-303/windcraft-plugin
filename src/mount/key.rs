//! The same rectangular cross slot fits every keeper. The split is at the
//! exit end only, leaving the central span of longer keys solid.
use super::skin::{map_mesh, Ring, Skin};
use crate::Mesh;
use std::f64::consts::PI;

pub(super) const HALF_WIDTH: f64 = 2.45;
pub(super) const HALF_DEPTH: f64 = 1.45;
pub(super) const SPINDLE: f64 = 5.8;
pub(super) const SLEEVE: f64 = 14.7;
pub(super) const STUD: f64 = 9.95;
pub(super) const SOCKET: f64 = 10.3;
pub(super) const YAW: f64 = -18.6;
pub(super) const FOOT: f64 = -130.0;
pub(super) const AXLE: f64 = -37.5;

pub(super) fn keeper(half: f64) -> Result<Mesh, String> {
    let b = half + 0.25;
    let end = (half - 0.25).min(10.0 - half);
    // The shallow insertion ramps spread load onto two cantilevers.
    // A round relief at the end of the split reduces the notch stress.
    let mut outline = vec![
        (b + 2.4, -2.8),
        (b + 1.6, -3.6),
        (b, -3.6),
        (b, -2.15),
        (-b, -2.15),
        (-b, -2.95),
        (-b - 0.65, -2.95),
        (-b - 2.7, -2.05),
        (-b - 2.7, -1.2),
        (-b, -0.85),
    ];
    let underside = outline.clone();
    for i in 0..=10 {
        let a = PI * (i as f64 / 10.0 - 0.5);
        outline.push((end + 0.85 * a.cos(), 0.85 * a.sin()));
    }
    outline.extend(underside.iter().rev().map(|(x, y)| (*x, -*y)));
    let face = |z| outline.iter().map(|&(x, y)| [x, y, z]).collect::<Ring>();
    let mut s = Skin::default();
    let a = face(-1.2);
    let b = face(1.2);
    s.face(&a);
    s.face(&b);
    s.band(&a, &b, true);
    s.finish()
}

/// Local Z is the mast axis. A positive local Y points downwind in use.
pub(super) fn upright(m: Mesh) -> Mesh {
    map_mesh(m, |[x, y, z]| [x, z, -22.0 - y])
}

// Each side arc runs exactly between the two slot edges. Adjacent profiles
// thus share vertices without approximating the slot by a rectangular cutout
// in the unwrapped cylinder. This also handles the two walls of a socket.
const SIDE: usize = 12;
const HALF: usize = SIDE + 24;
pub(super) fn barrel(r: f64, z: f64, flat: bool) -> Ring {
    barrel_with_flat(r, z, if flat { -3.6 } else { -r })
}

fn barrel_with_flat(r: f64, z: f64, bed: f64) -> Ring {
    let b = (HALF_WIDTH / r).asin();
    (0..2 * HALF)
        .map(|i| {
            let j = i % HALF;
            let a = if j < SIDE {
                -b + 2.0 * b * j as f64 / SIDE as f64
            } else {
                b + (PI - 2.0 * b) * (j - SIDE) as f64 / (HALF - SIDE) as f64
            } + if i < HALF { 0.0 } else { PI };
            let x = r * a.cos();
            [x.max(bed), r * a.sin(), z]
        })
        .collect()
}

/// Fill a straight shaft section pierced along X. In a sleeve the radial
/// walls stop at the bore, leaving room for the separate removable stud.
pub(super) fn slot(s: &mut Skin, r: f64, mid: f64, bore: Option<f64>) {
    let section = |rad| [mid - HALF_DEPTH, mid + HALF_DEPTH].map(|z| barrel(rad, z, false));
    slot_profiles(s, section(r), bore.map(section));
}

/// On a round barrel the curved perimeters over a flat slot can start
/// over empty space. Build the two walls together instead. Keep the 4.9
/// by 2.9 mm rectangular clearance below the pitched roof. A 1.1:1 rise
/// also allows for the radial growth at the ends of the passage.
/// The stop is the next profile station above the passage in print
/// orientation. The stake prints upside down, so its stop is below mid.
pub(super) fn pitched_slot(
    s: &mut Skin,
    radius: f64,
    mid: f64,
    stop: f64,
    bore: Option<(f64, f64)>,
) {
    let up = (stop - mid).signum();
    let top = usize::from(stop > mid);
    let mut section = |(r, end): (f64, f64)| {
        debug_assert!((end - mid) * up > HALF_DEPTH + 1.1 * HALF_WIDTH);
        let mut rim = [mid - HALF_DEPTH, mid + HALF_DEPTH].map(|z| barrel(r, z, false));
        for (i, p) in rim[top].iter_mut().enumerate() {
            if (1..SIDE).contains(&(i % HALF)) {
                p[2] += up * 1.1 * (HALF_WIDTH - p[1].abs());
            }
        }
        s.band(&barrel(r, end, false), &rim[top], true);
        rim
    };
    let outer = section((radius, stop));
    let inner = bore.map(section);
    slot_profiles(s, outer, inner);
}

fn slot_profiles(s: &mut Skin, outer: [Ring; 2], inner: Option<[Ring; 2]>) {
    for diam in std::iter::once(&outer).chain(inner.iter()) {
        for offset in [0, HALF] {
            for i in offset + SIDE..offset + HALF {
                let j = (i + 1) % (2 * HALF);
                s.quad(diam[0][i], diam[0][j], diam[1][j], diam[1][i]);
            }
        }
    }
    if let Some(inner) = inner {
        for i in [0, HALF] {
            for k in 0..2 {
                s.band(&outer[k][i..=i + SIDE], &inner[k][i..=i + SIDE], false);
            }
            for j in [i, i + SIDE] {
                s.quad(outer[0][j], outer[1][j], inner[1][j], inner[0][j]);
            }
        }
    } else {
        for rim in &outer {
            if rim[SIDE / 2][2] != rim[0][2] {
                for i in 0..SIDE {
                    let j = HALF + SIDE - i;
                    s.quad(rim[i], rim[i + 1], rim[j - 1], rim[j]);
                }
                continue;
            }
            let mut wall = rim[..=SIDE].to_vec();
            wall.extend_from_slice(&rim[HALF..=HALF + SIDE]);
            s.face(&wall);
        }
        for (i, j) in [(0, HALF + SIDE), (SIDE, HALF)] {
            s.quad(outer[0][i], outer[1][i], outer[1][j], outer[0][j]);
        }
    }
}

pub(super) fn profile(s: &mut Skin, section: &[(f64, f64)]) {
    for segment in section.windows(2) {
        let (r, z) = segment[0];
        let (rr, zz) = segment[1];
        s.band(&barrel(r, z, false), &barrel(rr, zz, false), true);
    }
}

/// Same taper and triangulation in the stake and socket. It supports the
/// mast without putting the weight on the removable key.
pub(super) const SEAT: [(f64, f64); 2] = [(13.45, -145.0), (12.45, -143.9)];

/// Shared plug on both the ground stake and clamp. Leave the shoulder face
/// open for the caller to close into its particular support.
pub(super) fn stud(s: &mut Skin, stake: bool, air: bool) -> Ring {
    let taper = stake && air;
    let shoulder = if stake { SEAT[0].0 } else { STUD };
    let rim = STUD - if taper { 0.5 } else { 0.6 };
    let end = barrel(rim, -104.0, false);
    s.cap(&end, [0.0, 0.0, -104.0]);
    profile(s, &[(rim, -104.0), (STUD, -104.6)]);
    if stake || !air {
        profile(s, &[(STUD, -104.6), (STUD, FOOT + HALF_DEPTH)]);
    }
    if air {
        let stop = if stake { -141.2 } else { -104.6 };
        pitched_slot(s, STUD, FOOT, stop, None);
    } else {
        slot(s, STUD, FOOT, None);
    }
    if taper {
        profile(s, &SEAT);
        profile(s, &[SEAT[1], (STUD, -141.2)]);
        return barrel(SEAT[0].0, SEAT[0].1, false);
    }
    profile(
        s,
        &[
            (STUD, FOOT - HALF_DEPTH),
            (STUD, -141.5),
            (shoulder, -145.0),
        ],
    );
    barrel(shoulder, -145.0, false)
}

/// Horizontal print with a 0.4 mm flat under the shank and a full, integral
/// drive bar. The key cut is behind the support, outside the bending span.
pub(super) fn axle(head: f64, air: bool) -> Result<Mesh, String> {
    make_axle(head, air, 4.)
}

/// Ø7.90 mm through the entire stack. Both bearings need to pass over
/// the slot. Keep its cross-section and the full-size key unchanged.
pub(super) fn bearing_axle(head: f64) -> Result<Mesh, String> {
    make_axle(head, true, 3.95)
}

fn make_axle(head: f64, air: bool, radius: f64) -> Result<Mesh, String> {
    let mut s = Skin::default();
    let bed = 0.4 - radius;
    let ring = |z| {
        let mut points = barrel_with_flat(radius, z, bed);
        if air {
            // Replace both bulging lower corners of the barrel with
            // chords rising one millimetre per millimetre. Keep the
            // original flat and full diameter under gravity.
            let edge = points
                .iter()
                .filter(|p| p[0] == bed)
                .map(|p| p[1].abs())
                .fold(0.0, f64::max);
            for [x, y, _] in &mut points {
                *x = x.max(bed + (y.abs() - edge).max(0.));
            }
        }
        points
    };
    // Keep the entire bed side of the lead-in flat along its length. A
    // radial chamfer at the end would leave the underside unsupported.
    let rear = if air {
        ring(-43.0)
            .into_iter()
            .map(|[x, y, z]| {
                let f = 1.0 - 0.025 * x.max(0.);
                [x * f, y * f, z]
            })
            .collect()
    } else {
        barrel(3.6, -43.0, true)
    };
    s.cap(&rear, [0.0, 0.0, -43.0]);
    s.band(&rear, &ring(-42.45), true);
    s.band(&ring(-42.45), &ring(AXLE - HALF_DEPTH), true);
    slot_profiles(
        &mut s,
        [AXLE - HALF_DEPTH, AXLE + HALF_DEPTH].map(ring),
        None,
    );
    let end = ring(head);
    s.band(&ring(AXLE + HALF_DEPTH), &end, true);
    let first = end
        .iter()
        .position(|p| p[0] == bed)
        .ok_or("Missing axle print flat")?;
    let last = end
        .iter()
        .rposition(|p| p[0] == bed)
        .ok_or("Missing axle print flat")?;
    let mut shape: Ring = [
        (bed, -6.2),
        (bed + 1.4, -7.6),
        (3.8, -7.6),
        (5.2, -6.2),
        (5.2, 6.2),
        (3.8, 7.6),
        (bed + 1.4, 7.6),
        (bed, 6.2),
    ]
    .into_iter()
    .map(|(x, y)| [x, y, head])
    .collect();
    let mut shoulder = shape.clone();
    shoulder.extend(end[..=first].iter().rev().copied());
    shoulder.extend(end[last..].iter().rev().copied());
    s.face(&shoulder);
    shape.extend_from_slice(&end[first..=last]);
    let face: Ring = shape.iter().map(|&[x, y, z]| [x, y, z + 4.0]).collect();
    s.band(&shape, &face, true);
    s.cap(&face, [0.0, 0.0, head + 4.0]);
    s.finish()
}
