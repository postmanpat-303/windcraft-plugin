use super::*;
use std::collections::BTreeSet;

fn spec(bearing: bool, double: bool, gap: f64, base: &str) -> Mount {
    Mount {
        bearing,
        keyed: false,
        double,
        gap,
        base: base.into(),
        diameter: 180.0,
        tail: "leaf".into(),
    }
}
fn get<'a>(kit: &'a [Part], name: &str) -> &'a Mesh {
    &kit.iter()
        .find(|p| p.name == name)
        .unwrap_or_else(|| panic!("Missing {name}"))
        .mesh
}
fn extents(m: &Mesh, axis: usize) -> [f64; 2] {
    m.vertices
        .iter()
        .fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], p| {
            [a.min(p[axis]), b.max(p[axis])]
        })
}
fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-6, "{a} differs from {b}");
}
fn length(m: &Mesh, axis: usize) -> f64 {
    let [a, b] = extents(m, axis);
    b - a
}
fn outer_at(m: &Mesh, z: f64) -> f64 {
    m.vertices
        .iter()
        .filter(|p| (p[2] - z).abs() < 1e-6)
        .map(|p| p[0].hypot(p[1]))
        .fold(0.0, f64::max)
}

#[test]
fn bearing_lands_and_lift_stops() {
    for (double, gap) in [(false, 10.0), (true, 8.0), (true, 10.0), (true, 18.0)] {
        let parts = build(&spec(true, double, gap, "pole")).unwrap();
        let front = if double { 14.0 + gap } else { 0.0 };
        for (z, label) in [(0.0, "Rear 608 support"), (front, "Middle 608 support")] {
            if !double && label.starts_with("Middle") {
                continue;
            }
            let m = get(&parts, label);
            near(extents(m, 2)[1], z + 7.0);
            near(outer_at(m, z + 7.0), 5.1);
            assert!(outer_at(m, z - 0.8) > 10.5);
            // Inside the hub the flange must stay clear of the 19.5 mm bore.
            for &[x, y, h] in &m.vertices {
                if h > z - 0.799 {
                    assert!(x.hypot(y) < 9.75);
                }
            }
        }
        let nose = get(&parts, "608 nose cap");
        near(outer_at(nose, front + 14.0), 5.1);
        near(extents(nose, 2)[1], if double { 52.0 } else { 22.0 });
        let bolt = &parts
            .iter()
            .find(|p| p.name.contains("axle bolt"))
            .unwrap()
            .mesh;
        near(
            extents(get(&parts, "M8 locknut DIN 985"), 2)[0] - extents(bolt, 2)[0],
            2.4,
        );
    }
}

#[test]
fn printed_axle_has_play_and_an_unloaded_slot() {
    for gap in [8.0, 10.0, 18.0] {
        let parts = build(&spec(false, true, gap, "stake")).unwrap();
        assert!(parts.iter().all(|p| !p.hardware));
        near(length(get(&parts, "Middle thrust sleeve"), 2), gap - 0.4);
        near(extents(get(&parts, "Rear thrust sleeve"), 2)[1], -0.2);
        near(extents(get(&parts, "Plain nose cap"), 2)[0], 28.2 + gap);
        let shaft = get(&parts, "D8 printed axle");
        near(extents(shaft, 0)[0], -3.6);
        for &[x, y, z] in &shaft.vertices {
            if z >= -36.0 && z < 34.6 + gap - 0.01 {
                assert!(x.hypot(y) <= 4.00001);
            }
        }
        let rear_face = get(&parts, "Swivel yoke")
            .vertices
            .iter()
            .filter(|v| v[1] >= -9.0)
            .map(|v| v[2])
            .fold(f64::INFINITY, f64::min);
        near(rear_face, -36.0);
        assert!(key::AXLE + key::HALF_DEPTH < rear_face);
    }
}

#[test]
fn key_identification_and_full_turn_room() {
    let parts = build(&spec(false, true, 10.0, "pole")).unwrap();
    for (name, expected) in [
        ("Axle key", 13.6),
        ("Swivel key", 17.2),
        ("Upper tail key", 26.6),
        ("Lower tail key", 26.6),
        ("Socket key", 35.0),
    ] {
        near(length(get(&parts, name), 0), expected);
    }
    for &[x, y, z] in &get(&parts, "Swivel key").vertices {
        // The entire rotating key lies in the straight part of the window.
        // Include 0.3 mm for journal play and a 0.5 mm reserve at the wall.
        assert!((-20.0..=-16.8).contains(&y));
        assert!(x.hypot(z + 22.0) + 0.8 < 10.4);
    }
    let mast = get(&parts, "Mast and 20mm socket");
    near(extents(mast, 1)[1], -9.0);
    let pole = get(&parts, "20mm pole sample 6mm cross hole");
    near(length(pole, 1), 110.0);
    near(extents(pole, 1)[1] - key::FOOT, 26.0);
}

