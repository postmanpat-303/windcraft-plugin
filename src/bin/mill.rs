//! Development and validation CLI. One settings object per input line.
//! With --summary, omit meshes. A bad recipe is a line-level error in batch mode.
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use windcraft::{build, Settings};
fn process(input: &str, summary: bool) -> Result<Vec<u8>, String> {
    let s: Value = serde_json::from_str(input).map_err(|e| e.to_string())?;
    let kit = build(Settings::from_json(s)?, false)?;
    if summary {
        serde_json::to_vec(&kit.summary())
    } else {
        serde_json::to_vec(&kit)
    }
    .map_err(|e| e.to_string())
}
fn main() {
    let summary = std::env::args().any(|s| s == "--summary");
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        let data =
            process(&line, summary).unwrap_or_else(|e| json!({"error":e}).to_string().into_bytes());
        if out
            .write_all(&data)
            .and_then(|_| out.write_all(b"\n"))
            .and_then(|_| out.flush())
            .is_err()
        {
            break;
        }
    }
}
