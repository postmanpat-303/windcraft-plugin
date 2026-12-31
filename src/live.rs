//! Current-design vanes are never serialized back into a WC2 / WV1 code.
//! The edit guard on rebuilding the design is deliberately independent.
use crate::{vanes::Loops, workshop::dim, Part};

#[derive(Clone, Debug)]
pub struct Vane {
    pub(crate) parts: Vec<Part>,
    pub(crate) loops: Vec<Loops>,
    pub(crate) veins: Loops,
}

impl Vane {
    pub(crate) fn accent(&self) -> Option<&str> {
        self.parts
            .iter()
            .find(|p| p.color != self.parts[0].color)
            .map(|p| p.color.as_str())
    }
    pub(crate) fn has_accent(&self) -> bool {
        self.accent().is_some()
    }
    pub(crate) fn assembly(&self) -> String {
        let mut instructions: String = if self.parts.len() == 1 {
            "Print the custom vane flat. Reuse both tail keys.".into()
        } else {
            format!("Print all {} pieces flat. Dry-fit the details against the .sc model, then bond each to the matching face with a suitable adhesive. Keep both key slots clear.", self.parts.len())
        };
        if !self.veins.is_empty() {
            instructions.push_str(
                " Leaf veins face up. They print as three 0.20 mm layers on the keyed vane.",
            );
        }
        instructions
    }
    pub(crate) fn guide(&self, native: bool, kit: bool) -> String {
        let mut lines = vec!["CUSTOM TAIL VANE".to_string(), self.assembly()];
        let (lo, hi) = self.parts[0].mesh.bbox();
        if !self.veins.is_empty() {
            lines.push("Leaf veins    On".into());
            lines.push(
                "The 2.8 mm base is 3.4 mm thick at the veins. The mounting tab stays flat.".into(),
            );
        }
        lines.push(format!(
            "Keyed vane   {}   {} × {} × 2.8 mm",
            self.parts[0].color,
            dim(hi[1] - lo[1]),
            dim(hi[2] - lo[2])
        ));
        if self.parts.len() > 1 {
            lines.push("With the narrow tab pointing left, face A is the visible side (+X). Face B is the reverse. Match the top and far-end margins against the outline before bonding.".into());
            for (i, p) in self.parts.iter().enumerate().skip(1) {
                let (a, b) = p.mesh.bbox();
                lines.push(format!(
                    "Detail {i}   {}   {} mm   face {}   top {} mm   far end {} mm",
                    p.color,
                    dim(b[0] - a[0]),
                    if p.print[0] > 0. { "A" } else { "B" },
                    dim((hi[2] - b[2]).abs()),
                    dim((hi[1] - b[1]).abs())
                ));
            }
        }
        if native {
            lines.push(format!(
                "U1 tool 3 holds the vane colour{}.",
                if self.has_accent() {
                    " and tool 4 holds the accent"
                } else {
                    ""
                }
            ));
            if kit && self.has_accent() {
                lines.push(
                    "The mast and yoke share tool 2 to keep the project within four colours."
                        .into(),
                );
            }
        }
        lines.push(
            "Keep the editable .sc with this print. A design code cannot reproduce hand edits."
                .into(),
        );
        lines.join("\r\n")
    }
}

#[cfg(any(feature = "plugin", feature = "save-as", test))]
pub(crate) mod read {
    use super::Vane;
    use crate::{
        live_pick, live_shape, plate_state,
        u1::{self, Scope},
        Mesh, Part, Settings,
    };
    use serde_json::{json, Value};

    type Result<T> = std::result::Result<T, String>;
    pub(crate) const INSPECT: &str =
        r#"{"timeline":"summary","bodies":true,"measure":false,"sketches":false}"#;

    /// SolidCraft 0.78 permits appearance and body history queries only in
    /// command execution. A form and a file exporter can read feature definitions.
    #[derive(Clone, Copy, PartialEq)]
    #[allow(dead_code)] // The form and exporter live in different WASM components.
    pub(crate) enum Source {
        Command,
        Exporter,
        Form,
    }

