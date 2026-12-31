//! Per-design purchasing and assembly notes. Derive these from the full
//! recipe even when SolidCraft is showing just one part or one print plate.
use crate::Settings;

pub fn dim(v: f64) -> String {
    let text = format!("{v:.2}");
    text.trim_end_matches('0').trim_end_matches('.').into()
}

pub fn shopping(s: &Settings) -> Vec<String> {
    let mut list = Vec::new();
    if s.bearing {
        list.push(format!(
            "{} × 608 sealed bearing, 8 × 22 × 7 mm",
            if s.double { 2 } else { 1 }
        ));
        if s.base != "none" && !s.keyed {
            list.push(format!(
                "1 × M8 × 1.25 × {} mm partly threaded hex bolt (DIN 931)",
                if s.double { 100 } else { 70 }
            ));
            list.push("1 × M8 flat washer, 8.4 × 16 × 1.6 mm (ISO 7089)".into());
            list.push("1 × M8 nylon locknut (DIN 985)".into());
        }
    }
    match s.base.as_str() {
        "pole" => list.push(format!(
            "1 × round pole, {} mm outside diameter, length to suit your site",
            dim(s.pole_mm)
        )),
        "clamp" => list.extend([
            "2 × M6 × 1.0 × 80 mm fully threaded hex bolts (DIN 933)".into(),
            "4 × M6 flat washers, 6.4 × 12 × 1.6 mm (ISO 7089)".into(),
            "2 × M6 nylon locknuts (DIN 985)".into(),
            "1 × rectangular post, 24–40 mm wide and 20–34 mm deep".into(),
        ]),
        _ => {}
    }
    list
}

pub fn notes(s: &Settings) -> Vec<String> {
    let mut out=vec![
        format!("Test the {} mm {} first. Count the bumps. One is 0.10 mm tighter, two match the design, three are 0.10 mm looser.",
               dim(if s.bearing{22.}else{8.}+s.bore_extra()), if s.bearing {"bearing pocket"} else {"plain bore"}),
    ];
    if s.base == "none" {
        out.push("Rotors only. Supply your own shaft, spacers, retention and mount. No mounting parts are included.".into());
        return out;
    }
    match s.base.as_str(){
        "pole"=>out.push(format!("Measure the actual pole outside diameter. For {} mm the socket bore is {} mm and the key is {} mm long. Insert 41 mm. Centre a 6 mm through-hole 26 mm below the pole top. Confirm alignment before drilling. The 110 mm model is a reference.",
                            dim(s.pole_mm),dim(s.pole_mm+0.6),dim(s.pole_mm+15.))),
        "stake"=>out.push("Print the stake. Seat its taper in the standard socket by hand, align the holes and fit the socket key.".into()),
        "clamp"=>out.push("Centre the post between the clamp bolts. Use a washer under each head and locknut. Tighten evenly, then fit the mast with its socket key.".into()),
        _=>{}
    }
    if s.base == "pole" {
        out.push("Remove any burrs. Align the pole hole with the socket slots. Press the matching socket key through until both tips open.".into());
    }
    if let Ok(Some(v)) = s.vane() {
        out.push(format!("{} vane · {}. Print flat at 100%. Reuse both tail keys. The vane code shares the outline. {}",v.title(),v.code(),
            if s.veins(){"Turn on Leaf veins in WindCraft 2.6 or later. Print the 0.6 mm veins facing up."}else{"Keep Leaf veins off for this flat version."}));
    }
    out.push("Fit the tail in the yoke with the two tail keys. Fit the yoke on the mast spindle with the swivel key. Check that the head turns freely.".into());
    if s.bearing {
        if s.keyed {
            out.push("Printed 608 axle trial for light, supervised airflow. Print the 7.90 mm shaft on its flat. Test each real 608 on the entire shaft by hand before pressing it into a hub. Stop for a tight spot, rocking or a warped shaft. Seat bearings flush, pressing only the outer rings.".into());
        } else {
            out.push("Check that the smooth M8 shank fits each bearing. Seat each bearing flush in its hub, pressing on the outer ring only.".into());
        }
        let middle = if s.double {
            " → middle 608 support → rear rotor"
        } else {
            ""
        };
        if s.keyed {
            out.push(format!("Keep the 608 hubs, cap and spacers. From the printed shaft head, fit 608 nose cap → front rotor{middle} → rear 608 support → yoke → 13.6 mm axle key. Omit the washer and nut. Check that the spacers touch only the inner rings."));
            out.push("The key retains the stack without clamping it. Check both split tips have opened fully behind the yoke. Check for seal rubbing, loose parts or movement of the inner rings on the shaft. If the stack rocks or binds, stop the test.".into());
        } else {
            out.push(format!("From the bolt head, fit nose cap → front rotor{middle} → rear 608 support → yoke → washer → locknut. The spacers contact the inner rings. Check that the thread passes through the nylon insert."));
        }
    } else {
        let middle = if s.double {
            " → middle thrust sleeve → rear rotor"
        } else {
            ""
        };
        out.push("Print the 8 mm shaft on its flat. Try it in the samples for each rotor colour. Choose the smallest bore that turns freely in every colour. Set Bore correction and rebuild before printing the rotors. Use plain hubs and sleeves throughout.".into());
        out.push(format!("Use the printed axle. From its head, fit plain nose cap → front rotor{middle} → rear thrust sleeve → yoke → axle key. Use the short 13.6 mm key. Check that both split tips open fully."));
    }
    out.push("Turn each rotor and the complete head by hand. Check blade clearance, wobble and retention before trying light airflow. Inspect the printed keys and short bridges before use.".into());
    out
}

