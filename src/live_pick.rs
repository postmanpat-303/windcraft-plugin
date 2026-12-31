//! Read-only export selection. A body name is only an address for the next
//! geometry check. Never use these results to delete or rebuild features.
use crate::{plate_state, u1::Scope};
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const HISTORY: &str = "Check the later features. Keep the rest of the WindCraft kit unchanged, or open the vane alone in a new design and export Tail vane only.";
const SHOW: &str = "Show the vane and its artwork only (up to five bodies), then export again.";
const BUILD: &str = "Build a design in WindCraft first. For a standalone vane, choose Tail vane only or Share to community.";

#[derive(Deserialize)]
struct Feature<'a> {
    id: u64,
    name: &'a str,
    #[serde(rename = "type")]
    kind: &'a str,
    #[serde(default)]
    suppressed: bool,
    #[serde(default)]
    rolled_back: bool,
    error: Option<&'a str>,
}

#[derive(Deserialize)]
struct Body<'a> {
    name: &'a str,
    feature: u64,
    visible: bool,
    #[serde(default)]
    removed_later: bool,
}

fn visible(names: Vec<String>) -> Result<Vec<String>, String> {
    if (1..=5).contains(&names.len()) {
        Ok(names)
    } else {
        Err(SHOW.into())
    }
}

