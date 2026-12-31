//! Both export paths use one catalogue, one print plan and one set of names.
//! A geometry-only 3MF must never inherit U1, material or machine settings.
use super::{job_name, portable, Options, Scope};
use crate::{workshop, Settings};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct Family<'a> {
    id: &'a str,
    label: &'a str,
    app: &'a str,
    #[serde(borrow)]
    beds: Vec<(&'a str, &'a str, f64, f64)>,
}

#[derive(Clone, Debug)]
pub struct Target {
    pub id: &'static str,
    pub label: &'static str,
    pub app: &'static str,
    pub printer: &'static str,
    pub bed: [f64; 2],
}

impl Target {
    pub fn from_values(v: &Value) -> Result<Self, String> {
        if v["scope"] == "share" {
            return Ok(Self {
                id: "share",
                label: "Workshop",
                app: "SolidCraft",
                printer: "",
                bed: [200., 200.],
            });
        }
        let catalog: Vec<Family<'static>> = serde_json::from_str(include_str!("slicers.json"))
            .map_err(|_| "Cannot read the WindCraft printer list.")?;
        let key = v.get("slicer").map_or(Some("u1"), Value::as_str);
        let f = catalog
            .into_iter()
            .find(|f| Some(f.id) == key)
            .ok_or("Choose a slicer from the list.")?;
        let field = format!("bed_{}", f.id);
        let choice = if f.id == "u1" {
            "u1"
        } else {
            v.get(&field)
                .map_or(Some(f.beds[0].0), Value::as_str)
                .ok_or("Choose a printer or bed size.")?
        };
        let (printer, bed) = if choice == "custom" {
            let dimension = |k: &str| {
                v.get(k)
                    .map_or(Some(220.), Value::as_f64)
                    .filter(|n| (120.0..=500.0).contains(n))
                    .map(|n| (n * 100.).round() / 100.)
                    .ok_or("Enter a bed width and depth between 120 and 500 mm.")
            };
            ("Custom", [dimension("size_x")?, dimension("size_y")?])
        } else {
            let &(_, title, w, h) = f
                .beds
                .iter()
                .find(|row| row.0 == choice)
                .ok_or("Choose a bed from the selected slicer’s list.")?;
            (title, [w, h])
        };
        Ok(Self {
            id: f.id,
            label: f.label,
            app: f.app,
            printer,
            bed,
        })
    }
    pub fn native(&self) -> bool {
        self.id == "u1"
    }
    pub fn size(&self) -> String {
        format!(
            "{} × {} mm",
            workshop::dim(self.bed[0]),
            workshop::dim(self.bed[1])
        )
    }
    pub fn display(&self) -> String {
        match self.id {
            "generic" => format!("3MF · {}", self.size()),
            "orca" => format!("OrcaSlicer · {}", self.size()),
            _ => format!("{} · {} · {}", self.app, self.printer, self.size()),
        }
    }
    /// Instant guidance only. The encoder checks the actual oriented mesh bounds.
    pub fn fit_hint(&self, s: &Settings, o: &Options) -> Option<String> {
        let d = match o.scope {
            Scope::Mount | Scope::Axle | Scope::Fit | Scope::Vane | Scope::Share => return None,
            Scope::Rear if !s.double => return None,
            Scope::Front => s.front_diameter(),
            _ => s.diameter,
        };
        let limit = self.bed[0].min(self.bed[1]) - 10. - if o.brim { 4. } else { 0. };
        (d > limit).then(|| {
            format!("The {} mm rotor may be too large. Aim for {} mm or less. Save checks the full-size parts.",
                    workshop::dim(d), workshop::dim(limit))
        })
    }
}

