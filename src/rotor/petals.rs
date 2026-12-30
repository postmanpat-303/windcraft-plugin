//! Chordwise grids for the free-ended pattern families.
use super::{mix, smooth, Pair, Rotor, Sheet, Station, ROOT_FRACTION, TAU};

/// Hand-shaped width stations. Pull the corners of the broad petal back
/// to form a rounded cap without squeezing the last row of triangles.
fn sunflower(p: &Rotor, j: usize, v: f64) -> Station {
    let sweep = (4.0 + 0.32 * p.sweep).to_radians();
    let profile = [
        (0.0, ROOT_FRACTION),
        (0.035, 0.656),
        (0.09, 0.59),
        (0.155, 0.572),
        (0.225, 0.6),
        (0.30, 0.65),
        (0.375, 0.71),
        (0.45, 0.756),
        (0.525, 0.78),
        (0.60, 0.785),
        (0.675, 0.763),
        (0.745, 0.714),
        (0.81, 0.638),
        (0.865, 0.545),
        (0.915, 0.469),
        (0.955, 0.436),
        (0.982, 0.424),
        (1.0, 0.42),
    ];
    let t = profile[j].0;
    let cap = 0.76 * v.abs().powf(1.4) + 0.24 * (1.0 - (1.0 - v * v).sqrt());
    let u = t - 0.11 * cap * smooth((t - 0.62) / 0.38);
    let mut i = j.max(1);
    while i > 1 && profile[i - 1].0 > u {
        i -= 1;
    }
    let (a, lo) = profile[i - 1];
    let (b, hi) = profile[i];
    let w = mix(lo, hi, (u - a) / (b - a));
    Station::new(p, u, sweep * smooth(u), sweep * 6.0 * u * (1.0 - u), w)
}

fn spiral(p: &Rotor, u: f64, v: f64) -> Station {
    let cut = 0.046 * (0.5 + 0.5 * v).powf(1.55);
    let u = u - cut * smooth((u - 0.70) / 0.30);
    let sweep = (52.0 + 1.18 * p.sweep).to_radians();
    let width = ROOT_FRACTION - 0.16 * smooth(u * 3.0) - 0.35 * smooth((u - 0.69) / 0.36);
    Station::new(
        p,
        u,
        sweep * (u + 0.70 * u * u * (1.0 - u)),
        sweep * (1.0 + 0.70 * u * (2.0 - 3.0 * u)),
        width,
    )
}

/// Two cycles per blade make coherent inward/outward travelling waves
/// when seen through a counter-rotating replica.
fn optical(p: &Rotor, u: f64, v: f64) -> Station {
    let u = u - 0.023 * v.abs().powi(3) * smooth((u - 0.8) / 0.2);
    let amp = (0.18 + 0.0025 * p.sweep) * p.sector().min(0.50);
    let drift = (3.0 + 0.14 * p.sweep).to_radians();
    let frequency = 2.25 * TAU;
    let phase = (u / 0.96).min(1.0);
    let offset = amp * (frequency * phase).sin() + smooth(phase) * drift;
    let width = 0.56 + 0.16 * (2.0 * TAU * phase).cos();
    Station::new(p, u, offset, drift + amp * frequency / 0.96, width)
}

/// A split, rolled crown. Pull the middle and corners radially inwards,
/// leaving two rounded lobes with their peaks at v = +/-0.5.
fn rose(p: &Rotor, u: f64, v: f64) -> Station {
    let cut = if v.abs() < 0.5 {
        0.12 * (1.0 - 4.0 * v * v).powi(2)
    } else {
        let t = (2.0 * v.abs() - 1.0).powi(2);
        0.17 * mix(t, 1.0 - (1.0 - t).sqrt(), 0.30)
    };
    let u = u - cut * smooth((u - 0.60) / 0.40);
    let sweep = (2.0 + 0.26 * p.sweep).to_radians();
    let width = ROOT_FRACTION - 0.22 * smooth(u / 0.15) + 0.37 * smooth((u - 0.15) / 0.48);
    let mut q = Station::new(
        p,
        u,
        sweep * u * (1.3 - 0.3 * u),
        sweep * (1.3 - 0.6 * u),
        width,
    );
    q.camber *= 1.2 * (2.0 * v.abs() - 0.55);
    q
}