#[test]
fn leaf_and_arrow_have_a_flat_bed_and_switchable_original_ridge() {
    for diameter in [120., 180., 240.] {
        for token in ["leaf", "arrow"] {
            let raised = tail_part(token, diameter, true, true).unwrap().mesh;
            let flat = tail_part(token, diameter, true, false).unwrap().mesh;
            assert!(raised.volume() > flat.volume());
            assert_eq!(raised.triangles, flat.triangles);
            let mut max = 0.0_f64;
            for (p, q) in raised.vertices.iter().zip(&flat.vertices) {
                assert_eq!(p[1..], q[1..]);
                if -p[2] <= 56. || q[0] < 0. {
                    assert_eq!(p, q)
                }
                max = max.max(p[0] - q[0]);
            }
            near(max, 1.);
            near(length(&flat, 0), 2.8);
            crate::live_shape::topology(&flat).unwrap();
            crate::live_shape::topology(&raised).unwrap();
        }
    }
}

#[test]
fn each_option_is_one_closed_shell_per_part() {
    for base in ["pole", "stake", "clamp"] {
        for bearing in [false, true] {
            let mut config = spec(bearing, true, 10.0, base);
            if bearing {
                config.tail = "arrow".into();
                config.diameter = 240.0;
            }
            let parts = build(&config).unwrap();
            let refs = if bearing { 5 } else { 0 }
                + match base {
                    "pole" => 1,
                    "clamp" => 8,
                    _ => 0,
                };
            assert_eq!(parts.iter().filter(|p| p.hardware).count(), refs);
            let mut names = BTreeSet::new();
            for part in parts {
                assert!(part.name.is_ascii() && names.insert(part.name.clone()));
                let m = &part.mesh;
                let mut edges = BTreeSet::new();
                for &[i, j, k] in &m.triangles {
                    for pair in [(i, j), (j, k), (k, i)] {
                        assert!(edges.insert(pair));
                    }
                }
                assert!(edges.iter().all(|&(i, j)| edges.contains(&(j, i))));
                // Preserve topology when coordinates pass through a float32 STL.
                let vertex_count = m
                    .vertices
                    .iter()
                    .map(|p| p.map(|v| (v as f32).to_bits()))
                    .collect::<BTreeSet<_>>()
                    .len();
                assert_eq!(vertex_count, m.vertices.len());
                assert!(vertex_count < 5000);
                let genus = 1 + (m.triangles.len() as i32 - 2 * vertex_count as i32) / 4;
                let expected = match part.name.as_str() {
                    "Swivel yoke" => 7,
                    "Mast and 20mm socket" | "Clamp fixed jaw" => 3,
                    "Clamp rear jaw" | "Leaf tail" | "Arrow tail" => 2,
                    n if n.ends_with(" key") || n.contains("bolt") => 0,
                    _ => 1,
                };
                assert_eq!(genus, expected, "{}", part.name);
            }
        }
    }
}

#[test]
fn air_keeps_hardware_and_original_print_layout() {
    for (bearing, double, gap, base) in [
        (true, true, 10.0, "pole"),
        (true, false, 8.0, "stake"),
        (false, true, 18.0, "clamp"),
    ] {
        let m = spec(bearing, double, gap, base);
        let legacy = build(&m).unwrap();
        let air = build_air(&m).unwrap();
        assert_eq!(legacy.len(), air.len());
        for (a, b) in legacy.iter().zip(&air) {
            assert_eq!(a.name, b.name);
            assert_eq!(a.print, b.print);
            assert_eq!(a.hardware, b.hardware);
            assert_eq!(a.color, b.color);
            for axis in 0..3 {
                assert_eq!(extents(&a.mesh, axis), extents(&b.mesh, axis));
            }
            if !matches!(
                a.name.as_str(),
                "Swivel yoke"
                    | "Mast and 20mm socket"
                    | "D8 printed axle"
                    | "Ground stake"
                    | "Clamp fixed jaw"
            ) {
                assert_eq!(a.mesh.vertices, b.mesh.vertices);
                assert_eq!(a.mesh.triangles, b.mesh.triangles);
            }
        }
    }
}

#[test]
fn air_yoke_crown_and_tip_seat() {
    let m = carriage::yoke(true).unwrap();
    // At 61.2 mm print height, the old round crown closed in a single
    // layer over the length of the axle. Require a clear, pitched roof.
    for z in [-8.4, -35.6] {
        let mut points = m.vertices.iter().filter(|v| (v[2] - z).abs() < 1e-8);
        let apex = 4.25 * std::f64::consts::SQRT_2;
        assert!(points
            .clone()
            .any(|v| v[0] == 0. && (v[1] - apex).abs() < 1e-8));
        for sign in [1.0, -1.0] {
            assert!(points.clone().any(|v| {
                (v[0] * sign - apex * 0.5).abs() < 1e-8 && (v[1] - apex * 0.5).abs() < 1e-8
            }));
        }
        assert!(points.all(|v| v[0].hypot(v[1]) >= 4.25 - 1e-8));
    }
    let flat: Vec<_> = m.vertices.iter().filter(|v| v[1] == -9.0).collect();
    assert_eq!(flat.len(), 4);
    for v in flat {
        near((v[2] + 22.0).abs(), 2.2);
    }
}