    /// This changes the initial form choice only. An explicit Complete kit
    /// request is never silently downgraded to a smaller export.
    pub(crate) fn suggest_vane(d: &Value, state: &Value, v: &Value, h: &mut Value) -> bool {
        if d.is_null()
            && state["bodies"].as_array().is_some_and(|b| {
                (1..=5).contains(&b.iter().filter(|x| x["visible"] == true).count())
            })
            && v["scope"] != "share"
        {
            h["scope"] = json!({"default":"vane","hint":"For a single vane keep Tail vane only, or choose Share to community for the editable files."});
            return v["scope"] == "all" || v["scope"].is_null();
        }
        false
    }

    fn independent_additions(
        d: &Value,
        state: &Value,
        query: &impl Fn(&str, Value) -> Result<Value>,
    ) -> Result<Value> {
        let help="Check the later features. For joined or cut details use Model → Export plates. To use Save As, sketch a flat vane and extrude each piece as a new body.";
        let timeline = state["timeline"].as_array().ok_or(help)?;
        let end = d["ids"].as_array().and_then(|a| a.last()).ok_or(help)?;
        let index = timeline.iter().position(|f| f["id"] == *end).ok_or(help)?;
        let ids: Vec<_> = timeline[index + 1..]
            .iter()
            .filter(|f| f["suppressed"] != true && f["type"] != "Sketch")
            .map(|f| &f["id"])
            .collect();
        if ids.is_empty() {
            return Ok(json!([]));
        }
        if ids.len() > 6 {
            return Err(help.into());
        }
        let data = query("timeline.inspect", json!({"features":ids}))?;
        let defs = data["features"].as_array().ok_or(help)?;
        if defs.len() != ids.len() {
            return Err(help.into());
        }
        let bodies = state["bodies"].as_array().ok_or(help)?;
        let mut raised = None;
        for &id in &ids {
            let f = defs.iter().find(|f| f["id"] == *id).ok_or(help)?;
            let info = &f["definition"];
            // 0.78's export form can only infer lineage from the feature
            // definitions. Accept a single explicitly targeted final join
            // on a newly added vane, never a join into original hardware.
            if f["component"] == 0
                && f["name"] == "WindCraft / Leaf veins"
                && f["type"] == "extrude"
                && info["operation"] == "join"
                && f["id"] == timeline.last().ok_or(help)?["id"]
                && info["extent"]["direction"] == "positive"
                && info["extent"]["distance"] == "0.6"
            {
                let [target] = info["targets"].as_array().ok_or(help)?.as_slice() else {
                    return Err(help.into());
                };
                let base = bodies
                    .iter()
                    .find(|b| b["name"] == *target && b["visible"] == true)
                    .ok_or(help)?;
                if base["feature"] == *id || !ids.contains(&&base["feature"]) {
                    return Err(help.into());
                }
                raised = Some((target, id));
                continue;
            }
            let separate = info["operation"] == "new_body"
                && matches!(f["type"].as_str(), Some("extrude" | "box" | "cylinder"));
            let reflected = f["type"] == "mirror"
                && info["features"].as_array().is_some_and(Vec::is_empty)
                && info["bodies"].as_array().is_some_and(|x| !x.is_empty());
            if f["component"] != 0
                || (!separate && !reflected)
                || !bodies.iter().any(|b| b["feature"] == *id)
            {
                return Err(help.into());
            }
        }
        // All other permitted operations leave earlier bodies unchanged.
        Ok(Value::Array(
            bodies
                .iter()
                .map(|b| {
                    let mut features = vec![json!({"id":b["feature"]})];
                    if let Some((target, id)) = raised {
                        if b["name"] == *target {
                            features.push(json!({"id":id}));
                        }
                    }
                    json!({"body":b["name"],"features":features})
                })
                .collect(),
        ))
    }
    pub(crate) fn candidates(
        d: &Value,
        state: &mut Value,
        scope: Scope,
        source: Source,
        query: impl Fn(&str, Value) -> Result<Value>,
    ) -> Result<Vec<String>> {
        if !d.is_null() {
            let end = d["ids"].as_array().and_then(|a| a.last());
            if let Some(t) = state["timeline"].as_array() {
                if end.is_some() && t.last().map(|f| &f["id"]) != end {
                    state["lineage"] = if source == Source::Command {
                        query("model.body_features", json!({}))?["bodies"].take()
                    } else {
                        independent_additions(d, state, &query)?
                    };
                }
            }
            if source == Source::Command
                && matches!(
                    scope,
                    Scope::Vane | Scope::Share | Scope::Mount | Scope::All
                )
            {
                if let Some(tail) = d["parts"].as_array().and_then(|p| {
                    p.iter()
                        .filter_map(Value::as_str)
                        .find(|s| s.ends_with(" tail"))
                }) {
                    let looks = query("appearance.list", json!({"active_only":true}))?;
                    if looks["bodies"].get(tail).is_some() {
                        state["tail_recoloured"] = json!(true);
                    }
                }
            }
        }
        let names = live_pick::pick((!d.is_null()).then_some(d), state, scope)?;
        Ok(names)
    }
    fn body_color(name: &str, query: &impl Fn(&str, Value) -> Result<Value>) -> Result<String> {
        let looks = query("appearance.list", json!({"body":name,"active_only":true}))?;
        let body = &looks["body"];
        if body["name"] != name || body["faces"].as_array().is_some_and(|a| !a.is_empty()) {
            return Err("Use a single body colour for each vane piece. Make different-coloured artwork a separate solid.".into());
        }
        // Unpainted solids report null, not an RGB triplet. Keep them printable.
        if body["color"].is_null() {
            return Ok("#D9DFE5".into());
        }
        let rgb: [f64; 3] = serde_json::from_value(body["color"].clone())
            .map_err(|_| "Assign a solid colour to each visible vane body.")?;
        if rgb.iter().any(|v| !(0.0..=1.0).contains(v)) {
            return Err("Check each vane body colour.".into());
        }
        let [r, g, b] = rgb.map(|v| (v * 255.).round() as u8);
        Ok(format!("#{r:02X}{g:02X}{b:02X}"))
    }
    fn part(
        name: &str,
        source: Source,
        query: &impl Fn(&str, Value) -> Result<Value>,
    ) -> Result<Part> {
        let color = if source == Source::Command {
            body_color(name, query)?
        } else {
            "#FFCF00".into()
        };
        let read = |tol: f64| query("model.mesh", json!({"body":name,"tolerance":tol}));
        let mut m = match read(0.02) {
            // Dense curved cutouts such as Shamrock can exceed 0.78's
            // triangle budget. Keep the fine read for ordinary profiles.
            Err(e) if e.contains("transfer budget") => match read(0.046) {
                Err(e) if e.contains("transfer budget") => {
                    read(0.075).map_err(|_| "Simplify the vane outline and try again.")?
                }
                other => other?,
            },
            other => other?,
        };
        if m["component"] != 0 || m["frame"] != "component-local-mm" || m["body"] != name {
            return Err(
                "Keep the vane in the main design, in the same position as the original tail."
                    .into(),
            );
        }
        let mesh = Mesh {
            vertices: serde_json::from_value(m["positions"].take())
                .map_err(|_| "Cannot read the vane points.")?,
            triangles: serde_json::from_value(m["triangles"].take())
                .map_err(|_| "Cannot read the vane faces.")?,
        };
        Ok(Part {
            name: String::new(),
            color,
            mesh,
            hardware: false,
            print: [1., 0., 0.],
        })
    }
    fn joined(state: &Value) -> bool {
        state["timeline"].as_array().is_some_and(|t| {
            t.iter().any(|f| {
                f["name"] == "WindCraft / Leaf veins"
                    && f["suppressed"] != true
                    && f["type"] != "Sketch"
            })
        })
    }

