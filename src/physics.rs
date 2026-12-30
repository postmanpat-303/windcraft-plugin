//! Stationary wind and bending estimates. See docs/physics.md for assumptions and units.
use crate::{rotor::Rotor, Mesh};
use serde_json::{json, Value};
use std::f64::consts::PI;
mod exposure;

const HUB: f64 = 18.0;
const DR: f64 = 2.0;
const DENSITY: f64 = 0.00127; // g/mm³
const E: f64 = 1500.0; // PETG, MPa
const WEIGHT: f64 = 0.00980665; // N/g
const Q: f64 = 0.5 * 1.225 * 1.28e-6; // N/mm² on a face normal to 1 m/s wind

#[derive(Default, Clone, Copy)]
struct Band {
    area: f64,   // projected blade area in mm²
    torque: f64, // signed N mm per (m/s)²
    thrust: f64, // axial magnitude in N per (m/s)²
    load: f64,   // sum of force magnitudes per (m/s)²
    mask: u128,  // 128 angular samples along the middle of this band
}

struct Disc<'a> {
    spec: &'a Rotor,
    bands: Vec<Band>,
    mass: f64, // printed solid only
    blades: f64,
    area: f64,
    hub_drag: f64,
    underside: f64,
}

// Fraction of a triangle below a cut, linearly interpolating the sorted vertex radii.
// Similar triangles give the areas on either side, including repeated vertex radii.
fn below([a, b, c]: [f64; 3], r: f64) -> f64 {
    if r <= a {
        0.0
    } else if r >= c {
        1.0
    } else if r < b {
        (r - a).powi(2) / ((b - a) * (c - a))
    } else {
        1.0 - (c - r).powi(2) / ((c - a) * (c - b))
    }
}

fn radius(i: usize) -> f64 {
    HUB + i as f64 * DR
}

// Intersect a triangle in radius/angle space with one radial station.
// Angles are in sample units. Unwrap the seam before interpolating.
fn angular_mask(triangle: [(f64, f64); 3], station: f64) -> u128 {
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for i in 0..3 {
        let (r0, a0) = triangle[i];
        let (r1, a1) = triangle[(i + 1) % 3];
        if (r0 <= station) != (r1 <= station) {
            let a = a0 + (a1 - a0) * (station - r0) / (r1 - r0);
            lo = lo.min(a);
            hi = hi.max(a);
        }
    }
    let mut mask = 0;
    for j in (lo - 0.5).ceil() as i32..(hi - 0.5).ceil() as i32 {
        mask |= 1_u128 << (j & 127);
    }
    mask
}