#[test]
fn air_axle_retains_bending_section() {
    // Integrate the actual shank polygon above the keyway. Compare with
    // the 7.6 mm circular section used for gravity loads in physics.rs.
    let m = key::axle(44.6, true).unwrap();
    let mut rim: Vec<_> = m
        .vertices
        .iter()
        .filter(|v| (v[2] - key::AXLE - key::HALF_DEPTH).abs() < 1e-8)
        .collect();
    rim.sort_by(|a, b| a[1].atan2(a[0]).total_cmp(&b[1].atan2(b[0])));
    let mut area = 0.0;
    let mut inertia = 0.0;
    for (p, q) in rim.iter().zip(rim.iter().cycle().skip(1)) {
        let det = p[0] * q[1] - q[0] * p[1];
        area += det * 0.5;
        inertia += det * (p[1] * p[1] + p[1] * q[1] + q[1] * q[1]) / 12.0;
    }
    let radius = 3.8_f64;
    let circle = std::f64::consts::PI * radius.powi(2);
    assert!(area > circle);
    assert!(inertia / 4.0 > circle * radius / 4.0);
}

#[test]
fn air_pole_limits_and_drill_location() {
    let m = spec(true, true, 10.0, "pole");
    for d in [11.99, 32.01, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(build_air_pole(&m, d).is_err());
    }
    for d in [12., 12.7, 19.05, 20., 20.25, 21.5, 22., 25.4, 32.] {
        let parts = build_air_pole(&m, d).unwrap();
        let mast = get(&parts, &format!("Mast and {d}mm socket"));
        let pole = get(&parts, &format!("{d}mm pole sample 6mm cross hole"));
        let key = get(&parts, "Socket key");
        near(length(mast, 0), d + 12.);
        near(length(mast, 1), 136. + ((d - 20.) * 14.).clamp(0., 28.));
        near(length(key, 0), d + 15.);
        near(length(pole, 0), d);
        near(length(pole, 1), 110.);
        let end = extents(pole, 1)[1];
        let center = end - 26.;
        near(end - extents(mast, 1)[0], 41.);
        near(extents(key, 1)[0], center - 1.2);
        near(extents(key, 1)[1], center + 1.2);
        let mut hole_vertices = 0;
        for &[x, y, z] in &pole.vertices {
            if y < end - 1. && y > end - 109. {
                near(x.hypot(z + 22.), d * 0.5);
                // The rest of the cylinder has a seam at hole height.
                if (y - center).abs() > 1e-6 || (z + 22.).abs() <= 3.000001 {
                    near((y - center).hypot(z + 22.), 3.);
                    hole_vertices += 1;
                }
            }
        }
        assert_eq!(hole_vertices, 80);
        // The cone starts one millimetre above the inserted pole.
        let lip = mast
            .vertices
            .iter()
            .filter(|v| (v[1] - end - 1.).abs() < 1e-7);
        let bore = lip
            .map(|p| p[0].hypot(p[2] + 22.))
            .fold(f64::INFINITY, f64::min);
        near(2. * bore, d + 0.6);
    }
}

#[test]
fn air_hardware_bill_and_fixed_plugs() {
    for base in ["pole", "stake", "clamp"] {
        for double in [false, true] {
            for bearing in [false, true] {
                let m = spec(bearing, double, 10., base);
                let kit = build_air_pole(&m, 25.4).unwrap();
                let mut expected = BTreeSet::new();
                if bearing {
                    expected.insert("Front W 608-2RS1".to_string());
                    if double {
                        expected.insert("Rear W 608-2RS1".to_string());
                    }
                    let length = if double { 100 } else { 70 };
                    expected.insert(format!("M8x{length} axle bolt DIN 931"));
                    expected.insert("M8 washer ISO 7089".to_string());
                    expected.insert("M8 locknut DIN 985".to_string());
                }
                if base == "pole" {
                    expected.insert("25.4mm pole sample 6mm cross hole".to_string());
                } else {
                    let stock = build_air(&m).unwrap();
                    assert_eq!(kit.len(), stock.len());
                    for (a, b) in kit.iter().zip(&stock) {
                        assert_eq!(a.name, b.name);
                        assert_eq!(a.mesh.vertices, b.mesh.vertices);
                        assert_eq!(a.mesh.triangles, b.mesh.triangles);
                    }
                }
                if base == "clamp" {
                    for side in ["Left", "Right"] {
                        for label in [
                            "M6x80 bolt DIN 933",
                            "front M6 washer ISO 7089",
                            "rear M6 washer ISO 7089",
                            "M6 locknut DIN 985",
                        ] {
                            expected.insert(format!("{side} {label}"));
                        }
                    }
                }
                let bought = kit.iter().filter(|p| p.hardware).map(|p| p.name.clone());
                assert_eq!(bought.clone().count(), expected.len());
                assert_eq!(bought.collect::<BTreeSet<_>>(), expected);
            }
        }
    }
}
