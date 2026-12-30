//! Native QA harness. JSON {"settings":{...},"options":{...}} on stdin.
use serde_json::{json, Value};
use windcraft::{u1, Settings};

fn main() -> Result<(), String> {
    let output = std::env::args_os()
        .nth(1)
        .ok_or("Pass a .3mf destination.")?;
    let mut params: Value = serde_json::from_reader(std::io::stdin()).map_err(|e| e.to_string())?;
    let s = Settings::from_json(params["settings"].take())?;
    let o = serde_json::from_value(
        params
            .get_mut("options")
            .map(Value::take)
            .unwrap_or(json!({})),
    )
    .map_err(|e| e.to_string())?;
    let project = u1::export(&s, &o)?;
    std::fs::write(output, &project.bytes).map_err(|e| e.to_string())?;
    if let Some(path) = std::env::args_os().nth(2) {
        std::fs::write(path, windcraft::workshop::sheet(&s, &project))
            .map_err(|e| e.to_string())?;
    }
    println!(
        "{}",
        json!({"code":s.encode(),"bytes":project.bytes.len(),"name":project.name,
                         "objects":project.objects,"plates":project.plates})
    );
    Ok(())
}
