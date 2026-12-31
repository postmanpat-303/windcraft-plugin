//! Moving head, with the yaw journal beneath the axle to shorten the lever
//! arm. The inspection window is open on both sides for the spindle key.

use super::key::{HALF_DEPTH, HALF_WIDTH};
use super::skin::{circle, cross_bore, Ring, Skin, P};
use crate::Mesh;
use std::f64::consts::PI;

pub(super) const CHEEK: f64 = 10.5;
pub(super) const KEY_Y: [f64; 2] = [-47.0, -30.0];
const CHANNEL: f64 = 1.7;
const FIN: f64 = 1.4;
const MID: f64 = -38.5;

// d measures distance downwind of the back of the first hub.
fn p(x: f64, d: f64, y: f64) -> P {
    [x, y, -d]
}

/// Slotted cheek or vane tongue. Top and bottom faces meet the adjoining
/// panels, leaving only the flat side walls and the two keyways here.
fn pierced(s: &mut Skin, faces: [(f64, f64); 2], dd: f64, y: f64, yy: f64) {
    for (low, high, center) in [(y, MID, KEY_Y[0]), (MID, yy, KEY_Y[1])] {
        let panel = |x, f, g, b, t| [p(x, f, b), p(x, g, b), p(x, g, t), p(x, f, t)];
        let hole = |x| {
            panel(
                x,
                46.0 - HALF_DEPTH,
                46.0 + HALF_DEPTH,
                center - HALF_WIDTH,
                center + HALF_WIDTH,
            )
        };
        for (w, d) in faces {
            s.frame(&panel(w, d, dd, low, high), &hole(w), 2, 2);
        }
        s.band(&hole(faces[0].0), &hole(faces[1].0), true);
    }
}

fn end(s: &mut Skin, x: f64, xx: f64, d: f64, y: f64, yy: f64) {
    for (b, t) in [(y, MID), (MID, yy)] {
        s.quad(p(x, d, b), p(xx, d, b), p(xx, d, t), p(x, d, t));
    }
}

pub(super) fn yoke(air: bool) -> Result<Mesh, String> {
    let mut s = Skin::default();
    let a = CHEEK;
    // The spindle rides against a small flat rather than a pointed roof.
    // 4.4 mm still covers the 3.2 mm tip including 0.3 mm journal play.
    // The entire key (upper face at -17.4) stays below the sloped walls.
    let (spring, left, right) = if air {
        (-17.2, 19.8, 24.2)
    } else {
        (-16.3, 18.9, 25.1)
    };
    let slot = |x| {
        [
            p(x, 11.6, -21.0),
            p(x, 32.4, -21.0),
            p(x, 32.4, spring),
            p(x, right, -9.0),
            p(x, left, -9.0),
            p(x, 11.6, spring),
        ]
    };
    for x in [-a, a] {
        let side = [
            p(x, 8.0, -57.0),
            p(x, 36.0, -57.0),
            p(x, 36.0, MID),
            p(x, 36.0, -21.0),
            p(x, 36.0, 0.0),
            p(x, 8.0, 0.0),
        ];
        s.frame(&side, &slot(x), 4, 3);
    }
    let left = slot(-a);
    let right = slot(a);
    for i in 1..left.len() {
        let j = (i + 1) % left.len();
        s.quad(left[i], left[j], right[j], right[i]);
    }

    // Two 0.4 mm mouth chamfers lead into a 36 mm long yaw journal.
    let journal = |r, y| circle(r, 64, |x, d| p(x, 22.0 + d, y));
    for (y, f, g) in [(-57.0, 8.0, 36.0), (-21.0, 11.6, 32.4)] {
        s.frame(
            &[p(-a, f, y), p(a, f, y), p(a, g, y), p(-a, g, y)],
            &journal(6.5, y),
            2,
            32,
        );
    }
    let mut last = journal(6.5, -57.0);
    for (r, y) in [(6.1, -56.6), (6.1, -21.4), (6.5, -21.0)] {
        let next = journal(r, y);
        s.band(&last, &next, true);
        last = next;
    }

    let arch = |d| {
        (0..=32)
            .map(|i| {
                let t = PI * i as f64 / 32.0;
                p(a * t.cos(), d, a * t.sin())
            })
            .collect::<Ring>()
    };
    let socket = |r, d| cross_bore(r, 64, air, |x, y| p(x, d, y));
    for (d, b) in [(8.0, -57.0), (36.0, -21.0)] {
        let mut rim = vec![p(-a, d, b), p(a, d, b)];
        rim.extend(arch(d));
        s.frame(&rim, &socket(4.65, d), 10, 32);
    }
    s.band(&arch(8.0), &arch(36.0), false);
    let mut last = socket(4.65, 8.0);
    for (r, d) in [(4.25, 8.4), (4.25, 35.6), (4.65, 36.0)] {
        let next = socket(r, d);
        s.band(&last, &next, true);
        last = next;
    }

    // Forked rear edge. The two rectangular holes in each cheek align
    // through the separate vane. Leave the slot open for rainwater.
    let c = CHANNEL;
    for sign in [-1.0, 1.0] {
        pierced(
            &mut s,
            [(sign * a, 36.0), (sign * c, 40.0)],
            52.0,
            -57.0,
            -21.0,
        );
        end(&mut s, sign * a, sign * c, 52.0, -57.0, -21.0);
    }
    end(&mut s, -c, c, 40.0, -57.0, -21.0);
    for y in [-57.0, -21.0] {
        s.face(&[
            p(-a, 36.0, y),
            p(a, 36.0, y),
            p(a, 52.0, y),
            p(c, 52.0, y),
            p(c, 40.0, y),
            p(-c, 40.0, y),
            p(-c, 52.0, y),
            p(-a, 52.0, y),
        ]);
    }
    s.finish()
}

