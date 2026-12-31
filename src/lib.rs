#[cfg(any(feature = "plugin", test))]
mod destination;
#[cfg(feature = "plugin")]
mod host;
mod live;
mod live_native;
#[cfg(any(feature = "plugin", feature = "save-as", test))]
mod live_pick;
#[cfg(any(feature = "plugin", feature = "save-as", test))]
mod live_relief;
#[cfg(any(feature = "plugin", feature = "save-as", test))]
mod live_shape;
pub mod mount;
mod parts;
pub mod physics;
#[cfg(any(feature = "plugin", feature = "save-as", test))]
mod plate_state;
pub mod rotor;
#[cfg(all(feature = "save-as", not(feature = "plugin")))]
mod save_as;
pub mod settings;
#[cfg(all(
    target_arch = "wasm32",
    not(any(feature = "plugin", feature = "save-as"))
))]
mod studio;
pub mod tail;
pub mod u1;
mod vane_native;
pub mod vanes;
mod vein_paths;
pub mod workshop;
pub use parts::{Mesh, Part, Point, PrintPlan};
use serde::Serialize;
use serde_json::{json, Value};
pub use settings::Settings;

#[derive(Serialize)]
pub struct Kit {
    pub settings: Settings,
    pub code: String,
    pub parts: Vec<Part>,
    pub plan: PrintPlan,
    pub report: Value,
    pub hardware: Vec<String>,
}

fn rotor_part(spec: &rotor::Rotor, mesh: Mesh, front: bool, color: &str) -> Part {
    let side = if front { "Front" } else { "Rear" };
    let arrow = if spec.hand > 0. { "CCW" } else { "CW" };
    Part {
        name: format!("{} {} {} {}", side, spec.style, spec.count, arrow),
        mesh,
        color: color.into(),
        hardware: false,
        print: [0., 0., 1.],
    }
}