fn disc<'a>((spec, mesh): (&'a Rotor, &Mesh)) -> Disc<'a> {
    let shadow = exposure::Shadow::from_mesh(spec, mesh);
    let n = ((spec.diameter * 0.5 - HUB) / DR).ceil() as usize;
    let mut bands = vec![Band::default(); n];
    let (mut volume, mut blade_vol, mut hub_drag) = (0., 0., 0.);
    let mut underside = 14_f64;
    let polar: Vec<_> = mesh
        .vertices
        .iter()
        .map(|p| {
            (
                (p[0] * p[0] + p[1] * p[1]).sqrt(),
                p[1].atan2(p[0]) * 64. / PI,
            )
        })
        .collect();
    for tri in &mesh.triangles {
        let [a, b, c] = tri.map(|i| mesh.vertices[i as usize]);
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let z = u[0] * v[1] - u[1] * v[0];
        if z.abs() < 1e-12 {
            continue;
        }
        let dv = z * (a[2] + b[2] + c[2]) / 6.;
        volume += dv;
        let mut triangle = tri.map(|i| polar[i as usize]);
        let mut r = triangle.map(|p| p.0);
        r.sort_unstable_by(f64::total_cmp);
        let blade = r[2] > HUB + 1e-6;
        if blade {
            blade_vol += dv;
            underside = underside.min(a[2]).min(b[2]).min(c[2]);
        }
        if z < 0. {
            continue;
        }
        let x = u[1] * v[2] - u[2] * v[1];
        let y = u[2] * v[0] - u[0] * v[2];
        let norm = (x * x + y * y + z * z).sqrt();
        // Remove the hidden part of the lattice from projected loading and
        // the mean wake. Volume and the union of phase masks remain intact.
        let visible = if blade {
            shadow.as_ref().map_or(1., |s| s.visible([a, b, c], z))
        } else {
            1.
        };
        let load = Q * (z * 0.5) * z / norm * visible;
        let thrust = load * z / norm;
        if !blade {
            hub_drag += thrust;
            continue;
        }
        let torque = load * ((a[1] + b[1] + c[1]) * x - (a[0] + b[0] + c[0]) * y) / (3. * norm);
        let first = ((r[0] - HUB) / DR) as usize;
        let last = (((r[2] - HUB) / DR) as usize + 1).min(n);
        let anchor = triangle[0].1;
        for (_, a) in &mut triangle[1..] {
            *a -= 128. * ((*a - anchor) / 128.).round();
        }
        let mut prev = 0.;
        for (i, band) in bands.iter_mut().enumerate().take(last).skip(first) {
            let next = if i + 1 == last {
                1.
            } else {
                below(r, radius(i + 1))
            };
            let share = next - prev;
            prev = next;
            band.area += share * z * 0.5 * visible;
            band.load += share * load;
            band.thrust += share * thrust;
            band.torque += share * torque;
            let station = (radius(i) + radius(i + 1).min(spec.diameter / 2.)) / 2.;
            if station >= r[0] && station < r[2] {
                band.mask |= angular_mask(triangle, station);
            }
        }
    }
    Disc {
        spec,
        mass: volume.abs() * DENSITY,
        blades: blade_vol.abs() * DENSITY,
        area: bands.iter().map(|b| b.area).sum(),
        bands,
        hub_drag,
        underside,
    }
}

#[derive(Default)]
struct Bend {
    stress: f64,
    tip: f64,
    weak: f64,
}

// Correct the independent radial strip model where material follows a curved
// load path. Empirical log-compliance coefficients from tests/spiral_study.py.
// Only valid within Rotor::validate() limits and for this blade construction.
fn compliance_factor(p: &Rotor) -> f64 {
    // The WC1 spiral fit is invalid for a folded blade. Use the plain
    // thin strip screen without counting on extra stiffness from the lip.
    if p.pitch >= 50. {
        return match p.style.as_str() {
            "spiral" => 2.0,
            "optical" => 1.25,
            _ => 1.,
        };
    }
    if p.style == "optical" {
        return 1.25;
    }
    if p.style != "spiral" {
        return 1.;
    }
    let u = (p.sweep - 50.) / 50.;
    let v = 72. / (p.diameter / 2. - HUB) - 1.;
    let w = (p.pitch - 22.5) / 12.5;
    let x = (p.thickness - 2.4) / 0.8;
    let c = (p.count as f64 / 10.).ln();
    let terms = [
        1.,
        u,
        v,
        w,
        x,
        c,
        u * u,
        v * v,
        w * w,
        x * x,
        c * c,
        u * v,
        u * w,
        u * x,
        u * c,
        v * w,
        v * x,
        v * c,
        w * x,
        w * c,
        x * c,
        u * u * u,
        u * u * v,
        u * u * w,
        u * v * w,
        u * x * c,
        v * w * c,
    ];
    let coefficients = [
        1.0578353, 1.2414506, 1.0847057, -0.1925087, 0.0867039, 0.3100437, -0.0662718, 0.0598711,
        -0.0586270, -0.0351863, -0.0744471, 0.5525188, 0.0178948, 0.0081190, 0.0132060, 0.0417941,
        0.0418159, 0.0942830, 0.0104071, 0.0603497, 0.0266848, -0.0642918, -0.1647289, 0.0104067,
        -0.0180625, 0.0637620, -0.0862761,
    ];
    let log_ratio: f64 = terms
        .into_iter()
        .zip(coefficients)
        .map(|(a, b)| a * b)
        .sum();
    (1.25 * log_ratio.exp()).max(1.)
}

