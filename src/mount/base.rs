//! Interchangeable lower fixtures. Construct in local coordinates with
//! vertical Z, then rotate onto the assembled mast's positive Y axis.
use super::key::{
    barrel, pitched_slot, profile, slot, stud, upright, FOOT, HALF_DEPTH, SEAT, SLEEVE, SOCKET,
    SPINDLE, YAW,
};
use super::skin::{cross_bore, Ring, Skin};
use crate::Mesh;

/// Radius change from the original 20 mm pole and the extra length of
/// the mast below the rotating head. Never move the spindle or the yoke.
#[derive(Clone, Copy)]
pub(super) struct Socket {
    radius: f64,
    delta: f64,
    extension: f64,
}

impl Socket {
    pub fn new(diameter: f64) -> Self {
        Self {
            radius: diameter / 2.0,
            delta: (diameter - 20.0) / 2.0,
            // Lower larger sockets below the 120 mm maximum blade radius.
            // Fully extended, the top of the bore is at -131 mm.
            extension: ((diameter - 20.0) * 14.0).clamp(0.0, 28.0),
        }
    }

    pub fn sleeve(self) -> f64 {
        SLEEVE + self.delta
    }

    pub fn key_axis(self) -> f64 {
        FOOT - self.extension
    }
}

pub(super) fn mast(air: bool, socket: Socket) -> Result<Mesh, String> {
    let mut s = Skin::default();
    let d = socket.delta;
    let extra = socket.extension;
    let sleeve = socket.sleeve();
    let foot = socket.key_axis();
    let bore = SOCKET + d;
    let waist = 13.5 + d.min(0.);
    // Weight rides on a 3.2 mm central pad against the flat at the top
    // of the inspection window. The collar below has 0.8 mm running room.
    let taper = barrel(SPINDLE, -14.0, false);
    // Follow the same rays as the slotted shank, with a matching first seam.
    let tip: Ring = taper
        .iter()
        .map(|&[x, y, _]| [1.6 * x / SPINDLE, 1.6 * y / SPINDLE, -9.0])
        .collect();
    s.cap(&tip, [0.0, 0.0, -9.0]);
    s.band(&tip, &taper, true);
    if air {
        pitched_slot(&mut s, SPINDLE, YAW, -14., None);
    } else {
        profile(&mut s, &[(SPINDLE, -14.0), (SPINDLE, YAW + HALF_DEPTH)]);
        slot(&mut s, SPINDLE, YAW, None);
    }
    // Clear the blade envelope and support the journal if the pad wears.
    profile(
        &mut s,
        &[
            (SPINDLE, YAW - HALF_DEPTH),
            (SPINDLE, -57.5),
            (6.1, -57.8),
            (8.5, -57.8),
            (8.5, -58.6),
            (10.4, -60.5),
            (10.4, -66.0),
            (9.0, if air { -67.5 } else { -67.4 }),
            (9.0, -84.5),
            (waist, -89.0),
            (waist, if air { -94.4 } else { -94.5 }),
            (waist - 0.75, -95.25),
            (waist - 0.75, -96.5),
            (waist, -97.25),
            (waist, -124.0),
        ],
    );
    let shoulder = (sleeve, -125.2 - extra);
    if extra > 0.0 {
        // Start the flare below the rotor sweep. Use the first quarter
        // of the extra run to get a full wall at the top of the bore.
        // At zero extension the bend lies on the stock 1.2 mm chamfer.
        let bend = (
            13.5 + d + 0.3 * (1.0 - extra / 28.0),
            -124.0 - (1.2 + extra) * 0.25,
        );
        profile(&mut s, &[(waist, -124.0), bend, shoulder]);
    } else {
        profile(&mut s, &[(waist, -124.0), shoulder]);
    }
    if air {
        pitched_slot(
            &mut s,
            sleeve,
            foot,
            shoulder.1,
            Some((bore, -103.0 - extra)),
        );
    } else {
        profile(&mut s, &[(SLEEVE, -125.2), (SLEEVE, FOOT + HALF_DEPTH)]);
        slot(&mut s, SLEEVE, FOOT, Some(SOCKET));
    }
    profile(
        &mut s,
        &[
            (sleeve, foot - HALF_DEPTH),
            (sleeve, -141.5 - extra),
            (16.0 + d, -142.8 - extra),
            (16.0 + d, -145.0 - extra),
        ],
    );
    if air {
        profile(
            &mut s,
            &[
                (16.0 + d, -145.0 - extra),
                (SEAT[0].0 + d, SEAT[0].1 - extra),
                (SEAT[1].0 + d, SEAT[1].1 - extra),
                (bore, -141.2 - extra),
                (bore, foot - HALF_DEPTH),
            ],
        );
    } else {
        profile(
            &mut s,
            &[
                (16.0, -145.0),
                (13.8, -145.0),
                (SOCKET, -141.5),
                (SOCKET, FOOT - HALF_DEPTH),
            ],
        );
    }
    // Close the socket with a continuous cone, about 42 degrees from
    // vertical. Even a small horizontal ceiling invites trapped supports.
    if !air {
        profile(&mut s, &[(SOCKET, FOOT + HALF_DEPTH), (SOCKET, -103.0)]);
    }
    // The cone rises 11.5 mm at 20 mm OD and 18.1 mm at 32 mm OD.
    s.cap(
        &barrel(bore, -103.0 - extra, false),
        [0.0, 0.0, -91.5 - extra + 1.1 * d],
    );
    s.finish().map(upright)
}

