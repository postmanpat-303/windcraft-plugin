//! Top-down U1 plate previews, in the same orientation as the build items.
//! Projected scanlines visit the covered samples of even long, narrow triangles.
use crate::Mesh;

type Vertex = [f64; 3];

#[derive(Clone, Copy)]
struct Pixel {
    z: f32,
    rgb: [u8; 3],
    id: u8,
}

fn start(t: f64, side: usize) -> usize {
    // Half-open intervals sampled at pixel centres. The unsigned cast clips at 0.
    ((t - 0.5).ceil() as usize).min(side)
}

fn x_at(a: Vertex, b: Vertex, y: f64) -> f64 {
    a[0] + (b[0] - a[0]) * ((y - a[1]) / (b[1] - a[1]))
}

fn face(
    pixels: &mut [Pixel],
    side: usize,
    [mut a, mut b, mut c]: [Vertex; 3],
    color: [u8; 3],
    id: u8,
) {
    let (u, v) = (b[0] - a[0], b[1] - a[1]);
    let (s, t) = (c[0] - a[0], c[1] - a[1]);
    let nz = u * t - v * s;
    if nz <= 0. {
        return;
    }
    let nx = v * (c[2] - a[2]) - (b[2] - a[2]) * t;
    let ny = (b[2] - a[2]) * s - u * (c[2] - a[2]);
    // Light from the upper left. Keep flat areas at their filament colour.
    let norm = (nx * nx + ny * ny + nz * nz).sqrt();
    let light = ((-0.42 * nx + 0.37 * ny + 0.80 * nz) / norm).max(0.);
    let rgb = color.map(|q| (q as f64 * (0.64 + 0.45 * light) + 0.5) as u8);
    if b[1] < a[1] {
        std::mem::swap(&mut a, &mut b);
    }
    if c[1] < b[1] {
        std::mem::swap(&mut b, &mut c);
    }
    if b[1] < a[1] {
        std::mem::swap(&mut a, &mut b);
    }
    let dx = -nx / nz;
    let dy = -ny / nz;
    for row in start(a[1], side)..start(c[1], side) {
        let y = row as f64 + 0.5;
        let x1 = x_at(a, c, y);
        let x2 = if y < b[1] {
            x_at(a, b, y)
        } else {
            x_at(b, c, y)
        };
        let left = start(x1.min(x2), side);
        let right = start(x1.max(x2), side);
        let mut z = a[2] + dx * (left as f64 + 0.5 - a[0]) + dy * (y - a[1]);
        for p in &mut pixels[row * side + left..row * side + right] {
            if z as f32 > p.z {
                *p = Pixel {
                    z: z as f32,
                    rgb,
                    id,
                };
            }
            z += dx;
        }
    }
}

fn chunk(out: &mut Vec<u8>, name: &[u8; 4], bytes: &[u8]) {
    out.extend_from_slice(&(bytes.len() as u32).to_be_bytes());
    let first = out.len();
    out.extend_from_slice(name);
    out.extend_from_slice(bytes);
    out.extend_from_slice(&crc32fast::hash(&out[first..]).to_be_bytes());
}

fn png(pixels: &[Pixel], size: usize) -> Vec<u8> {
    let mut raw = Vec::with_capacity(size * (4 * size + 1));
    // The plate has a bottom-left origin. PNG rows start at the top.
    for block in pixels.chunks_exact(4 * size).rev() {
        raw.push(0);
        let (a, b) = block.split_at(2 * size);
        for (u, v) in a.as_chunks::<2>().0.iter().zip(b.as_chunks::<2>().0) {
            let mut count = 0u16;
            let mut sum = [0u16; 3];
            for px in [u[0], u[1], v[0], v[1]] {
                if px.z > f32::NEG_INFINITY {
                    count += 1;
                    for (dst, q) in sum.iter_mut().zip(px.rgb) {
                        *dst += q as u16;
                    }
                }
            }
            // PNG uses straight alpha. Never mix empty black samples into an edge.
            if count == 0 {
                raw.extend_from_slice(&[0; 4]);
            } else {
                raw.extend_from_slice(&sum.map(|q| ((q + count / 2) / count) as u8));
                raw.push(((count * 255 + 2) / 4) as u8);
            }
        }
    }
    encode(&raw, size)
}
pub(super) fn encode(raw: &[u8], size: usize) -> Vec<u8> {
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut header = [0u8; 13];
    let edge = (size as u32).to_be_bytes();
    header[..4].copy_from_slice(&edge);
    header[4..8].copy_from_slice(&edge);
    header[8] = 8;
    header[9] = 6;
    chunk(&mut out, b"IHDR", &header);
    chunk(
        &mut out,
        b"IDAT",
        &miniz_oxide::deflate::compress_to_vec_zlib(raw, 3),
    );
    chunk(&mut out, b"IEND", &[]);
    out
}

