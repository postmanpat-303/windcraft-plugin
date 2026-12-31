//! Project-level Snapmaker U1 export. Only committed Air recipes may reach
//! this path. Build from the same generator, independent of the visible pose,
//! plate selection and purchased assembly references.
pub(crate) mod archive;
mod art;
mod live_bed;
mod model;
pub mod output;
pub mod portable;
pub(crate) mod share;
pub mod vane_art;
pub use crate::live::Vane;

use crate::{build, parts::samples, Mesh, Part, Settings};
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Scope {
    #[default]
    All,
    Rotors,
    Front,
    Rear,
    Mount,
    Vane,
    Share,
    Axle,
    Fit,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Options {
    pub scope: Scope,
    pub fits: bool,
    pub spares: bool,
    /// Optional 2 mm outer rotor brim. Never inherited from the U1 preset.
    pub brim: bool,
    /// Independent adhesion setting for tall or narrow mount parts.
    pub stabilize: bool,
    pub name: String,
    /// Validated in-process CAD data. Never take meshes from dialog values.
    #[serde(skip)]
    pub custom: Option<Vane>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            scope: Scope::All,
            fits: true,
            spares: true,
            brim: false,
            stabilize: true,
            name: String::new(),
            custom: None,
        }
    }
}

pub struct Project {
    pub bytes: Vec<u8>,
    pub plates: Vec<String>,
    pub objects: usize,
    pub name: String,
    pub rotor_brim: Option<bool>,
    pub fitting_brim: Option<bool>,
}

pub const LIMIT: usize = 1_048_576;
pub const NEED_AIR: &str = "Rebuild this design in WindCraft before exporting plates. Earlier raised blades need supports and cannot be exported here.";

struct Item {
    name: String,
    mesh: Mesh,
    xy: [f64; 2],
    slot: usize,
    brim: u8,
    walls: u8,
    half_z: f64,
    rotor: bool,
}

#[derive(Default)]
struct Bed {
    title: String,
    items: Vec<Item>,
}

impl Bed {
    fn add(
        &mut self,
        mut p: Part,
        xy: [f64; 2],
        slot: usize,
        brim: u8,
        walls: u8,
        rotor: bool,
    ) -> Result<(), String> {
        if p.hardware || p.mesh.vertices.is_empty() || p.mesh.triangles.is_empty() {
            return Err(format!("{} is not a printable part.", p.name));
        }
        let (lo, hi) = p.mesh.bbox();
        if lo[2].abs() > 1e-5 || hi[2] <= 0. || hi[2] > 270. {
            return Err(format!("Check the print orientation of {}.", p.name));
        }
        let mut half = [0.; 2];
        for i in 0..2 {
            half[i] = (hi[i] - lo[i]) * 0.5 + f64::from(brim);
            if (xy[i] - [135.5, 136.][i]).abs() + half[i] > 130. {
                return Err(format!("{} is too close to the U1 bed edge.", p.name));
            }
        }
        for item in &self.items {
            let (a, b) = item.mesh.bbox();
            if (0..2).all(|i| {
                (item.xy[i] - xy[i]).abs()
                    < half[i] + (b[i] - a[i]) * 0.5 + f64::from(item.brim) + 4.
            }) {
                return Err(format!(
                    "{} and {} need more print clearance.",
                    p.name, item.name
                ));
            }
        }
        for v in &mut p.mesh.vertices {
            v[0] -= (lo[0] + hi[0]) * 0.5;
            v[1] -= (lo[1] + hi[1]) * 0.5;
            v[2] -= lo[2];
        }
        self.items.push(Item {
            name: p.name,
            mesh: p.mesh,
            xy,
            slot,
            brim,
            walls,
            half_z: (hi[2] - lo[2]) * 0.5,
            rotor,
        });
        Ok(())
    }
}

pub fn suggested_name(s: &Settings) -> String {
    format!(
        "{}{} {}mm {}",
        if s.double { "Double " } else { "" },
        s.style,
        s.diameter.round(),
        if s.keyed {
            "608 Keyed"
        } else if s.bearing {
            "608"
        } else {
            "Plain"
        }
    )
}

pub fn job_name(s: &Settings, o: &Options) -> Result<String, String> {
    let name = o.name.trim();
    let name = name.strip_suffix(".3mf").unwrap_or(name).trim();
    if name.len() > 56
        || !name
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
    {
        return Err("Use a short name with letters, numbers, spaces, hyphens or underscores. Leave out folders and extensions.".into());
    }
    let mut name =
        if name.is_empty() && o.custom.is_some() && matches!(o.scope, Scope::Vane | Scope::Share) {
            "Custom vane".into()
        } else if name.is_empty() {
            if matches!(o.scope, Scope::Vane | Scope::Share) {
                s.vane()?.map(|d| d.title()).unwrap_or_else(|| {
                    if s.tail == "arrow" {
                        "Arrow".into()
                    } else {
                        "Leaf".into()
                    }
                })
            } else {
                suggested_name(s)
            }
        } else {
            name.to_string()
        };
    name.push_str(match o.scope {
        Scope::All => "",
        Scope::Rotors => " - Rotors",
        Scope::Front => " - Front",
        Scope::Rear => " - Rear",
        Scope::Mount => " - Mount",
        Scope::Vane => " - Tail vane",
        Scope::Share => " - Workshop vane",
        Scope::Axle => " - Printed axle",
        Scope::Fit => " - Fit",
    });
    Ok(name)
}

