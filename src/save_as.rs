//! Native folder / zip export for SolidCraft 0.78. The host opens the picker,
//! checks every entry and publishes the pair. No file or folder grant is used.
wit_bindgen::generate!({path:"wit",world:"exporter-dialog-plugin"});
use crate::{live::read, plate_state, u1::output};
use craft::plugin::{
    commands, control,
    types::{FieldFailure, PluginError},
};
use serde_json::Value;

struct SaveAs;
type Reply<T> = Result<T, PluginError>;
const UPDATE:&str="Choose Model → WindCraft → Build or update once for this design. You can also use Model → Export plates to save to your usual folder.";
fn invalid(reason: impl Into<String>) -> PluginError {
    PluginError::InvalidInput(FieldFailure {
        field: "design".into(),
        reason: reason.into(),
    })
}
fn parse(s: &str) -> Reply<Value> {
    serde_json::from_str(s).map_err(|e| invalid(e.to_string()))
}
fn inspect() -> Reply<Value> {
    parse(&commands::run("document.inspect", read::INSPECT)?)
}
fn read_geometry(id: &str, p: Value) -> Result<Value, String> {
    let data = commands::run(id, &p.to_string()).map_err(|e| match e {
        PluginError::CommandFailed(f) => f.reason,
        _ => format!("SolidCraft could not read {id}. Reopen the design and try again."),
    })?;
    serde_json::from_str(&data).map_err(|_| "Could not read the current geometry.".into())
}
fn model(doc: &Value) -> Option<&Value> {
    doc["metadata"]
        .get(plate_state::METADATA)
        .filter(|v| v["version"] == 1)
}
impl exports::craft::plugin::dialog_provider::Guest for SaveAs {
    fn update_fields(_entry: String, values: String) -> Reply<String> {
        let mut doc = inspect()?;
        let source = model(&doc).ok_or_else(|| UPDATE.to_owned());
        let v = parse(&values)?;
        let mut hints = plate_state::hints(source, &v, true);
        for key in ["vane_inks", "vane_hex", "detail_hex"] {
            hints[key] = serde_json::json!({"visible":false});
        }
        let d = model(&doc).cloned().unwrap_or_default();
        if let Ok(mut o) = plate_state::fields(&v) {
            if read::suggest_vane(&d, &doc, &v, &mut hints) {
                o.scope = crate::u1::Scope::Vane;
            }
            if !d.is_null() || matches!(o.scope, crate::u1::Scope::Vane | crate::u1::Scope::Share) {
                let names =
                    read::candidates(&d, &mut doc, o.scope, read::Source::Exporter, read_geometry);
                if let Ok(n) = &names {
                    if !n.is_empty() {
                        hints["vane_inks"] = serde_json::json!({"visible":true});
                        if v["vane_inks"] == "custom" {
                            hints["vane_hex"] = serde_json::json!({"visible":true});
                            hints["detail_hex"] = serde_json::json!({"visible":n.len()>1});
                        }
                    }
                }
                read::hints(&mut hints, o.scope, names, &doc);
            }
        }
        Ok(hints.to_string())
    }
}
impl exports::craft::plugin::formats_provider::Guest for SaveAs {
    fn export_file(slot: String, options: String) -> Reply<Vec<u8>> {
        if slot != "plates" {
            return Err(invalid("Choose WindCraft plates in File → Export."));
        }
        let mut state = inspect()?;
        let d = model(&state).cloned().unwrap_or_default();
        let v = parse(&options)?;
        if d.is_null() && v["scope"] != "vane" && v["scope"] != "share" {
            return Err(invalid(UPDATE));
        }
        let (s, opts) = read::resolve(&d, &mut state, &v, read::Source::Exporter, read_geometry)
            .map_err(invalid)?;
        if control::cancelled() {
            return Err(PluginError::Cancelled);
        }
        let target = output::Target::from_values(&v).map_err(invalid)?;
        control::progress(0.1, &format!("Preparing {} plates", target.label));
        let p = output::prepare(
            &s,
            &opts,
            &target,
            v["notes"].as_bool().unwrap_or(true),
            None,
        )
        .map_err(invalid)?;
        if control::cancelled() {
            return Err(PluginError::Cancelled);
        }
        control::progress(0.9, "Packaging the selected files");
        Ok(p.zip())
    }
}
export!(SaveAs);
