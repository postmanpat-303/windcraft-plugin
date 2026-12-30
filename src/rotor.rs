//! Indexed wind rotor construction. All dimensions in millimetres. Model the
//! positive hand first, then reflect the entire solid for the opposite hand.
use crate::Mesh;
use std::f64::consts::TAU;

mod air;
mod honeycomb;
mod hub;
mod petals;
mod sheet;
mod spokes;

#[cfg(test)]
mod tests;

use sheet::{Pair, Sheet};

const HUB: f64 = 18.0;
const HEIGHT: f64 = 14.0;
const MID: f64 = HEIGHT * 0.5;
const ROOT_FRACTION: f64 = 0.72;

#[derive(Clone, Debug)]
pub struct Rotor {
    pub style: String,
    pub diameter: f64,
    pub count: usize,
    pub pitch: f64,
    pub sweep: f64,
    pub thickness: f64,
    pub hand: f64,
    pub bearing: bool,
    /// Total diametral allowance, including any printer compensation.
    pub fit: f64,
}

impl Rotor {
    fn sector(&self) -> f64 {
        TAU / self.count as f64
    }

    fn span(&self) -> f64 {
        self.diameter * 0.5 - HUB
    }

    fn root_wall(&self) -> f64 {
        (self.thickness * 1.6).max(3.2)
    }

    fn validate(&self) -> Result<(), String> {
        for (name, value, low, high) in [
            ("diameter", self.diameter, 120.0, 240.0),
            ("thickness", self.thickness, 1.6, 3.2),
            ("pitch", self.pitch, 10.0, 35.0),
            ("sweep", self.sweep, 0.0, 100.0),
            ("fit", self.fit, 0.0, 1.0),
        ] {
            if !(low..=high).contains(&value) {
                return Err(format!("Rotor {name} must be in {low}..{high}"));
            }
        }
        if !(5..=20).contains(&self.count) {
            return Err("Rotor count must be in 5..20".into());
        }
        if self.hand.abs() != 1.0 {
            return Err("Rotor hand must be +1 or -1".into());
        }
        Ok(())
    }
}

fn smooth(x: f64) -> f64 {
    let t = x.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + t * (b - a)
}

/// A circular station in a blade. The end sections remain flat at the hub,
/// and the slope is limited to preserve a printable wall on swept vanes.
struct Station {
    r: f64,
    center: f64,
    arc: f64,
    rise: f64,
    half_wall: f64,
    camber: f64,
}

impl Station {
    fn new(p: &Rotor, u: f64, offset: f64, derivative: f64, width: f64) -> Self {
        let r = HUB + p.span() * u;
        let eased = smooth((r - HUB) / (p.span() * 0.22).min(14.0));
        let pitch = p.pitch.to_radians();
        let stretch = (r * derivative / p.span()).hypot(1.0);
        Self {
            r,
            center: offset,
            arc: width * p.sector(),
            rise: pitch.tan() * eased / stretch,
            half_wall: 0.5 * mix(p.root_wall(), p.thickness / pitch.cos(), eased),
            // Pull the crown down on narrow tips. A fixed-height camber
            // would create a crease as the two sides approach each other.
            camber: eased * (0.038 * r * p.sector() * width / stretch).min(0.65),
        }
    }

    /// v runs across the chord from -1 to +1. Saturation keeps even a broad
    /// low-count petal within its rotor's axial clearance.
    fn elevation(&self, v: f64) -> f64 {
        let phi = 0.5 * self.arc * v;
        let a = MID - self.half_wall - 0.95;
        let camber = self.camber * (1.0 - v * v);
        MID + a * (self.rise * self.r * phi / a).tanh() + camber
    }

    fn vertex(&self, s: &mut Sheet, angle: f64, v: f64) -> Pair {
        let phi = 0.5 * self.arc * v;
        s.pair(
            self.r,
            angle + self.center + phi,
            self.elevation(v),
            self.half_wall,
        )
    }
}

fn footprint(p: &Rotor) -> Result<(Sheet, Vec<Vec<Pair>>), String> {
    let mut s = Sheet::default();
    let roots = match p.style.as_str() {
        "honeycomb" => honeycomb::draw(p, &mut s)?,
        "web" => spokes::web(p, &mut s)?,
        "snowflake" => spokes::snowflake(p, &mut s)?,
        "sunflower" | "spiral" | "optical" | "rose" | "toroidal" => petals::draw(p, &mut s)?,
        name => return Err(format!("Unknown rotor style {name}")),
    };
    Ok((s, roots))
}

fn generate(p: &Rotor) -> Result<Mesh, String> {
    let (s, roots) = footprint(p)?;
    let mut mesh = s.close(&roots)?;
    hub::attach(p, &mut mesh, &roots);
    Ok(mesh)
}

pub fn build(p: &Rotor) -> Result<Mesh, String> {
    p.validate()?;
    Ok(oriented(generate(p)?, p.hand))
}

pub fn build_air(p: &Rotor) -> Result<Mesh, String> {
    air::validate(p)?;
    Ok(oriented(air::generate(p)?, p.hand))
}

/// Check the actual vane triangles in print orientation. Count bed contact
/// outside the hub, then find the shallowest unsupported underside. The axial
/// seat and the fitting bridges are separate from this blade-only criterion.
pub(crate) fn print_metrics(mesh: &Mesh) -> Result<(f64, f64), String> {
    let mut bed = 0.;
    let mut cosine = 0_f64;
    for tri in &mesh.triangles {
        let pts = tri.map(|k| mesh.vertices[k as usize]);
        let [a, b, c] = pts;
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let z = u[0] * v[1] - u[1] * v[0];
        if z >= -1e-7
            || pts
                .iter()
                .all(|p| p[0] * p[0] + p[1] * p[1] <= (HUB + 1e-6).powi(2))
        {
            continue;
        }
        if pts.iter().all(|p| p[2] < 1e-7) {
            bed -= z * 0.5;
            continue;
        }
        let x = u[1] * v[2] - u[2] * v[1];
        let y = u[2] * v[0] - u[0] * v[2];
        cosine = cosine.max(-z / (x * x + y * y + z * z).sqrt());
    }
    let angle = cosine.clamp(0., 1.).acos().to_degrees();
    if bed <= 0. || angle < 49.99 {
        return Err(
            "Blade print check failed. Choose a steeper fin or less curve and rebuild.".into(),
        );
    }
    Ok((bed, angle))
}

fn oriented(mut mesh: Mesh, hand: f64) -> Mesh {
    if hand < 0.0 {
        for v in &mut mesh.vertices {
            v[1] = -v[1];
        }
        for t in &mut mesh.triangles {
            t.swap(1, 2);
        }
    }
    mesh
}
