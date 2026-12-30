//! Axial stack and purchased references. The 608 spacer noses are sized for
//! the 10.0–10.4 mm abutment specified for SKF W 608-2RS1 stainless bearings.
use super::skin::{map_mesh, turn};
use crate::Mesh;

const LAND: f64 = 5.1;
const BORE: f64 = 4.2;
const PLAIN: f64 = 4.25;

pub(super) fn thrust(start: f64, end: f64) -> Result<Mesh, String> {
    turn(&[
        (PLAIN, start),
        (6.5, start),
        (6.5, end),
        (PLAIN, end),
        (PLAIN, start),
    ])
}

/// Flange lies 0.8 mm behind the hub. It prevents a released outer race
/// from letting a rotor slip all the way off its seat under wind thrust.
pub(super) fn support(back: f64, middle: bool) -> Result<Mesh, String> {
    let z = if middle { 14.0 } else { -8.0 };
    let mut profile = vec![(BORE, z)];
    let flange = if middle {
        (back - z + 2.7).min(11.2)
    } else {
        11.2
    };
    if middle {
        // Contact the previous rotor's inner ring only.
        profile.extend([
            (LAND, z),
            (LAND, z + 1.0),
            (flange, z + 1.0 + flange - LAND),
        ]);
    } else {
        profile.extend([(9.0, z), (11.2, z + 2.2)]);
    }
    profile.extend([
        (flange, back - 0.8),
        (7.0, back - 0.8),
        (7.0, back + 3.7),
        (LAND, back + 5.6),
        (LAND, back + 7.0),
        (BORE, back + 7.0),
        (BORE, z),
    ]);
    turn(&profile)
}

pub(super) fn nose(start: f64, end: f64, bearing: bool) -> Result<Mesh, String> {
    let (bore, contact) = if bearing { (BORE, LAND) } else { (PLAIN, 6.5) };
    let mut m = turn(&[
        (bore, start),
        (contact, start),
        (contact, start + 1.35),
        (12.4, start + 1.35),
        (13.0, start + 1.95),
        (13.0, start + 2.6),
        (12.25, end - 1.1),
        (11.15, end),
        (bore + 0.5, end),
        (bore, end - 0.5),
        (bore, start),
    ])?;
    // Twelve shallow scallops around the centre button. The central contact
    // faces remain flat for the shaft head and abutment.
    for [x, y, _] in &mut m.vertices {
        let r = x.hypot(*y);
        if r > 10.9 {
            let k = 1.0 - 0.045 * (1.0 - (12.0 * y.atan2(*x)).cos());
            *x *= k;
            *y *= k;
        }
    }
    Ok(m)
}

// Purchased parts are deliberately simplified to single solid reference
// meshes. The M8 grip and the threaded section share a smooth envelope.
pub(super) fn bearing(back: f64) -> Result<Mesh, String> {
    let z = back + 7.0;
    turn(&[
        (4.0, z + 0.3),
        (4.3, z),
        (5.25, z),
        (5.25, z + 0.25),
        (9.515, z + 0.25),
        (9.515, z),
        (10.7, z),
        (11.0, z + 0.3),
        (11.0, z + 6.7),
        (10.7, z + 7.0),
        (9.515, z + 7.0),
        (9.515, z + 6.75),
        (5.25, z + 6.75),
        (5.25, z + 7.0),
        (4.3, z + 7.0),
        (4.0, z + 6.7),
        (4.0, z + 0.3),
    ])
}

#[derive(Clone, Copy)]
pub(super) struct Fastener {
    pub x: f64,
    pub y: f64,
    pub thickness: f64,
}

impl Fastener {
    fn place(self, m: Mesh) -> Mesh {
        map_mesh(m, |[x, y, z]| [self.x + x, self.y + y, z])
    }
    pub fn bolt(self, head: f64, length: f64) -> Result<Mesh, String> {
        let r = self.thickness * 0.5 - 0.05;
        let (a, t) = if self.thickness == 8.0 {
            (6.5, 5.3)
        } else {
            (5.0, 4.0)
        };
        let z = head - length;
        turn(&[
            (0.0, z),
            (r - 0.55, z),
            (r, z + 0.55),
            (r, head),
            (-a, head),
            (-a, head + t - 0.5),
            (-a + 0.5, head + t),
            (0.0, head + t),
        ])
        .map(|m| self.place(m))
    }
    pub fn washer(self, front: f64) -> Result<Mesh, String> {
        let r = self.thickness * 0.5 + 0.2;
        let d = self.thickness;
        turn(&[
            (r, front),
            (d, front),
            (d, front - 1.6),
            (r, front - 1.6),
            (r, front),
        ])
        .map(|m| self.place(m))
    }
    pub fn nut(self, front: f64) -> Result<Mesh, String> {
        let r = self.thickness * 0.5 + 0.05;
        let a = if self.thickness == 8.0 { 6.5 } else { 5.0 };
        let z = front - self.thickness;
        turn(&[
            (r, front),
            (-a, front),
            (-a, z + 2.1),
            (a - 0.3, z + 2.1),
            (a - 0.3, z + 0.5),
            (a - 0.8, z),
            (r, z),
            (r, front),
        ])
        .map(|m| self.place(m))
    }
}