// (distance downwind, lower outline, upper outline) cubic Bezier samples.
fn arc(rows: &mut Vec<P>, a: P, b: P, c: P) {
    let start = rows[rows.len() - 1];
    for i in 1..=16 {
        let t = i as f64 / 16.0;
        let u = 1.0 - t;
        rows.push(std::array::from_fn(|j| {
            u * u * u * start[j]
                + 3.0 * u * u * t * a[j]
                + 3.0 * u * t * t * b[j]
                + t * t * t * c[j]
        }));
    }
}

pub(super) fn fin(diameter: f64, leaf: bool, veins: bool) -> Result<Mesh, String> {
    let scale = (diameter - 120.0) / 120.0;
    let length = 186.0 + 26.0 * scale;
    let high = 40.0 + 20.0 * scale;
    let low = -52.0 - 10.0 * scale;
    let mut rows = vec![[56.0, -54.0, -23.0]];
    if leaf {
        arc(
            &mut rows,
            [73.0, -55.0, -20.0],
            [79.0, -51.0, 0.28 * high],
            [98.0, -50.0, 0.63 * high],
        );
        arc(
            &mut rows,
            [125.0, low - 4.0, 1.19 * high],
            [length - 47.0, low - 4.0, 0.71 * high],
            [length - 23.0, -14.0, 0.9 * high],
        );
        arc(
            &mut rows,
            [length - 11.0, 4.0, 0.94 * high],
            [length - 3.0, high - 8.0, high + 1.0],
            [length, high - 3.0, high],
        );
    } else {
        rows.extend([
            [71.0, -51.0, -11.0],
            [93.0, -25.0, 12.0],
            [103.0, -23.0, 15.0],
            [104.0, low + 3.0, high - 3.0],
            [107.0, low, high],
            [length - 9.0, -7.0, 13.0],
            [length - 1.5, 0.0, 7.0],
            [length, 2.0, 5.0],
        ]);
    }
    let mut s = Skin::default();
    pierced(&mut s, [(-FIN, 40.35), (FIN, 40.35)], 56.0, -54.0, -23.0);
    end(&mut s, -FIN, FIN, 40.35, -54.0, -23.0);
    for y in [-54.0, -23.0] {
        s.quad(
            p(-FIN, 40.35, y),
            p(FIN, 40.35, y),
            p(FIN, 56.0, y),
            p(-FIN, 56.0, y),
        );
    }
    // A flat print face with a low midrib on the opposite side.
    let mut prev = Ring::new();
    for [d, b, t] in rows {
        let mid = (b + t) * 0.5;
        let ridge = if veins {
            ((d - 56.0) * 0.14).min(1.0).min((t - b) * 0.12)
        } else {
            0.
        };
        let row = vec![
            p(-FIN, d, b),
            p(FIN, d, b),
            p(FIN + ridge, d, mid),
            p(FIN, d, t),
            p(-FIN, d, t),
            p(-FIN, d, mid),
        ];
        if !prev.is_empty() {
            s.band(&prev, &row, true);
        }
        prev = row;
    }
    s.face(&prev);
    s.finish()
}
