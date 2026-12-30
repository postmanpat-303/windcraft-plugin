//! Save only after the user submits the dedicated, preview-disabled entry.
use super::craft::plugin::{files, log, user_storage};
use super::{bad, control, json, old_features, PluginError, Reply, Settings, Value};
use crate::destination::{Location, KEY};
use crate::plate_state::{self, fields, mount, settings};
use crate::{u1, workshop};

const COUNTER: &str = "u1.serial";

fn location() -> Reply<Location> {
    Ok(Location::from_saved(user_storage::get(KEY)?.as_deref()))
}
fn remember(loc: &Location) -> Reply<()> {
    user_storage::set(
        KEY,
        &serde_json::to_string(loc).map_err(|e| bad(e.to_string()))?,
    )
}

/// Settings-only command for the folder chooser. The user approves a root in
/// SolidCraft separately. This can't grant access, discover files or edit CAD.
pub(super) fn configure(v: Value) -> Reply<String> {
    let loc = match v.get("root") {
        None => location()?,
        Some(value) => {
            let loc = Location::from_root(
                value
                    .as_str()
                    .ok_or_else(|| bad("Choose the approved folder."))?,
            )
            .map_err(bad)?;
            remember(&loc)?;
            loc
        }
    };
    Ok(json!(loc).to_string())
}

pub(super) fn report(s: &Settings, hints: &mut Value) {
    let list = workshop::shopping(s);
    let count = if !s.bearing {
        0
    } else if s.base == "none" || s.keyed {
        1
    } else {
        4
    };
    let drive = if !s.bearing && s.base == "none" {
        "Supply your own shaft".to_owned()
    } else if !s.bearing {
        "Printed 8 mm axle".into()
    } else if s.keyed {
        format!(
            "{} × 608 · printed 7.90 mm shaft",
            if s.double { 2 } else { 1 }
        )
    } else if s.base == "none" {
        list[0].clone()
    } else {
        format!(
            "{} × 608 · M8 × {} mm",
            if s.double { 2 } else { 1 },
            if s.double { 100 } else { 70 }
        )
    };
    let notes = workshop::notes(s);
    hints["drive"] = json!({"default":drive,"hint":if s.keyed {format!("{} · Trial only. Check fit with the short axle key.",list[0])} else if count==0 {notes[0].clone()}else{list[..count].join(" · ")}});
    let extras = if count == list.len() {
        "No extra mount hardware in this selection.".into()
    } else {
        list[count..].join(" · ")
    };
    hints["mounting"] = json!({"default":mount(s),"hint":extras});
    hints["fitting"] = json!({"default":"See Export plates","hint":notes[1]});
}

pub(super) fn dialog(d: &Value, v: &Value) -> Reply<Value> {
    let mut hints = plate_state::hints(Ok(d), v, false);
    let loc = location()?;
    if let Ok(t) = loc.select(v["destination"].as_str()) {
        if t.location.destination != t.location.root {
            hints["scope"] = json!({"hint":format!("Approved folder · {} · Use File → Export → Additional Formats for other locations.",loc.root)});
        }
    }
    hints["destination"] =
        json!({"default":loc.destination,"hint":loc.hint(v["destination"].as_str())});
    Ok(hints)
}

pub(super) fn save(d: &Value, v: Value) -> Reply<String> {
    let s = settings(d).map_err(bad)?;
    old_features(d)?;
    let o = fields(&v).map_err(bad)?;
    let loc = location()?;
    let target = loc.select(v["destination"].as_str()).map_err(bad)?;
    let notes = v["notes"].as_bool().unwrap_or(true);
    if control::cancelled() {
        return Err(PluginError::Cancelled);
    }
    let profile = u1::output::Target::from_values(&v).map_err(bad)?;
    control::progress(0.1, &format!("Preparing {} plates", profile.label));
    let serial = user_storage::get(COUNTER)?
        .as_deref()
        .unwrap_or("0")
        .parse::<u64>()
        .ok()
        .and_then(|n| n.checked_add(1))
        .ok_or_else(|| bad("Cannot allocate the next project number."))?;
    let p = u1::output::prepare(&s, &o, &profile, notes, Some(serial)).map_err(bad)?;
    if p.files().any(|asset| asset.data.len() > u1::LIMIT) {
        return Err(bad("A file exceeds the quick save limit. Use File → Export → Additional Formats → WindCraft plates to save it in a folder or ZIP."));
    }
    let file = &p.models[0].path;
    control::progress(0.9, file);
    for asset in p.files() {
        if control::cancelled() {
            return Err(PluginError::Cancelled);
        }
        files::write_file("plates", &target.file(&asset.path), &asset.data)?;
    }
    if target.location != loc {
        remember(&target.location)?;
    }
    user_storage::set(COUNTER, &serial.to_string())?;
    if control::cancelled() {
        return Err(PluginError::Cancelled);
    }
    let destination = target.location.destination;
    let saved = match file.split_once('/') {
        None => destination.clone(),
        Some((dir, _)) => format!(
            "{destination}{}{dir}",
            if destination.contains('\\') {
                "\\"
            } else {
                "/"
            }
        ),
    };
    control::progress(1.0, &format!("Saved to {saved}"));
    log::log(
        log::Level::Info,
        &format!(
            "WindCraft · {} · {} plates saved in {saved}",
            profile.label,
            p.plates.len()
        ),
    );
    let message = if profile.native() {
        format!("Saved to {saved}. Open the 3MF as a project in Snapmaker Orca.")
    } else {
        format!(
            "Saved to {saved}. Import one 3MF per plate in {} at 100% scale.",
            profile.app
        )
    };
    Ok(
        json!({"destination":destination,"folder":saved,"file":file,
              "files":p.models.iter().map(|m| &m.path).collect::<Vec<_>>(),
              "workshop":p.workshop.as_ref().map(|m| &m.path),
              "plates":p.plates,"parts":p.objects,"bytes":p.models.iter().map(|m|m.data.len()).sum::<usize>(),
              "code":s.encode(),"slicer":profile.id,"bed":profile.bed,"message":message})
        .to_string(),
    )
}