pub struct Asset {
    pub path: String,
    pub data: Vec<u8>,
}
pub struct Delivery {
    pub models: Vec<Asset>,
    pub workshop: Option<Asset>,
    pub plates: Vec<String>,
    pub objects: usize,
}
impl Delivery {
    pub fn files(&self) -> impl Iterator<Item = &Asset> {
        self.models.iter().chain(self.workshop.iter())
    }
    pub fn zip(&self) -> Vec<u8> {
        let mut archive = super::archive::Zip::default();
        for file in self.files() {
            archive.put(&file.path, &file.data);
        }
        archive.finish()
    }
}
/// Relative names are computed only from validated input and internal labels.
pub(super) fn base(index: Option<u64>, name: &str, crc: u32) -> String {
    let number = index.map(|i| format!("{i:04} - ")).unwrap_or_default();
    format!("WindCraft - {number}{name} - {crc:08X}")
}
fn filename(title: &str) -> String {
    let mut name = String::new();
    for c in title.chars() {
        name.push(
            if c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.') {
                c
            } else {
                '-'
            },
        );
    }
    format!(
        "{}.3mf",
        name.replace("..", "-").trim_end_matches(['.', ' '])
    )
}

/// A numbered quick save has a per-user index. The host's Folder and ZIP
/// actions are independent of that counter and check conflicts before writing.
pub fn prepare(
    s: &Settings,
    o: &Options,
    t: &Target,
    notes: bool,
    index: Option<u64>,
) -> Result<Delivery, String> {
    if o.scope == Scope::Share {
        return super::share::pack(s, o, index);
    }
    if t.native() {
        let project = super::export(s, o)?;
        let stem = base(index, &project.name, crc32fast::hash(&project.bytes));
        let workshop = notes.then(|| Asset {
            path: format!("{stem} - Workshop.txt"),
            data: workshop::project_sheet(s, &project, o).into_bytes(),
        });
        return Ok(Delivery {
            models: vec![Asset {
                path: format!("{stem}.3mf"),
                data: project.bytes,
            }],
            workshop,
            plates: project.plates,
            objects: project.objects,
        });
    }
    let job = job_name(s, o)?;
    let parts = portable::export(s, o, t.bed, &t.display())?;
    if parts.is_empty() {
        return Err("No printable plates selected.".into());
    }
    let mut digest = crc32fast::Hasher::new();
    let mut objects = 0;
    for p in &parts {
        objects += p.objects;
        digest.update(&p.bytes);
    }
    let family = if t.id == "generic" { "3MF" } else { t.label };
    let stem = base(index, &format!("{job} - {family}"), digest.finalize());
    let workshop = notes.then(|| Asset {
        path: format!("{stem}/Workshop.txt"),
        data: workshop::portable_sheet(s, o, t, &job, &parts).into_bytes(),
    });
    let mut plates = Vec::with_capacity(parts.len());
    let mut models = Vec::with_capacity(parts.len());
    for p in parts {
        let path = format!("{stem}/{}", filename(&p.title));
        plates.push(p.title);
        models.push(Asset {
            path,
            data: p.bytes,
        });
    }
    Ok(Delivery {
        models,
        workshop,
        plates,
        objects,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn catalog_and_custom_beds() {
        assert_eq!(Target::from_values(&json!({})).unwrap().bed, [270., 270.]);
        for (f, w) in [
            ("bambu", 256.),
            ("creality", 220.),
            ("anycubic", 250.),
            ("orca", 220.),
            ("generic", 220.),
        ] {
            let target = Target::from_values(&json!({"slicer":f})).unwrap();
            assert_eq!(target.bed, [w, w]);
            assert!(!target.native());
            let custom = Target::from_values(
                &json!({"slicer":f,(format!("bed_{f}")):"custom","size_x":230.5,"size_y":152.}),
            )
            .unwrap();
            assert_eq!(custom.bed, [230.5, 152.]);
        }
        for bad in [
            json!({"slicer":"ghost"}),
            json!({"slicer":"bambu","bed_bambu":"k1"}),
            json!({"slicer":"orca","bed_orca":"custom","size_y":99.}),
        ] {
            assert!(Target::from_values(&bad).is_err());
        }
    }
}