    pub(crate) fn resolve(
        d: &Value,
        state: &mut Value,
        v: &Value,
        source: Source,
        query: impl Fn(&str, Value) -> Result<Value>,
    ) -> Result<(Settings, u1::Options)> {
        let mut o = plate_state::fields(v)?;
        let names = candidates(d, state, o.scope, source, &query)?;
        let s = if d.is_null() {
            // Only Share / Tail vane only can reach this branch. No synthetic
            // windmill, hardware list or base design code leaves the process.
            Settings::from_json(json!({"construction":"air","bearing":false}))?
        } else {
            plate_state::settings(d)?
        };
        if !names.is_empty() {
            let mut parts = names
                .iter()
                .map(|n| part(n, source, &query))
                .collect::<Result<Vec<_>>>()?;
            let existing = joined(state);
            let mut veins = if existing {
                crate::live_relief::extract(&mut parts)?
            } else {
                Vec::new()
            };
            if existing && veins.is_empty() {
                return Err(
                    "Check the Leaf veins feature, or suppress it before exporting the flat vane."
                        .into(),
                );
            }
            let loops = live_shape::validate(&mut parts).map_err(|e| {
                if d.is_null() {
                    e
                } else {
                    format!("Check the later features. {e}")
                }
            })?;
            for (i, p) in parts.iter_mut().enumerate() {
                if source == Source::Exporter {
                    let palette = match v["vane_inks"].as_str().unwrap_or("gold") {
                        "gold" => ["#FFCF00", "#EA4335"],
                        "mint" => ["#67AE91", "#164769"],
                        "white" => ["#F2EDDA", "#273146"],
                        "custom" => [
                            v["vane_hex"].as_str().unwrap_or("#FFCF00"),
                            v["detail_hex"].as_str().unwrap_or("#EA4335"),
                        ],
                        _ => return Err("Choose colours for the custom vane.".into()),
                    };
                    let hex = palette[usize::from(i > 0)].trim().trim_start_matches('#');
                    if hex.len() != 6 || !hex.bytes().all(|c| c.is_ascii_hexdigit()) {
                        return Err("Enter a six-digit colour such as #FFCF00.".into());
                    }
                    p.color = format!("#{}", hex.to_ascii_uppercase());
                }
                p.name = if i == 0 {
                    "Keyed vane".into()
                } else {
                    format!(
                        "Detail {i} - face {}",
                        if p.print[0] > 0. { "A" } else { "B" }
                    )
                };
            }
            if existing || v["add_veins"] == true {
                let avoid: Vec<_> = loops
                    .iter()
                    .zip(&parts)
                    .skip(1)
                    .filter(|(_, part)| part.print[0] > 0.)
                    .map(|(r, _)| r.clone())
                    .collect();
                if !existing {
                    veins = crate::vein_paths::paths(&loops[0], &avoid)?;
                }
                live_shape::check_relief(&loops[0], &avoid, &veins)?;
            }
            o.custom = Some(Vane {
                parts,
                loops,
                veins,
            });
        }
        Ok((s, o))
    }

