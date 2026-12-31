//! A vane-only SolidCraft document for a validated live design. Each body
//! gets an editable YZ sketch and extrusion. The contours follow the print
//! mesh, so the file carries no assembly history, names or plugin storage.
use crate::{u1::archive::Zip, vanes::Loops, Part};
use serde_json::{json, Value};

fn rgb(color: &str) -> Result<[u32; 3], String> {
    let n = color
        .strip_prefix('#')
        .filter(|s| s.len() == 6 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .and_then(|s| u32::from_str_radix(s, 16).ok())
        .ok_or("Choose a solid colour for each vane body.")?;
    Ok([n >> 16, (n >> 8) & 255, n & 255])
}

// Each corner belongs to both adjacent lines. Unfixing lines to edit the
// outline in SolidCraft therefore keeps the endpoints joined.
fn sketch(id: usize, name: &str, x: f64, rings: &Loops) -> Result<Value, String> {
    if rings.is_empty()
        || rings.iter().any(|r| {
            r.len() < 3 || r.first() == r.last() || r.iter().flatten().any(|v| !v.is_finite())
        })
    {
        return Err("Each vane body needs a complete, closed outline.".into());
    }
    let mut points = vec![json!({"id":"origin","fixed":true,"pos":[0.,0.]})];
    let mut curves = Vec::new();
    for ring in rings {
        let first = points.len();
        for (i, p) in ring.iter().enumerate() {
            let n = first + i;
            points.push(json!({"id":format!("p{n}"),"fixed":false,"pos":p}));
            curves.push(
                json!({"id":format!("l{n}"),"type":"line","construction":false,
                "fixed":true,"a":n,"b":first+(i+1)%ring.len()}),
            );
        }
    }
    let mut feature = json!({
        "id":id, "type":"sketch", "name":format!("{name} outline"), "suppressed":false,
        "plane":{"type":"offset","base":{"name":"YZ","type":"origin"},"distance":mm(x)},
        "param_names":[format!("d{id}")],
        "sketch":{"constraints":[],"counters":{"p":points.len()-1,"l":curves.len()}}
    });
    // Move the long arrays into the document to avoid cloning them in WASM.
    feature["sketch"]["points"] = Value::Array(points);
    feature["sketch"]["curves"] = Value::Array(curves);
    Ok(feature)
}

// The centre of the bounding box could be in a hole. Keep the pick inside
// the widest available cap triangle, well clear of its edges.
fn print_point(part: &Part, x: f64) -> Option<[f64; 3]> {
    let mut best = 0.0;
    let mut pick = None;
    for tri in &part.mesh.triangles {
        let [a, b, c] = tri.map(|i| part.mesh.vertices.get(i as usize));
        let (a, b, c) = (a?, b?, c?);
        if [a, b, c].iter().any(|v| (v[0] - x).abs() > 1e-6) {
            continue;
        }
        let area = ((b[1] - a[1]) * (c[2] - a[2]) - (c[1] - a[1]) * (b[2] - a[2])).abs();
        if area > best {
            best = area;
            pick = Some([x, (a[1] + b[1] + c[1]) / 3., (a[2] + b[2] + c[2]) / 3.]);
        }
    }
    pick
}

// Remove tessellation noise from the distances shown in the feature editor.
fn mm(n: f64) -> String {
    ((n * 1.0e8).round() / 1.0e8).to_string()
}

pub(crate) fn document(title: &str, parts: &[Part], loops: &[Loops]) -> Result<Vec<u8>, String> {
    if !(1..=5).contains(&parts.len()) || parts.len() != loops.len() {
        return Err("Choose one vane and up to four flat details.".into());
    }
    let mut features = Vec::with_capacity(parts.len() * 2);
    let mut bodies = json!({});
    let mut faces = json!({});
    let mut reverse_only = parts.len() > 1;
    for (i, (part, rings)) in parts.iter().zip(loops).enumerate() {
        let (lo, hi) = part.mesh.bbox();
        let thickness = hi[0] - lo[0];
        if !thickness.is_finite() || thickness <= 0.0 {
            return Err("Check each vane body's thickness.".into());
        }
        let id = (i + 1) * 2;
        let name = if i == 0 {
            "Keyed vane".to_string()
        } else {
            format!("Detail {i}")
        };
        // Build outward from each mating face. Changing a badge thickness
        // then leaves the contact surface on the vane.
        let (x, direction) = if hi[0] < 0. {
            (hi[0], "negative")
        } else {
            if i > 0 {
                reverse_only = false;
            }
            (lo[0], "positive")
        };
        features.push(sketch(id - 1, &name, x, rings)?);
        features.push(json!({
            "id":id,"type":"extrude","name":name,"sketch":id-1,"suppressed":false,
            "body_names":[name],"requested_body_names":[name],"operation":"new_body",
            "param_names":[format!("d{id}")],"profiles":{"type":"drawn_material_filled"},
            "extent":{"direction":direction,"convention":"total_distance","distance":mm(thickness)}
        }));
        bodies[&name] = json!({"name":"Custom","color":rgb(&part.color)?,"opacity":1.0});
        if let Some(point) = print_point(part, x) {
            faces[&name] = json!({"body":name,"name":format!("F{id}:start"),"origin_feature":id,
                "certificate":{"kind":"lineage"},"point":point});
        }
    }
    let (a, b) = parts[0].mesh.bbox();
    let distance = 1.7 * (b[1] - a[1]).max(b[2] - a[2]);
    let yaw = if reverse_only { 1. } else { -1. } * std::f64::consts::FRAC_PI_2;
    let mut design = json!({
        "format":"solidcraft/108","units":"mm","name":title,"params":[],
        "next_id":features.len()+1,"next_component_color_index":0,
        "appearances":{"bodies":bodies},"print_faces":faces,
        "home_view":{"name":"","up":"z","yaw":yaw,
            "pitch":0.,"roll":0.,"distance":distance,"fov":0.,
            "target":[0.,(a[1]+b[1])/2.,(a[2]+b[2])/2.]}
    });
    design["features"] = Value::Array(features);
    archive(&design)
}

fn archive(design: &Value) -> Result<Vec<u8>, String> {
    let mut zip = Zip::default();
    zip.put(
        "document.json",
        &serde_json::to_vec(design).map_err(|e| e.to_string())?,
    );
    zip.put("container.json", br#"{"format":"solidcraft-container/1"}"#);
    Ok(zip.finish())
}

const VEINS: &str = "WindCraft / Leaf veins";
const INVALID: &str =
    "Could not read the generated vane. Prepare a fresh copy before adding veins.";

// Only our own freshly generated two-member standalones pass through here.
// Both generators use u1::archive::Zip with a deflated document.json first,
// no local extras, and no data descriptor. Never open uploaded .sc files.
fn generated_design(plain: &[u8]) -> Result<Value, String> {
    let header = plain.get(..43).ok_or(INVALID)?;
    let tail = &plain[plain.len() - 22..];
    if &header[..4] != b"PK\x03\x04"
        || header[8..10] != [8, 0]
        || header[26..30] != [13, 0, 0, 0]
        || &header[30..] != b"document.json"
        || &tail[..4] != b"PK\x05\x06"
        || tail[8..12] != [2, 0, 2, 0]
    {
        return Err(INVALID.into());
    }
    let field =
        |i: usize| u32::from_le_bytes([header[i], header[i + 1], header[i + 2], header[i + 3]]);
    let compressed = plain[43..].get(..field(18) as usize).ok_or(INVALID)?;
    let size = field(22) as usize;
    let raw =
        miniz_oxide::inflate::decompress_to_vec_with_limit(compressed, size.min(8 * 1024 * 1024))
            .map_err(|_| INVALID)?;
    if raw.len() != size || crc32fast::hash(&raw) != field(14) {
        return Err(INVALID.into());
    }
    serde_json::from_slice(&raw).map_err(|_| INVALID.into())
}

/// Join the same separate CCW islands used for the printed relief, all on
/// the +X broad face. Explicit targeting keeps the decorative bodies separate.
/// The last extrusion can be suppressed independently of any original feature.
pub(crate) fn with_veins(plain: &[u8], paths: &Loops) -> Result<Vec<u8>, String> {
    let mut design = generated_design(plain)?;
    let next = design["next_id"].as_u64().ok_or(INVALID)?;
    let features = design
        .get_mut("features")
        .and_then(Value::as_array_mut)
        .ok_or(INVALID)?;
    let id = features.len() + 1;
    if next != id as u64 {
        return Err(INVALID.into());
    }
    let name = features
        .get(1)
        .and_then(|f| f["body_names"][0].as_str())
        .ok_or(INVALID)?
        .to_owned();
    if features.iter().any(|f| f["name"] == VEINS) {
        return Err("This vane already includes leaf veins.".into());
    }
    let outline = sketch(id, VEINS, 1.4, paths)?;
    for path in paths {
        let area: f64 = path
            .iter()
            .zip(path.iter().cycle().skip(1))
            .map(|(p, q)| p[0] * q[1] - p[1] * q[0])
            .sum();
        if area <= 0. || !area.is_finite() {
            return Err("Each leaf vein needs a counterclockwise outline.".into());
        }
    }
    features.push(outline);
    features.push(json!({
        "id":id+1, "type":"extrude", "name":VEINS, "sketch":id, "suppressed":false,
        "operation":"join", "targets":[name], "name_kept_by":[],
        "param_names":[format!("d{}",id+1)], "profiles":{"type":"all"},
        "extent":{"direction":"positive","convention":"total_distance","distance":"0.6"}
    }));
    design["next_id"] = json!(id + 2);
    archive(&design)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(x: [f64; 2]) -> (Part, Loops) {
        let ring = [[60., -10.], [80., -10.], [70., 10.]];
        let part = Part {
            name: "Private project".into(),
            mesh: crate::Mesh {
                vertices: x
                    .into_iter()
                    .flat_map(|x| ring.map(|[y, z]| [x, y, z]))
                    .collect(),
                triangles: vec![
                    [0, 2, 1],
                    [3, 4, 5],
                    [0, 1, 4],
                    [0, 4, 3],
                    [1, 2, 5],
                    [1, 5, 4],
                    [2, 0, 3],
                    [2, 3, 5],
                ],
            },
            color: "#Ea4335".into(),
            hardware: false,
            print: [1., 0., 0.],
        };
        (part, vec![ring.to_vec()])
    }

    #[test]
    fn reverse_detail_keeps_its_mounting_face_and_private_names_stay_local() {
        let (main, r) = body([-1.4, 1.4]);
        let (back, s) = body([-2., -1.4]);
        let file = document("My vane", &[main, back], &[r, s]).unwrap();
        assert_eq!(&file[30..43], b"document.json");
        let len = u32::from_le_bytes(file[18..22].try_into().unwrap()) as usize;
        let raw = miniz_oxide::inflate::decompress_to_vec(&file[43..43 + len]).unwrap();
        assert!(!String::from_utf8_lossy(&raw).contains("Private project"));
        let doc: Value = serde_json::from_slice(&raw).unwrap();
        assert_eq!(doc["name"], "My vane");
        assert_eq!(doc["features"][0]["sketch"]["curves"][2]["b"], 1);
        assert_eq!(doc["features"][2]["plane"]["distance"], "-1.4");
        assert_eq!(doc["features"][3]["extent"]["direction"], "negative");
        assert_eq!(doc["features"][3]["extent"]["distance"], "0.6");
        assert_eq!(
            doc["appearances"]["bodies"]["Detail 1"]["color"],
            json!([234, 67, 53])
        );
        assert_eq!(doc["print_faces"]["Detail 1"]["name"], "F4:start");
        assert_eq!(doc["home_view"]["yaw"], std::f64::consts::FRAC_PI_2);
    }

    #[test]
    fn missing_or_broken_outlines_are_not_exported() {
        let (p, mut r) = body([-1.4, 1.4]);
        assert!(document("Vane", std::slice::from_ref(&p), &[]).is_err());
        r[0][1][0] = f64::NAN;
        assert!(document("Vane", &[p], &[r]).is_err());
    }

    #[test]
    fn veins_are_one_suppressible_join_on_the_vane_only() {
        let (main, r) = body([-1.4, 1.4]);
        let (back, s) = body([-2., -1.4]);
        let plain = document("My vane", &[main, back], &[r, s]).unwrap();
        let paths = vec![
            vec![[63., -9.], [70., -9.], [66., -7.]],
            vec![[70., -4.], [74., -4.], [72., -2.]],
        ];
        let result = with_veins(&plain, &paths).unwrap();
        let a = generated_design(&plain).unwrap();
        let b = generated_design(&result).unwrap();
        for key in [
            "name",
            "units",
            "params",
            "appearances",
            "print_faces",
            "home_view",
        ] {
            assert_eq!(a[key], b[key]);
        }
        let features = b["features"].as_array().unwrap();
        assert_eq!(&features[..4], a["features"].as_array().unwrap());
        assert_eq!(features[4]["plane"]["distance"], "1.4");
        assert_eq!(features[4]["sketch"]["curves"][5]["b"], 4);
        assert_eq!(features[5]["name"], VEINS);
        assert_eq!(features[5]["operation"], "join");
        assert_eq!(features[5]["targets"], json!(["Keyed vane"]));
        assert_eq!(features[5]["extent"]["distance"], "0.6");
        assert_eq!(b["next_id"], 7);
        assert!(with_veins(&result, &paths).is_err());
        assert!(with_veins(&plain[..plain.len() - 1], &paths).is_err());
        assert!(with_veins(&plain, &vec![]).is_err());
        let mut clockwise = paths;
        clockwise[0].reverse();
        assert!(with_veins(&plain, &clockwise).is_err());
    }
}
