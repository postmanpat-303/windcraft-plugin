//! The direct writer and SolidCraft's native Save As exporter enforce the
//! same recipe, geometry and selection rules. No path is part of a design.
use crate::{u1, workshop, Settings};
use serde_json::{json, Value};

pub const METADATA: &str = "org.windcraft.plates";

pub fn settings(d: &Value) -> Result<Settings, String> {
    if d.is_null() {
        return Err("Build a design in WindCraft, then reopen Export plates.".into());
    }
    if d["settings"]["construction"] != "air" {
        return Err(u1::NEED_AIR.into());
    }
    let s = Settings::from_json(d["settings"].clone())?;
    if !s.air() || d["code"] != s.encode() {
        return Err(
            "The saved recipe does not match this design. Build it again in WindCraft.".into(),
        );
    }
    Ok(s)
}

#[test]
fn both_exporters_verify_the_custom_pair_against_the_stored_recipe() {
    let s = Settings::from_json(json!({"construction":"air","palette":"berry",
        "rotor_colours":["#001122","#FEDCBA"],"tail":"community","community_vane":"shamrock",
        "pole_mm":19.05}))
    .unwrap();
    let mut document = json!({"version":1,"code":s.encode(),"settings":s});
    assert_eq!(settings(&document).unwrap(), s);
    document["settings"]["rotor_colours"][0] = json!("#001121");
    assert!(settings(&document).is_err());
    document["settings"]
        .as_object_mut()
        .unwrap()
        .remove("rotor_colours");
    assert!(settings(&document).is_err());
    document["code"] = json!(s.encode().replace("~001122~FEDCBA", ""));
    assert_eq!(
        settings(&document).unwrap().colors(),
        ("#DC356A", "#542457")
    );
}

pub fn fields(v: &Value) -> Result<u1::Options, String> {
    let mut params = json!({});
    for k in ["name", "scope", "fits", "spares", "brim", "stabilize"] {
        if let Some(value) = v.get(k) {
            params[k] = value.clone();
        }
    }
    if !u1::output::Target::from_values(v)?.native() {
        // The slicer owns these settings. Only reserve room on the bed.
        params["brim"] = json!(v["reserve"].as_bool().unwrap_or(false));
        params["stabilize"] = json!(true);
    }
    serde_json::from_value(params)
        .map_err(|_| "Check which parts to include in this export.".into())
}
pub fn mount(s: &Settings) -> String {
    match s.base.as_str() {
        "pole" => format!("{} mm pole", workshop::dim(s.pole_mm)),
        "stake" => "Printed stake".into(),
        "clamp" => "Post clamp".into(),
        _ => "No mount".into(),
    }
}

fn plan(s: &Settings, o: &u1::Options) -> String {
    use u1::Scope::*;
    let rotors = 1 + usize::from(s.double);
    let mount = match s.base.as_str() {
        "none" => 0,
        "clamp" => 4,
        _ => 3,
    };
    let beds = match o.scope {
        All => rotors + mount + usize::from(o.fits),
        Rear if !s.double => return "No rear rotor".into(),
        Mount if mount == 0 => return "No mount".into(),
        Mount => mount,
        Rotors => rotors,
        Axle if !s.printed_axle() => return "No printed axle".into(),
        Vane | Share if mount == 0 => return "No mount".into(),
        Front | Rear | Fit | Axle | Vane | Share => 1,
    };
    format!("{beds} {}", if beds == 1 { "plate" } else { "plates" })
}

