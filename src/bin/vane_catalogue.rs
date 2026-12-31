//! Generate the designer's chooser tiles or a local test pack from a vane code.
use serde_json::json;
use std::{fs, path::PathBuf};
use windcraft::{
    u1::{self, output},
    vanes, Settings,
};
fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let dest = PathBuf::from(
        args.next()
            .ok_or("Pass an output folder and optionally a WV1 code.")?,
    );
    fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
    if let Some(code) = args.next() {
        let s = Settings::from_json(
            json!({"construction":"air","tail":"community","community_vane":"code","vane_code":code}),
        )?;
        let t = output::Target::from_values(&json!({"scope":"share"}))?;
        let o = u1::Options {
            scope: u1::Scope::Share,
            ..Default::default()
        };
        let p = output::prepare(&s, &o, &t, true, None)?;
        for f in p.files() {
            let path = dest.join(&f.path);
            fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
            fs::write(&path, &f.data).map_err(|e| e.to_string())?;
            println!("{}  {}", f.data.len(), path.display());
        }
        return Ok(());
    }
    for (id, ink) in [
        ("smiley", "#FFDF00"),
        ("shamrock", "#159657"),
        ("fart", "#FFDF00"),
        ("round", "#078CBA"),
        ("shield", "#EF5849"),
        ("pennant", "#263854"),
        ("code", "#18485C"),
    ] {
        let mut loops = if id == "code" {
            vanes::profile("pennant", "WV1")?
        } else {
            vanes::profile(id, "")?
        };
        if id == "code" {
            // A standalone coupon, distinct from the selectable printed vanes.
            loops.drain(1..3);
            loops[0] = vec![
                [75., -33.],
                [82., -40.],
                [188., -40.],
                [195., -33.],
                [195., -7.],
                [188., 0.],
                [195., 7.],
                [195., 33.],
                [188., 40.],
                [82., 40.],
                [75., 33.],
                [75., 7.],
                [82., 0.],
                [75., -7.],
            ];
        }
        let data = u1::vane_art::render(&loops, ink, 384)?;
        fs::write(dest.join(format!("vane-{id}.png")), data).map_err(|e| e.to_string())?;
    }
    Ok(())
}