// Equivalent radial cantilever per repeated vane, free tip to root.
// Integrate M(x)(L-x)/EI by Simpson's rule (exact for a constant load per band).
fn bend(d: &Disc, speed2: f64) -> Bend {
    let mut result = Bend {
        weak: HUB,
        ..Default::default()
    };
    let (mut shear, mut moment) = (0., 0.);
    let tip = d.spec.diameter * 0.5;
    let t = d.spec.thickness;
    let count = d.spec.count as f64;
    for (i, b) in d.bands.iter().enumerate().rev() {
        let r = radius(i);
        let h = DR.min(tip - r);
        let width = b.area / (h * count);
        let load = (b.load * speed2 + d.blades * WEIGHT * b.area / d.area.max(1e-9)) / count;
        let mid = moment + h * (0.5 * shear + load / 8.);
        let root = moment + h * (shear + 0.5 * load);
        if width > 1e-8 {
            let stress = 6. * root / (width * t * t);
            if stress > result.stress {
                result.stress = stress;
                result.weak = r;
            }
            let ei = E * width * t.powi(3) / 12.;
            result.tip += h
                * ((tip - r) * root + 4. * (tip - r - h * 0.5) * mid + (tip - r - h) * moment)
                / (6. * ei);
        }
        shear += load;
        moment = root;
    }
    let factor = compliance_factor(d.spec);
    result.tip *= factor;
    result.stress *= factor.cbrt();
    result
}

#[derive(Default)]
struct Drive {
    torque: f64,
    thrust: f64,
    fixed: f64,
    friction: f64, // wind-dependent thrust face resistance
    wind_factor: f64,
}

impl Drive {
    fn start(&self) -> Option<f64> {
        self.start_with_drag(1.)
    }
    fn start_with_drag(&self, factor: f64) -> Option<f64> {
        let effective = self.torque.abs() - factor * self.friction;
        (effective > 1e-12).then(|| (factor * self.fixed / effective).sqrt())
    }
    fn resistance(&self, v2: f64) -> f64 {
        self.fixed + self.friction * v2
    }
    fn starts(&self, v2: f64) -> bool {
        self.torque.abs() * v2 > self.resistance(v2)
    }
}

// Mean relative phase of the two rotors. Intercepted streamlines lose a
// scenario-dependent fraction of their speed, unblocked ones retain full speed.
fn drive(d: &Disc, upstream: Option<(&Disc, f64)>, gap: f64, deficit: f64) -> Drive {
    drive_at_phase(d, upstream, gap, deficit, None)
}