pub fn hints(model: Result<&Value, String>, v: &Value, choose: bool) -> Value {
    let mut hints = json!({});
    hints["add_veins"] = json!({"visible":false});
    let s = match model.and_then(settings) {
        Ok(x) => x,
        Err(message) => {
            hints["current"] = json!({"default":"Build first","hint":message});
            return hints;
        }
    };
    let o = fields(v).unwrap_or_default();
    let name = u1::job_name(&s, &o).unwrap_or_else(|e| e);
    let style = match s.style.as_str() {
        "sunflower" => "Sunflower",
        "spiral" => "Spiral",
        "optical" => "Ripple",
        "honeycomb" => "Honeycomb",
        "web" => "Spiderweb",
        "snowflake" => "Snowflake",
        "rose" => "Rose",
        "toroidal" => "Open loop",
        "fan" => "Swept fan",
        _ => "Windmill",
    };
    let rotor_count = if s.double { "2 rotors" } else { "1 rotor" };
    let drive = if s.keyed {
        "608 · printed axle"
    } else if s.bearing && s.base != "none" {
        "608 · steel bolt"
    } else if s.bearing {
        "608 bearings"
    } else {
        "Plain hubs"
    };
    let current = format!(
        "{} mm · {rotor_count} · {drive} · {}",
        workshop::dim(s.diameter),
        mount(&s)
    );
    hints["current"] = json!({"default":style,"hint":current});
    if matches!(o.scope, u1::Scope::Vane | u1::Scope::Share) {
        let vane = s.vane().ok().flatten();
        let design = vane.as_ref().map(|d| d.title()).unwrap_or_else(|| {
            if s.tail == "arrow" {
                "Arrow".into()
            } else {
                "Leaf".into()
            }
        });
        hints["current"] = json!({"default":design,
            "hint":format!("Leaf veins {} · Reuse the yoke and two tail keys.",if s.veins(){"on"}else{"off"})});
        if s.base == "none" {
            hints["summary"] = json!({"default":"No mount","hint":"Choose a mount in WindCraft and build the windmill first."});
            return hints;
        }
        if o.scope == u1::Scope::Share {
            hints["name"] = json!({"hint":format!("{name} · Folder name only. The shared files contain just the vane.")});
            if let Some(d) = vane {
                hints["summary"] = json!({"default":"4 local files","hint":format!("{} · Editable .sc, print .3mf, picture and Workshop.txt. Review them and upload at workshop.solidcraft.io/publish.",d.code())});
            } else {
                hints["summary"] = json!({"default":"Choose a vane","hint":u1::share::CHOOSE});
            }
            return hints;
        }
    }
    let target = match u1::output::Target::from_values(v) {
        Ok(t) => t,
        Err(msg) => {
            hints["summary"] = json!({"default":"Check bed","hint":msg});
            return hints;
        }
    };
    let suffix = if choose {
        "Choose Folder… or .zip… below."
    } else if target.native() {
        "A number is added on save."
    } else {
        "Plates go in a numbered project folder."
    };
    hints["name"] = json!({"hint":format!("{name} · {suffix}")});
    if target.native() {
        let rim = match o.scope {
            u1::Scope::Vane => "One vane, flat at 100%. Reuse your two tail keys.",
            u1::Scope::Fit | u1::Scope::Mount | u1::Scope::Axle | u1::Scope::Share => {
                "No rotors selected."
            }
            _ if o.brim => "2 mm outer rotor brims selected.",
            _ => "Rotor brims off. Try 2 mm only if the tips lift.",
        };
        hints["slicer"] = json!({"hint":"One 3MF project for Snapmaker Orca."});
        hints["summary"] =
            json!({"default":plan(&s,&o),"hint":format!("PETG · 0.20 mm · supports off. {rim}")});
    } else {
        let field = if target.printer == "Custom" {
            "size_y".to_string()
        } else {
            format!("bed_{}", target.id)
        };
        let tip = target.fit_hint(&s, &o);
        let details = match &tip {
            Some(msg) => format!("{} · {msg}", target.size()),
            None if target.printer == "H2D" => format!(
                "{} · Check the active nozzle’s area in Bambu Studio.",
                target.size()
            ),
            None if target.printer == "P1 / X1" => format!(
                "{} · Check the front-left exclusion in Bambu Studio.",
                target.size()
            ),
            None if target.printer == "Custom" || matches!(target.id, "orca" | "generic") => {
                "5 mm clear at each edge.".into()
            }
            None => format!("{} · 5 mm clear at each edge.", target.size()),
        };
        let output = if target.id == "generic" {
            "One 3MF per plate. Import as models.".into()
        } else {
            format!("One 3MF per plate for {}.", target.app)
        };
        hints["slicer"] = json!({"hint":output});
        hints[&field] = json!({"hint":details});
        let estimate = if tip.is_some() {
            "Check fit".to_owned()
        } else {
            let count = plan(&s, &o);
            if count.ends_with("plates") {
                format!("~{count}")
            } else {
                count
            }
        };
        hints["summary"] = json!({"default":estimate,"hint":"Keep 100% scale. Select your printer and material in the slicer. Start with supports and rotor brims off."});
    }
    if s.base == "none" {
        hints["spares"] = json!({"hint":"This design has no mount or keys."});
    }
    if o.scope == u1::Scope::Axle {
        hints["scope"] = json!({"hint":if s.base=="none" {
            "Choose a mount in WindCraft and rebuild first."
        } else if !s.printed_axle() {
            "This design uses steel. Select Print 608 axle in WindCraft and rebuild first."
        } else if s.keyed {
            "7.90 mm trial shaft and short key. Test each real 608 on the shaft before assembly."
        } else {
            "8 mm shaft and short key for plain hubs. Test with the plain bore samples."
        }});
    }
    hints
}

pub fn verified_features(d: &Value, state: &Value) -> Result<Vec<u64>, String> {
    let problem = || {
        "Rebuilding would replace your edits or later features. Save a copy first. Use Export plates to print a custom vane or Share to community to prepare its own files.".to_string()
    };
    let ids = d["ids"].as_array().ok_or_else(problem)?;
    let names = d["parts"].as_array().ok_or_else(problem)?;
    if ids.is_empty() || ids.len() != names.len() || ids.len() > 100 {
        return Err(problem());
    }
    let features = state["timeline"].as_array().ok_or_else(problem)?;
    let tail = features
        .get(features.len().checked_sub(ids.len()).ok_or_else(problem)?..)
        .ok_or_else(problem)?;
    let mut result = Vec::new();
    for ((id, name), f) in ids.iter().zip(names).zip(tail) {
        let n = id.as_u64().ok_or_else(problem)?;
        if *id != f["id"]
            || f["name"] != format!("WindCraft / {}", name.as_str().ok_or_else(problem)?)
            || f["type"] != "MeshFeature"
            || f.get("suppressed").is_some()
            || f.get("rolled_back").is_some()
            || f.get("error").is_some()
        {
            return Err(problem());
        }
        result.push(n);
    }
    Ok(result)
}