pub fn sheet(s: &Settings, p: &crate::u1::Project) -> String {
    project_sheet(s, p, &crate::u1::Options::default())
}

fn custom_notes(s: &Settings, o: &crate::u1::Options, native: bool, lines: &mut Vec<String>) {
    use crate::u1::Scope;
    if let Some([front, rear]) = &s.rotor_colours {
        let inks = match o.scope {
            Scope::All | Scope::Rotors if s.double => Some(format!("Front {front} · Rear {rear}")),
            Scope::All | Scope::Rotors | Scope::Front => Some(format!("Front {front}")),
            Scope::Rear => Some(format!("Rear {rear}")),
            _ => None,
        };
        if let Some(inks) = inks {
            lines.push(format!(
                "Studio colours · {inks}. Match the filaments in your slicer."
            ));
        }
    }
    if let Some(custom) = &o.custom {
        let kit = o.scope != crate::u1::Scope::Vane;
        if !kit {
            lines.push("Check the first layer. Print flat at 100% in millimetres, PETG, 0.20 mm, supports off. Reuse your two keys.".into());
        }
        lines.push(custom.guide(native, kit));
        if !kit {
            return;
        }
        let mut original = s.clone();
        original.tail = "leaf".into();
        for (i, n) in notes(&original).iter().enumerate() {
            lines.push(format!("{}. {n}", i + 1));
        }
    } else {
        for (i, n) in notes(s).iter().enumerate() {
            lines.push(format!("{}. {n}", i + 1));
        }
        lines.extend([
            "".into(),
            "WINDCRAFT RECIPE".into(),
            s.encode(),
            String::new(),
        ]);
    }
}

pub(crate) fn project_sheet(
    s: &Settings,
    p: &crate::u1::Project,
    o: &crate::u1::Options,
) -> String {
    if o.scope == crate::u1::Scope::Vane && o.custom.is_some() {
        let mut lines = vec![
            "WINDCRAFT    /    SNAPMAKER U1".to_string(),
            p.name.clone(),
            String::new(),
        ];
        lines.extend(p.plates.clone());
        custom_notes(s, o, true, &mut lines);
        return lines.join("\r\n");
    }
    let mut lines = vec![
        "WINDCRAFT    /    SNAPMAKER U1".to_string(),
        p.name.clone(),
        String::new(),
        "WHAT YOU WILL NEED FOR THE COMPLETE DESIGN".into(),
    ];
    let list = shopping(s);
    if list.is_empty() {
        lines.push("No bought hardware for this configuration. Print the axle and stake.".into());
    }
    for item in list {
        lines.push(format!("[ ] {item}"));
    }
    lines.extend(["".into(), "PLATES IN THIS FILE".into()]);
    for name in &p.plates {
        lines.push(format!("[ ] {name}"));
    }
    lines.extend(["".into(),"PRINT AND ASSEMBLE".into(),
        "Open the 3MF as a project in Snapmaker Orca. Check the four PETG slots and the U1 0.4 mm profile.".into(),
        "Keep 100% scale, 0.20 mm layers and supports off. Check adhesion, short bridges and the layer preview.".into(),
        "Printed keys labelled Spare are extras. Bought hardware is excluded from all plates.".into(),String::new()]);
    if let Some(on) = p.rotor_brim {
        let face = if s.bearing {
            "Keep the hub pockets up."
        } else {
            "Keep the webs flat on the bed."
        };
        let rim = if on {
            "Rotor brims selected at 2 mm, outer edge only."
        } else {
            "Rotor brims are off. If the petal tips lift, try an optional 2 mm outer brim."
        };
        lines.push(format!("{rim} {face}"));
    }
    if let Some(on) = p.fitting_brim {
        lines.push(
            if on {
                "Tall fittings use separate 4–6 mm outer brims. Trim them flush before assembly."
            } else {
                "Fitting brims are off. Check that the narrow parts stay seated on the bed."
            }
            .into(),
        );
    }
    lines.push(String::new());
    custom_notes(s, o, true, &mut lines);
    lines.join("\r\n")
}

