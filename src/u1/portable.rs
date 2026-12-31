//! One self-contained 3MF Core model per bed. Use the reviewed kit and print
//! orientations, but leave the printer, process and material to the slicer.
use super::{archive::Zip, job_name, model::coord, plan, Bed, Item, Options};
use crate::Settings;
use std::fmt::Write;

const EDGE: f64 = 5.;
const GAP: f64 = 4.;
const EPS: f64 = 1e-8;

pub struct Plate {
    pub title: String,
    pub bytes: Vec<u8>,
    pub objects: usize,
    /// Full footprint in mm, including reserved brims but excluding bed margins.
    pub extent: [f64; 2],
}

#[derive(Clone, Copy)]
struct Tile<'a> {
    item: &'a Item,
    size: [f64; 2],
    turned: bool,
    center: [f64; 2],
}

#[derive(Default)]
struct Layout<'a> {
    tiles: Vec<Tile<'a>>,
    extent: [f64; 2],
}

// Each row uses the tallest part's depth. Centre the shorter rows and
// the parts within each row so small pieces stay together on large beds.
fn rows<'a>(mut tiles: &[Tile<'a>], axis: usize, width: f64, depth: f64) -> Vec<Layout<'a>> {
    let cross = 1 - axis;
    let mut plates = Vec::new();
    let mut plate = Layout::default();
    while !tiles.is_empty() {
        let (mut w, mut h) = (0_f64, 0_f64);
        let mut count = 0;
        for tile in tiles {
            let next = w + if count == 0 { 0. } else { GAP } + tile.size[axis];
            if next > width + EPS {
                break;
            }
            w = next;
            h = h.max(tile.size[cross]);
            count += 1;
        }
        // Width and depth were checked against every individual footprint.
        debug_assert!(count > 0);
        let mut y = if plate.tiles.is_empty() {
            0.
        } else {
            plate.extent[cross] + GAP
        };
        if y + h > depth + EPS {
            plates.push(plate);
            plate = Layout::default();
            y = 0.;
        }
        let mut x = -w * 0.5;
        for mut tile in tiles[..count].iter().copied() {
            tile.center[axis] = x + tile.size[axis] * 0.5;
            tile.center[cross] = y + h * 0.5;
            x += tile.size[axis] + GAP;
            plate.tiles.push(tile);
        }
        plate.extent[axis] = plate.extent[axis].max(w);
        plate.extent[cross] = y + h;
        tiles = &tiles[count..];
    }
    plates.push(plate);
    for plate in &mut plates {
        for tile in &mut plate.tiles {
            tile.center[cross] -= plate.extent[cross] * 0.5;
        }
    }
    plates
}

fn arrange(group: &Bed, bed: [f64; 2]) -> Result<Vec<Layout<'_>>, String> {
    let usable = bed.map(|x| x - 2. * EDGE);
    let fits = |[w, h]: [f64; 2]| w <= usable[0] + EPS && h <= usable[1] + EPS;
    let mut tiles = Vec::with_capacity(group.items.len());
    for item in &group.items {
        let (lo, hi) = item.mesh.bbox();
        let mut size = std::array::from_fn(|i| hi[i] - lo[i] + 2. * f64::from(item.brim));
        let turned = !fits(size);
        if turned {
            size.swap(0, 1);
            if !fits(size) {
                let [w, h] = bed;
                let need_x = (size[1] + 2. * EDGE - EPS).ceil();
                let need_y = (size[0] + 2. * EDGE - EPS).ceil();
                return Err(format!(
                    "{} needs a {need_x} × {need_y} mm bed at full scale, including 5 mm edges and {} mm brim clearance. The selected {w} × {h} mm bed is too small. Choose a larger bed or rebuild a smaller design.",
                    item.name, item.brim
                ));
            }
        }
        tiles.push(Tile {
            item,
            size,
            turned,
            center: [0.; 2],
        });
    }

    // Keep the three gauges for each rotor together, in bump order.
    // The full two rows fit even on the smallest supported bed.
    if group.title.ends_with("fit samples") {
        let w = tiles.iter().map(|t| t.size[0]).fold(0., f64::max);
        return Ok(rows(
            &tiles,
            0,
            (3. * w + 2. * GAP).min(usable[0]),
            usable[1],
        ));
    }

    // At most a dozen objects per group. Try both row directions and each
    // width at which another consecutive run of parts fits. Prefer fewer
    // plates, then shorter perimeters.
    let mut best = Vec::new();
    let mut score = (usize::MAX, f64::INFINITY, f64::INFINITY);
    for axis in 0..=1 {
        let cross = 1 - axis;
        tiles.sort_by(|a, b| {
            b.size[cross]
                .total_cmp(&a.size[cross])
                .then_with(|| b.size[axis].total_cmp(&a.size[axis]))
        });
        let widest = tiles.iter().map(|t| t.size[axis]).fold(0., f64::max);
        for start in 0..tiles.len() {
            let mut width = -GAP;
            for tile in &tiles[start..] {
                width += GAP + tile.size[axis];
                if width > usable[axis] + EPS {
                    break;
                }
                if width + EPS < widest {
                    continue;
                }
                let trial = rows(&tiles, axis, width, usable[cross]);
                let perimeter = trial.iter().map(|p| p.extent[0] + p.extent[1]).sum::<f64>();
                let longest = trial.iter().flat_map(|p| p.extent).fold(0., f64::max);
                let cost = (trial.len(), perimeter, longest);
                if cost < score {
                    best = trial;
                    score = cost;
                }
            }
        }
    }
    if best.is_empty() {
        return Err(format!(
            "Could not arrange {}. Check the bed dimensions.",
            group.title
        ));
    }
    Ok(best)
}

