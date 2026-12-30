//! WC2. A bed face, reinforced crease and rising windward fin form a
//! continuous skin. The fold is part of the mesh, no bending after printing.
use super::{hub, mix, smooth, spokes, Mesh, Pair, Rotor, Sheet, HUB, ROOT_FRACTION, TAU};

pub(super) fn validate(p: &Rotor) -> Result<(), String> {
    if !(50.0..=62.0).contains(&p.pitch) || !(0.8..=1.4).contains(&p.thickness) {
        return Err("Use a fin angle of 50–62 degrees and a 0.8–1.4 mm petal skin.".into());
    }
    Rotor {
        pitch: 25.,
        thickness: 2.,
        ..p.clone()
    }
    .validate()
}

#[derive(Clone, Copy)]
struct Row {
    r: f64,
    left: f64,
    bend: f64,
    right: f64,
    skin: f64,
}

fn profile(p: &Rotor, u: f64) -> (f64, f64) {
    // All lengths are angular fractions of one blade sector. A finite
    // chord across the tip avoids a brittle point and a zero-width toolpath.
    let sweep = p.sweep * 0.01;
    let (a, width) = match p.style.as_str() {
        "sunflower" => {
            let neck = mix(ROOT_FRACTION, 0.47, smooth(u / 0.18));
            let w = mix(neck, 0.67, smooth((u - 0.18) / 0.42));
            let cap = smooth((u - 0.60) / 0.40);
            (
                (5. + 23. * sweep).to_radians() * smooth(u),
                w - 0.37 * cap.powf(1.45),
            )
        }
        "spiral" => {
            let a = (40. + 64. * sweep).to_radians() * u * (1.32 - 0.32 * u);
            let w = mix(ROOT_FRACTION, 0.49, smooth(u / 0.30)) - 0.29 * smooth((u - 0.72) / 0.28);
            (a, w)
        }
        "fan" => {
            // Elliptical palm and a rounded backward-swept tip.
            let a = (9. + 30. * sweep).to_radians() * u * u;
            let w = mix(ROOT_FRACTION, 0.49, smooth(u / 0.21)) + 0.25 * smooth((u - 0.21) / 0.45);
            (a, w - 0.31 * smooth((u - 0.70) / 0.30).powf(1.8))
        }
        "optical" => {
            let amp = (0.12 + 0.15 * sweep) * p.sector().min(0.44);
            let a = amp * (2. * TAU * u).sin() + (5. + 10. * sweep).to_radians() * smooth(u);
            (
                a,
                0.55 + 0.17 * (2. * TAU * u).cos() - 0.40 * smooth((u - 0.86) / 0.14),
            )
        }
        "rose" => {
            let a = (4. + 25. * sweep).to_radians() * u * (1.3 - 0.3 * u)
                - 0.055 * smooth((u - 0.8) / 0.2);
            let w = mix(ROOT_FRACTION, 0.42, smooth(u / 0.19)) + 0.36 * smooth((u - 0.19) / 0.47);
            (a, w - 0.54 * smooth((u - 0.76) / 0.24))
        }
        "toroidal" => {
            let a = (6. + 30. * sweep).to_radians() * u * (1.35 - 0.35 * u);
            let w = mix(ROOT_FRACTION, 0.55, smooth(u / 0.18)) + 0.26 * smooth((u - 0.18) / 0.35);
            (a, w - 0.55 * smooth((u - 0.65) / 0.35))
        }
        "honeycomb" => {
            let a = (2. + 15. * sweep).to_radians() * u;
            (
                a,
                mix(ROOT_FRACTION, 0.81, smooth(u / 0.25)) - 0.19 * smooth((u - 0.90) / 0.10),
            )
        }
        _ => unreachable!(),
    };
    (a, width)
}

fn row(p: &Rotor, u: f64) -> Row {
    let (a, mut w) = profile(p, u);
    let r = HUB + p.span() * u;
    let sector = p.sector();
    let slope = p.pitch.to_radians().tan();
    let lace = matches!(p.style.as_str(), "toroidal" | "honeycomb");
    // Sample the perimeter of a rounded crown, leaving an actual toolpath
    // at its end. Trimming a broad flat terminal row looked like a paddle.
    let cap = match p.style.as_str() {
        "sunflower" => 0.85,
        "fan" => 0.79,
        "toroidal" => 0.88,
        "rose" => 0.93,
        _ => 1.,
    };
    if u > cap {
        let t = (u - cap) / (1. - cap);
        let half = (1. - t * t).max(0.).sqrt();
        w = mix((2.8 / (sector * r)).min(w), w, half);
    }
    // Keep the fold independent of the terminal taper. Changing the outline
    // should never wrinkle a thin crease or create a high island at the root.
    let root = (0.24 * sector * HUB).min(1.55);
    let bias = 0.5 * ROOT_FRACTION * sector - root / HUB;
    let bend = a + bias * (1. - smooth(u / 0.52));
    let left = a - (if lace { 0.58 } else { 0.5 }) * w * sector
        + if lace {
            0.08 * ROOT_FRACTION * sector * (1. - smooth(u / 0.22))
        } else {
            0.
        };
    let limit = if matches!(p.style.as_str(), "spiral" | "optical") {
        8.9
    } else {
        10.30
    };
    let drive = if lace {
        0.31
    } else if p.style == "fan" {
        0.45
    } else {
        0.405
    };
    let chord_limit = drive * r * sector;
    let tip = (if lace { 0.43 } else { 0.6 }) * r * w * sector;
    let growth = (root + 0.47 * (r - HUB)).min(limit / slope);
    let clearance = (a + 0.466 * sector - bend) * r;
    let run = growth.min(chord_limit).min(tip).min(clearance);
    let right = bend + run / r;
    let skin = mix(
        2.0_f64.max(p.thickness + 0.6),
        p.thickness,
        smooth((r - HUB) / 13.),
    );
    Row {
        r,
        left,
        bend,
        right,
        skin,
    }
}