pub fn build(s: Settings, preview: bool) -> Result<Kit, String> {
    s.validate()?;
    let code = s.encode();
    let mut parts = Vec::<Part>::new();
    let mut report = Value::Null;
    let (front_color, rear_color) = s.colors();
    if s.layout == "fit" {
        parts = parts::samples(&s);
    } else {
        let (f, r) = s.rotors();
        let generate = if s.air() {
            rotor::build_air
        } else {
            rotor::build
        };
        let fm = generate(&f)?;
        let mut rm = r.as_ref().map(generate).transpose()?;
        if !preview {
            report = physics::analyze_axle(
                (&f, &fm),
                r.as_ref().zip(rm.as_ref()),
                s.gap,
                s.wind,
                s.keyed,
            );
            if s.base == "none" {
                report["stock_mount_margin_mm"] = Value::Null;
                if let Some(messages) = report["warnings"].as_array_mut() {
                    messages.retain(|v| {
                        !v.as_str()
                            .unwrap_or("")
                            .to_ascii_lowercase()
                            .contains("stock mount")
                    });
                }
            }
            let rear_count = r.as_ref().map(|t| t.count);
            report["beats"] = json!(rear_count.map(|n| n.abs_diff(f.count)));
            report["front_mm"] = json!(f.diameter);
            report["rear_mm"] = json!(r.as_ref().map(|t| t.diameter));
            report["bore_mm"] = json!((if s.bearing { 22. } else { 8. }) + s.bore_extra());
            if s.air() {
                report["construction"] = json!("air");
                report["nominal_skin_mm"] = json!(s.thickness);
                report["print_face"] = json!(if s.bearing {
                    "Flat petal web down, bearing pocket up. Supports off."
                } else {
                    "Flat petal web down. Keep the plain bore clear. Supports off."
                });
                for (side, mesh) in [("front", Some(&fm)), ("rear", rm.as_ref())] {
                    if let Some(m) = mesh {
                        let (area, angle) = rotor::print_metrics(m)?;
                        report[side]["blade_foot_mm2"] = json!(area);
                        report[side]["minimum_fin_deg"] = json!(angle);
                    }
                }
            }
        }
        if !matches!(s.layout.as_str(), "rear" | "mount") {
            parts.push(rotor_part(&f, fm, true, front_color));
        }
        if !matches!(s.layout.as_str(), "front" | "mount") {
            if let (Some(t), Some(mesh)) = (r, rm.take()) {
                parts.push(rotor_part(&t, mesh, false, rear_color));
            }
        }
        if s.base != "none" && matches!(s.layout.as_str(), "assembly" | "mount" | "print") {
            let m = mount::Mount {
                double: s.double,
                bearing: s.bearing,
                keyed: s.keyed,
                gap: s.gap,
                base: s.base.clone(),
                diameter: s.diameter,
                tail: s.tail_token(),
            };
            parts.extend(if s.air() {
                mount::assemble(&m, true, s.pole_mm, s.veins())?
            } else {
                mount::build(&m)?
            });
        }
    }
    for (i, p) in parts.iter().enumerate() {
        if p.mesh.vertices.is_empty()
            || p.mesh.triangles.is_empty()
            || p.name.is_empty()
            || parts[..i].iter().any(|q| q.name == p.name)
        {
            return Err(format!("Missing or duplicate geometry for {}.", p.name));
        }
    }
    let hardware = parts
        .iter()
        .filter(|p| p.hardware)
        .map(|p| p.name.clone())
        .collect();
    // Pack the same unclocked parts for both the Studio and the desktop.
    // Compensate for assembly motion in the inverse print transform, so
    // adjusting the preview angle never changes the plate count or position.
    let mut plan = PrintPlan::layout(&parts, &s);
    if matches!(s.layout.as_str(), "assembly" | "rotors") && s.double {
        let dz = 14. + s.gap;
        parts[0].mesh.position(s.phase, dz);
        let item = plan
            .items
            .iter_mut()
            .find(|t| t.name == parts[0].name)
            .ok_or("Missing front rotor placement.")?;
        let (sin, cos) = s.phase.to_radians().sin_cos();
        for (row, offset) in item.basis.iter_mut().zip(item.offset.iter_mut()) {
            let [x, y, z] = *row;
            *row = [x * cos - y * sin, x * sin + y * cos, z];
            *offset -= z * dz;
        }
    }
    if !s.hardware {
        parts.retain(|p| !p.hardware);
    }
    match s.layout.as_str() {
        "print" | "mount" => plan.apply(&mut parts, s.plate)?,
        "fit" | "front" | "rear" => plan.apply(&mut parts, 0)?,
        _ => {}
    }
    if parts.is_empty() {
        return Err("The selected output has no parts.".into());
    }
    Ok(Kit {
        settings: s,
        code,
        parts,
        plan,
        report,
        hardware,
    })
}
impl Kit {
    pub fn summary(&self) -> Value {
        json!({"settings":self.settings,"code":self.code,"report":self.report,"hardware":self.hardware,
               "vane_code":self.settings.vane().ok().flatten().filter(|_| self.settings.base != "none").map(|d| d.code()),
               "plate_count":self.plan.plates,"plate_names":self.plan.labels,"oversize":self.plan.oversize,
               "parts":self.parts.iter().map(|p|&p.name).collect::<Vec<_>>(),
               "shopping":workshop::shopping(&self.settings),"workshop":workshop::notes(&self.settings),
               "faces":self.parts.iter().map(|p|p.mesh.triangles.len()).sum::<usize>()})
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn margin_and_wake_warnings_follow_the_chosen_hardware() {
        let run = |s| build(s, false).unwrap().report;
        let risk = run(Settings {
            base: "none".into(),
            counter: false,
            ..Settings::default()
        });
        assert!(risk["stock_mount_margin_mm"].is_null());
        assert!(risk["warnings"].to_string().contains("Swirl"));
        let light = run(Settings {
            wind: 2.2,
            ..Settings::default()
        });
        assert_eq!(light["front"]["starts"], true);
        assert!(light["warnings"].to_string().contains("drag doubles"));
        assert!(light["warnings"].to_string().contains("deeper wake"));
        let full = run(Settings::default());
        assert!(!full["warnings"].to_string().contains("Swirl"));
        assert!(full["stock_mount_margin_mm"].as_f64().unwrap() > 8.);
    }
    #[test]
    fn twins() {
        let k = build(
            Settings {
                layout: "rotors".into(),
                ..Settings::default()
            },
            false,
        )
        .unwrap();
        assert_eq!(k.parts.len(), 2);
        let (lo, hi) = k.parts[0].mesh.bbox();
        assert_eq!((lo[2], hi[2]), (24., 38.));
        assert_eq!(k.parts[1].mesh.bbox().1[2], 14.);
        assert_eq!(k.report["beats"], 2);
        assert!(k.report["front"]["torque_nmm"].as_f64().unwrap() > 0.);
        assert!(k.report["rear"]["torque_nmm"].as_f64().unwrap() < 0.);
    }
    #[test]
    fn changing_phase_preserves_exact_print_layout() {
        let mut s = Settings {
            count: 5,
            style: "spiral".into(),
            ..Settings::default()
        };
        let flat = build(
            Settings {
                layout: "print".into(),
                ..s.clone()
            },
            false,
        )
        .unwrap();
        for phase in [0., 12.5, 90., 183., 342.35] {
            s.phase = phase;
            let kit = build(s.clone(), false).unwrap();
            assert_eq!(kit.plan.plates, flat.plan.plates);
            for placed in &kit.plan.items {
                let model = &kit
                    .parts
                    .iter()
                    .find(|p| p.name == placed.name)
                    .unwrap()
                    .mesh;
                let printed = &flat
                    .parts
                    .iter()
                    .find(|p| p.name == placed.name)
                    .unwrap()
                    .mesh;
                for (&v, &w) in model.vertices.iter().zip(&printed.vertices) {
                    let mut point = placed.transform(v);
                    point[0] += (placed.plate - 1) as f64 * (s.bed + 18.);
                    assert!(point.into_iter().zip(w).all(|(a, b)| (a - b).abs() < 1e-8));
                }
            }
        }
    }
}
