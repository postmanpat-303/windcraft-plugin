//! Stock host operations plus a write-only grant for U1 projects. The save
//! entry does not edit the timeline. Its preference stores the output folder and export number.
mod plates;
wit_bindgen::generate!({path:"wit",world:"command-dialog-plugin"});
use crate::live::read;
use crate::{build, Part, Settings};
use craft::plugin::{
    commands::run,
    control,
    types::{FieldFailure, PluginError},
};
use serde_json::{json, Value};

struct Plugin;
type Reply<T> = Result<T, PluginError>;
fn bad(s: impl Into<String>) -> PluginError {
    invalid("design", s)
}
fn invalid(field: &str, s: impl Into<String>) -> PluginError {
    PluginError::InvalidInput(FieldFailure {
        field: field.into(),
        reason: s.into(),
    })
}
fn parse(s: &str) -> Reply<Value> {
    serde_json::from_str(s).map_err(|e| bad(e.to_string()))
}
fn call(id: &str, p: Value) -> Reply<Value> {
    parse(&run(id, &p.to_string())?)
}
fn read_geometry(id: &str, p: Value) -> Result<Value, String> {
    call(id, p).map_err(|e| match e {
        PluginError::CommandFailed(f) => f.reason,
        _ => format!("SolidCraft could not read {id}. Reopen the design and try again."),
    })
}
fn inspect_export() -> Reply<Value> {
    parse(&run("document.inspect", read::INSPECT)?)
}
fn export_input(entry: &str, mut v: Value) -> Value {
    if entry == "share" {
        v["scope"] = json!("share");
    }
    v
}
fn saved() -> Reply<Value> {
    Ok(call("storage.get", json!({}))?["document"].take())
}