fn folded(p: &Rotor) -> Result<(Sheet, Vec<Vec<Pair>>), String> {
    let mut s = Sheet::default();
    let mut roots = Vec::new();
    let steps = match p.style.as_str() {
        "optical" => (470 / p.count).min(32),
        "honeycomb" => {
            if p.count > 18 {
                20
            } else {
                22
            }
        }
        _ => {
            if p.count > 16 {
                19
            } else {
                23
            }
        }
    };
    let mut rows: Vec<_> = (0..=steps)
        .map(|j| {
            let t = j as f64 / steps as f64;
            let u = if t > 0.76
                && matches!(p.style.as_str(), "sunflower" | "fan" | "toroidal" | "rose")
            {
                let u = (t - 0.76) / 0.24;
                0.76 + 0.24 * (u + 0.74 * u * u * (1. - u))
            } else {
                t
            };
            row(p, u)
        })
        .collect();
    let slope = p.pitch.to_radians().tan();
    let looped = p.style == "toroidal";
    let comb = p.style == "honeycomb";
    let walls: Vec<f64> = rows
        .iter()
        .enumerate()
        .map(|(j, q)| {
            let drift = |v: Row| ((v.bend - q.bend) * q.r / (v.r - q.r)).abs();
            let mut tangent = 0_f64;
            if j > 0 {
                tangent = tangent.max(drift(rows[j - 1]));
            }
            if j < steps {
                tangent = tangent.max(drift(rows[j + 1]));
            }
            (q.skin * (1. + slope * slope * (1. + tangent * tangent)).sqrt()).min(3.65)
        })
        .collect();
    // Root reinforcement fades as the blade rises. Keep that combined
    // upper edge monotone to avoid isolated single-line peaks in Arachne.
    let mut ceiling = 14.;
    for j in (1..=steps / 2).rev() {
        let q = &mut rows[j];
        let available = ((ceiling - walls[j]) / slope).max(0.55);
        q.right = q.right.min(q.bend + available / q.r);
        let crest = (q.right - q.bend) * q.r * slope + walls[j];
        ceiling = if crest < 11.3 { crest - 0.13 } else { crest };
    }
    for k in 0..p.count {
        let a = k as f64 * p.sector();
        let mut last = Vec::new();
        for (j, &row) in rows.iter().enumerate() {
            let Row {
                r,
                left,
                bend,
                right,
                skin,
            } = row;
            // Thickness across an inclined face is the vertical separation
            // divided by sqrt(1+|grad z|^2). Allow for the curved crease.
            let wall = walls[j];
            let foot = (bend - left) * r;
            let roll = ((wall - skin) / slope).min(foot * 0.40);
            let lip = bend - roll / r;
            let window = if looped {
                let t = smooth((j as f64 - 3.) / ((steps as f64 - 6.) * 0.5));
                let b = smooth(((steps - j) as f64 - 3.) / ((steps as f64 - 6.) * 0.5));
                (0.15 + 0.65 * (t.min(b)).powf(0.38)).min((1. - 3.3 / ((lip - left) * r)).max(0.10))
            } else if comb {
                if (j % 4) == 1 || (j % 4) == 0 {
                    0.14
                } else {
                    0.56
                }
            } else {
                0.34
            };
            let post = (1. - window) * 0.5;
            let mut line = Vec::with_capacity(8);
            let bands = [0., post, 1. - post, 1.];
            let flat: &[f64] = if !(looped || comb) && p.count >= 11 {
                &[0., 0.5, 1.]
            } else {
                &bands
            };
            for &f in flat {
                line.push(s.pair(r, a + mix(left, lip, f), skin * 0.5, skin * 0.5));
            }
            line.push(s.pair(r, a + bend, wall * 0.5, wall * 0.5));
            for f in [0.50, 1.] {
                let z = (right - bend) * r * slope * f;
                line.push(s.pair(r, a + mix(bend, right, f), z + wall * 0.5, wall * 0.5));
            }
            if j == 0 {
                roots.push(line.clone());
            } else {
                for i in 0..line.len() - 1 {
                    if i == 1
                        && ((looped && (4..=steps - 3).contains(&j))
                            || (comb && (6..=steps - 2).contains(&j) && j % 4 != 1))
                    {
                        continue;
                    }
                    s.quad(last[i], line[i], line[i + 1], last[i + 1])?;
                }
            }
            last = line;
        }
    }
    Ok((s, roots))
}

/// The decorative parts stay on the bed. The continuous spine of each
/// spoke carries a thin self-supporting louvre above the transverse ribs.
fn tracery(p: &Rotor) -> Result<(Sheet, Vec<Vec<Pair>>), String> {
    let mut sheet = Sheet::lattice(p.thickness);
    let roots = if p.style == "web" {
        spokes::web(p, &mut sheet)?
    } else {
        spokes::snowflake(p, &mut sheet)?
    };
    Ok((sheet, roots))
}

pub(super) fn generate(p: &Rotor) -> Result<Mesh, String> {
    let (sheet, roots) = match p.style.as_str() {
        "sunflower" | "fan" | "spiral" | "optical" | "rose" | "toroidal" | "honeycomb" => {
            folded(p)?
        }
        "snowflake" | "web" => tracery(p)?,
        other => return Err(format!("Unknown rotor style {other}")),
    };
    let mut mesh = sheet.close(&roots)?;
    hub::attach_air(p, &mut mesh, &roots);
    Ok(mesh)
}
