use super::*;
use crate::u1::Scope;

fn air() -> Settings {
    Settings {
        construction: "air".into(),
        pitch: 52.,
        thickness: 1.,
        ..Settings::default()
    }
}

#[test]
fn keep_custom_recipe_in_neutral_rotor_exports_only() {
    let s = Settings::from_json(serde_json::json!({"construction":"air","palette":"berry",
        "rotor_colours":["#001122","#FEDCBA"],"tail":"community","community_vane":"shamrock",
        "pole_mm":19.05}))
    .unwrap();
    let mut o = Options {
        scope: Scope::Rotors,
        ..Options::default()
    };
    let plates = export(&s, &o, [250., 250.], "OrcaSlicer").unwrap();
    assert_eq!(plates.len(), 2);
    for plate in &plates {
        let xml = model(plate);
        assert!(xml.contains(&s.encode()) && xml.contains("berry~001122~FEDCBA/19.05"));
        assert!(!xml.contains("filament_colour"));
    }
    o.scope = Scope::Share;
    let shared = export(&s, &o, [250., 250.], "Workshop").unwrap();
    let xml = model(&shared[0]);
    assert!(xml.contains("WV1-SHAMROCK") && !xml.contains("001122~FEDCBA"));
}

// Inspect the actual deflated OPC records, including the CRC of each part.
fn model(plate: &Plate) -> String {
    let mut data = plate.bytes.as_slice();
    let mut xml = String::new();
    for (name, marker) in [
        ("[Content_Types].xml", "3dmanufacturing-3dmodel+xml"),
        ("_rels/.rels", r#"Target="/3D/3dmodel.model""#),
        ("3D/3dmodel.model", "3dmanufacturing/core/2015/02"),
    ] {
        assert_eq!(&data[..4], b"PK\x03\x04");
        let word = |n| u16::from_le_bytes([data[n], data[n + 1]]) as usize;
        let dword = |n| word(n) + (word(n + 2) << 16);
        assert_eq!(word(8), 8);
        assert_eq!(&data[30..30 + word(26)], name.as_bytes());
        let start = 30 + word(26) + word(28);
        let end = start + dword(18);
        let raw = miniz_oxide::inflate::decompress_to_vec(&data[start..end]).unwrap();
        assert_eq!(raw.len(), dword(22));
        assert_eq!(crc32fast::hash(&raw) as usize, dword(14));
        xml = String::from_utf8(raw).unwrap();
        assert!(xml.contains(marker));
        data = &data[end..];
    }
    assert_eq!(&data[..4], b"PK\x01\x02");
    xml
}

#[test]
fn standard_metadata_and_one_named_mesh_per_part() {
    let s = air();
    let options = Options {
        scope: Scope::Fit,
        name: "Árbol 風".into(),
        ..Options::default()
    };
    let plates = export(&s, &options, [120.; 2], "A & B <C> \"D\"").unwrap();
    assert_eq!(plates.len(), 1);
    let p = &plates[0];
    assert_eq!(p.objects, 6);
    assert_eq!(p.title, "01 608 fit samples");
    let xml = model(p);
    assert!(xml.contains("Árbol 風 - Fit - 01 608 fit samples"));
    assert!(xml.contains(r#"name="Front - Fit 1"#));
    assert!(!xml.contains("Front /") && !xml.contains("Rear /"));
    assert!(xml.contains("For A &amp; B &lt;C&gt; &quot;D&quot;"));
    assert!(xml.contains(&s.encode()));
    assert!(xml.contains(r#"unit="millimeter""#));
    for forbidden in [
        "Snapmaker",
        "requiredextensions",
        "<components",
        "xmlns:",
        "printer",
        "material",
    ] {
        assert!(!xml.contains(forbidden));
    }
    assert_eq!(xml.matches("<object ").count(), p.objects);
    assert_eq!(xml.matches("<mesh>").count(), p.objects);
    assert_eq!(xml.matches("<item ").count(), p.objects);
    let groups = plan(&s, &options).unwrap();
    let placed = arrange(&groups[0], [120.; 2]).unwrap();
    let mut verts = 0;
    let mut tris = 0;
    for (i, item) in groups[0].items.iter().enumerate() {
        let id = i + 1;
        assert!(xml.contains(&format!(
            r#"<object id="{id}" type="model" name="{}">"#,
            item.name.replace('/', "-")
        )));
        assert!(xml.contains(&format!(r#"<item objectid="{id}"/>"#)));
        verts += item.mesh.vertices.len();
        tris += item.mesh.triangles.len();
    }
    for row in placed[0].tiles.chunks(3) {
        assert!(row
            .windows(2)
            .all(|p| p[0].center[0] < p[1].center[0] && p[0].center[1] == p[1].center[1]));
    }
    assert_eq!(xml.matches("<vertex ").count(), verts);
    assert_eq!(xml.matches("<triangle ").count(), tris);
}

fn check_layout(group: &Bed, bed: [f64; 2], count: usize) {
    let plates = arrange(group, bed).unwrap();
    assert_eq!(plates.len(), count, "{} on {bed:?}", group.title);
    let mut names = std::collections::BTreeSet::new();
    for plate in &plates {
        assert!(!plate.tiles.is_empty());
        for (i, tile) in plate.tiles.iter().enumerate() {
            assert!(names.insert(&tile.item.name));
            for other in &plate.tiles[..i] {
                assert!(
                    (0..2).any(|a| (tile.center[a] - other.center[a]).abs() + EPS
                        >= (tile.size[a] + other.size[a]) * 0.5 + GAP)
                );
            }
        }
        for (a, dim) in bed.into_iter().enumerate() {
            let lo = plate
                .tiles
                .iter()
                .map(|t| t.center[a] - t.size[a] * 0.5)
                .fold(f64::INFINITY, f64::min);
            let hi = plate
                .tiles
                .iter()
                .map(|t| t.center[a] + t.size[a] * 0.5)
                .fold(f64::NEG_INFINITY, f64::max);
            assert!((hi + lo).abs() < EPS);
            assert!((hi - lo - plate.extent[a]).abs() < EPS);
            assert!(hi + EDGE <= dim * 0.5 + EPS);
        }
    }
    assert_eq!(names.len(), group.items.len());
}

#[test]
fn compact_kits_reserve_each_brim_even_on_small_beds() {
    for (base, bearing) in [("stake", true), ("pole", false), ("clamp", false)] {
        let s = Settings {
            base: base.into(),
            bearing,
            gap: 18.,
            pole_mm: 32.,
            ..air()
        };
        let o = Options {
            brim: true,
            ..Options::default()
        };
        let groups = plan(&s, &o).unwrap();
        for group in &groups {
            check_layout(group, [500.; 2], 1);
            check_layout(group, [200.; 2], 1);
            if group.title.ends_with("Tail and spacers") {
                check_layout(group, [170., 120.], 2);
                check_layout(group, [120., 170.], 2);
                check_layout(group, [120., 210.], 1);
                check_layout(group, [210., 120.], 1);
            } else if !group.items[0].rotor {
                check_layout(group, [120.; 2], 1);
            }
        }
    }
}

#[test]
fn split_plates_are_serialized_and_numbered_in_sequence() {
    let o = Options {
        scope: Scope::Mount,
        ..Options::default()
    };
    let plates = export(&air(), &o, [120., 170.], "OrcaSlicer").unwrap();
    assert_eq!(plates.len(), 4);
    assert_eq!(plates[0].title, "01 Tail and spacers - 1 of 2");
    assert_eq!(plates[1].title, "02 Tail and spacers - 2 of 2");
    assert_eq!(plates[2].title, "03 20 mm mast and yoke");
    assert_eq!(plates[3].title, "04 Nose and keys");
    assert_eq!(plates.iter().map(|p| p.objects).sum::<usize>(), 14);
    assert!(plates[0].extent[1] > 158. && plates[0].extent[0] < 110.);
    assert!(model(&plates[0]).contains("Leaf tail"));
    assert!(model(&plates[1]).contains("Middle 608 support"));
    assert!(model(&plates[3]).contains("Spare - Socket key"));
}

#[test]
fn invalid_beds_classic_recipes_and_oversize_rotors_are_rejected() {
    let mut o = Options {
        scope: Scope::Front,
        ..Options::default()
    };
    for invalid in [119.99, 500.1, f64::NAN, f64::INFINITY] {
        assert!(export(&air(), &o, [invalid, 255.], "Anycubic Slicer Next").is_err());
        assert!(export(&air(), &o, [255., invalid], "Creality Print").is_err());
    }
    assert!(export(&Settings::default(), &o, [256.; 2], "Bambu Studio").is_err());
    let s = air();
    let p = export(&s, &o, [162.; 2], "Bambu Studio").unwrap();
    assert_eq!(p.len(), 1);
    assert_eq!(p[0].objects, 1);
    assert!(p[0].extent[0] > 150.);
    o.brim = true;
    let e = export(&s, &o, [162.; 2], "Bambu Studio").err().unwrap();
    assert!(e.contains("Front sunflower") && e.contains("165 × 165") && e.contains("162 × 162"));
    assert!(e.contains("2 mm brim") && e.contains("larger bed"));
}