fn drive_at_phase(
    d: &Disc,
    upstream: Option<(&Disc, f64)>,
    gap: f64,
    deficit: f64,
    phase: Option<u32>,
) -> Drive {
    let mut out = Drive::default();
    let mut weighted = 0.;
    let speed = upstream.map_or(1., |(f, _)| {
        1. - deficit / (1. + 0.15 * (gap + 14.) / f.spec.diameter).powi(2)
    });
    out.thrust = d.hub_drag * speed.powi(2);
    for (i, b) in d.bands.iter().enumerate() {
        let blocked = upstream
            .and_then(|(f, _)| f.bands.get(i).map(|a| (f, a)))
            .map_or(0., |(f, a)| {
                // In the last partial band, average over the larger radial extent
                // so a shorter rear rotor samples only the overlapping front area.
                let upper = radius(i + 1).min(f.spec.diameter.max(d.spec.diameter) / 2.);
                let ring = PI * (upper.powi(2) - radius(i).powi(2));
                if let Some(step) = phase {
                    if b.mask != 0 && a.mask != 0 {
                        let overlap = (b.mask.rotate_left(step) & a.mask).count_ones();
                        let partial = radius(i + 1).min(f.spec.diameter / 2.);
                        let fraction = PI * (partial.powi(2) - radius(i).powi(2)) / ring;
                        return fraction * overlap as f64 / b.mask.count_ones() as f64;
                    }
                }
                (a.area / ring).clamp(0., 1.)
            });
        let q = 1. - blocked * (1. - speed.powi(2));
        weighted += b.area * q;
        out.torque += b.torque * q;
        out.thrust += b.thrust * q;
    }
    out.wind_factor = (weighted / d.area.max(1e-9)).sqrt();
    if d.spec.bearing {
        out.fixed = 0.6;
    } else {
        let mu = 0.25;
        out.fixed = 0.15 + mu * 4. * d.mass * WEIGHT;
        // Front rotor rubs one face. The rear can rub the middle spacer
        // as well as the fixed shoulder carrying the combined thrust.
        out.friction = mu * 5.375 * (out.thrust + 2. * upstream.map_or(0., |(_, thrust)| thrust));
    }
    out
}

fn stats(d: &Disc, drive: &Drive, wind: f64, name: &str, warnings: &mut Vec<String>) -> Value {
    let v2 = wind * wind;
    let solidity = d.area / (PI * ((d.spec.diameter * 0.5).powi(2) - HUB * HUB));
    let direction = if drive.torque.abs() < 1e-12 {
        "none"
    } else if drive.torque > 0. {
        "CCW"
    } else {
        "CW"
    };
    let b = bend(d, v2);
    if !drive.starts(v2) {
        warnings.push(format!(
            "{name} may stall at this wind. Check breakaway friction."
        ));
    } else if drive.start_with_drag(2.).is_none_or(|v| wind <= v) {
        let fit = if d.spec.bearing {
            "tight bearings"
        } else {
            "a tight printed bore"
        };
        warnings.push(format!(
            "{name} may stall if drag doubles. Check for rubbing and {fit}."
        ));
    }
    if drive.torque * d.spec.hand <= 0. {
        warnings.push(format!("{name} lacks drive in the intended direction."));
    }
    if drive.wind_factor < 0.85 {
        warnings.push(format!(
            "{name} estimated inflow is {:.0}% of free wind. A smaller front rotor can help.",
            100. * drive.wind_factor
        ));
    }
    if solidity > 0.8 {
        warnings.push(format!(
            "{name} covers over 80% of its annulus. Check airflow through the openings."
        ));
    }
    if b.stress > 5. {
        warnings.push(format!(
            "{name} bending exceeds the 5 MPa review threshold near radius {:.1} mm.",
            b.weak
        ));
    }
    if b.tip > 0.1 * (d.spec.diameter / 2. - HUB) {
        warnings.push(format!("{name} flex exceeds the small-deflection screen."));
    }
    let sensitivity: Vec<_> = [2., 4., 6., 10., 15.]
        .iter()
        .map(|&v| {
            let case = bend(d, v * v);
            json!({"wind_m_s":v,"torque_nmm":drive.torque*v*v,"starts":drive.starts(v*v),
            "stress_mpa":case.stress,"tip_mm":case.tip})
        })
        .collect();
    json!({"mass_g":d.mass,"solidity":solidity,"wind_factor":drive.wind_factor,
        "torque_nmm":drive.torque*v2,"rotation":direction,"resistance_nmm":drive.resistance(v2),
        "start_m_s":drive.start(),"starts":drive.starts(v2),"thrust_n":drive.thrust*v2,
        "start_low_drag_m_s":drive.start_with_drag(0.5),"start_high_drag_m_s":drive.start_with_drag(2.),
        "stress_mpa":b.stress,"tip_mm":b.tip,"play_mm":play(d),"compliance_factor":compliance_factor(d.spec),
        "weak_radius_mm":b.weak,"sensitivity":sensitivity})
}