fn samples(
    items: &[(&Mesh, [f64; 2], [u8; 3])],
    size: usize,
    first: u8,
) -> Result<Vec<Pixel>, String> {
    if !(1..=512).contains(&size) {
        return Err("The plate preview must be between 1 and 512 pixels wide.".into());
    }
    let side = size * 2;
    let scale = side as f64 / 270.;
    let clear = Pixel {
        z: f32::NEG_INFINITY,
        rgb: [0; 3],
        id: 0,
    };
    let mut pixels = vec![clear; side * side];
    for (offset, &(mesh, [cx, cy], rgb)) in items.iter().enumerate() {
        let id = u8::try_from(first as usize + offset).map_err(|_| "Too many plate objects.")?;
        let mut vertices = Vec::with_capacity(mesh.vertices.len());
        for &[x, y, z] in &mesh.vertices {
            let p = [(x + cx - 0.5) * scale, (y + cy - 1.) * scale, z * scale];
            if !p.iter().all(|v| v.is_finite()) {
                return Err("A plate preview vertex is invalid.".into());
            }
            vertices.push(p);
        }
        let vertex = |i: u32| {
            vertices
                .get(i as usize)
                .copied()
                .ok_or("Missing plate preview vertex.")
        };
        for &[i, j, k] in &mesh.triangles {
            face(
                &mut pixels,
                side,
                [vertex(i)?, vertex(j)?, vertex(k)?],
                rgb,
                id,
            );
        }
    }
    Ok(pixels)
}
pub(super) fn render(items: &[(&Mesh, [f64; 2], [u8; 3])], size: usize) -> Result<Vec<u8>, String> {
    Ok(png(&samples(items, size, 1)?, size))
}
// Orca 2.4.3 reads a per-plate pick image when saving a sliced project.
// Encode the object IDs in the red channel with no colour interpolation.
pub(super) fn preview(
    items: &[(&Mesh, [f64; 2], [u8; 3])],
    first: u8,
) -> Result<(Vec<u8>, Vec<u8>), String> {
    let size = 256;
    let side = size * 2;
    let pixels = samples(items, size, first)?;
    let mut raw = Vec::with_capacity((side * 4 + 1) * side);
    for row in pixels.chunks_exact(side).rev() {
        raw.push(0);
        for p in row {
            raw.extend_from_slice(&[p.id, 0, 0, if p.id == 0 { 0 } else { 255 }]);
        }
    }
    Ok((png(&pixels, size), encode(&raw, side)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode(bytes: &[u8], side: usize) -> Vec<[u8; 4]> {
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
        let word = |p: &[u8]| u32::from_be_bytes(p[..4].try_into().unwrap());
        let mut p = &bytes[8..];
        let mut data = Vec::new();
        for kind in [b"IHDR", b"IDAT", b"IEND"] {
            let n = word(p) as usize;
            assert_eq!(&p[4..8], kind);
            assert_eq!(word(&p[n + 8..]), crc32fast::hash(&p[4..n + 8]));
            let body = &p[8..8 + n];
            if kind == b"IHDR" {
                assert_eq!(
                    (word(body) as usize, word(&body[4..]) as usize),
                    (side, side)
                );
                assert_eq!(&body[8..], &[8, 6, 0, 0, 0]);
            } else if kind == b"IDAT" {
                let raw = miniz_oxide::inflate::decompress_to_vec_zlib(body).unwrap();
                assert_eq!(raw.len(), side * (side * 4 + 1));
                for row in raw.chunks_exact(4 * side + 1) {
                    assert_eq!(row[0], 0);
                    data.extend_from_slice(row[1..].as_chunks::<4>().0);
                }
            } else {
                assert_eq!(n, 0);
            }
            p = &p[n + 12..];
        }
        assert!(p.is_empty());
        data
    }

    fn square(h: f64, left: f64, right: f64) -> Mesh {
        Mesh {
            vertices: vec![[-h, -h, left], [h, -h, right], [h, h, right], [-h, h, left]],
            triangles: vec![[0, 1, 2], [2, 3, 0]],
        }
    }

    #[test]
    fn bed_origin_inverts_y_and_shared_edges_have_no_cracks() {
        let mesh = square(67.5, 0., 0.);
        let input = [(&mesh, [68., 203.5], [255, 170, 20])];
        let pixels = decode(&render(&input, 16).unwrap(), 16);
        for (i, p) in pixels.iter().enumerate() {
            let on = i % 16 < 8 && i / 16 < 8;
            assert_eq!(*p, if on { [255, 170, 20, 255] } else { [0; 4] });
        }
    }

    #[test]
    fn crossing_faces_use_sample_depth_in_any_order() {
        let flat = square(135., 4., 4.);
        let slope = square(135., 0., 8.);
        let a = (&flat, [135.5, 136.], [220, 0, 0]);
        let b = (&slope, [135.5, 136.], [0, 0, 220]);
        let png = render(&[a, b], 12).unwrap();
        assert_eq!(png, render(&[b, a], 12).unwrap());
        let pixels = decode(&png, 12);
        assert_eq!(pixels[0], [220, 0, 0, 255]);
        assert_eq!(pixels[11][0], 0);
        assert!(pixels[11][2] > 200);
    }

    #[test]
    fn filtered_boundaries_keep_straight_alpha() {
        let mut mesh = square(135., 0., 0.);
        mesh.triangles.pop();
        let result = render(&[(&mesh, [135.5, 136.], [60, 200, 187])], 19).unwrap();
        let pixels = decode(&result, 19);
        assert!(pixels.iter().any(|p| p[3] > 0 && p[3] < 255));
        for p in pixels.iter().filter(|p| p[3] != 0) {
            assert_eq!(&p[..3], &[60, 200, 187]);
        }
    }

    #[test]
    fn reject_invalid_dimensions_and_meshes() {
        assert!(render(&[], 0).is_err());
        assert!(render(&[], usize::MAX).is_err());
        let mut mesh = square(20., 1., 1.);
        let check = |m: &Mesh| render(&[(m, [135., 135.], [0; 3])], 8);
        mesh.vertices.pop();
        assert!(check(&mesh).is_err());
        mesh.vertices.push([f64::NAN; 3]);
        assert!(check(&mesh).is_err());
    }
}