/// Empty means the normal recipe is safe. For later solid edits the host
/// attaches model.body_features.bodies as "lineage": document.inspect gives
/// just the creation feature, which cannot reveal cuts or consumed bodies.
/// A separate appearance query flags a recolour invisible to the timeline.
pub(crate) fn pick(d: Option<&Value>, state: &Value, scope: Scope) -> Result<Vec<String>, String> {
    let vane_only = matches!(scope, Scope::Vane | Scope::Share);
    if d.is_none() && !vane_only {
        return Err(BUILD.into());
    }
    let timeline = Vec::<Feature>::deserialize(&state["timeline"]).map_err(|_| HISTORY)?;
    let bodies = Vec::<Body>::deserialize(&state["bodies"]).map_err(|_| HISTORY)?;
    if ["truncated", "timeline_truncated", "bodies_truncated"]
        .iter()
        .any(|k| state[k] == true)
        || state["offset"].as_u64().unwrap_or(0) != 0
        || state["marker"]
            .as_u64()
            .is_some_and(|n| n != timeline.len() as u64)
        || !state["active_sketch"].is_null()
    {
        return Err(
            "Finish the sketch and move the history marker to the end before exporting.".into(),
        );
    }
    let mut active = BTreeSet::new();
    let mut seen = BTreeSet::new();
    for f in &timeline {
        if !seen.insert(f.id) || f.rolled_back || f.error.is_some() {
            return Err(HISTORY.into());
        }
        if !f.suppressed {
            active.insert(f.id);
        }
    }
    let mut names = BTreeSet::new();
    for b in &bodies {
        if b.removed_later
            || b.name.trim().is_empty()
            || !names.insert(b.name)
            || !active.contains(&b.feature)
        {
            return Err(HISTORY.into());
        }
    }
    let Some(d) = d else {
        return visible(
            bodies
                .iter()
                .filter(|b| b.visible)
                .map(|b| b.name.into())
                .collect(),
        );
    };

    let s = plate_state::settings(d)?;
    let ids = Vec::<u64>::deserialize(&d["ids"]).map_err(|_| HISTORY)?;
    let parts = Vec::<&str>::deserialize(&d["parts"]).map_err(|_| HISTORY)?;
    if ids.is_empty()
        || ids.len() > 100
        || ids.len() != parts.len()
        || ids.iter().collect::<BTreeSet<_>>().len() != ids.len()
        || parts.iter().collect::<BTreeSet<_>>().len() != parts.len()
    {
        return Err(HISTORY.into());
    }
    let expected = match s.vane()? {
        Some(design) => design.body(),
        None if s.tail == "arrow" => "Arrow tail".into(),
        None => "Leaf tail".into(),
    };
    let tail = parts.iter().position(|&n| n == expected).map(|i| ids[i]);
    let fitted = matches!(s.layout.as_str(), "assembly" | "mount") && s.base != "none";
    if parts.iter().filter(|n| n.ends_with(" tail")).count() != usize::from(tail.is_some())
        || (fitted && (s.layout == "assembly" || s.plate == 0) && tail.is_none())
    {
        return Err(HISTORY.into());
    }

    // Keep the original ordered block, including its feature names and IDs.
    // Sketches or bodies that predate the block are never vane candidates.
    let mut end = timeline
        .iter()
        .position(|f| f.id == ids[0])
        .ok_or(HISTORY)?;
    let mut protected = BTreeMap::new();
    for (&id, &name) in ids.iter().zip(&parts) {
        let is_tail = Some(id) == tail;
        if is_tail && !seen.contains(&id) && !matches!(scope, Scope::All | Scope::Mount) {
            continue;
        }
        let f = timeline.get(end).ok_or(HISTORY)?;
        if f.id != id
            || f.kind != "MeshFeature"
            || f.name.strip_prefix("WindCraft / ") != Some(name)
            || (f.suppressed && !is_tail)
        {
            return Err(HISTORY.into());
        }
        if !is_tail {
            protected.insert(id, name);
        }
        end += 1;
    }
    let added: BTreeSet<_> = timeline[end..]
        .iter()
        .filter(|f| !f.suppressed && f.kind != "Sketch")
        .map(|f| f.id)
        .collect();
    let mut unaccounted = added.clone();
    let mut traces = BTreeMap::new();
    if !added.is_empty() {
        for row in state["lineage"].as_array().ok_or(HISTORY)? {
            let name = row["body"].as_str().ok_or(HISTORY)?;
            let features = row["features"].as_array().ok_or(HISTORY)?;
            if traces.insert(name, features).is_some() {
                return Err(HISTORY.into());
            }
        }
    }

    let mut candidates = Vec::new();
    let mut original_visible = false;
    let mut original_edited = false;
    for b in &bodies {
        let original = Some(b.feature) == tail;
        let candidate = original || added.contains(&b.feature);
        if !candidate && ids.contains(&b.feature) && protected.remove(&b.feature) != Some(b.name) {
            return Err(HISTORY.into());
        }
        if !added.is_empty() {
            let trace = traces.get(b.name).ok_or(HISTORY)?;
            if !trace.iter().any(|f| f["id"] == b.feature) {
                return Err(HISTORY.into());
            }
            for f in *trace {
                let id = f["id"].as_u64().ok_or(HISTORY)?;
                let later = added.contains(&id);
                if candidate {
                    if !later && Some(id) != tail {
                        return Err(HISTORY.into());
                    }
                    unaccounted.remove(&id);
                    original_edited |= original && later;
                } else if later || (ids.contains(&b.feature) && id != b.feature) {
                    return Err(HISTORY.into());
                }
            }
        }
        if candidate && b.visible {
            original_visible |= original;
            candidates.push(b.name.to_owned());
        }
    }
    if !protected.is_empty() || !unaccounted.is_empty() {
        return Err(HISTORY.into());
    }
    if !matches!(
        scope,
        Scope::Vane | Scope::Share | Scope::Mount | Scope::All
    ) {
        return Ok(vec![]);
    }
    if !original_edited
        && state["tail_recoloured"] != true
        && candidates.len() == usize::from(original_visible)
        && (tail.is_none() || original_visible)
    {
        // The build guard remains authoritative for an untouched group. With
        // extra sketches/hidden bodies the checks above cover the same block.
        if end == timeline.len() {
            plate_state::verified_features(d, state)?;
        }
        return Ok(vec![]);
    }
    if !vane_only && (!fitted || tail.is_none()) {
        return Err(HISTORY.into());
    }
    visible(candidates)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn body(state: &mut Value, id: u64, kind: &str, name: &str) {
        let label = if kind == "MeshFeature" {
            format!("WindCraft / {name}")
        } else {
            name.into()
        };
        state["timeline"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":id,"type":kind,"name":label}));
        state["bodies"]
            .as_array_mut()
            .unwrap()
            .push(json!({"feature":id,"visible":true,"name":name}));
        state["lineage"]
            .as_array_mut()
            .unwrap()
            .push(json!({"body":name,"features":[{"id":id}]}));
    }

    fn kit() -> (Value, Value) {
        let settings =
            crate::Settings::from_json(json!({"construction":"air","tail":"custom"})).unwrap();
        let parts = ["Front wheel", "Round tail", "Upper tail key"];
        let d = json!({"code":settings.encode(),"settings":settings,"ids":[1,2,3],"parts":parts});
        let mut state = json!({"timeline":[],"bodies":[],"lineage":[]});
        for (i, name) in parts.iter().enumerate() {
            body(&mut state, i as u64 + 1, "MeshFeature", name);
        }
        (d, state)
    }

    #[test]
    fn standalone_uses_only_visible_bodies_for_explicit_vane_exports() {
        let mut state = json!({"timeline":[],"bodies":[],"lineage":[]});
        body(&mut state, 1, "ExtrudeFeature", "Fin");
        body(&mut state, 2, "ExtrudeFeature", "Reference");
        state["bodies"][1]["visible"] = json!(false);
        for scope in [Scope::Share, Scope::Vane] {
            assert_eq!(pick(None, &state, scope).unwrap(), ["Fin"]);
        }
        assert!(pick(None, &state, Scope::All).is_err());
        state["bodies"][0]["visible"] = json!(false);
        assert!(pick(None, &state, Scope::Vane).is_err());
        for i in 3..=8 {
            body(&mut state, i, "ExtrudeFeature", &format!("Fin {i}"));
        }
        assert!(pick(None, &state, Scope::Share).is_err());
    }

    #[test]
    fn sketches_preserve_the_recipe_but_colour_and_artwork_use_the_original_body() {
        let (d, mut state) = kit();
        assert!(pick(Some(&d), &state, Scope::All).unwrap().is_empty());
        state["timeline"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":4,"type":"Sketch","name":"Outline"}));
        assert!(pick(Some(&d), &state, Scope::Share).unwrap().is_empty());
        state["tail_recoloured"] = json!(true);
        assert_eq!(pick(Some(&d), &state, Scope::Vane).unwrap(), ["Round tail"]);
        state["tail_recoloured"] = json!(false);
        body(&mut state, 5, "ExtrudeFeature", "Raised dot");
        assert_eq!(
            pick(Some(&d), &state, Scope::Mount).unwrap(),
            ["Round tail", "Raised dot"]
        );
        state["bodies"][1]["visible"] = json!(false);
        assert_eq!(
            pick(Some(&d), &state, Scope::Share).unwrap(),
            ["Raised dot"]
        );
    }

    #[test]
    fn suppressed_tail_and_three_replacement_parts_do_not_change_the_rotors() {
        let (d, mut state) = kit();
        state["timeline"][1]["suppressed"] = json!(true);
        state["bodies"].as_array_mut().unwrap().remove(1);
        state["lineage"].as_array_mut().unwrap().remove(1);
        assert!(pick(Some(&d), &state, Scope::All).is_err());
        assert!(pick(Some(&d), &state, Scope::Rotors).unwrap().is_empty());
        body(&mut state, 4, "ExtrudeFeature", "Mark");
        body(&mut state, 5, "MirrorFeature", "Reverse mark");
        body(&mut state, 6, "ExtrudeFeature", "New fin");
        for scope in [Scope::Share, Scope::Vane, Scope::All, Scope::Mount] {
            assert_eq!(
                pick(Some(&d), &state, scope).unwrap(),
                ["Mark", "Reverse mark", "New fin"]
            );
        }
        assert!(pick(Some(&d), &state, Scope::Front).unwrap().is_empty());
        assert!(plate_state::verified_features(&d, &state).is_err());
        state["lineage"] = Value::Null;
        assert!(pick(Some(&d), &state, Scope::All).is_err());
    }

    #[test]
    fn in_place_edits_must_belong_only_to_the_vane() {
        let (d, mut state) = kit();
        state["timeline"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":4,"type":"CutFeature","name":"Slot"}));
        state["lineage"][1]["features"] = json!([{"id":2},{"id":4}]);
        assert_eq!(pick(Some(&d), &state, Scope::All).unwrap(), ["Round tail"]);
        state["lineage"][0]["features"] = json!([{"id":1},{"id":4}]);
        assert!(pick(Some(&d), &state, Scope::All).is_err());
        state["lineage"][0]["features"] = json!([{"id":1}]);
        state["lineage"][1]["features"] = json!([{"id":1},{"id":2},{"id":4}]);
        assert!(pick(Some(&d), &state, Scope::Mount).is_err());
    }

    #[test]
    fn invalid_or_incomplete_histories_cannot_fall_back_to_the_recipe() {
        let (d, state) = kit();
        for key in ["suppressed", "rolled_back"] {
            let mut s = state.clone();
            s["timeline"][0][key] = json!(true);
            assert!(pick(Some(&d), &s, Scope::All).is_err());
        }
        for key in ["timeline_truncated", "bodies_truncated"] {
            let mut s = state.clone();
            s[key] = json!(true);
            assert!(pick(Some(&d), &s, Scope::All).is_err());
        }
        let mut changed = state.clone();
        changed["bodies"][0]["name"] = json!("Another body");
        assert!(pick(Some(&d), &changed, Scope::All).is_err());
        let mut forged = d.clone();
        forged["ids"][1] = json!(1);
        assert!(pick(Some(&forged), &state, Scope::All).is_err());
    }
}