// Small-angle tip motion from bore clearance across the effective journal length.
fn play(d: &Disc) -> f64 {
    if d.spec.bearing {
        0.
    } else {
        d.spec.diameter * 0.5 * d.spec.fit / 13.2
    }
}

// Downwind rotor vs. the stock yoke face or the outer sleeve of the mast.
// Combine the nearest blade face with full tip motion at any clocking.
fn stock_mount_margin(d: &Disc, wind: f64, keyed: bool) -> f64 {
    let standoff = if d.spec.diameter * 0.5 >= 84.5 {
        22. - 14.7
    } else {
        8.
    };
    let take_up = if keyed {
        KEY_PLAY
    } else if d.spec.bearing {
        0.
    } else {
        0.2
    };
    standoff + d.underside - take_up - axle_play(d, keyed) - bend(d, wind * wind).tip
}

// 0.30 to the yoke + half of the 0.50 slot clearance. Estimate
// possible race tilt from the 0.10 diametral gap over 6.4 mm of seat.
// Neither value includes print error, creep or internal bearing play.
const KEY_PLAY: f64 = 0.55;
fn axle_play(d: &Disc, keyed: bool) -> f64 {
    if keyed {
        0.5 * d.spec.diameter * 0.10 / 6.4
    } else {
        play(d)
    }
}

fn phase_sweep(
    d: &Disc,
    upstream: Option<(&Disc, f64)>,
    gap: f64,
    wind: f64,
) -> (usize, Option<f64>) {
    let mut starts = 0;
    let mut worst = 0_f64;
    for step in 0..128 {
        let sample = drive_at_phase(d, upstream, gap, 0.5, Some(step));
        if sample.starts(wind * wind) {
            starts += 1;
        }
        worst = worst.max(sample.start().unwrap_or(f64::INFINITY));
    }
    (starts, worst.is_finite().then_some(worst))
}

fn shaft(front: &Disc, rear: Option<&Disc>, gap: f64, axial: f64, keyed: bool) -> (f64, f64) {
    let (dia, modulus): (f64, f64) = if keyed {
        (7.5, E)
    } else if front.spec.bearing {
        (6.4, 200000.)
    } else {
        (7.6, E)
    };
    let outer_hub = if rear.is_some() { 29. + gap } else { 15. };
    let length = outer_hub + if front.spec.bearing { 3.5 } else { 0. };
    let inertia = PI * dia.powi(4) / 64.;
    let (mut moment, mut sag) = (0., 0.);
    let mut add_weight = |mass: f64, x: f64| {
        let weight = WEIGHT * mass;
        moment += weight * x;
        sag += weight * x * x * (3. * length - x) / (6. * modulus * inertia);
    };
    for (d, x) in [(Some(front), outer_hub), (rear, 15.)] {
        if let Some(d) = d {
            add_weight(d.mass, x);
            if d.spec.bearing {
                add_weight(12., x + 3.5);
            }
        }
    }
    (
        moment * dia / (2. * inertia) + 4. * axial / (PI * dia * dia),
        sag,
    )
}

pub fn analyze(
    front: (&Rotor, &Mesh),
    rear: Option<(&Rotor, &Mesh)>,
    gap: f64,
    wind: f64,
) -> Value {
    analyze_axle(front, rear, gap, wind, false)
}

