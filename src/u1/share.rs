//! Standalone editable model, neutral print and picture for Workshop.
//! Only a maker clicking Publish on Workshop can put a design online.
use super::{
    job_name,
    output::{base, Asset, Delivery},
    portable, vane_art, Options, Scope,
};
use crate::{tail::Design, vane_native, Settings};

const AUTOFILL:&str = concat!(
    "AUTOFILL THE WORKSHOP FORM\r\n",
    "Optional browser extension · WindCraft Workshop drafts\r\n",
    "https://github.com/postmanpat-303/windcraft-plugin/blob/main/docs/SHARING.md#optional-browser-helper\r\n",
    "On Workshop, open Upload a model → Share a WindCraft vane. Drop this Workshop.txt or the original ZIP into the extension. Preview the formatted description, check the name and summary, then choose Fill Workshop draft. Keep windcraft-vane in the tags.\r\n",
    "Add your .sc, 3MF and picture separately. You choose the licence, confirm your rights and publish.\r\n",
    "Prefer to copy the text? Open https://postmanpat-303.github.io/windcraft-plugin/share/\r\n"
);

pub(crate) const CHOOSE:&str="Choose Tail → Create your own or Community vanes and build first. For a handmade vane, show it in place of the original tail. For the stock Leaf or Arrow use Export plates → Tail vane only.";

fn draft(d: &Design, veins: bool) -> Vec<u8> {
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
    let minimum = if veins {
        "2.6.0"
    } else if code == "WV1-FART" {
        "2.5.1"
    } else {
        "2.5"
    };
    let finish = if veins {
        "Turn on Leaf veins before building. The 0.6 mm pattern faces up."
    } else {
        "Leave Leaf veins off for the flat version."
    };
    let lines=[
        format!("WindCraft · {title} vane"),
        String::new(),
        "DESCRIPTION FOR WORKSHOP".into(),
        format!("A swappable {title} vane for WindCraft garden windmills. Fits the standard two-key swivel yoke."),
        format!("Vane code    {code}"),
        format!("Leaf veins    {}",if veins {"On"}else{"Off"}),
        format!("In WindCraft {minimum} or later, choose Tail → Community vanes → Paste a vane code. Paste the outline code. {finish} Build to change just the vane."),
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
        "3. After editing the sketch, choose Model → Share to community to prepare a fresh set. Keep the original .sc with its history. Remove the outline code if the shape changed.".into(),
        "4. Visit https://workshop.solidcraft.io/publish and choose Upload a model. Add the .sc, the 3MF preview and the PNG picture. Paste the title and description above. Add your own credit, test notes and licence.".into(),
        "5. Review the files and credits. Publish only artwork you have permission to share. Nothing was uploaded by WindCraft.".into(),
        "".into(),
    ];
    (lines.join("\r\n") + "\r\n" + AUTOFILL).into_bytes()
}

pub(super) fn pack(s: &Settings, o: &Options, index: Option<u64>) -> Result<Delivery, String> {
    if let Some(v) = &o.custom {
        return hand(s, o, v, index);
    }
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
    let (sc, picture) = if s.veins() {
        let paths = crate::vein_paths::paths(&loops, &[])?;
        (
            crate::live_native::with_veins(&sc, &paths)?,
            vane_art::veined(&loops, &paths, d.hex(), 1024)?,
        )
    } else {
        (sc, vane_art::render(&loops, d.hex(), 1024)?)
    };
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
        workshop: Some(asset("Workshop.txt".into(), draft(&d, s.veins()))),
        plates: vec![plate.title],
        objects: 1,
    })
}

fn hand(
    s: &Settings,
    o: &Options,
    v: &super::Vane,
    index: Option<u64>,
) -> Result<Delivery, String> {
    let folder = job_name(s, o)?;
    let title = folder
        .strip_suffix(" - Workshop vane")
        .ok_or("Check the vane name.")?;
    if title.chars().count() > 52 || !title.chars().any(char::is_alphanumeric) {
        return Err(
            "Use a vane name of 52 characters or fewer with at least one letter or number.".into(),
        );
    }
    let plates = portable::export(s, o, [270., 270.], "Workshop")?;
    let n = plates.iter().map(|p| p.objects).sum();
    if n != v.parts.len() || plates.is_empty() {
        return Err("Check all the vane pieces before sharing.".into());
    }
    let sc = crate::live_native::document(title, &v.parts, &v.loops)?;
    let sc = if v.veins.is_empty() {
        sc
    } else {
        crate::live_native::with_veins(&sc, &v.veins)?
    };
    let picture = vane_art::custom(v, 768)?;
    let mut hash = crc32fast::Hasher::new();
    hash.update(&sc);
    for p in &plates {
        hash.update(&p.bytes);
    }
    let prefix = base(index, &folder, hash.finalize());
    let file = |name: String, data: Vec<u8>| Asset {
        path: format!("{prefix}/{name}"),
        data,
    };
    let stem = format!("WindCraft - {title}");
    let mut models = vec![file(format!("{stem}.sc"), sc)];
    let mut labels = Vec::new();
    let multiple = plates.len() > 1;
    for (i, p) in plates.into_iter().enumerate() {
        let suffix = if multiple {
            format!(" - {}", i + 1)
        } else {
            String::new()
        };
        models.push(file(format!("{stem}{suffix}.3mf"), p.bytes));
        labels.push(p.title);
    }
    models.push(file(format!("{stem}.png"), picture));
    let text = format!(
        include_str!("hand-vane.txt"),
        title = title,
        assembly = v.assembly(),
        guide = v.guide(false, false),
    );
    let draft = text.lines().collect::<Vec<_>>().join("\r\n") + "\r\n\r\n" + AUTOFILL;
    Ok(Delivery {
        models,
        workshop: Some(file("Workshop.txt".into(), draft.into_bytes())),
        plates: labels,
        objects: n,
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
            assert!(guide.contains("AUTOFILL THE WORKSHOP FORM"));
            assert!(guide.contains("docs/SHARING.md#optional-browser-helper"));
            if code == "WV1-FART" {
                assert!(guide.contains("In WindCraft 2.5.1 or later"));
                assert!(p.models[0].path.ends_with("WindCraft - Fart Tail.sc"));
                assert!(guide.starts_with("WindCraft · Fart Tail vane\r\n"));
                assert!(guide.contains("Original vane by mrgreen"));
            }
        }
    }
}
