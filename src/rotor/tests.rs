use super::{build, Mesh, Rotor, HEIGHT, HUB};

const PATTERNS: [(&str, usize); 8] = [
    ("sunflower", 12),
    ("spiral", 8),
    ("optical", 16),
    ("honeycomb", 8),
    ("web", 12),
    ("snowflake", 6),
    ("rose", 8),
    ("toroidal", 10),
];

fn sample(style: &str, count: usize) -> Rotor {
    Rotor {
        style: style.into(),
        count,
        diameter: 180.0,
        pitch: 25.0,
        sweep: 55.0,
        thickness: 2.0,
        hand: 1.0,
        bearing: true,
        fit: 0.15,
    }
}

fn normal([a, b, c]: [[f64; 3]; 3]) -> [f64; 3] {
    let d = |i| b[i] - a[i];
    let e = |i| c[i] - a[i];
    [
        d(1) * e(2) - d(2) * e(1),
        d(2) * e(0) - d(0) * e(2),
        d(0) * e(1) - d(1) * e(0),
    ]
}

/// Upward blade faces are one height field per footprint. Edges shared
/// by two such triangles are internal. No two unrelated boundary segments
/// may cross, including segments belonging to different openings.
fn outline(m: &Mesh, edges: &mut [(u32, u32)]) {
    let point = |i: u32| m.vertices[i as usize];
    let bbox = |(a, b): (u32, u32), axis: usize| {
        let x = point(a)[axis];
        let y = point(b)[axis];
        (x.min(y), x.max(y))
    };
    let side = |a, b, c| normal([point(a), point(b), point(c)])[2];
    edges.sort_unstable_by(|a, b| bbox(*a, 0).0.total_cmp(&bbox(*b, 0).0));
    for (i, &e) in edges.iter().enumerate() {
        let (a, b) = e;
        let (_, max_x) = bbox(e, 0);
        let (min_y, max_y) = bbox(e, 1);
        for &f in &edges[i + 1..] {
            if bbox(f, 0).0 > max_x {
                break;
            }
            let (c, d) = f;
            let (lo, hi) = bbox(f, 1);
            if a == c || b == d || a == d || b == c || lo > max_y || hi < min_y {
                continue;
            }
            assert!(
                side(a, b, c) * side(a, b, d) > 0.0 || side(c, d, a) * side(c, d, b) > 0.0,
                "crossing blade outline at {e:?} and {f:?}"
            );
        }
    }
}