    pub(crate) fn hints(h: &mut Value, scope: Scope, names: Result<Vec<String>>, state: &Value) {
        let n = match names {
            Err(reason) => {
                h["current"] = json!({"default":"Check design","hint":reason});
                h["summary"] = json!({"default":"Check design","hint":reason});
                return;
            }
            Ok(n) if n.is_empty() => return,
            Ok(n) => n.len(),
        };
        let count = if n == 1 {
            "1 piece".to_owned()
        } else {
            format!("{n} pieces")
        };
        let msg = if n == 1 {
            "Both key slots and the flat face will be checked."
        } else {
            "Raised details print separately. Dry-fit and bond them after printing."
        };
        h["current"] =
            json!({"default":"Custom tail","hint":format!("Current design · {count}. {msg}")});
        if joined(state) {
            h["current"]["hint"] = json!(format!("{count} · Leaf veins included. Suppress the Leaf veins feature to print flat. {msg}"));
        } else {
            h["add_veins"] = json!({"visible":true});
        }
        if matches!(scope, Scope::Vane | Scope::Share) {
            h["name"] = json!({"hint":if scope==Scope::Share {"Optional name for the public draft and files. Leave out personal details."}else{"Optional. Prints only the visible vane and its details."}});
            h["summary"] = if scope == Scope::Share {
                json!({"default":"Private draft","hint":"Editable outline copy, flat 3MF, preview and Workshop.txt. Review before uploading. Keep your original .sc for its curves and history."})
            } else {
                json!({"default":count,"hint":"Keep the full size. Print flat with supports off and reuse both keys."})
            };
        } else {
            let previous = h["summary"]["hint"].as_str().unwrap_or("");
            h["summary"]["hint"] = json!(format!(
                "{previous} Your custom tail is included. {msg} Extra plates are added if needed."
            ));
        }
    }
}
