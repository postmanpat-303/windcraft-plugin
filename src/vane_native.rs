//! Standalone SolidCraft 0.78 designs. The two community feature lists are
//! the original fixed curves and extrusions, stripped of the assembly and its
//! metadata. Personal designs use the same planar rings as the print mesh.
//! Omit all optional caches so the reader rebuilds from the actual features.
use crate::mount::{TAIL_KEY_CENTRES, TAIL_KEY_HALF_SIZE};
use crate::u1::archive::Zip;
use serde_json::{json, Value};

type Point = [f64; 2];
const TAB: [Point; 4] = [[40.35, -54.], [56., -54.], [56., -23.], [40.35, -23.]];

/// Write a single keyed vane from the unclosed YZ rings of vanes::profile.
pub fn document(
    id: &str,
    name: &str,
    color: &str,
    loops: &[Vec<Point>],
) -> Result<Vec<u8>, String> {
    if name.trim().is_empty()
        || name.len() > 80
        || !name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b" -_".contains(&c))
    {
        return Err("Invalid vane body name.".into());
    }
    let rgb = color
        .strip_prefix('#')
        .filter(|s| s.len() == 6 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .and_then(|s| u32::from_str_radix(s, 16).ok())
        .ok_or("Expected a vane colour in #RRGGBB format.")?;
    let rgb = [rgb >> 16, (rgb >> 8) & 255, rgb & 255];
    check_mount(loops)?;
    let outer = &loops[0];
    let (tip, low, high) = outer.iter().fold(
        (56.0_f64, -54.0_f64, -23.0_f64),
        |(tip, low, high), &[y, z]| (tip.max(y), low.min(z), high.max(z)),
    );
    let mut params = vec![];
    let (mut features, face) = match id {
        "smiley" | "shamrock" => {
            let source = if id == "smiley" {
                include_str!("vane_native/smiley.json")
            } else {
                include_str!("vane_native/shamrock.json")
            };
            let features = serde_json::from_str::<Vec<Value>>(source)
                .map_err(|e| format!("Could not load the {id} sketch. {e}"))?;
            (features, "F2:start")
        }
        "round" | "shield" | "pennant" => {
            (personalized(loops, tip - 56., &mut params)?, "F2:bottom")
        }
        _ => return Err("Unknown vane shape.".into()),
    };
    features[1]["body_names"] = json!([name]);
    features[1]["requested_body_names"] = json!([name]);
    let favorites: Vec<_> = params.iter().map(|p| &p["name"]).collect();
    let design = json!({
        "format":"solidcraft/108", "units":"mm", "name":name,
        "params":params, "favorites":favorites,
        "next_id":features.len()+1, "next_component_color_index":0, "features":features,
        "appearances":{"bodies":{(name):{"name":"Custom", "color":rgb, "opacity":1.0}}},
        "print_faces":{(name):{"body":name, "name":face, "origin_feature":2,
            "certificate":{"kind":"lineage"}, "point":[-1.4,51.,-38.5]}},
        "home_view":{"name":"", "up":"z", "yaw":-std::f64::consts::FRAC_PI_2,
            "pitch":0., "roll":0., "distance":230., "fov":0.,
            "target":[0.,(40.35+tip)/2.,(low+high)/2.]}
    });
    let mut zip = Zip::default();
    zip.put(
        "document.json",
        &serde_json::to_vec(&design).map_err(|e| e.to_string())?,
    );
    zip.put("container.json", br#"{"format":"solidcraft-container/1"}"#);
    Ok(zip.finish())
}

// The split between the tongue and the editable field relies on this ordering.
// Reject a changed interface rather than cutting a different set of slots.
fn check_mount(loops: &[Vec<Point>]) -> Result<(), String> {
    if loops.len() < 3
        || loops.iter().any(|r| {
            r.len() < 3 || r.first() == r.last() || r.iter().flatten().any(|v| !v.is_finite())
        })
    {
        return Err("Incomplete vane profile.".into());
    }
    let outer = &loops[0];
    if outer.len() < 5 || !outer.starts_with(&TAB[..2]) || !outer.ends_with(&TAB[2..]) {
        return Err("The vane tongue must match the WindCraft mount.".into());
    }
    let [dy, dz] = TAIL_KEY_HALF_SIZE;
    for (slot, z) in loops[1..3].iter().zip(TAIL_KEY_CENTRES) {
        let expected = [
            [46. - dy, z - dz],
            [46. - dy, z + dz],
            [46. + dy, z + dz],
            [46. + dy, z - dz],
        ];
        if slot.len() != 4
            || slot
                .iter()
                .flatten()
                .zip(expected.iter().flatten())
                .any(|(a, b)| (a - b).abs() > 1e-8)
        {
            return Err("The vane needs both standard WindCraft key slots.".into());
        }
    }
    Ok(())
}

fn parameter(name: &str, mm: f64, comment: &str) -> Value {
    json!({"name":name,"unit":"mm","model":false,"expr":format!("{mm} mm"),"comment":comment})
}

fn personalized(
    loops: &[Vec<Point>],
    span: f64,
    params: &mut Vec<Value>,
) -> Result<Vec<Value>, String> {
    if span <= 0. {
        return Err("The vane has no span beyond the tongue.".into());
    }
    params.push(parameter("Span",span,
        "Distance from the tongue to the tip. The lettering follows the outline. Check clearance after resizing."));
    let mount = sketch(
        1,
        "Mount and key slots (keep fixed)",
        [&TAB[..], &loops[1], &loops[2]],
        |_, _| None,
    );
    // Share an edge at Y=56. Both closed regions extrude symmetrically about YZ
    // and join without changing the outside contour or the holes in the tab.
    let outer = &loops[0];
    let field = &outer[1..outer.len() - 1];
    let along = |y: f64| format!("56 + Span * {:.15}", (y - 56.) / span);
    let shape = sketch(3, "Vane outline", [field], |y, _| {
        Some(json!({"x":along(y)}))
    });
    let mut features = vec![
        mount,
        extrude(2, "Keyed tongue (keep 2.8 mm)", "new_body"),
        shape,
        extrude(4, "Join vane to tongue", "join"),
    ];
    if loops.len() > 3 {
        let rings = &loops[3..];
        let (lo, hi) = rings
            .iter()
            .flatten()
            .map(|p| p[1])
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), z| {
                (a.min(z), b.max(z))
            });
        let height = hi - lo;
        if height <= 0. {
            return Err("The lettering has no height.".into());
        }
        let center = (hi + lo) / 2.;
        params.push(parameter("LetterHeight",height,
            "Height of the lettering about its centre. Check that all strokes stay inside the outline."));
        features.push(sketch(5,"Letter outlines",rings.iter().map(Vec::as_slice),|y,z| Some(json!({
            "x":along(y), "y":format!("{center} + LetterHeight * ({:.15})",(z-center)/height)
        }))));
        features.push(extrude(6, "Cut lettering through vane", "cut"));
    }
    Ok(features)
}