fn inspect(p: &Rotor, m: &Mesh) {
    let lattice = p.pitch >= 50. && matches!(p.style.as_str(), "web" | "snowflake");
    let faces = m.triangles.len();
    assert!(faces > 0 && faces <= 14_000);
    let mut edges = Vec::with_capacity(faces * 3);
    let mut uses = vec![0; m.vertices.len()];
    let mut radius = 0.0_f64;
    for &[x, y, z] in &m.vertices {
        assert!(x.is_finite() && y.is_finite() && (0.0..=HEIGHT).contains(&z));
        radius = radius.max(x.hypot(y));
    }
    assert!((radius * 2.0 - p.diameter).abs() < 1e-8);
    let mut vol6 = 0.0;
    let mut moment = [0.0, 0.0];
    let mut torque = 0.0;
    for (id, &tri) in m.triangles.iter().enumerate() {
        let pts = tri.map(|i| m.vertices[i as usize]);
        let n = normal(pts);
        let len = n[0].hypot(n[1]).hypot(n[2]);
        assert!(len > 1e-8);
        let [a, b, c] = tri;
        let v = (0..3).map(|k| pts[0][k] * n[k]).sum::<f64>();
        vol6 += v;
        let x = pts[0][0] + pts[1][0] + pts[2][0];
        let y = pts[0][1] + pts[1][1] + pts[2][1];
        moment[0] += v * x;
        moment[1] += v * y;
        let skin = n[2] > 1e-8 && pts.iter().any(|q| q[0].hypot(q[1]) > HUB + 1e-6);
        if skin {
            // Screen the local normal component of the paired sheet
            // thickness. Every top vertex follows its corresponding bottom.
            for i in tri.into_iter().filter(|_| !lattice) {
                let top = m.vertices[i as usize];
                let back = m.vertices[i as usize - 1];
                assert_eq!(&top[..2], &back[..2]);
                let dz = top[2] - back[2];
                // At a folded inner corner the projection onto the upper
                // ramp normal cuts through air. Use its actual underside.
                let min_skin = if p.pitch >= 50. { 0. } else { 1.20 };
                assert!(
                    dz + 1e-9 >= p.thickness && dz * n[2] / len >= min_skin,
                    "thin skin at vertex {i}, thickness {} (axial {dz}), {p:?}",
                    dz * n[2] / len
                );
            }
            torque += (y * n[0] - x * n[1]) * (n[2] / len).powi(2);
        }
        for (i, j) in [(a, b), (b, c), (c, a)] {
            uses[i as usize] += 1;
            edges.push((i.min(j), i.max(j), i < j, id, skin));
        }
    }
    assert!(uses.iter().all(|&n| n >= 3));
    assert!(vol6 > 0.0 && torque * p.hand > 0.0);
    assert!(moment[0].hypot(moment[1]) < 4e-7 * vol6);

    // Edge neighbours must have exactly opposite winding. Walk the dual
    // graph to catch any second closed component, even at a point contact.
    edges.sort_unstable();
    let mut neighbours = vec![Vec::with_capacity(3); faces];
    let mut boundary = Vec::new();
    let (pairs, remainder) = edges.as_chunks::<2>();
    assert!(remainder.is_empty());
    for pair in pairs {
        let (a, b, forward, i, skin) = pair[0];
        let (u, v, reverse, j, other) = pair[1];
        assert_eq!((a, b, forward), (u, v, !reverse));
        neighbours[i].push(j);
        neighbours[j].push(i);
        if skin != other {
            boundary.push((a, b));
        }
    }
    let mut seen = vec![false; faces];
    let mut stack = vec![0];
    while let Some(i) = stack.pop() {
        if !seen[i] {
            seen[i] = true;
            stack.extend_from_slice(&neighbours[i]);
        }
    }
    assert!(seen.into_iter().all(|x| x));
    let chi = m.vertices.len() as i64 - faces as i64 / 2;
    assert!(chi <= 0 && chi % 2 == 0);
    let windows = (-chi / 2) as usize; // The central bore contributes genus one.
    match p.style.as_str() {
        "toroidal" => assert_eq!(windows, p.count),
        "honeycomb" | "web" => assert!(windows >= p.count && windows.is_multiple_of(p.count)),
        _ => assert_eq!(windows, 0),
    }
    // A louvre deliberately overlaps the ribs in XY. Its surfaces are
    // checked in 3D by tests/air_matrix.py --exact.
    if !lattice {
        outline(m, &mut boundary);
    }
}

fn inspect_air(p: &Rotor) {
    let m = super::build_air(p).unwrap();
    inspect(p, &m);
    let mut bed = 0.;
    for tri in &m.triangles {
        let pts = tri.map(|i| m.vertices[i as usize]);
        let [nx, ny, nz] = normal(pts);
        if nz >= -1e-8 || !pts.iter().any(|q| q[0].hypot(q[1]) > HUB + 1e-6) {
            continue;
        }
        if pts.iter().all(|q| q[2].abs() < 1e-8) {
            bed -= nz / 2.;
        } else {
            let angle = nx.hypot(ny).atan2(-nz).to_degrees();
            assert!(angle >= 49.99, "underside angle {angle} in {p:?}");
            for &i in tri
                .iter()
                .filter(|_| !matches!(p.style.as_str(), "web" | "snowflake"))
            {
                let dz = m.vertices[i as usize + 1][2] - m.vertices[i as usize][2];
                let t = dz * angle.to_radians().cos();
                assert!(t >= 0.65, "normal skin {t:.3} at {i} in {p:?}");
            }
        }
    }
    assert!(
        bed > p.span() * p.count as f64,
        "insufficient bed contact {bed}"
    );
    check_circle(&m, (if p.bearing { 11.0 } else { 4.0 }) + 0.5 * p.fit, 13.6);
}

#[test]
fn air_bed_foot_and_mirrored_drive() {
    for (style, count) in PATTERNS.into_iter().chain([("fan", 9)]) {
        for hand in [-1., 1.] {
            let p = Rotor {
                pitch: 52.,
                thickness: 1.,
                hand,
                ..sample(style, count)
            };
            inspect_air(&p);
        }
    }
}