pub fn analyze_axle(
    front: (&Rotor, &Mesh),
    rear: Option<(&Rotor, &Mesh)>,
    gap: f64,
    wind: f64,
    keyed: bool,
) -> Value {
    let mut warnings = Vec::new();
    let f = disc(front);
    let r = rear.map(disc);
    let fd = drive(&f, None, gap, 0.);
    let mut front_stats = stats(&f, &fd, wind, "Front", &mut warnings);
    front_stats["play_mm"] = json!(axle_play(&f, keyed));
    if keyed {
        warnings.push("Printed 608 shaft trial. Fit both the axle and key by hand. The key retains the stack without bolt preload. Check for play and rubbing before light airflow.".to_string());
    }
    let mut axial = fd.thrust;
    let mut clearance = None;
    let rear_stats = r.as_ref().map(|r| {
        let upstream = Some((&f, fd.thrust));
        let rd = drive(r, upstream, gap, 0.5);
        axial += rd.thrust;
        let mut value = stats(r, &rd, wind, "Rear", &mut warnings);
        value["play_mm"]=json!(axle_play(r,keyed));
        value["start_clear_m_s"] = json!(drive(r, upstream, gap, 0.).start());
        let deep = drive(r, upstream, gap, 1.);
        value["start_deep_shadow_m_s"] = json!(deep.start());
        if f.spec.hand*r.spec.hand > 0. {
            warnings.push("Both rotors turn the same way. Swirl can reduce rear drive more than this estimate allows. Try opposing rotation.".to_string());
        } else if rd.starts(wind*wind) && !deep.starts(wind*wind) {
            warnings.push("The rear may stall in a deeper wake. Reduce the front size or increase the pitch.".to_string());
        }
        let (starts, worst) = phase_sweep(r, upstream, gap, wind);
        value["phase_start_fraction"] = json!(starts as f64 / 128.);
        value["start_worst_phase_m_s"] = json!(worst);
        if rd.starts(wind * wind) && starts < 128 {
            warnings.push(format!(
                "Rear clears friction in {starts} of 128 positions. Test several angles."
            ));
        }
        if f.spec.hand*r.spec.hand < 0. && rd.torque * fd.torque >= 0. {
            warnings.push("The two aerodynamic torques do not oppose each other.".to_string());
        }
        let take_up = if keyed {KEY_PLAY} else if f.spec.bearing {0.} else {0.4};
        let margin =
            gap - take_up - bend(&f, wind * wind).tip - bend(r, wind * wind).tip - axle_play(&f,keyed) - axle_play(r,keyed);
        clearance = Some(margin);
        if margin <= 0. {
            warnings.insert(0,format!(
                "Collision risk ({margin:.1} mm margin). Increase spacing or stiffness before testing."
            ));
        } else if margin <= 2. {
            warnings.insert(0,format!(
                "Tight rotor gap ({margin:.1} mm margin). Increase spacing and verify free travel."
            ));
        }
        value
    });
    let (stress, sag) = shaft(&f, r.as_ref(), gap, axial * wind * wind, keyed);
    let mount_margin = stock_mount_margin(r.as_ref().unwrap_or(&f), wind, keyed);
    if mount_margin <= 0. {
        warnings.insert(0,format!(
            "Possible stock mount contact ({mount_margin:.1} mm estimated margin). Reduce span or stiffen the blades."
        ));
    } else if mount_margin <= 2. {
        warnings.insert(0,format!(
            "Stock mount clearance may be tight ({mount_margin:.1} mm estimated). Check the full sweep."
        ));
    }
    if (keyed || !f.spec.bearing) && stress > 5. {
        warnings.push("Printed axle stress exceeds the 5 MPa review threshold.".to_string());
    }
    json!({"wind_m_s":wind,"gap_mm":gap,"clearance_margin_mm":clearance,"stock_mount_margin_mm":mount_margin,"front":front_stats,"rear":rear_stats,
        "shaft_stress_mpa":stress,"shaft_deflection_mm":sag,"warnings":warnings})
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Rotor {
        Rotor {
            style: "sunflower".into(),
            diameter: 180.,
            count: 10,
            pitch: 25.,
            sweep: 40.,
            thickness: 2.,
            hand: 1.,
            bearing: true,
            fit: 0.25,
        }
    }

    fn near(a: f64, b: f64) {
        assert!(
            (a - b).abs() < 1e-9 * (1. + b.abs()),
            "got {a}, expected {b}"
        );
    }

    #[test]
    fn plate_with_known_pitch() {
        // 40 x 10 mm projected plate sheared by z=y/2. Vertical walls have zero flux.
        let p = example();
        let m = Mesh {
            vertices: vec![
                [20., -5., 5.],
                [60., -5., 5.],
                [60., 5., 10.],
                [20., 5., 10.],
                [20., -5., 3.],
                [60., -5., 3.],
                [60., 5., 8.],
                [20., 5., 8.],
            ],
            triangles: vec![[0, 1, 2], [0, 2, 3], [4, 6, 5], [4, 7, 6]],
        };
        let d = disc((&p, &m));
        let drive = drive(&d, None, 0., 0.);
        near(d.area, 400.);
        near(d.mass, 800. * DENSITY);
        near(drive.thrust, 400. * Q / 1.25);
        near(drive.torque, 40. * 0.5 * drive.thrust);
        near(drive.start().unwrap().powi(2) * drive.torque, 0.6);
    }

    #[test]
    fn overlap_sweep_matches_half_disc() {
        let p = example();
        let band = Band {
            area: 0.5 * PI * (20_f64.powi(2) - 18_f64.powi(2)),
            torque: 1.,
            mask: u64::MAX as u128,
            ..Default::default()
        };
        let d = Disc {
            spec: &p,
            bands: vec![band],
            mass: 0.,
            blades: 0.,
            area: band.area,
            hub_drag: 0.,
            underside: 0.,
        };
        let front = Some((&d, 0.));
        let aligned = drive_at_phase(&d, front, 8., 0.5, Some(0));
        let apart = drive_at_phase(&d, front, 8., 0.5, Some(64));
        near(apart.torque, 1.);
        near(
            0.5 * (aligned.torque + apart.torque),
            drive(&d, front, 8., 0.5).torque,
        );
        near(apart.start_with_drag(2.).unwrap().powi(2), 1.2);
        let (starts, worst) = phase_sweep(&d, front, 8., 1.);
        assert!(starts > 0 && starts < 128);
        near(worst.unwrap(), aligned.start().unwrap());
    }

    #[test]
    fn curved_vane_adjustment_is_sweep_sensitive() {
        let mut p = Rotor {
            style: "spiral".into(),
            diameter: 180.,
            pitch: 22.5,
            thickness: 2.4,
            sweep: 50.,
            count: 10,
            ..example()
        };
        near(compliance_factor(&p), 1.25 * 1.0578353_f64.exp());
        p.sweep = 0.;
        let straight = compliance_factor(&p);
        p.sweep = 100.;
        assert!(straight >= 1. && compliance_factor(&p) > 8. * straight);
        p.style = "sunflower".into();
        near(compliance_factor(&p), 1.);
        p.style = "optical".into();
        near(compliance_factor(&p), 1.25);
    }

    #[test]
    fn uniform_cantilever_matches_closed_form() {
        let p = example();
        let length = p.diameter / 2. - HUB;
        let width = 10.;
        let t = p.thickness;
        let load = 0.01; // N/mm per blade
        let band = Band {
            area: width * DR * p.count as f64,
            load: load * DR * p.count as f64,
            ..Default::default()
        };
        let d = Disc {
            spec: &p,
            bands: vec![band; (length / DR) as usize],
            mass: 0.,
            blades: 0.,
            area: length * width * p.count as f64,
            hub_drag: 0.,
            underside: 0.,
        };
        let res = bend(&d, 1.);
        near(res.stress, 3. * load * length.powi(2) / (width * t * t));
        near(
            res.tip,
            load * length.powi(4) / (8. * E * width * t.powi(3) / 12.),
        );
        near(res.weak, HUB);
    }

    #[test]
    fn paired_rotors_reverse_and_shadow() {
        let a = example();
        let b = Rotor {
            hand: -1.,
            ..a.clone()
        };
        let ma = crate::rotor::build(&a).unwrap();
        let mb = crate::rotor::build(&b).unwrap();
        let f = disc((&a, &ma));
        let r = disc((&b, &mb));
        let clear = drive(&f, None, 8., 0.);
        near(clear.torque, -drive(&r, None, 8., 0.).torque);
        assert!(clear.torque > 0.);
        assert!(f.mass > f.blades && f.blades > 0.);
        let shadow = drive(&r, Some((&f, clear.thrust)), 8., 0.5);
        assert!(shadow.torque < 0. && shadow.torque.abs() < clear.torque);
        let far = drive(&r, Some((&f, clear.thrust)), 100., 0.5);
        assert!(far.wind_factor > shadow.wind_factor && far.wind_factor < 1.);
        let pair = analyze((&a, &ma), Some((&b, &mb)), 8., 4.);
        let rear = &pair["rear"];
        assert_eq!(rear["rotation"], "CW");
        near(
            rear["sensitivity"][0]["torque_nmm"].as_f64().unwrap() * 4.,
            rear["torque_nmm"].as_f64().unwrap(),
        );
        let still = analyze((&a, &ma), None, 8., 0.);
        assert!(still["rear"].is_null());
        assert_eq!(still["front"]["starts"], false);
        assert_eq!(still["front"]["thrust_n"], 0.);
    }

    #[test]
    fn stock_mount_uses_nearest_rotor_in_single_and_twin_cases() {
        let p = Rotor {
            diameter: 240.,
            bearing: false,
            fit: 0.65,
            thickness: 1.6,
            ..example()
        };
        let b = Rotor {
            hand: -1.,
            diameter: 120.,
            ..p.clone()
        };
        let front = crate::rotor::build(&p).unwrap();
        let rear = crate::rotor::build(&b).unwrap();
        let single = analyze((&p, &front), None, 18., 15.);
        let double = analyze((&p, &front), Some((&b, &rear)), 18., 15.);
        assert!(single["stock_mount_margin_mm"].as_f64().unwrap() < 0.);
        assert!(single["warnings"][0]
            .as_str()
            .unwrap()
            .contains("stock mount"));
        let small = disc((&b, &rear));
        near(
            double["stock_mount_margin_mm"].as_f64().unwrap(),
            8. + small.underside - 0.2 - play(&small) - bend(&small, 225.).tip,
        );
    }

    #[test]
    fn printed_clearance_includes_axial_takeup_and_both_tilts() {
        let p = Rotor {
            diameter: 240.,
            bearing: false,
            fit: 0.5,
            ..example()
        };
        let b = Rotor {
            hand: -1.,
            ..p.clone()
        };
        let front = crate::rotor::build(&p).unwrap();
        let rear = crate::rotor::build(&b).unwrap();
        let report = analyze((&p, &front), Some((&b, &rear)), 8., 4.);
        let expected =
            8. - 0.4 - 240. * 0.5 / 13.2 - 2. * report["front"]["tip_mm"].as_f64().unwrap();
        near(report["clearance_margin_mm"].as_f64().unwrap(), expected);
        assert!(report["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|w| w.as_str().unwrap().starts_with("Collision risk")));
    }

    #[test]
    fn printed_axle_and_thrust_can_prevent_start() {
        let p = Rotor {
            bearing: false,
            ..example()
        };
        let m = crate::rotor::build(&p).unwrap();
        let f = disc((&p, &m));
        let fd = drive(&f, None, 8., 0.);
        assert!(fd.friction > 0.);
        let below = drive(&f, Some((&f, 1.)), 8., 0.5);
        assert!(below.start().is_none() && !below.starts(100.));
        let (_, sag) = shaft(&f, None, 8., 0., false);
        near(
            sag,
            f.mass * WEIGHT * 15_f64.powi(3) / (3. * E * PI * 7.6_f64.powi(4) / 64.),
        );
    }
}
