//! WindCraft mounting kit. Coordinates in mm. Wind arrives from +Z.
//! Front and rear refer to the upwind and downwind faces, respectively.

mod base;
mod carriage;
mod drive;
mod key;
mod skin;
#[cfg(test)]
mod tests;

use crate::{Mesh, Part};
use drive::Fastener;
use skin::{map_mesh, P};

pub(crate) const TAIL_KEY_CENTRES: [f64; 2] = carriage::KEY_Y;
pub(crate) const TAIL_KEY_HALF_SIZE: [f64; 2] = [key::HALF_DEPTH, key::HALF_WIDTH];

const FOREST: &str = "#154C4A";
const MINT: &str = "#67AE91";
const GOLD: &str = "#F3AF33";
const METAL: &str = "#ABBABD";
const X: P = [1.0, 0.0, 0.0];
const Y: P = [0.0, 1.0, 0.0];
const Z: P = [0.0, 0.0, 1.0];
const DOWN: P = [0.0, -1.0, 0.0];
const BACK: P = [0.0, 0.0, -1.0];

#[derive(Clone, Debug)]
pub struct Mount {
    pub double: bool,
    pub bearing: bool,
    pub keyed: bool,
    pub gap: f64,
    pub base: String,
    pub diameter: f64,
    pub tail: String,
}

#[derive(Default)]
struct Pieces(Vec<Part>);

impl Pieces {
    fn print(&mut self, name: &str, m: Mesh, color: &str, print: P) {
        self.0.push(Part {
            name: name.into(),
            mesh: m,
            color: color.into(),
            hardware: false,
            print,
        });
    }
    fn buy(&mut self, name: &str, m: Mesh) {
        self.0.push(Part {
            name: name.into(),
            mesh: m,
            color: METAL.into(),
            hardware: true,
            print: Z,
        });
    }
    fn drive(&mut self, m: &Mount, air: bool) -> Result<(), String> {
        let front = if m.double { 14.0 + m.gap } else { 0.0 };
        let tip = front + 14.0;
        if m.bearing {
            // 1.6 washer + 8 locknut + 2.4 protrusion beyond the yoke at -36.
            let length = if m.double { 100.0 } else { 70.0 };
            let head = length - 48.0;
            let axle = Fastener {
                x: 0.0,
                y: 0.0,
                thickness: 8.0,
            };
            self.print("Rear 608 support", drive::support(0.0, false)?, MINT, Z);
            if m.double {
                self.print("Middle 608 support", drive::support(front, true)?, MINT, Z);
                self.buy("Rear W 608-2RS1", drive::bearing(0.0)?);
            }
            self.print("608 nose cap", drive::nose(tip, head, true)?, GOLD, BACK);
            self.buy("Front W 608-2RS1", drive::bearing(front)?);
            if m.keyed {
                if !air {
                    return Err("The printed 608 shaft needs a support-free design.".into());
                }
                self.print("D7.9 printed axle", key::bearing_axle(head)?, FOREST, X);
                return self.axle_key();
            }
            self.buy(
                &format!("M8x{length} axle bolt DIN 931"),
                axle.bolt(head, length)?,
            );
            self.buy("M8 washer ISO 7089", axle.washer(-36.0)?);
            self.buy("M8 locknut DIN 985", axle.nut(-37.6)?);
        } else {
            let head = tip + 6.6;
            self.print("Rear thrust sleeve", drive::thrust(-8.0, -0.2)?, MINT, Z);
            if m.double {
                self.print(
                    "Middle thrust sleeve",
                    drive::thrust(14.2, front - 0.2)?,
                    MINT,
                    Z,
                );
            }
            self.print(
                "Plain nose cap",
                drive::nose(tip + 0.2, head, false)?,
                GOLD,
                BACK,
            );
            self.print("D8 printed axle", key::axle(head, air)?, FOREST, X);
            self.axle_key()?;
        }
        Ok(())
    }

    fn axle_key(&mut self) -> Result<(), String> {
        self.print(
            "Axle key",
            map_mesh(key::keeper(4.0)?, |[x, y, z]| [x, y, z + key::AXLE]),
            GOLD,
            Z,
        );
        Ok(())
    }