#[test]
#[ignore = "extended support-free mesh and underside survey"]
fn air_sweep() {
    for style in crate::settings::AIR_STYLES {
        for count in 5..=20 {
            for diameter in [120., 180., 240.] {
                for sweep in [0., 55., 100.] {
                    for (pitch, thickness, bearing) in [(50., 0.8, true), (62., 1.4, false)] {
                        inspect_air(&Rotor {
                            pitch,
                            thickness,
                            bearing,
                            diameter,
                            sweep,
                            ..sample(style, count)
                        });
                    }
                }
            }
        }
    }
}

fn check_circle(m: &Mesh, radius: f64, z: f64) {
    let mut ring: Vec<_> = m
        .vertices
        .iter()
        .copied()
        .filter(|v| (v[2] - z).abs() < 1e-8 && (v[0].hypot(v[1]) - radius).abs() < 0.01)
        .collect();
    assert!(ring.len() >= 120);
    ring.sort_by(|a, b| a[1].atan2(a[0]).total_cmp(&b[1].atan2(b[0])));
    for i in 0..ring.len() {
        let [x, y, _] = ring[i];
        let [u, v, _] = ring[(i + 1) % ring.len()];
        let flat = (x * v - y * u).abs() / (x - u).hypot(y - v);
        assert!((radius..radius + 0.0001).contains(&flat));
    }
}

#[test]
fn all_patterns_form_one_balanced_solid_and_mirror_exactly() {
    for (style, count) in PATTERNS {
        let mut p = sample(style, count);
        let a = build(&p).unwrap();
        inspect(&p, &a);
        p.hand = -1.0;
        let b = build(&p).unwrap();
        assert!(a
            .vertices
            .iter()
            .map(|&[x, y, z]| [x, -y, z])
            .eq(b.vertices));
        assert!(a
            .triangles
            .iter()
            .map(|&[i, j, k]| [i, k, j])
            .eq(b.triangles));
    }
}

#[test]
fn densely_packed_and_wide_vanes() {
    for (style, _) in PATTERNS {
        for (count, diameter) in [(20, 120.0), (5, 240.0)] {
            let p = Rotor {
                diameter,
                sweep: 100.0,
                pitch: 35.0,
                thickness: 1.6,
                bearing: false,
                fit: 0.5,
                hand: -1.0,
                ..sample(style, count)
            };
            inspect(&p, &build(&p).unwrap());
        }
    }
}

#[test]
fn bore_flats_clear_the_axle_and_zero_allowance_bearing() {
    for count in 5..=20 {
        let mut p = sample("sunflower", count);
        p.fit = 0.0;
        let bearing = build(&p).unwrap();
        for (r, z) in [
            (9.75, 0.0),
            (9.75, 7.0),
            (11.0, 7.0),
            (11.0, 13.6),
            (11.4, 14.0),
        ] {
            check_circle(&bearing, r, z);
        }
        p.fit = 0.5;
        p.bearing = false;
        let plain = build(&p).unwrap();
        for (r, z) in [(4.65, 0.0), (4.25, 0.4), (4.25, 13.6), (4.65, 14.0)] {
            check_circle(&plain, r, z);
        }
    }
}

#[test]
fn invalid_geometry_never_reaches_tessellation() {
    let p = sample("sunflower", 12);
    for bad in [
        Rotor {
            hand: 0.0,
            ..p.clone()
        },
        Rotor {
            style: "other".into(),
            ..p.clone()
        },
        Rotor {
            diameter: f64::NAN,
            ..p.clone()
        },
        Rotor {
            pitch: 36.0,
            ..p.clone()
        },
        Rotor {
            thickness: 1.59,
            ..p.clone()
        },
        Rotor {
            count: 0,
            ..p.clone()
        },
        Rotor {
            fit: -0.01,
            ..p.clone()
        },
        Rotor {
            sweep: f64::INFINITY,
            ..p
        },
    ] {
        assert!(build(&bad).is_err());
    }
}

#[test]
#[ignore = "extended rotor sweep, run in release mode"]
fn parameter_sweep() {
    for (style, _) in PATTERNS {
        for count in 5..=20 {
            for diameter in [120.0, 180.0, 240.0] {
                for sweep in [0.0, 55.0, 100.0] {
                    for (pitch, thickness, bearing) in [(10.0, 1.6, true), (35.0, 3.2, false)] {
                        let p = Rotor {
                            diameter,
                            sweep,
                            pitch,
                            thickness,
                            bearing,
                            ..sample(style, count)
                        };
                        inspect(&p, &build(&p).unwrap());
                    }
                }
            }
        }
    }
}