const TYPES: &[u8] = br#"<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="model" ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/>
</Types>"#;
const RELS: &[u8] = br#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Target="/3D/3dmodel.model" Id="rel-1" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/>
</Relationships>"#;

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn serialize(layout: &Layout, bed: [f64; 2], title: &str, description: &str) -> Vec<u8> {
    let triangles = layout
        .tiles
        .iter()
        .map(|t| t.item.mesh.triangles.len())
        .sum::<usize>();
    let mut xml = String::with_capacity(1024 + triangles * 74);
    write!(xml, r#"<?xml version="1.0" encoding="UTF-8"?>
<model unit="millimeter" xml:lang="en-US" xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">
<metadata name="Application">WindCraft</metadata>
<metadata name="Title">{}</metadata>
<metadata name="Description">{}</metadata>
<resources>"#, escape(title), escape(description)).unwrap();
    for (i, tile) in layout.tiles.iter().enumerate() {
        let item = tile.item;
        // Some slicer CLIs derive output paths directly from object names.
        let name = item.name.replace(['/', '\\'], "-");
        write!(
            xml,
            r#"<object id="{}" type="model" name="{}"><mesh><vertices>"#,
            i + 1,
            escape(&name)
        )
        .unwrap();
        // Bake XY placement into each mesh. All meshes rest on Z=0, including
        // after a positive quarter turn on a portrait bed. No scale or mirror.
        let dx = bed[0] * 0.5 + tile.center[0];
        let dy = bed[1] * 0.5 + tile.center[1];
        for &[x, y, z] in &item.mesh.vertices {
            let (x, y) = if tile.turned { (-y, x) } else { (x, y) };
            xml.push_str("<vertex x=\"");
            coord(&mut xml, x + dx);
            xml.push_str("\" y=\"");
            coord(&mut xml, y + dy);
            xml.push_str("\" z=\"");
            coord(&mut xml, z);
            xml.push_str("\"/>");
        }
        xml.push_str("</vertices><triangles>");
        for &[a, b, c] in &item.mesh.triangles {
            write!(xml, r#"<triangle v1="{a}" v2="{b}" v3="{c}"/>"#).unwrap();
        }
        xml.push_str("</triangles></mesh></object>");
    }
    xml.push_str("</resources><build>");
    for id in 1..=layout.tiles.len() {
        write!(xml, r#"<item objectid="{id}"/>"#).unwrap();
    }
    xml.push_str("</build></model>");
    let mut zip = Zip::default();
    zip.put("[Content_Types].xml", TYPES);
    zip.put("_rels/.rels", RELS);
    zip.put("3D/3dmodel.model", xml.as_bytes());
    zip.finish()
}

pub fn export(
    s: &Settings,
    o: &Options,
    bed: [f64; 2],
    target: &str,
) -> Result<Vec<Plate>, String> {
    if !bed.iter().all(|v| (120.0..=500.0).contains(v)) {
        return Err("Enter a bed width and depth between 120 and 500 mm.".into());
    }
    let name = job_name(s, o)?;
    let groups = plan(s, o)?;
    // Reject oversize jobs before encoding any archives.
    let layouts = groups
        .iter()
        .map(|b| arrange(b, bed))
        .collect::<Result<Vec<_>, _>>()?;
    let description = if let Some(v) = &o.custom {
        format!("WindCraft. Print flat at 100% in mm. {}", v.assembly())
    } else if o.scope == super::Scope::Share {
        format!(
            "WindCraft tail vane {}. Leaf veins {}. Print flat at 100% in mm. Reuse the two tail keys.",
            s.tail_token(), if s.veins() {"on, raised side up"}else{"off"}
        )
    } else {
        format!(
            "For {target}. {} × {} mm bed. Keep at 100%. WindCraft recipe {}",
            bed[0],
            bed[1],
            s.encode()
        )
    };
    let mut plates = Vec::new();
    for (group, layouts) in groups.iter().zip(layouts) {
        let label = group
            .title
            .split_once(' ')
            .map_or(group.title.as_str(), |(_, label)| label);
        let count = layouts.len();
        for (i, layout) in layouts.iter().enumerate() {
            let mut title = format!("{:02} {label}", plates.len() + 1);
            if count > 1 {
                write!(title, " - {} of {count}", i + 1).unwrap();
            }
            let bytes = serialize(
                layout,
                bed,
                &format!("WindCraft - {name} - {title}"),
                &description,
            );
            plates.push(Plate {
                title,
                bytes,
                objects: layout.tiles.len(),
                extent: layout.extent,
            });
        }
    }
    Ok(plates)
}

#[cfg(test)]
mod tests;
