//! Standalone editable model, neutral print and picture for Workshop.
//! Only a maker clicking Publish on Workshop can put a design online.
use super::{
    job_name,
    output::{base, Asset, Delivery},
    portable, vane_art, Options, Scope,
};
use crate::{tail::Design, vane_native, Settings};

pub(crate) const CHOOSE:&str="In WindCraft choose Tail → Community vanes or Create your own, then build. For Leaf or Arrow choose Tail vane only.";

fn draft(d: &Design) -> Vec<u8> {
    let source = if d.is_gallery() {
        "Original vane by mrgreen for WindCraft. Please credit the original maker when you share a remix."
    } else {
        "Made with the WindCraft keyed vane template by mrgreen."
    };
    let edit = if d.is_gallery() {
        "Work on a copy of the SolidCraft sketch. Preserve both key slots and the mounting end."
    } else {
        "Open the .sc in a new tab. Edit the outline or add a new sketch on the broad face and cut through. Leave the mounting tab and key slots unchanged."
    };
    let mut title = d.title();
    if !title.ends_with(" Tail") {
        title.push_str(" tail");
    }
    let code = d.code();
    let minimum = if code == "WV1-FART" { "2.5.1" } else { "2.5" };
    let lines=[
        format!("WindCraft · {title} vane"),
        String::new(),
        "DESCRIPTION FOR WORKSHOP".into(),
        format!("A swappable {title} vane for WindCraft garden windmills. Fits the standard two-key swivel yoke."),
        format!("Vane code    {code}"),
        format!("In WindCraft {minimum} or later, choose Tail → Community vanes → Paste a vane code. Paste this code and build to change just the vane."),
        "Print the 3MF flat at 100% in millimetres. Start with PETG, 0.20 mm layers and supports off. Reuse the two tail keys. Check that the keys seat and the head turns freely.".into(),
        source.into(),
        "https://workshop.solidcraft.io/plugin/mrgreen/windcraft".into(),
        "".into(),
        "SUGGESTED SEARCH TERMS".into(),
        "WindCraft, tail vane, windmill, garden, two-key mount".into(),
        "".into(),
        "BEFORE YOU SHARE".into(),
        "1. Open the .sc and check the shape. Preview the 3MF in your slicer and test the fit.".into(),
        format!("2. {edit} The mounting end is 2.8 mm thick. The two 2.9 × 4.9 mm openings are 17 mm apart, centre to centre."),
        "3. If you edit the model outside WindCraft, export a fresh flat 3MF and picture. Remove the vane code from the description or label it as the starting design.".into(),
        "4. Visit https://workshop.solidcraft.io/publish and choose Upload a model. Add the .sc, the 3MF preview and the PNG picture. Paste the title and description above. Add your own credit, test notes and licence.".into(),
        "5. Review the files and credits. Publish only artwork you have permission to share. Nothing was uploaded by WindCraft.".into(),
        "".into(),
    ];
    lines.join("\r\n").into_bytes()
}

pub(super) fn pack(s: &Settings, o: &Options, index: Option<u64>) -> Result<Delivery, String> {
    if o.scope != Scope::Share || s.base == "none" {
        return Err("Choose a mount and build your WindCraft vane before sharing.".into());
    }
    let d = s.vane()?.ok_or(CHOOSE)?;
    // The local project name belongs to the enclosing directory only.
    let folder = job_name(s, o)?;
    let plain = Options {
        scope: Scope::Share,
        ..Default::default()
    };
    let mut plates = portable::export(s, &plain, [200., 200.], "Workshop")?;
    if plates.len() != 1 || plates[0].objects != 1 {
        return Err("Expected one standalone vane.".into());
    }
    let plate = plates.remove(0);
    let loops = d.loops()?;
    let sc = vane_native::document(&d.id, &d.body(), d.hex(), &loops)?;
    let picture = vane_art::render(&loops, d.hex(), 1024)?;
    let prefix = base(index, &folder, crc32fast::hash(&plate.bytes));
    let name = format!("WindCraft - {}", d.title());
    let asset = |file: String, data: Vec<u8>| Asset {
        path: format!("{prefix}/{file}"),
        data,
    };
    Ok(Delivery {
        models: vec![
            asset(format!("{name}.sc"), sc),
            asset(format!("{name}.3mf"), plate.bytes),
            asset(format!("{name}.png"), picture),
        ],
        workshop: Some(asset("Workshop.txt".into(), draft(&d))),
        plates: vec![plate.title],
        objects: 1,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn pack_is_a_standalone_vane_not_a_windmill_project() {
        for code in [
            "WV1-SMILEY",
            "WV1-SHAMROCK",
            "WV1-FART",
            "WV1-PENNANT-GREEN-A7",
            "WV1-ROUND-INK",
            "WV1-SHIELD-CORAL-BOB",
        ] {
            let make = |style: &str, pole: f64| {
                let s=Settings::from_json(json!({"construction":"air","tail":"community","community_vane":"code","vane_code":code,"style":style,"pole_mm":pole})).unwrap();
                let o = Options {
                    scope: Scope::Share,
                    name: "Private client".into(),
                    ..Default::default()
                };
                pack(&s, &o, Some(3)).unwrap()
            };
            let p = make("sunflower", 25.4);
            let alt = make("web", 18.);
            assert_eq!(p.objects, 1);
            assert_eq!(p.files().count(), 4);
            for (file, other) in p.files().zip(alt.files()) {
                assert!(file.data.len() < super::super::LIMIT);
                assert_eq!(file.data, other.data, "Different pack for the same vane");
                assert!(!file.data.is_empty());
            }
            assert!(p.models[0].path.ends_with(".sc"));
            assert!(p.models[1].path.ends_with(".3mf"));
            assert!(p.models[2].data.starts_with(b"\x89PNG"));
            let guide = String::from_utf8_lossy(&p.workshop.as_ref().unwrap().data);
            assert!(guide.contains(code));
            if code == "WV1-FART" {
                assert!(guide.contains("In WindCraft 2.5.1 or later"));
                assert!(p.models[0].path.ends_with("WindCraft - Fart Tail.sc"));
                assert!(guide.starts_with("WindCraft · Fart Tail vane\r\n"));
                assert!(guide.contains("Original vane by mrgreen"));
            }
        }
    }
}
