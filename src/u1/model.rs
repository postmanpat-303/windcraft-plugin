//! 3MF production extension + Snapmaker Orca's editable plate metadata.
//! The reviewed stock U1 0.4 mm PETG template contains no printer address,
//! authentication, custom post-processing, project history or sliced G-code.
use super::{archive::Zip, art, Bed, Item, Settings};
use serde_json::{json, Value};
use std::fmt::Write;

const TYPES: &[u8] = br#"<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="model" ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/>
<Default Extension="png" ContentType="image/png"/>
<Default Extension="config" ContentType="application/octet-stream"/>
</Types>"#;
const HEAD: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<model unit="millimeter" xml:lang="en-US" xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02" xmlns:p="http://schemas.microsoft.com/3dmanufacturing/production/2015/06" requiredextensions="p"><metadata name="Application">Snapmaker_Orca-2.4.3</metadata><metadata name="Snapmaker_Orca:3mfVersion">1</metadata>"#;
const ID: &str = "1 0 0 0 1 0 0 0 1";
const MATRIX: &str = "1 0 0 0 0 1 0 0 0 0 1 0 0 0 0 1";
fn uid(group: usize, n: usize) -> String {
    format!("99cc703c-2d66-4073-8e21-{group:04x}{n:08x}")
}

fn attr(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
fn meta(dst: &mut String, k: &str, v: impl ToString) {
    write!(
        dst,
        r#"<metadata key="{k}" value="{}"/>"#,
        attr(&v.to_string())
    )
    .unwrap();
}

// Decimal output is stable across Wasm and native. There is no lossy mesh
// simplification or floating-point exponent in 3MF coordinates.
pub(super) fn coord(out: &mut String, v: f64) {
    let n = (v * 1_000_000.).round() as i64;
    if n < 0 {
        out.push('-');
    }
    let n = n.unsigned_abs();
    write!(out, "{}", n / 1_000_000).unwrap();
    let mut fract = n % 1_000_000;
    if fract != 0 {
        let mut width = 6;
        while fract.is_multiple_of(10) {
            fract /= 10;
            width -= 1;
        }
        write!(out, ".{fract:0width$}").unwrap();
    }
}

fn object(item: &Item, num: usize) -> String {
    let mut xml = String::with_capacity(640 + item.mesh.triangles.len() * 73);
    write!(
        xml,
        r#"{HEAD}<resources><object id="{num}" type="model" p:UUID="{}"><mesh><vertices>"#,
        uid(1, num)
    )
    .unwrap();
    for &[x, y, z] in &item.mesh.vertices {
        xml.push_str("<vertex x=\"");
        coord(&mut xml, x);
        xml.push_str("\" y=\"");
        coord(&mut xml, y);
        xml.push_str("\" z=\"");
        coord(&mut xml, z - item.half_z);
        xml.push_str("\"/>");
    }
    xml.push_str("</vertices><triangles>");
    for &[a, b, c] in &item.mesh.triangles {
        write!(xml, r#"<triangle v1="{a}" v2="{b}" v3="{c}"/>"#).unwrap();
    }
    xml.push_str("</triangles></mesh></object></resources><build/></model>");
    xml
}

fn preferences(cfg: &mut String, item: &Item, num: usize, oid: usize) {
    write!(cfg, r#"<object id="{oid}">"#).unwrap();
    meta(cfg, "name", &item.name);
    meta(cfg, "extruder", item.slot);
    meta(cfg, "enable_support", 0);
    if item.brim > 0 {
        meta(cfg, "brim_type", "outer_only");
        meta(cfg, "brim_width", item.brim);
    } else {
        meta(cfg, "brim_type", "no_brim");
        meta(cfg, "brim_width", 0);
    }
    if item.walls > 0 {
        meta(cfg, "wall_loops", item.walls);
    }
    if item.walls == 5 {
        meta(cfg, "sparse_infill_density", "35%");
    }
    if item.rotor {
        meta(cfg, "elefant_foot_compensation", "0.06");
        if item.name.contains("toroidal") {
            meta(cfg, "bottom_shell_layers", 9);
        }
    }
    write!(cfg, r#"<part id="{num}" subtype="normal_part">"#).unwrap();
    meta(cfg, "name", &item.name);
    meta(cfg, "extruder", item.slot);
    meta(cfg, "matrix", MATRIX);
    cfg.push_str(r#"<mesh_stat edges_fixed="0" degenerate_facets="0" facets_removed="0" facets_reversed="0" backwards_edges="0"/></part></object>"#);
}

fn profile(beds: &[Bed], colors: &[&str; 4]) -> Result<Vec<u8>, String> {
    let mut cfg: Value =
        serde_json::from_str(include_str!("template.json")).map_err(|e| e.to_string())?;
    for k in [
        "filament_colour",
        "default_filament_colour",
        "extruder_colour",
        "filament_multi_colors",
    ] {
        cfg[k] = json!(colors);
    }
    let multi = beds
        .iter()
        .any(|b| b.items.iter().any(|x| x.slot != b.items[0].slot));
    cfg["enable_prime_tower"] = json!(if multi { "1" } else { "0" });
    cfg["wipe_tower_x"] = json!(vec!["48"; beds.len()]);
    cfg["wipe_tower_y"] = json!(vec!["199"; beds.len()]);
    if cfg["enable_support"] != "0"
        || cfg["brim_type"] != "no_brim"
        || cfg["brim_width"] != "0"
        || cfg["prime_tower_brim_width"] != "0"
        || cfg["post_process"] != json!([])
    {
        return Err("Check the U1 support, brim and post-processing settings.".into());
    }
    if beds
        .iter()
        .flat_map(|b| b.items.iter())
        .any(|p| p.rotor && p.brim == 2)
    {
        cfg["brim_type"] = json!("outer_only");
        cfg["brim_width"] = json!("2");
    }
    serde_json::to_vec(&cfg).map_err(|e| e.to_string())
}

pub(super) fn serialize(
    s: &Settings,
    name: &str,
    beds: &[Bed],
    custom: Option<&super::Vane>,
) -> Result<Vec<u8>, String> {
    let (front, rear) = s.colors();
    let vane = s.vane()?.map_or("#67AE91", |d| d.hex());
    let mut colors = [front, rear, vane, "#154C4A"];
    if let Some(v) = custom {
        colors[2] = &v.parts[0].color;
        if let Some(accent) = v.accent() {
            colors[3] = accent;
        }
        if v.parts
            .iter()
            .any(|p| p.color != colors[2] && p.color != colors[3])
        {
            return Err("The U1 preset reserves two colours for the vane. Match the detail colours or choose General 3MF and assign materials in your slicer.".into());
        }
    }
    let inks = colors.map(|color| {
        let c = u32::from_str_radix(&color[1..], 16).unwrap_or(0x447766);
        [(c >> 16) as u8, (c >> 8) as u8, c as u8]
    });
    let mut zip = Zip::default();
    zip.put("[Content_Types].xml", TYPES);
    zip.put("_rels/.rels", include_bytes!("root.rels"));
    zip.put("Metadata/project_settings.config", &profile(beds, &colors)?);
    let mut main = format!(
        r#"{HEAD}<metadata name="Title">WindCraft / {}</metadata><metadata name="Description">U1 PETG. Keep at 100%. Supports off. {}</metadata><resources>"#,
        attr(name),
        attr(&custom.map_or_else(
            || format!("WindCraft recipe {}", s.encode()),
            |v| v.assembly()
        ))
    );
    let mut build = format!(r#"<build p:UUID="{}">"#, uid(0, 0));
    let mut rels = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#,
    );
    let mut cfg = String::from(r#"<?xml version="1.0" encoding="UTF-8"?><config>"#);
    let mut plates = String::new();
    let mut assemble = String::from("<assemble>");
    let cols = (beds.len() as f64).sqrt().ceil() as usize;
    let mut num = 0;
    for (index, bed) in beds.iter().enumerate() {
        let i = index + 1;
        let thumb = format!("Metadata/plate_{i}.png");
        let items: Vec<_> = bed
            .items
            .iter()
            .map(|p| (&p.mesh, p.xy, inks[p.slot - 1]))
            .collect();
        let pick_path = format!("Metadata/pick_{i}.png");
        let (image, pick) = art::preview(&items, (num + 101) as u8)?;
        zip.put(&thumb, &image);
        zip.put(&pick_path, &pick);
        if i == 1 {
            zip.put("Metadata/plate_1_small.png", &art::render(&items, 128)?);
        }
        plates.push_str("<plate>");
        meta(&mut plates, "plater_id", i);
        meta(&mut plates, "plater_name", &bed.title);
        meta(&mut plates, "locked", "false");
        meta(&mut plates, "filament_map_mode", "Auto For Flush");
        meta(&mut plates, "filament_maps", "1 2 3 4");
        meta(&mut plates, "pick_file", &pick_path);
        meta(&mut plates, "thumbnail_file", &thumb);
        meta(&mut plates, "thumbnail_no_light_file", &thumb);
        meta(&mut plates, "top_file", &thumb);
        for item in &bed.items {
            num += 1;
            let oid = num + 100;
            let path = format!("/3D/Objects/part_{num}.model");
            zip.put(&path[1..], object(item, num).as_bytes());
            write!(rels,r#"<Relationship Target="{path}" Id="rel-{num}" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/>"#).unwrap();
            write!(main,r#"<object id="{oid}" type="model" p:UUID="{}"><components><component p:path="{path}" objectid="{num}" p:UUID="{}" transform="{ID} 0 0 0"/></components></object>"#,uid(2,num),uid(3,num)).unwrap();
            let x = item.xy[0] + 324. * (index % cols) as f64;
            let y = item.xy[1] - 324. * (index / cols) as f64;
            let tr = format!("{ID} {x} {y} {:.6}", item.half_z);
            write!(
                build,
                r#"<item objectid="{oid}" printable="1" transform="{tr}" p:UUID="{}"/>"#,
                uid(4, num)
            )
            .unwrap();
            preferences(&mut cfg, item, num, oid);
            plates.push_str("<model_instance>");
            meta(&mut plates, "object_id", oid);
            meta(&mut plates, "instance_id", 0);
            meta(&mut plates, "identify_id", oid);
            plates.push_str("</model_instance>");
            write!(assemble,r#"<assemble_item object_id="{oid}" instance_id="0" transform="{tr}" offset="0 0 0"/>"#).unwrap();
        }
        plates.push_str("</plate>");
    }
    write!(main, "</resources>{build}</build></model>").unwrap();
    write!(cfg, "{plates}{assemble}</assemble></config>").unwrap();
    rels.push_str("</Relationships>");
    zip.put("3D/3dmodel.model", main.as_bytes());
    zip.put("3D/_rels/3dmodel.model.rels", rels.as_bytes());
    zip.put("Metadata/model_settings.config", cfg.as_bytes());
    Ok(zip.finish())
}
