//! Native folder / zip export for SolidCraft 0.78. The host opens the picker,
//! checks every entry and publishes the pair. No file or folder grant is used.
wit_bindgen::generate!({path:"wit",world:"exporter-dialog-plugin"});
use crate::{plate_state, u1::output};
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
    parse(&commands::run(
        "document.inspect",
        r#"{"timeline":"summary","bodies":false,"measure":false,"sketches":false}"#,
    )?)
}
fn model(doc: &Value) -> Option<&Value> {
    doc["metadata"]
        .get(plate_state::METADATA)
        .filter(|v| v["version"] == 1)
}
impl exports::craft::plugin::dialog_provider::Guest for SaveAs {
    fn update_fields(_entry: String, values: String) -> Reply<String> {
        let doc = inspect()?;
        let source = model(&doc).ok_or_else(|| UPDATE.to_owned());
        Ok(plate_state::hints(source, &parse(&values)?, true).to_string())
    }
}
impl exports::craft::plugin::formats_provider::Guest for SaveAs {
    fn export_file(slot: String, options: String) -> Reply<Vec<u8>> {
        if slot != "plates" {
            return Err(invalid("Choose WindCraft plates in File → Export."));
        }
        let state = inspect()?;
        let d = model(&state).ok_or_else(|| invalid(UPDATE))?;
        let s = plate_state::settings(d).map_err(invalid)?;
        plate_state::verified_features(d, &state).map_err(invalid)?;
        let v = parse(&options)?;
        let opts = plate_state::fields(&v).map_err(invalid)?;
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