    fn clamp(&mut self, air: bool) -> Result<(), String> {
        self.print("Clamp fixed jaw", base::jaw(true, air)?, FOREST, Y);
        self.print("Clamp rear jaw", base::jaw(false, air)?, FOREST, Z);
        for (side, x) in [("Left", -base::CLAMP_X), ("Right", base::CLAMP_X)] {
            let screw = Fastener {
                x,
                y: base::CLAMP_Y,
                thickness: 6.0,
            };
            self.buy(
                &format!("{side} M6x80 bolt DIN 933"),
                screw.bolt(-9.4, 80.0)?,
            );
            self.buy(
                &format!("{side} front M6 washer ISO 7089"),
                screw.washer(-9.4)?,
            );
            self.buy(
                &format!("{side} rear M6 washer ISO 7089"),
                screw.washer(-75.0)?,
            );
            self.buy(&format!("{side} M6 locknut DIN 985"), screw.nut(-76.6)?);
        }
        Ok(())
    }
}

pub fn build(m: &Mount) -> Result<Vec<Part>, String> {
    assemble(m, false, 20.0, true)
}

/// Mount for the support-free kit. Keep all print normals, purchased parts,
/// names and assembly stations compatible with the original kit.
pub fn build_air(m: &Mount) -> Result<Vec<Part>, String> {
    build_air_pole(m, 20.0)
}

/// Use the measured outside diameter of the round pole. The stake and
/// clamp plugs retain their own standard seat regardless of this setting.
pub fn build_air_pole(m: &Mount, pole_mm: f64) -> Result<Vec<Part>, String> {
    assemble(
        m,
        true,
        pole_mm,
        matches!(m.tail.as_str(), "leaf" | "arrow"),
    )
}

pub(crate) fn assemble(
    m: &Mount,
    air: bool,
    pole_mm: f64,
    veins: bool,
) -> Result<Vec<Part>, String> {
    if !(8.0..=18.0).contains(&m.gap) || !(120.0..=240.0).contains(&m.diameter) {
        return Err("Use an 8 to 18 mm gap and 120 to 240 mm rotor diameter.".into());
    }
    let pole_mm = if m.base == "pole" { pole_mm } else { 20.0 };
    if !(12.0..=32.0).contains(&pole_mm) {
        return Err("Use a pole outside diameter from 12 to 32 mm.".into());
    }
    let socket = base::Socket::new(pole_mm);
    let mut pieces = Pieces::default();
    pieces.drive(m, air)?;
    pieces.print("Swivel yoke", carriage::yoke(air)?, FOREST, Y);
    pieces.0.push(tail_part(&m.tail, m.diameter, air, veins)?);
    for (name, h) in ["Lower tail key", "Upper tail key"]
        .into_iter()
        .zip(carriage::KEY_Y)
    {
        let k = map_mesh(key::keeper(carriage::CHEEK)?, |[x, y, z]| {
            [x, y + h, z - 46.0]
        });
        pieces.print(name, k, GOLD, Z);
    }
    pieces.print(
        &format!("Mast and {pole_mm}mm socket"),
        base::mast(air, socket)?,
        FOREST,
        Y,
    );
    for (label, r, h) in [
        ("Swivel key", key::SPINDLE, key::YAW),
        ("Socket key", socket.sleeve(), socket.key_axis()),
    ] {
        let k = map_mesh(key::keeper(r)?, |[x, y, z]| [x, y, z + h]);
        pieces.print(label, key::upright(k), GOLD, Y);
    }
    match m.base.as_str() {
        "pole" => pieces.buy(
            &format!("{pole_mm}mm pole sample 6mm cross hole"),
            base::pole(socket)?,
        ),
        "stake" => pieces.print("Ground stake", base::stake(air)?, FOREST, DOWN),
        "clamp" => pieces.clamp(air)?,
        _ => return Err("Choose a pole, stake or clamp mount.".into()),
    }
    Ok(pieces.0)
}

/// One source for the fitted part, single-vane reprints and Workshop models.
pub(crate) fn tail_part(
    token: &str,
    diameter: f64,
    air: bool,
    veins: bool,
) -> Result<Part, String> {
    let (name, mesh, colour) = match token {
        "leaf" => (
            "Leaf tail".into(),
            carriage::fin(diameter, true, veins)?,
            MINT,
        ),
        "arrow" => (
            "Arrow tail".into(),
            carriage::fin(diameter, false, veins)?,
            MINT,
        ),
        _ if air => {
            let d = crate::tail::Design::parse(token)?;
            let loops = d.loops()?;
            let mesh = if veins {
                crate::vanes::embossed(&loops, &crate::vein_paths::paths(&loops, &[])?)?
            } else {
                crate::vanes::mesh(&loops)?
            };
            (d.body(), mesh, d.hex())
        }
        _ => return Err("Choose a leaf or arrow tail.".into()),
    };
    Ok(Part {
        name,
        mesh,
        color: colour.into(),
        print: X,
        hardware: false,
    })
}
