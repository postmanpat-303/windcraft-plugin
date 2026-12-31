//! Save only after the user submits the dedicated, preview-disabled entry.
use super::craft::plugin::{files, log, user_storage};
use super::{
    bad, control, inspect_export, invalid, json, read_geometry, PluginError, Reply, Settings, Value,
};
use crate::destination::{subfolder, Location, Target, KEY};
use crate::live::read;
use crate::plate_state::{self, fields, mount};
use crate::{u1, workshop};

const COUNTER: &str = "u1.serial";
const RELATIVE: &str = "u1.subfolder";
const APPROVED_HINT: &str = "The folder chosen at installation. Check write access to ‘plates’ in Preferences → Plugins. For other locations use File → Export → Additional Formats → WindCraft plates with Save As.";
const CHILD_HINT: &str =
    "Enter a name such as Garden or Garden/Blue. Missing subfolders are created when you save.";

fn last_child() -> Reply<Option<String>> {
    let value = user_storage::get(RELATIVE)?;
    Ok(value
        .and_then(|s| serde_json::from_str::<String>(&s).ok())
        .and_then(|s| {
            if s.is_empty() {
                Some(s)
            } else {
                subfolder(&s).ok()
            }
        }))
}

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
    let mut result = json!(loc);
    if loc.root.is_empty() {
        // The Windows helper can resolve the last successful relative save
        // against the host's current grant. This does not grant any access.
        if let Some(child) = last_child()? {
            result["subfolder"] = json!(child);
        }
    }
    Ok(result.to_string())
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
    if let Ok(o) = fields(v) {
        let mut state = inspect_export()?;
        let scope = if read::suggest_vane(d, &state, v, &mut hints) {
            u1::Scope::Vane
        } else {
            o.scope
        };
        let names = read::candidates(d, &mut state, scope, read::Source::Form, read_geometry);
        read::hints(&mut hints, scope, names, &state);
    }
    let loc = location()?;
    // Install grants and per-user settings have different lifetimes. On a
    // clean install the host knows the folder but the plugin knows only its
    // grant name. Don't show Browse until we can validate an absolute path.
    if loc.root.is_empty() {
        hints["other_folders"] = json!({"visible":false});
        let last = last_child()?.unwrap_or_default();
        let mode = if last.is_empty() {
            "approved"
        } else {
            "subfolder"
        };
        hints["save_to"] = json!({"default":mode,"hint":APPROVED_HINT});
        let child = v["subfolder"].as_str().unwrap_or(&last);
        let hint = if child.is_empty() {
            CHILD_HINT.to_owned()
        } else {
            subfolder(child)
                .map(|s| format!("Inside the approved plates folder / {s}"))
                .unwrap_or_else(|e| e)
        };
        hints["subfolder"] = json!({"default":last,"hint":hint});
        // Never drop a supplied full path from a script or a stale dialog.
        // The save handler must reject it rather than writing somewhere else.
        hints["destination"] = match v["destination"].as_str() {
            Some(p) if !p.is_empty() => json!({"hint":loc.hint(Some(p))}),
            _ => json!({"visible":false}),
        };
        return Ok(hints);
    }
    hints["save_to"] = json!({"visible":false});
    hints["subfolder"] = json!({"visible":false});
    let route = "For another drive, choose Additional Formats → WindCraft plates with the Save As companion.";
    let help = match loc.select(v["destination"].as_str()) {
        Ok(t) if t.location.destination != t.location.root => {
            format!("Approved folder · {} · {route}", loc.root)
        }
        _ => route.to_string(),
    };
    hints["other_folders"] = json!({"hint":help});
    hints["destination"] =
        json!({"default":loc.destination,"hint":loc.hint(v["destination"].as_str())});
    Ok(hints)
}

pub(super) fn save(d: &Value, v: Value) -> Reply<String> {
    let (s, o) = read::resolve(
        d,
        &mut inspect_export()?,
        &v,
        read::Source::Command,
        read_geometry,
    )
    .map_err(bad)?;
    let loc = location()?;
    let choice = v["destination"].as_str();
    let target = if loc.root.is_empty() {
        if choice.is_some_and(|s| !s.is_empty()) {
            return Err(invalid("destination", loc.hint(choice)));
        }
        let child = match v["save_to"].as_str() {
            Some("approved") => None,
            Some("subfolder") => Some(v["subfolder"].as_str().unwrap_or("")),
            _ => return Err(invalid("save_to", "Choose Approved folder or Subfolder.")),
        };
        Target::approved(child).map_err(|s| invalid("subfolder", s))?
    } else {
        loc.select(choice).map_err(|s| invalid("destination", s))?
    };
    let notes = v["notes"].as_bool().unwrap_or(true);
    if control::cancelled() {
        return Err(PluginError::Cancelled);
    }
    let profile = u1::output::Target::from_values(&v).map_err(bad)?;
    let sharing = o.scope == u1::Scope::Share;
    control::progress(
        0.1,
        &format!(
            "Preparing {}",
            if sharing {
                "Workshop vane pack"
            } else {
                profile.label
            }
        ),
    );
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
    if loc.root.is_empty() {
        let child = serde_json::to_string(target.relative()).map_err(|e| bad(e.to_string()))?;
        user_storage::set(RELATIVE, &child)?;
    } else if target.location != loc {
        remember(&target.location)?;
    }
    user_storage::set(COUNTER, &serial.to_string())?;
    if control::cancelled() {
        return Err(PluginError::Cancelled);
    }
    let destination = target.display();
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
    let message = if sharing {
        format!("Draft saved in {saved}. Open Workshop.txt to review the files and tags. Nothing was uploaded.")
    } else if profile.native() {
        if o.custom.as_ref().is_some_and(|v| v.parts.len() > 1) {
            format!("Saved to {saved}. The tail and its raised details print flat as separate pieces. Open the 3MF as a project in Snapmaker Orca.")
        } else {
            format!("Saved to {saved}. Open the 3MF as a project in Snapmaker Orca.")
        }
    } else {
        format!(
            "Saved to {saved}. Import one 3MF per plate in {} at 100% scale.",
            profile.app
        )
    };
    Ok(
        json!({"destination":(!loc.root.is_empty()).then_some(&target.location.destination),
              "subfolder":target.relative(),"folder":saved,"file":file,
              "files":p.models.iter().map(|m| &m.path).collect::<Vec<_>>(),
              "workshop":p.workshop.as_ref().map(|m| &m.path),
              "plates":p.plates,"parts":p.objects,"bytes":p.models.iter().map(|m|m.data.len()).sum::<usize>(),
              "code":o.custom.is_none().then(||s.encode()),"slicer":profile.id,"bed":profile.bed,"message":message})
        .to_string(),
    )
}