// A shared point at each corner keeps each ring closed while editing. Fixed
// lines protect the mount. Elsewhere the point expressions drive the sketch.
fn sketch<'a>(
    id: usize,
    name: &str,
    rings: impl IntoIterator<Item = &'a [Point]>,
    exprs: impl Fn(f64, f64) -> Option<Value>,
) -> Value {
    let mut points = vec![json!({"id":"origin","fixed":true,"pos":[0.,0.]})];
    let mut curves = vec![];
    for ring in rings {
        let first = points.len();
        for (i, &[y, z]) in ring.iter().enumerate() {
            let n = first + i;
            let mut point = json!({"id":format!("p{n}"),"fixed":false,"pos":[y,z]});
            let mut line = json!({"id":format!("l{n}"),"type":"line","construction":false,
                "a":n,"b":first+(i+1)%ring.len()});
            if let Some(e) = exprs(y, z) {
                point["fixed"] = json!(true);
                point["exprs"] = e;
            } else {
                line["fixed"] = json!(true);
            }
            points.push(point);
            curves.push(line);
        }
    }
    json!({"id":id,"type":"sketch","name":name,"suppressed":false,"plane":{"type":"origin","name":"YZ"},
        "sketch":{"constraints":[],"counters":{"p":points.len()-1,"l":curves.len()},
            "points":points,"curves":curves}})
}

