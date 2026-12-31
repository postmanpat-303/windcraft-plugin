use super::*;
use std::collections::BTreeSet;

const SHAPES: [&str; 3] = ["round", "shield", "pennant"];

fn assert_tongue(loops: &Loops) {
    let rim = &loops[0];
    assert_eq!(&rim[..2], &[[40.35, -54.0], [56.0, -54.0]]);
    assert_eq!(&rim[rim.len() - 2..], &[[56.0, -23.0], [40.35, -23.0]]);
    assert!(rim[2..rim.len() - 2].iter().all(|p| p[0] > 56.0));
    for (i, z) in [-47.0, -30.0].into_iter().enumerate() {
        assert_eq!(loops[i + 1], slot(z));
        assert_eq!(loops[i + 1][0], [44.55, z - 2.45]);
        assert_eq!(loops[i + 1][2], [47.45, z + 2.45]);
    }
}

fn assert_shell(loops: &Loops) {
    let m = mesh(loops).unwrap();
    // Two plane faces and one full-height wall along every boundary edge.
    let mut area = 0.0;
    let mut perimeter = 0.0;
    for (i, ring) in loops.iter().enumerate() {
        let signed = twice_area(ring) / 2.0;
        assert_eq!(signed > 0.0, i == 0);
        area += signed;
        for (a, b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
            perimeter += (a[0] - b[0]).hypot(a[1] - b[1]);
        }
    }
    assert!(area > 8_000.0);
    assert!((m.volume() - 2.8 * area).abs() < 1e-6);
    let mut skin = 0.0;
    let mut edges = BTreeSet::new();
    let mut links = vec![vec![]; m.vertices.len()];
    for t in &m.triangles {
        let [a, b, c] = t.map(|i| m.vertices[i as usize]);
        let cross = [0, 1, 2].map(|i| {
            let (j, k) = ((i + 1) % 3, (i + 2) % 3);
            (b[j] - a[j]) * (c[k] - a[k]) - (b[k] - a[k]) * (c[j] - a[j])
        });
        let twice = cross[0].hypot(cross[1]).hypot(cross[2]);
        assert!(twice > 1e-8);
        skin += twice / 2.0;
        for j in 0..3 {
            let (u, v) = (t[j], t[(j + 1) % 3]);
            links[u as usize].push(v);
            assert!(edges.insert((u, v)));
        }
    }
    assert!((skin - 2.0 * area - 2.8 * perimeter).abs() < 1e-6);
    assert!(edges.iter().all(|&(u, v)| edges.contains(&(v, u))));
    let mut seen = vec![false; links.len()];
    let mut pending = vec![0u32];
    while let Some(i) = pending.pop() {
        if !seen[i as usize] {
            seen[i as usize] = true;
            pending.extend(&links[i as usize]);
        }
    }
    assert!(seen.iter().all(|&visited| visited));
    let chi = m.vertices.len() as i32 - (edges.len() / 2) as i32 + m.triangles.len() as i32;
    assert_eq!(chi, 2 - 2 * (loops.len() as i32 - 1));
}

#[test]
fn community_outlines_keep_the_original_slots_and_apertures() {
    for (shape, holes, y, bottom, top) in [
        ("smiley", 5, 199.0, -67.0, 57.0),
        ("shamrock", 26, 199.45264, -69.89408, 55.93215),
        ("fart", 5, 198.14071, -66.14157, 55.03949),
    ] {
        let loops = profile(shape, "").unwrap();
        assert_eq!(loops, profile(shape, "ignored").unwrap());
        assert_eq!(loops.len(), holes + 1);
        assert_tongue(&loops);
        assert_shell(&loops);
        let (lo, hi) = mesh(&loops).unwrap().bbox();
        assert_eq!(lo, [-1.4, bottom, -y]);
        assert_eq!(hi, [1.4, top, -40.35]);
    }
}

#[test]
fn fart_tail_print_volume_tracks_the_original_curved_solid() {
    let loops = profile("fart", "").unwrap();
    let volume = mesh(&loops).unwrap().volume();
    // The print profile samples the original curves. Allow 0.05% for the chords.
    let original = 9_512.53 * 2.8;
    assert!((volume - original).abs() < 0.0005 * original, "{volume}");
}

#[test]
fn lettering_preserves_the_blank_and_print_envelope() {
    for id in SHAPES {
        let blank = profile(id, "").unwrap();
        assert_eq!(blank.len(), 3);
        assert_tongue(&blank);
        assert_shell(&blank);
        assert!(blank[0].iter().all(|p| p[0] <= 205.0 && p[1].abs() <= 62.0));
        for text in ["A", "B8", "AIR", "WIND", "A 9", "0  X", "8888", "WWWW"] {
            let loops = profile(id, text).unwrap();
            assert_eq!(loops[..3], blank);
            assert!(loops.len() > blank.len());
            assert_shell(&loops);
        }
    }
}

fn distance(p: P, a: P, b: P) -> f64 {
    let (u, v) = (p[0] - a[0], p[1] - a[1]);
    let (x, y) = (b[0] - a[0], b[1] - a[1]);
    let t = ((u * x + v * y) / (x * x + y * y)).clamp(0.0, 1.0);
    (u - t * x).hypot(v - t * y)
}

#[test]
fn stencil_corners_meet_the_native_export_angle() {
    let limit = 25.0_f64.to_radians().cos();
    for c in "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789".chars() {
        let loops = profile("round", &c.to_string()).unwrap();
        for stroke in &loops[3..] {
            for i in 0..stroke.len() {
                let [a, b, d] = [0, 1, 2].map(|j| stroke[(i + j) % stroke.len()]);
                let (u, v) = (a[0] - b[0], a[1] - b[1]);
                let (x, y) = (d[0] - b[0], d[1] - b[1]);
                assert!(u * x + v * y <= limit * u.hypot(v) * x.hypot(y), "{c}");
            }
        }
    }
}

#[test]
fn stencil_clearance_and_aligned_cutouts() {
    for id in SHAPES {
        for c in "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789".chars() {
            for length in 1..=4 {
                let text = c.to_string().repeat(length);
                let loops = profile(id, &text).unwrap();
                mesh(&loops).unwrap_or_else(|e| panic!("{id} {text} {e}"));
                // The four-character layout has the smallest glyphs and
                // the narrowest breaks between stencil strokes.
                if length == 4 {
                    for &p in loops[3..].iter().flatten() {
                        for ring in &loops {
                            for (&a, &b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
                                if p != a && p != b {
                                    assert!(distance(p, a, b) >= 1.6, "{id} {text} {p:?}");
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn invalid_vanes_fail_without_producing_partial_geometry() {
    assert_eq!(profile("round", " a 9"), profile("round", "A 9"));
    assert!(profile("other", "").is_err());
    for text in ["FIFTH", " a 9 ", "A!B", "Å", "A\nB"] {
        assert!(profile("shield", text).is_err());
    }
    assert!(mesh(&vec![]).is_err());
    assert!(mesh(&vec![vec![[1., 0.]; 3]]).is_err());
    assert!(mesh(&vec![vec![[f64::NAN, 1.]; 4]]).is_err());
}