/// Purchased pole reference. A round 6 mm drilled cross-hole follows the
/// actual intersection of the drill cylinder and the measured pole.
pub(super) fn pole(socket: Socket) -> Result<Mesh, String> {
    use std::f64::consts::PI;
    const STEPS: usize = 20;
    const HALF: usize = STEPS + 32;
    let mut s = Skin::default();
    let mut bottom = Ring::new();
    let mut top = Ring::new();
    let mut upper = Ring::new();
    let mut lower = Ring::new();
    let r = socket.radius;
    let ratio = 3.0 / r;
    let b = ratio.asin();
    let foot = socket.key_axis();
    let end = foot + 26.0;
    for sign in [1.0, -1.0] {
        for i in 0..HALF {
            let (a, dz) = if i <= STEPS {
                let t = PI * (i as f64 / STEPS as f64 - 0.5);
                ((ratio * t.sin()).asin(), 3.0 * t.cos())
            } else {
                (
                    b + (PI - 2.0 * b) * (i - STEPS) as f64 / (HALF - STEPS) as f64,
                    0.0,
                )
            };
            let point = |z| [sign * r * a.cos(), sign * r * a.sin(), z];
            bottom.push(point(end - 110.0));
            lower.push(point(foot - dz));
            upper.push(point(foot + dz));
            top.push(point(end));
        }
    }
    s.cap(&bottom, [0.0, 0.0, end - 110.0]);
    s.cap(&top, [0.0, 0.0, end]);
    s.band(&bottom, &lower, true);
    s.band(&upper, &top, true);
    for rim in [&lower, &upper] {
        for i in 0..STEPS {
            let j = HALF + STEPS - i;
            s.quad(rim[i], rim[i + 1], rim[j - 1], rim[j]);
        }
    }
    s.finish().map(upright)
}

fn ribs(reach: f64, half: f64, bevel: f64, h: f64) -> Ring {
    let mut ring = Ring::new();
    for (a, b) in [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)] {
        for (x, y) in [
            (reach, 0.0),
            (reach, half - bevel),
            (reach - bevel, half),
            (half * 2.0, half),
            (half, half * 2.0),
            (half, reach - bevel),
            (half - bevel, reach),
        ] {
            ring.push([x * a - y * b, x * b + y * a, h]);
        }
    }
    ring
}

pub(super) fn stake(air: bool) -> Result<Mesh, String> {
    let mut s = Skin::default();
    stud(&mut s, true, air);
    if air {
        // Continue the cone under the socket. A horizontal annulus here
        // would start in midair over 40 mm above the bed.
        profile(&mut s, &[SEAT[0], (15.5, -147.2), (15.5, -148.0)]);
    } else {
        profile(
            &mut s,
            &[
                (13.45, -145.0),
                (14.6, -145.0),
                (15.5, -145.9),
                (15.5, -148.0),
            ],
        );
    }
    profile(
        &mut s,
        &[
            (15.5, -148.0),
            (12.0, -151.5),
            (12.0, -156.0),
            (18.0, if air { -162.2 } else { -162.0 }),
            (18.0, -165.0),
        ],
    );
    let stop = barrel(18.0, -165.0, false);
    let ribs_top = ribs(16.0, 3.0, 0.8, -165.0);
    s.frame(&stop, &ribs_top, stop.len() / 2, ribs_top.len() / 2);
    let ribs_base = ribs(12.0, 2.4, 0.8, -255.0);
    let end = ribs(5.0, 1.6, 0.5, -278.0);
    // Leave a blunt, flat end. Make a pilot hole rather than hammering.
    let tip: Ring = end
        .iter()
        .map(|&[x, y, _]| {
            let r = 2.6 / x.hypot(y);
            [r * x, r * y, -282.0]
        })
        .collect();
    s.band(&ribs_top, &ribs_base, true);
    s.band(&ribs_base, &end, true);
    s.band(&end, &tip, true);
    s.cap(&tip, [0.0, 0.0, -282.0]);
    s.finish().map(upright)
}

pub(super) const CLAMP_X: f64 = 26.0;
pub(super) const CLAMP_Y: f64 = -172.0;

/// Upright, parallel jaws for the end of a rectangular fence post. The
/// two screws straddle the post. Its top must stay below the socket.
pub(super) fn jaw(front: bool, air: bool) -> Result<Mesh, String> {
    let mut s = Skin::default();
    let (near, far) = if front { (-11.0, 11.0) } else { (41.0, 53.0) };
    let edge = |d| {
        [
            [-32.0, d, -199.0],
            [0.0, d, -199.0],
            [32.0, d, -199.0],
            [36.0, d, -195.0],
            [36.0, d, -149.0],
            [32.0, d, -145.0],
            [0.0, d, -145.0],
            [-32.0, d, -145.0],
            [-36.0, d, -149.0],
            [-36.0, d, -195.0],
        ]
    };
    let hole = |x: f64, d| cross_bore(3.35, 48, air && front, |u, v| [x + u, d, CLAMP_Y + v]);
    for d in [near, far] {
        let e = edge(d);
        s.frame(
            &[e[0], e[1], e[6], e[7], e[8], e[9]],
            &hole(-CLAMP_X, d),
            2,
            24,
        );
        s.frame(&e[1..=6], &hole(CLAMP_X, d), 4, 24);
    }
    for x in [-CLAMP_X, CLAMP_X] {
        s.band(&hole(x, near), &hole(x, far), true);
    }
    let a = edge(near);
    let b = edge(far);
    for i in [0, 1, 2, 3, 4, 7, 8, 9] {
        let j = (i + 1) % a.len();
        s.quad(a[i], a[j], b[j], b[i]);
    }
    let top = [a[5], b[5], b[6], b[7], a[7], a[6]];
    if front {
        let foot = stud(&mut s, false, air);
        s.frame(&top, &foot, 3, foot.len() / 2);
    } else {
        s.face(&top);
    }
    s.finish().map(upright)
}
