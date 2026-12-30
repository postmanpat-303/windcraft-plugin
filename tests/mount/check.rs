#![allow(dead_code)]
use std::{fs::File, io::Write};
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub vertices: Vec<[f64; 3]>,
    pub triangles: Vec<[u32; 3]>,
}
#[derive(Clone, Debug)]
pub struct Part {
    pub name: String,
    pub mesh: Mesh,
    pub color: String,
    pub hardware: bool,
    pub print: [f64; 3],
}
mod mount;
use mount::Mount;

fn emit(
    registry: &mut std::collections::BTreeSet<u64>,
    manifest: &mut impl Write,
    description: &str,
    out: Vec<Part>,
) {
    use std::hash::{Hash, Hasher};
    for p in out {
        let mut h = std::hash::DefaultHasher::new();
        for a in &p.mesh.vertices {
            a.map(f64::to_bits).hash(&mut h);
        }
        p.mesh.triangles.hash(&mut h);
        let id = h.finish();
        writeln!(manifest, "{description},{},{id}", p.name).unwrap();
        if !registry.insert(id) {
            continue;
        }
        let mut f = std::io::BufWriter::new(File::create(format!("out/{id}.obj")).unwrap());
        writeln!(
            f,
            "# {} {} {} {} {}",
            p.color, p.hardware, p.print[0], p.print[1], p.print[2]
        )
        .unwrap();
        for [x, y, z] in p.mesh.vertices {
            writeln!(f, "v {x} {y} {z}").unwrap();
        }
        for [i, j, k] in p.mesh.triangles {
            writeln!(f, "f {} {} {}", i + 1, j + 1, k + 1).unwrap();
        }
    }
}

fn main() {
    let build = if std::env::args().any(|arg| arg == "--air") {
        mount::build_air
    } else {
        mount::build
    };
    let mut registry = std::collections::BTreeSet::new();
    let mut manifest = std::io::BufWriter::new(File::create("index.csv").unwrap());
    std::fs::create_dir_all("out").unwrap();
    if std::env::args().nth(1).as_deref() == Some("--poles") {
        let spec = Mount {
            double: true,
            bearing: true,
            keyed: false,
            base: "pole".into(),
            tail: "leaf".into(),
            diameter: 240.,
            gap: 10.,
        };
        for label in std::env::args().skip(2) {
            let diameter: f64 = label.parse().unwrap();
            let parts = mount::build_air_pole(&spec, diameter).unwrap();
            emit(&mut registry, &mut manifest, &label, parts);
        }
        return;
    }
    let mut n = 0;
    let mut t = 0;
    for double in [false, true] {
        for bearing in [false, true] {
            for base in ["pole", "stake", "clamp"] {
                for tail in ["leaf", "arrow"] {
                    for diameter in [120., 180., 240.] {
                        for gap in [8., 10., 18.] {
                            let m = Mount {
                                double,
                                bearing,
                                keyed: false,
                                base: base.into(),
                                tail: tail.into(),
                                diameter,
                                gap,
                            };
                            let out = match build(&m) {
                                Ok(v) => v,
                                Err(e) => {
                                    eprintln!("{m:?} ERROR {e}");
                                    std::process::exit(1);
                                }
                            };
                            n += 1;
                            t += out.len();
                            if diameter == 180.
                                && base == "clamp"
                                && double
                                && bearing
                                && gap == 10.
                                && tail == "leaf"
                            {
                                for p in &out {
                                    println!(
                                        "{:<34} {:5} {:5} {:?}",
                                        p.name,
                                        p.mesh.vertices.len(),
                                        p.mesh.triangles.len(),
                                        p.print
                                    );
                                }
                            }
                            if std::env::args().len() > 1 {
                                let d =
                                    format!("{base}-{tail}-{diameter}-{gap}-{double}-{bearing}");
                                emit(&mut registry, &mut manifest, &d, out);
                            }
                        }
                    }
                }
            }
        }
    }
    println!("PASS {n} configurations {t} parts");
}