/// A closed blade loop. Allocate an odd number of columns and omit just
/// the centre strip. Its sides separate to form the return rails, then
/// converge again before the tip.
fn toroidal(p: &Rotor, j: usize, v: f64, cols: usize) -> (Station, f64) {
    let (u, width) = [
        (0.0, ROOT_FRACTION),
        (0.055, 0.65),
        (0.127, 0.61),
        (0.20, 0.635),
        (0.235, 0.66),
        (0.29, 0.72),
        (0.36, 0.79),
        (0.44, 0.84),
        (0.525, 0.86),
        (0.61, 0.85),
        (0.69, 0.814),
        (0.755, 0.765),
        (0.818, 0.69),
        (0.863, 0.61),
        (0.89, 0.54),
        (0.924, 0.45),
        (0.954, 0.355),
        (0.98, 0.24),
        (1.0, 0.11),
    ][j];
    let sweep = (6.0 + 0.34 * p.sweep).to_radians();
    let derivative = sweep * (1.35 - 0.7 * u);
    let mut q = Station::new(p, u, sweep * u * (1.35 - 0.35 * u), derivative, width);
    let end = (1.0 / cols as f64).min(0.12);
    let fraction = (u - 0.20) / 0.69;
    let round = (4.0 * fraction * (1.0 - fraction)).max(0.0).sqrt();
    let stretch = (q.r * derivative / p.span()).hypot(1.0);
    let room = 1.0 - 4.8 * stretch / (q.r * q.arc);
    let aperture = if (3..=14).contains(&j) {
        (end + round * 0.46).min(room).max(end)
    } else {
        1.0 / cols as f64
    };
    let rail = (v.abs() * cols as f64 - 1.0) / (cols - 1) as f64;
    q.camber *= 2.0 * rail * (1.0 - rail) * smooth((1.0 - u) / 0.11);
    (q, v.signum() * mix(aperture, 1.0, rail))
}

pub(super) fn draw(p: &Rotor, s: &mut Sheet) -> Result<Vec<Vec<Pair>>, String> {
    let style = p.style.as_str();
    let (steps, cols) = match style {
        "sunflower" => (
            17,
            if p.count <= 10 {
                12
            } else if p.count <= 16 {
                8
            } else {
                6
            },
        ),
        "spiral" | "optical" => (
            27,
            if p.count <= 8 {
                8
            } else if p.count <= 13 {
                6
            } else {
                4
            },
        ),
        "rose" => (
            13,
            if p.count <= 10 {
                16
            } else if p.count <= 14 {
                12
            } else {
                8
            },
        ),
        "toroidal" => (
            18,
            if p.count <= 10 {
                9
            } else if p.count <= 15 {
                7
            } else {
                5
            },
        ),
        _ => return Err("Unknown petal pattern".into()),
    };
    let mut roots = Vec::with_capacity(p.count);
    for k in 0..p.count {
        let angle = k as f64 * p.sector();
        let mut last = Vec::new();
        for j in 0..=steps {
            let u = j as f64 / steps as f64;
            let row: Vec<_> = (0..=cols)
                .map(|i| {
                    let v = 2.0 * i as f64 / cols as f64 - 1.0;
                    let (q, v) = match style {
                        "sunflower" => (sunflower(p, j, v), v),
                        "spiral" => (spiral(p, u, v), v),
                        "optical" => (optical(p, u, v), v),
                        "rose" => (rose(p, u, v), v),
                        _ => toroidal(p, j, v, cols),
                    };
                    q.vertex(s, angle, v)
                })
                .collect();
            if j == 0 {
                roots.push(row.clone());
            } else {
                for i in 0..cols {
                    if style == "toroidal" && (4..=14).contains(&j) && i == cols / 2 {
                        continue;
                    }
                    s.quad(last[i], row[i], row[i + 1], last[i + 1])?;
                }
            }
            last = row;
        }
    }
    Ok(roots)
}