fn num(v: &Value) -> String {
    v.as_f64()
        .map(|n| format!("{n:.2}"))
        .unwrap_or_else(|| "—".into())
}
fn stats(t: &Value) -> String {
    if t.is_null() {
        return "No rotor".into();
    }
    format!(
        "{} · {} N·mm · {} g · {} m/s",
        t["rotation"].as_str().unwrap_or("?"),
        num(&t["torque_nmm"]),
        num(&t["mass_g"]),
        num(&t["start_m_s"])
    )
}
fn report_dialog(d: &Value) -> Value {
    let air = d["settings"]["construction"] == "air";
    let r = &d["report"];
    let mut hints = json!({});
    if d.is_null() {
        hints["vane_code"] = json!({"visible":false});
        hints["status"] = json!({"default":"No windmill yet","hint":"Build a design with WindCraft first. This report follows the saved design."});
        return hints;
    }
    let field = |s: String| json!({"default":s});
    let messages = |v: &Value| {
        v.as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join(" ")
    };
    let status = if r.is_null() {
        "Bore test pieces".to_owned()
    } else if air {
        format!(
            "{} mm skin · {} m/s",
            num(&d["settings"]["thickness"]),
            num(&r["wind_m_s"])
        )
    } else {
        format!("At {} m/s · static estimate", num(&r["wind_m_s"]))
    };
    let status_note = if r.is_null() {
        "Count the bumps. One is 0.10 mm tighter, two match your correction and three are 0.10 mm looser."
    } else if air {
        "Support-free geometry. Seat opens up. Static estimates only. Test the fit, then turn by hand and try gentle airflow."
    } else {
        "Trial estimates at rest. Check retention, clearances and spin by hand, then try light controlled airflow."
    };
    hints["status"] = json!({"default":status,"hint":status_note});
    if !r.is_null() {
        for side in ["front", "rear"] {
            let t = &r[side];
            if !t.is_null() {
                let phase = if let Some(fraction) = t["phase_start_fraction"].as_f64() {
                    format!(
                        " Drive overcomes drag at {:.0} of 128 relative positions.",
                        fraction * 128.
                    )
                } else {
                    String::new()
                };
                let help=format!("Torque, solid mass and estimated start. Drag {} N·mm, bending {} MPa, tip flex {} mm, inflow {:.0}%.{}",
                    num(&t["resistance_nmm"]),num(&t["stress_mpa"]),num(&t["tip_mm"]),
                    t["wind_factor"].as_f64().unwrap_or(0.)*100.,phase);
                let mut help = help;
                if let (Some(foot), Some(angle)) =
                    (t["blade_foot_mm2"].as_f64(), t["minimum_fin_deg"].as_f64())
                {
                    help.push_str(&format!(" Blade contact {:.1} cm² on the bed. The shallowest raised underside is {:.1}° above the bed.",foot/100.,angle));
                }
                hints[side] = json!({"default":stats(t),"hint":help});
            }
        }
        let clear = if r["rear"].is_null() {
            "Single rotor".into()
        } else {
            format!("{} mm estimated free gap", num(&r["clearance_margin_mm"]))
        };
        let mount = if r["stock_mount_margin_mm"].is_number() {
            format!("Mount clearance {} mm. ", num(&r["stock_mount_margin_mm"]))
        } else {
            String::new()
        };
        hints["gap"] = json!({"default":clear,"hint":format!("{mount}Shaft stress {} MPa. Shaft deflection {} mm. Bearing play and gusts are not included.",num(&r["shaft_stress_mpa"]),num(&r["shaft_deflection_mm"]))});
    }
    let names = d["plate_names"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
        .map(|(i, k)| format!("{} {}", i + 1, k.as_str().unwrap_or("")))
        .collect::<Vec<_>>()
        .join(" · ");
    // Keep bed-size advice separate from the wind warnings. Each hint has
    // a 1024-byte desktop limit, including on the smallest printer setting.
    let size_notes = messages(&d["oversize"]);
    let print_note = if !size_notes.is_empty() {
        format!("Check your print area. {size_notes}")
    } else if r.is_null() {
        "Print all three samples on the same plate. Use the same settings for the final hubs."
            .into()
    } else if air {
        format!("CAD layout. {names}. Choose Export plates and select your slicer. Flat web down, supports off. Short bridges remain in the fittings.")
    } else {
        format!("{names}. Export one plate at a time. Exclude assembly references.")
    };
    let quantity = d["plate_count"].as_u64().unwrap_or(0);
    let units = if quantity == 1 { "plate" } else { "plates" };
    hints["plates"] = json!({"default":format!("{quantity} {units} · {} parts shown",d["parts"].as_array().map_or(0,Vec::len)),"hint":print_note});
    let warnings = messages(&r["warnings"]);
    let (review, why) = if !warnings.is_empty() {
        ("Review before printing", warnings.as_str())
    } else if !size_notes.is_empty() {
        (
            "Check bed size",
            "Reduce diameter or increase the usable printer area.",
        )
    } else if r.is_null() {
        ("Test fit","Choose a snug bearing fit or a freely turning printed bore. Adjust the diameter correction and rebuild.")
    } else if air {
        ("Test the fit first","Check the first layer and the short fitting bridges at 0.20 mm. Keep the 608 seats at 100% scale.")
    } else {
        (
            "No model flags",
            "Test fits, support the vanes and check free spin by hand.",
        )
    };
    hints["advice"] = json!({"default":review,"hint":why});
    if let Some(code) = d["code"].as_str() {
        hints["recipe"] = field(code.into());
    }
    hints["vane_code"] = json!({"visible":false});
    if let Ok(s) = Settings::from_json(d["settings"].clone()) {
        if s.air() {
            if let Some(pair) = &s.rotor_colours {
                hints["recipe"]["hint"] = json!(format!(
                    "{} Copy the whole code to keep both Studio colours.",
                    colour_label(pair, s.double)
                ));
            }
            plates::report(&s, &mut hints);
            if let Ok(Some(vane)) = s.vane() {
                if s.base != "none" {
                    hints["vane_code"] = json!({"default":vane.code(),"hint":format!("{} · Leaf veins {}. The code shares the outline. Choose Share to community for an editable copy.",vane.title(),if s.veins(){"on"}else{"off"})});
                }
            }
        }
    }
    hints
}
fn colour_label([front, rear]: &[String; 2], twin: bool) -> String {
    if twin {
        format!("Front {front} · Rear {rear}.")
    } else {
        format!("Front {front} · Rear {rear} saved for twin mode.")
    }
}
fn inputs(entry: &str, mut v: Value, previous: &Value) -> Result<Settings, String> {
    if entry == "air" {
        let fields = v.as_object_mut().ok_or("Check the design fields.")?;
        fields.insert("construction".into(), json!("air"));
        crate::settings::restore_studio_colours(fields, previous);
    }
    let mut s = Settings::from_json(v)?;
    if entry == "air" && !s.air() {
        // A WC1 code supplies the pattern and hardware. Rebuild the blades
        // with the Air cross section, never silently emit legacy overhangs.
        s.construction = "air".into();
        s.pitch = 52.;
        s.thickness = 1.;
        s.validate()?;
    }
    Ok(s)
}
impl exports::craft::plugin::dialog_provider::Guest for Plugin {
    fn update_fields(entry: String, values: String) -> Reply<String> {
        let d = saved()?;
        if entry == "report" {
            let mut hints = report_dialog(&d);
            if !d.is_null()
                && read::candidates(
                    &d,
                    &mut inspect_export()?,
                    crate::u1::Scope::Share,
                    read::Source::Form,
                    read_geometry,
                )
                .map_or(true, |n| !n.is_empty())
            {
                hints["vane_code"] = json!({"visible":false});
                hints["recipe"] = json!({"default":"Custom tail","hint":"The original code cannot reproduce your edits. Save the .sc or choose Share to community to prepare a separate vane."});
            }
            return Ok(hints.to_string());
        }
        let current = parse(&values)?;
        if matches!(entry.as_str(), "plates" | "share") {
            return Ok(plates::dialog(&d, &export_input(&entry, current))?.to_string());
        }
        let mut fields = json!({});
        // A stored finish takes precedence on reopen. SolidCraft applies
        // defaults only to controls that the user has not already touched.
        let mut finish = None;
        if !d.is_null() {
            if let Ok(p) = Settings::from_json(d["settings"].clone()) {
                finish = Some(p.veins());
                if let Ok(Value::Object(map)) = serde_json::to_value(&p) {
                    for (key, val) in map {
                        if matches!(
                            key.as_str(),
                            "mode" | "code" | "construction" | "rotor_colours"
                        ) {
                            continue;
                        }
                        if p.air() != (entry == "air")
                            && (matches!(key.as_str(), "pitch" | "thickness")
                                || (matches!(key.as_str(), "style" | "rear_style") && val == "fan"))
                        {
                            continue;
                        }
                        fields[&key] = json!({"default":val});
                    }
                }
            }
        }
        let tail = current["tail"].as_str().unwrap_or("leaf");
        let stock = matches!(tail, "leaf" | "arrow");
        let enabled = finish.unwrap_or(stock);
        fields["leaf_veins"] = json!({"default": enabled,
            "hint":"Leaf and Arrow have a centre ridge. Other vanes get 0.6 mm raised branches. Print the flat face down."});
        let mode = current["mode"].as_str().unwrap_or("design");
        // The picker is for named palettes. Showing the saved named swatch
        // as active while custom colours are in use would be misleading.
        fields["studio_colours"] = json!({"visible":false});
        if mode == "design" {
            if let Ok(p) = Settings::from_json(d["settings"].clone()) {
                if let Some(pair) = &p.rotor_colours {
                    fields["studio_colours"] = json!({
                        "default":true,
                        "hint":format!("{} Turn off to choose a preset instead.", colour_label(pair, p.double))
                    });
                    if current["studio_colours"] != false {
                        fields["palette"]["visible"] = json!(false);
                    }
                }
            }
        }
        let text=match mode{
            "preset"=>"Choose a starter pair. Size, mount and axle type stay fixed. Reopen after building to customise it.",
            "code" if entry=="air"=>"Paste the whole Studio code, including any custom colours. WC1 patterns convert to a 1 mm skin with a 52° fin.",
            "shuffle"=>"Change the number for a different pair. Size and hardware stay fixed.",
            _ if entry=="air" && d.is_null()=>"Start with two thin sunflowers. Print the flat web down with supports off. Test the bore samples first.",
            _ if entry=="air" && d["settings"]["construction"]!="air"=>"Rebuild with thin, self-supporting blades and matching fittings. Save a copy first to keep the original.",
            _=>"Build updates your kit in one undo step. Then choose Export plates and select your slicer.",
        };
        fields["mode"] = json!({"hint":text});
        // On 0.78 the hook may receive the schema baseline for an untouched
        // saved control. Do not label another vane with that default's name.
        fields["community_vane"]["hint"] = json!("Originals by mrgreen. Reuse both keys. Choose Share to community after building. Workshop.txt links to the optional browser extension for autofill.");
        fields["vane_colour"]["hint"] = json!("Build, then choose Model → Share to community. Workshop.txt includes instructions for the optional autofill extension.");
        fields["vane_code"]["hint"] = match current["vane_code"].as_str().and_then(|code|crate::tail::Design::parse(code).ok()){
            Some(d)=> json!(format!("{} · Build to use this vane. Your rotors and mount stay the same.",d.title())),
            None=>json!("Paste a WV1 code from Workshop or WindCraft report. Your rotors and mount stay the same."),
        };
        if let Ok(s) = inputs(&entry, current.clone(), &d["settings"]) {
            if s.base == "pole" && mode != "code" {
                fields["pole_mm"]["hint"]=json!(format!("Measure outside across the pole. Common sizes include 16, 19.05, 20, 22, 25, 25.4 and 32 mm. This makes a {} mm socket and {} mm key.",crate::workshop::dim(s.pole_mm+0.6),crate::workshop::dim(s.pole_mm+15.)));
            }
            let hint = if mode == "code" {
                if entry == "air"
                    && current["code"]
                        .as_str()
                        .unwrap_or("")
                        .trim()
                        .starts_with("WC1/")
                {
                    format!(
                        "Rebuild {} at {:.1} mm. New 1 mm skin and 52° fin.",
                        s.style, s.diameter
                    )
                } else if let Some(pair) = &s.rotor_colours {
                    format!(
                        "Loaded {} at {:.1} mm. {}",
                        s.style,
                        s.diameter,
                        colour_label(pair, s.double)
                    )
                } else {
                    format!("Loaded {} at {:.1} mm.", s.style, s.diameter)
                }
            } else if mode == "preset" {
                format!(
                    "{} and {} blades. {:.1} mm gap.",
                    s.count, s.rear_count, s.gap
                )
            } else if mode == "shuffle" {
                format!("{} · {} blades · {} colour", s.style, s.count, s.palette)
            } else if s.double {
                format!(
                    "Front {:.1} mm · rear {:.1} mm. Minimum front diameter 120 mm.",
                    s.front_diameter(),
                    s.diameter
                )
            } else {
                format!("Single rotor · {:.1} mm", s.diameter)
            };
            let key = match mode {
                "code" => "code",
                "shuffle" => "seed",
                "preset" => "preset",
                _ => "diameter",
            };
            fields[key]["hint"] = json!(hint);
            if entry == "air" && mode != "code" {
                let mut note=format!("{:.1} mm nominal. At 0.20 mm, about {:.0} layers on the flat web. Reinforced roots are thicker.",s.thickness,s.thickness/0.2);
                if s.thickness <= 0.9 && s.diameter > 200. {
                    note.push_str(" Long thin petals can flex. Try 1.2 mm and check clearance.");
                }
                fields["thickness"]["hint"] = json!(note);
                fields["pitch"]["hint"]=json!("Angle above the print bed. A steeper fin has less overhang. Start around 52° and check the wind estimate.");
            }
            if s.layout != "fit" && s.diameter + 2. * s.margin > s.bed {
                fields["bed"]["hint"]=json!("The rotor and margin exceed this bed. Reduce diameter or change the printer size.");
            }
            if mode != "code" && mode != "preset" && !s.bearing && s.double {
                fields["gap"]["hint"]=json!("Allow for wobble. Try 12 mm at 180 mm diameter, 16–18 mm at 240 mm. Check the report.");
            }
            if mode != "code" && s.base != "none" {
                if s.bearing {
                    fields["keyed"]["hint"] = json!(if s.keyed {
                        "Trial only. Test the 7.90 mm shaft in each 608 by hand. Keep the original cap and spacers. Use the short key without a nut or washer."
                    } else if s.double {
                        "Uses an M8 × 100 mm bolt, washer and locknut. Tick to try a printed shaft with the same bearings."
                    } else {
                        "Uses an M8 × 70 mm bolt, washer and locknut. Tick to try a printed shaft with the same bearing."
                    });
                } else {
                    fields["bearing"]["hint"]=json!("Printed 8 mm axle and short key included. Use the matching plain hubs. No axle hardware to buy.");
                }
            }
        }
        // The same hook behaviour affects untouched numeric inputs on reopen.
        // Only quote dimensions that are known to be the displayed values.
        if !d.is_null() && mode == "design" {
            let saved = &d["settings"];
            let changed = |keys: &[&str]| keys.iter().any(|k| current[*k] != saved[*k]);
            if changed(&["diameter", "double", "ratio"]) {
                fields["diameter"]["hint"]=json!("This sets the largest rotor. With two rotors, Front scale sets the smaller one. The minimum diameter is 120 mm.");
            }
            if changed(&["base", "pole_mm"]) {
                fields["pole_mm"]["hint"]=json!("Measure the outside diameter in mm. The socket adds 0.6 mm clearance. See WindCraft report for the matching key.");
            }
            if changed(&["thickness", "diameter"]) {
                fields["thickness"]["hint"]=json!("The flat web prints first. At 0.20 mm, each millimetre gives five layers. Reinforced roots are thicker.");
            }
            if changed(&["diameter", "bed", "margin"]) {
                fields["bed"]["hint"]=json!("Leave room for the largest rotor and both edge margins. Check Print plan after building.");
            }
            if changed(&["double", "bearing", "keyed", "base"]) {
                fields["bearing"]["hint"] = json!(
                    "Off uses plain hubs and a printed axle. On uses one 608 bearing per rotor."
                );
                fields["keyed"]["hint"]=json!("Off uses an M8 bolt, washer and locknut. The double uses 100 mm and the single 70 mm. On uses a trial 7.90 mm printed shaft with a short key.");
            }
        }
        Ok(fields.to_string())
    }
}
/// Refuse to remove anything except this plugin's own intact terminal group of
/// MeshFeatures. Never trust a list of IDs from a saved document on its own.
fn old_features(d: &Value) -> Reply<Vec<u64>> {
    if d.is_null() {
        return Ok(vec![]);
    }
    let state = call(
        "document.inspect",
        json!({"timeline":"summary","bodies":false,"measure":false}),
    )?;
    crate::plate_state::verified_features(d, &state).map_err(bad)
}
fn add(part: &Part, upright: bool) -> Reply<u64> {
    let p = &part.mesh;
    let color = u32::from_str_radix(part.color.trim_start_matches('#'), 16).unwrap_or(0x447766);
    let rgb = [16, 8, 0].map(|i| ((color >> i) & 255) as f64 / 255.);
    // The generator is Y-up, +Z windward. SolidCraft uses Z-up, -Y front.
    let xyz: Vec<f64> = p
        .vertices
        .iter()
        .flat_map(|&[x, y, z]| {
            let pt = if upright { [x, -z, y] } else { [x, y, z] };
            pt.map(|v| (v * 100000.).round() / 100000.)
        })
        .collect();
    let data = json!({"feature":{"type":"mesh_import","file":"WindCraft.stl",
        "name":format!("WindCraft / {}",part.name),"meshes":[{"name":part.name,
        "color":rgb,"positions":xyz,"triangles":p.triangles.as_flattened()}]}});
    let args = data.to_string();
    if args.len() > 1_048_576 {
        return Err(bad(format!(
            "{} exceeds the host mesh limit. Reduce the blade count.",
            part.name
        )));
    }
    let reply = parse(&run("timeline.add", &args)?)?;
    if let Some(s) = reply["error"].as_str() {
        return Err(bad(format!("{} failed. {s}", part.name)));
    }
    reply["feature"]
        .as_u64()
        .ok_or_else(|| bad("SolidCraft did not create the requested mesh."))
}
impl exports::craft::plugin::entry::Guest for Plugin {
    fn execute(entry: String, params: String) -> Reply<String> {
        if entry == "folder" {
            return plates::configure(parse(&params)?);
        }
        let d = saved()?;
        if entry == "report" {
            return if d.is_null() {
                Err(bad("Build a WindCraft design before reading its report."))
            } else {
                Ok(d.to_string())
            };
        }
        if matches!(entry.as_str(), "plates" | "share") {
            return plates::save(&d, export_input(&entry, parse(&params)?));
        }
        if entry != "air" {
            return Err(bad("Unknown WindCraft command."));
        }
        let mut input = parse(&params)?;
        // The desktop omits controls which are currently hidden. A wind-only
        // edit on a single rotor must not discard the paused rear design or
        // change its WC1 code. Codes, starter pairs and shuffle own their values.
        if input["mode"].as_str().unwrap_or("design") == "design" {
            if let Ok(previous) = Settings::from_json(d["settings"].clone()) {
                let prev = serde_json::to_value(previous).map_err(|e| bad(e.to_string()))?;
                let twin = input["double"].as_bool().unwrap_or(prev["double"] == true);
                if let Some(fields) = input.as_object_mut() {
                    // A partial edit from another client must not silently
                    // convert an existing 608 project to the new default.
                    if prev["construction"] == "air" {
                        for k in ["bearing", "keyed", "gap"] {
                            fields.entry(k).or_insert_with(|| prev[k].clone());
                        }
                    }
                    if !twin {
                        for k in [
                            "rear_style",
                            "rear_count",
                            "phase",
                            "ratio",
                            "gap",
                            "counter",
                        ] {
                            fields.entry(k).or_insert_with(|| prev[k].clone());
                        }
                    }
                    // Clearing an optional text box omits its key from the
                    // desktop submission. A visible empty field means blank.
                    if fields.get("tail").and_then(Value::as_str) == Some("custom")
                        && (fields.contains_key("vane_shape") || fields.contains_key("vane_colour"))
                    {
                        fields.entry("vane_text").or_insert(json!(""));
                    }
                    for key in [
                        "tail",
                        "leaf_veins",
                        "community_vane",
                        "vane_shape",
                        "vane_text",
                        "vane_colour",
                    ] {
                        fields.entry(key).or_insert_with(|| prev[key].clone());
                    }
                    fields
                        .entry("pole_mm")
                        .or_insert_with(|| prev["pole_mm"].clone());
                }
            }
        }
        let is_code = input["mode"] == "code";
        let settings = inputs(&entry, input, &d["settings"]).map_err(|reason| {
            if is_code {
                invalid("code", reason)
            } else if reason.starts_with("Paste a vane code") {
                invalid("vane_code", reason)
            } else if reason.starts_with("Use up to four letters") {
                invalid("vane_text", reason)
            } else {
                bad(reason)
            }
        })?;
        let old = old_features(&d)?;
        let upright = matches!(settings.layout.as_str(), "assembly" | "rotors");
        // The dialog already owns a disposable preview session. CLI callers
        // may also request a preview path within an ordinary command list.
        // Keep IDs and geometry in one transaction on both paths.
        let kit = build(settings, false).map_err(bad)?;
        if !old.is_empty() {
            call("timeline.delete", json!({"features":old}))?;
        }
        let mut ids = Vec::new();
        for (i, p) in kit.parts.iter().enumerate() {
            if control::cancelled() {
                return Err(PluginError::Cancelled);
            }
            control::progress(i as f32 / kit.parts.len() as f32, &p.name);
            ids.push(add(p, upright)?);
        }
        let mut summary = kit.summary();
        summary["ids"] = json!(ids);
        call("storage.set", json!({"document":summary}))?;
        // Publish only the recipe and identity of this build to the read-only
        // companion. Keep personal paths and the counter out of the design.
        let public = json!({"version":1,"code":summary["code"],"settings":summary["settings"],
            "ids":summary["ids"],"parts":summary["parts"]});
        call(
            "document.metadata.set",
            json!({"key":crate::plate_state::METADATA,"value":public}),
        )?;
        run("view.fit", "{}")?;
        Ok(summary.to_string())
    }
}
export!(Plugin);