/// Portable 3MF contains only positioned meshes. These settings are guidance
/// for the person working in the destination slicer.
pub fn portable_sheet(
    s: &Settings,
    o: &crate::u1::Options,
    t: &crate::u1::output::Target,
    name: &str,
    plates: &[crate::u1::portable::Plate],
) -> String {
    use crate::u1::Scope;
    if o.scope == Scope::Vane && o.custom.is_some() {
        let mut lines = vec![
            format!("WINDCRAFT    /    {}", t.display()),
            name.into(),
            String::new(),
        ];
        lines.extend(plates.iter().map(|p| p.title.clone()));
        custom_notes(s, o, false, &mut lines);
        return lines.join("\r\n");
    }
    let mut lines=vec![
        format!("WINDCRAFT    /    {}",t.display()),name.into(),String::new(),
        "OPEN ONE 3MF PER PLATE".into(),
        format!("In {}, select the actual printer, nozzle and material before slicing.",t.app),
        "Import each 3MF as geometry on a fresh plate. Keep all parts in place at 100% scale in millimetres. Keep the hubs facing up and the flat webs down.".into(),
        "These files contain geometry only. They leave printer settings, colours, brims and supports to you.".into(),
        "For a 0.4 mm nozzle, start with 0.20 mm layers and supports off. Check the first layer, bed exclusions, purge areas and short bridges in Preview.".into()
    ];
    if t.printer == "P1 / X1" {
        lines.push(
            "Check the front-left exclusion on the Bambu Lab build plate before printing.".into(),
        );
    }
    if !matches!(
        o.scope,
        Scope::Fit | Scope::Mount | Scope::Axle | Scope::Share | Scope::Vane
    ) {
        lines.push(if o.brim {
            "The layout leaves room for a 2 mm outer rotor brim. Add it in the slicer only if the tips lift."
        }else{
            "Start without rotor brims. If the tips lift, export again with extra space and set a 2 mm outer brim in the slicer."
        }.into());
    }
    if o.scope == Scope::Axle {
        lines.push("Lay the shaft lengthwise on its flat. Print it and the short key solid. Check the slot and the split tips. The spare key is optional.".into());
    }
    if s.base != "none" && matches!(o.scope, Scope::Mount | Scope::All) {
        lines.push("Use 5 walls and 35% infill on the mast, yoke and loaded fittings. Use solid keys and axle. The layout leaves room for optional 4–6 mm outer brims around tall or narrow fittings.".into());
        lines.push("Spare keys are extras. Purchased parts are excluded from all plates.".into());
    }
    lines.extend([
        "".into(),
        "PLATES    /    LAYOUT SIZE INCLUDING RESERVED BRIM SPACE".into(),
    ]);
    for p in plates {
        lines.push(format!(
            "[ ] {}    /    {} {}    /    {} × {} mm",
            p.title,
            p.objects,
            if p.objects == 1 { "part" } else { "parts" },
            dim(p.extent[0]),
            dim(p.extent[1])
        ));
    }
    lines.extend([
        "".into(),
        "WHAT YOU WILL NEED FOR THE COMPLETE DESIGN".into(),
    ]);
    let parts = shopping(s);
    if parts.is_empty() {
        lines.push("No bought hardware for this configuration. Print the axle and stake.".into());
    }
    lines.extend(parts.into_iter().map(|p| format!("[ ] {p}")));
    lines.extend(["".into(), "ASSEMBLY".into()]);
    custom_notes(s, o, false, &mut lines);
    lines.join("\r\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn list_tracks_mount_drive_and_count() {
        let mut s = Settings {
            construction: "air".into(),
            thickness: 1.,
            pitch: 52.,
            pole_mm: 25.4,
            ..Settings::default()
        };
        assert_eq!(shopping(&s).len(), 5);
        assert!(shopping(&s)[0].starts_with("2 × 608"));
        assert!(shopping(&s)[1].contains("100 mm"));
        assert!(notes(&s)[0].contains("22.15"));
        assert!(notes(&s)[1].contains("26 mm and the key is 40.4 mm"));
        s.base = "clamp".into();
        s.double = false;
        assert!(shopping(&s)[1].contains("70 mm"));
        assert_eq!(shopping(&s).len(), 8);
        assert!(!notes(&s).join(" ").contains("rear rotor"));
        s.bearing = false;
        assert_eq!(shopping(&s).len(), 4);
        s.base = "stake".into();
        assert!(shopping(&s).is_empty());
        s.base = "none".into();
        assert!(notes(&s)[1].contains("own shaft"));
    }
}