fn extrude(id: usize, name: &str, op: &str) -> Value {
    let mut feature = json!({"id":id,"type":"extrude","name":name,"sketch":id-1,"suppressed":false,
        "param_names":[format!("d{}",id/2)],"operation":op,
        "profiles":{"type":if op=="new_body" {"drawn_material_filled"} else {"all"}},
        "extent":{"direction":"symmetric","convention":"total_distance",
            "distance":if op=="cut" {"4.8"} else {"2.8"}}});
    if op != "new_body" {
        feature["name_kept_by"] = json!([]);
    }
    feature
}

#[cfg(test)]
mod tests {
    use super::*;

    // Read the first local member directly using the same dependency already
    // used to pack the document. No CAD installation is needed for these checks.
    fn open(id: &str, loops: &[Vec<Point>]) -> Value {
        let bytes = document(id, "Test tail", "#4A90CA", loops).unwrap();
        assert_eq!(&bytes[..4], b"PK\x03\x04");
        assert_eq!(&bytes[30..43], b"document.json");
        let size = u32::from_le_bytes(bytes[18..22].try_into().unwrap()) as usize;
        let raw = miniz_oxide::inflate::decompress_to_vec(&bytes[43..43 + size]).unwrap();
        let data: Value = serde_json::from_slice(&raw).unwrap();
        assert_eq!(data["features"][1]["body_names"], json!(["Test tail"]));
        assert_eq!(
            data["appearances"]["bodies"]["Test tail"]["color"],
            json!([74, 144, 202])
        );
        assert_eq!(data["home_view"]["yaw"], -std::f64::consts::FRAC_PI_2);
        data
    }

    #[test]
    fn original_curves_survive_community_export() {
        for (id, source, n, curves) in [
            ("smiley", include_str!("vanes/smiley.json"), 2, 30),
            ("shamrock", include_str!("vanes/shamrock.json"), 4, 19),
        ] {
            let loops: Vec<Vec<Point>> = serde_json::from_str(source).unwrap();
            let doc = open(id, &loops);
            let f = doc["features"].as_array().unwrap();
            assert_eq!(f.len(), n);
            assert_eq!(f[0]["sketch"]["curves"].as_array().unwrap().len(), curves);
            assert_eq!(doc["print_faces"]["Test tail"]["name"], "F2:start");
        }
    }

    #[test]
    fn lettering_is_independent_of_mount_and_outline() {
        let mut loops = vec![
            vec![TAB[0], TAB[1], [190., -54.], [190., 30.], TAB[2], TAB[3]],
            vec![
                [44.55, -49.45],
                [44.55, -44.55],
                [47.45, -44.55],
                [47.45, -49.45],
            ],
            vec![
                [44.55, -32.45],
                [44.55, -27.55],
                [47.45, -27.55],
                [47.45, -32.45],
            ],
        ];
        let blank = open("shield", &loops);
        assert_eq!(blank["favorites"], json!(["Span"]));
        assert_eq!(blank["features"][1]["extent"]["distance"], "2.8");
        assert_eq!(blank["print_faces"]["Test tail"]["name"], "F2:bottom");
        loops.push(vec![[135., -10.], [135., 10.], [140., 10.], [140., -10.]]);
        let marked = open("shield", &loops);
        assert_eq!(marked["favorites"], json!(["Span", "LetterHeight"]));
        assert_eq!(marked["features"][5]["operation"], "cut");
        assert_eq!(
            &marked["features"].as_array().unwrap()[..4],
            blank["features"].as_array().unwrap()
        );
        loops[1][0][0] += 0.1;
        assert!(document("shield", "Test tail", "#4A90CA", &loops).is_err());
    }
}
