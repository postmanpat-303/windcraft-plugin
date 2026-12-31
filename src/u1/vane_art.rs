//! Face-on catalogue renders from the *same* outlines used for the print.
//! Scanline coverage avoids a 4x supersampled RGBA framebuffer in the guest.
use crate::vanes::Loops;

fn coverage(loops: &Loops, size: usize) -> Result<Vec<u8>, String> {
    let outer = loops.first().ok_or("Missing vane outline.")?;
    let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    for p in outer {
        for j in 0..2 {
            lo[j] = lo[j].min(p[j]);
            hi[j] = hi[j].max(p[j]);
        }
    }
    let extent = (hi[0] - lo[0]).max(hi[1] - lo[1]);
    if !extent.is_finite() || extent < 1. || !(32..=1024).contains(&size) {
        return Err("Invalid preview size or vane outline.".into());
    }
    let sub = size * 4;
    let scale = sub as f64 * 0.864 / extent;
    let x0 = sub as f64 * 0.492 - (lo[0] + hi[0]) * 0.5 * scale;
    let y0 = sub as f64 * 0.475 + (lo[1] + hi[1]) * 0.5 * scale;
    let mut scan = vec![Vec::<u32>::new(); sub];
    for path in loops {
        if path.len() < 3 {
            return Err("The vane preview needs closed outlines.".into());
        }
        let mut a = path[path.len() - 1];
        for &b in path {
            let (top, bot) = if a[1] > b[1] { (a, b) } else { (b, a) };
            a = b;
            let (y, yy) = (y0 - top[1] * scale, y0 - bot[1] * scale);
            let start = (y - 0.5).ceil().max(0.) as usize;
            let end = ((yy - 0.5).ceil().max(0.) as usize).min(sub);
            if start >= end {
                continue;
            }
            let dx = scale * (bot[0] - top[0]) / (yy - y);
            for (i, row) in scan[start..end].iter_mut().enumerate() {
                let x = x0 + top[0] * scale + dx * ((i + start) as f64 + 0.5 - y);
                row.push((x - 0.5).ceil().clamp(0., sub as f64) as u32);
            }
        }
    }
    let mut mask = vec![0u8; size * size];
    for (i, row) in scan.iter_mut().enumerate() {
        row.sort_unstable();
        if row.len() % 2 != 0 {
            return Err("Could not fill the vane outline.".into());
        }
        for pair in row.chunks_exact(2) {
            let (x, xx) = (pair[0] as usize, pair[1] as usize);
            let offset = (i / 4) * size;
            if x == xx {
                continue;
            }
            let last = (xx - 1) / 4;
            for k in x / 4..=last {
                mask[offset + k] += (xx.min(4 * k + 4) - x.max(4 * k)) as u8;
            }
        }
    }
    Ok(mask)
}

fn mix(bg: [i32; 3], fg: [i32; 3], n: i32) -> [i32; 3] {
    std::array::from_fn(|j| (bg[j] * (16 - n) + fg[j] * n + 8) / 16)
}

/// No web assets, local filenames, printer or assembly data enter the picture.
pub fn render(loops: &Loops, hex: &str, size: usize) -> Result<Vec<u8>, String> {
    let mask = coverage(loops, size)?;
    let v = u32::from_str_radix(hex.trim_start_matches('#'), 16)
        .map_err(|_| "Invalid preview colour.")?;
    let ink = [16u32, 8, 0].map(|s| ((v >> s) & 255) as i32);
    let dark = ink[0] + ink[1] + ink[2] > 470;
    let mut raw = Vec::with_capacity((size * 4 + 1) * size);
    let rgb = |v: [i32; 3]| v.map(|c| c.clamp(0, 255) as u8);
    let step = (size / 96).max(1);
    let bevel = ink.map(|c| c * 53 / 100);
    let bg = if dark { [24, 47, 59] } else { [228, 236, 237] };
    for y in 0..size {
        raw.push(0);
        let shade = (14 * y / size) as i32;
        let base = bg.map(|c| c + 8 - shade);
        let face = ink.map(|c| c + 9 - shade);
        for x in 0..size {
            let i = y * size + x;
            let mut px = base;
            if y >= step * 3 && x >= step * 2 {
                let shadow = mask[i - step * (size * 3 + 2)] as i32;
                px = mix(base, [5, 23, 37], (shadow + 2) / 5);
            }
            if y >= step && x >= step {
                let side = mask[i - step * size - step / 2] as i32;
                px = mix(px, bevel, side);
            }
            let n = mask[i] as i32;
            if n > 0 {
                let gloss = if y > 0 && x > 0 {
                    (n - mask[i - size - 1] as i32).max(0) / 4
                } else {
                    0
                };
                px = mix(px, mix(face, [255, 255, 255], gloss), n);
            }
            raw.extend(rgb(px));
            raw.push(255);
        }
    }
    Ok(super::art::encode(&raw, size))
}