fn plan(s: &Settings, o: &Options) -> Result<Vec<Bed>, String> {
    if !s.air() {
        return Err(NEED_AIR.into());
    }
    s.validate()?;
    if matches!(o.scope, Scope::Vane | Scope::Share) {
        if s.base == "none" {
            return Err("Choose a mount in WindCraft and rebuild to include a tail vane.".into());
        }
        if let Some(v) = &o.custom {
            return live_bed::layout(v, vec![]);
        }
        if o.scope == Scope::Share && s.vane()?.is_none() {
            return Err(share::CHOOSE.into());
        }
        let mut p = crate::mount::tail_part(&s.tail_token(), s.diameter, true, s.veins())?;
        let place = crate::parts::Placement::of(&p);
        for v in &mut p.mesh.vertices {
            *v = place.transform(*v);
        }
        let mut bed = Bed {
            title: format!("01 {}", p.name),
            items: Vec::new(),
        };
        bed.add(p, [135.5, 136.], 3, 0, 5, false)?;
        return Ok(vec![bed]);
    }
    if o.scope == Scope::Rear && !s.double {
        return Err("This design has one rotor. Choose Front or Complete kit.".into());
    }
    if o.scope == Scope::Mount && s.base == "none" {
        return Err("Choose a mount in WindCraft and rebuild first.".into());
    }
    if o.scope == Scope::Axle && !s.printed_axle() {
        return Err(if s.base == "none" {
            "Choose a mount in WindCraft to include a printed axle."
        } else {
            "This design uses a steel bolt. Select Print 608 axle in WindCraft and rebuild before exporting the shaft."
        }.into());
    }
    let mut beds: Vec<Bed> = [
        "Fit samples",
        "Front",
        "Rear",
        "Tail and spacers",
        "Mast and yoke",
        "Clamp",
        "Nose and keys",
    ]
    .into_iter()
    .map(|title| Bed {
        title: title.into(),
        items: Vec::new(),
    })
    .collect();
    if o.scope == Scope::Fit || (o.scope == Scope::All && o.fits) {
        beds[0].title = if s.bearing {
            "608 fit samples"
        } else {
            "Axle fit samples"
        }
        .into();
        for slot in 1..=if s.double { 2 } else { 1 } {
            for (i, mut p) in samples(s).into_iter().enumerate() {
                p.name = format!("{} / {}", if slot == 1 { "Front" } else { "Rear" }, p.name);
                let y = if !s.double {
                    136.
                } else if slot == 1 {
                    112.
                } else {
                    160.
                };
                beds[0].add(p, [93. + 42.5 * i as f64, y], slot, 0, 0, false)?;
            }
        }
    }
    if o.scope != Scope::Fit {
        let print = Settings {
            layout: "print".into(),
            hardware: false,
            bed: 270.,
            margin: 8.,
            plate: 0,
            ..s.clone()
        };
        let kit = build(print, true)?;
        let (mut front, mut rear) = (false, false);
        for p in kit.parts {
            let n = p.name.as_str();
            if o.scope == Scope::Axle {
                if n.ends_with(" printed axle") {
                    beds[6].title = "Printed axle and key".into();
                    beds[6].add(p, [135.5, 145.], 1, 0, 12, false)?;
                } else if n == "Axle key" {
                    if o.spares {
                        let spare = Part {
                            name: format!("Spare / {n}"),
                            ..p.clone()
                        };
                        beds[6].add(spare, [152., 119.], 1, 0, 12, false)?;
                    }
                    beds[6].add(
                        p,
                        [if o.spares { 119. } else { 135.5 }, 119.],
                        1,
                        0,
                        12,
                        false,
                    )?;
                }
                continue;
            }
            let is_front = n.starts_with("Front ");
            if (is_front || n.starts_with("Rear ")) && n.ends_with("CW") {
                if is_front {
                    front = true;
                } else {
                    rear = true;
                }
                if o.scope == Scope::Mount
                    || (o.scope == Scope::Front && !is_front)
                    || (o.scope == Scope::Rear && is_front)
                {
                    continue;
                }
                let slot = if is_front { 1 } else { 2 };
                beds[slot].title = n.replace("toroidal", "open loop");
                beds[slot].add(p, [135.5, 136.], slot, if o.brim { 2 } else { 0 }, 0, true)?;
                continue;
            }
            if !matches!(o.scope, Scope::All | Scope::Mount) {
                continue;
            }
            match n {
                n if n.ends_with(" tail") && o.custom.is_some() => (),
                n if n.ends_with(" tail") => beds[3].add(p, [110., 136.], 3, 0, 5, false)?,
                "Rear 608 support" | "Rear thrust sleeve" => {
                    beds[3].add(p, [222., 107.], 3, 0, 5, false)?
                }
                "Middle 608 support" | "Middle thrust sleeve" => beds[3].add(
                    p,
                    [222., 165.],
                    3,
                    if o.stabilize { 4 } else { 0 },
                    5,
                    false,
                )?,
                n if n.starts_with("Mast and ") && n.ends_with("mm socket") => {
                    if s.base == "pole" {
                        beds[4].title = format!("{} mm mast and yoke", s.pole_mm);
                    }
                    beds[4].add(
                        p,
                        [99.5, 136.],
                        4,
                        if o.stabilize { 6 } else { 0 },
                        5,
                        false,
                    )?;
                }
                "Swivel yoke" => beds[4].add(
                    p,
                    [166.5, 136.],
                    4,
                    if o.stabilize { 4 } else { 0 },
                    5,
                    false,
                )?,
                "Ground stake" => {
                    beds[4].title = "Mast, yoke and stake".into();
                    beds[4].add(
                        p,
                        [224., 136.],
                        4,
                        if o.stabilize { 6 } else { 0 },
                        5,
                        false,
                    )?;
                }
                "Clamp fixed jaw" => beds[5].add(p, [80., 136.], 4, 0, 5, false)?,
                "Clamp rear jaw" => beds[5].add(p, [190., 136.], 4, 0, 5, false)?,
                "608 nose cap" | "Plain nose cap" => {
                    beds[6].add(p, [135.5, 165.], 1, 0, 5, false)?
                }
                "D8 printed axle" | "D7.9 printed axle" => {
                    beds[6].title = "Axle, nose and keys".into();
                    beds[6].add(p, [135.5, 205.], 1, 0, 12, false)?;
                }
                "Socket key" | "Lower tail key" | "Upper tail key" | "Swivel key" | "Axle key" => {
                    let x = match n {
                        "Socket key" => 55.,
                        "Lower tail key" => 100.,
                        "Upper tail key" => 144.,
                        "Swivel key" => 184.,
                        _ => 219.,
                    };
                    let spare = o.spares.then(|| Part {
                        name: format!("Spare / {n}"),
                        ..p.clone()
                    });
                    beds[6].add(p, [x, 128.], 1, 0, 12, false)?;
                    if let Some(sp) = spare {
                        beds[6].add(sp, [x, 105.], 1, 0, 12, false)?;
                    }
                }
                _ => return Err(format!("No U1 position is defined for {n}.")),
            }
        }
        if o.scope == Scope::Axle {
            if beds[6].items.len() != 2 + usize::from(o.spares) {
                return Err("Missing printed shaft or retaining key.".into());
            }
        } else if !front || rear != s.double {
            return Err("The print kit is missing a rotor.".into());
        }
    }
    if let Some(v) = &o.custom {
        if matches!(o.scope, Scope::All | Scope::Mount) {
            // Free the fourth tool for the applied colour if needed.
            if v.has_accent() {
                for bed in &mut beds[4..=5] {
                    for part in &mut bed.items {
                        part.slot = 2;
                    }
                }
            }
            let spacers = std::mem::take(&mut beds[3].items);
            beds.splice(3..4, live_bed::layout(v, spacers)?);
        }
    }
    beds.retain(|b| !b.items.is_empty());
    if beds.is_empty() {
        return Err("No printable parts selected.".into());
    }
    for (i, bed) in beds.iter_mut().enumerate() {
        bed.title = format!("{:02} {}", i + 1, bed.title);
    }
    Ok(beds)
}

pub fn export(s: &Settings, o: &Options) -> Result<Project, String> {
    let name = job_name(s, o)?;
    let beds = plan(s, o)?;
    let objects = beds.iter().map(|b| b.items.len()).sum();
    let items = || beds.iter().flat_map(|b| b.items.iter());
    let rotor_brim = items().find(|i| i.rotor).map(|i| i.brim > 0);
    let fitting_brim = items()
        .find(|i| i.name == "Swivel yoke")
        .map(|i| i.brim > 0);
    let bytes = model::serialize(s, &name, &beds, o.custom.as_ref())?;
    Ok(Project {
        bytes,
        plates: beds.into_iter().map(|b| b.title).collect(),
        objects,
        rotor_brim,
        fitting_brim,
        name,
    })
}
