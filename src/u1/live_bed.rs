//! Pack flat vane solids and any spacers, including adhesion clearance.
//! Every item is rechecked by Bed::add. Keep the U1 wipe tower clear.
use super::{Bed, Item, Vane};
use crate::Part;

#[derive(Clone, Copy)]
struct Rect {
    left: f64,
    bottom: f64,
    right: f64,
    top: f64,
}
const GAP: f64 = 6.;
const TOWER: Rect = Rect {
    left: 24.,
    right: 102.,
    bottom: 178.,
    top: 266.,
};
impl Rect {
    fn overlaps(&self, r: Rect) -> bool {
        self.left < r.right + GAP - 1e-6
            && self.right > r.left - GAP + 1e-6
            && self.bottom < r.top + GAP - 1e-6
            && self.top > r.bottom - GAP + 1e-6
    }
}
struct Piece {
    part: Part,
    slot: usize,
    brim: u8,
    walls: u8,
}
impl Piece {
    fn size(&self) -> [f64; 2] {
        let (lo, hi) = self.part.mesh.bbox();
        [0, 1].map(|i| hi[i] - lo[i] + 2. * f64::from(self.brim))
    }
    fn place(&self, occupied: &[Rect]) -> Option<(Rect, bool)> {
        let [w, h] = self.size();
        for turn in [false, true] {
            let (w, h) = if turn { (h, w) } else { (w, h) };
            // Centre very wide parts so a 252–260 mm outline can use the
            // remaining approved edge margin without reducing the scale.
            let mut xs = vec![9.5, 261.5 - w, 135.5 - w * 0.5];
            let mut ys = vec![10., 262. - h, 136. - h * 0.5];
            for o in occupied {
                xs.extend([o.right + GAP, o.left - GAP - w]);
                ys.extend([o.top + GAP, o.bottom - GAP - h]);
            }
            xs.sort_by(f64::total_cmp);
            ys.sort_by(f64::total_cmp);
            for &bottom in &ys {
                if bottom < 6. || bottom + h > 266. {
                    continue;
                }
                for &left in &xs {
                    if left < 5.5 || left + w > 265.5 {
                        continue;
                    }
                    let r = Rect {
                        left,
                        bottom,
                        right: left + w,
                        top: bottom + h,
                    };
                    if !occupied.iter().any(|o| o.overlaps(r)) {
                        return Some((r, turn));
                    }
                }
            }
        }
        None
    }
}
pub(super) fn layout(v: &Vane, spacers: Vec<Item>) -> Result<Vec<Bed>, String> {
    let with_spacers = !spacers.is_empty();
    let mut pieces = vec![];
    for (index, p) in v.parts.iter().enumerate() {
        let mut part = p.clone();
        if index == 0 && !v.veins.is_empty() {
            part.mesh = crate::vanes::embossed(&v.loops[0], &v.veins)?;
            for point in &mut part.mesh.vertices {
                let [x, z, neg_y] = *point;
                *point = [x, -neg_y, z];
            }
        }
        let (lo, hi) = part.mesh.bbox();
        // Keep the bond face on the bed for both hands. Two sign changes
        // preserve winding on the reverse side even with asymmetric details.
        for point in &mut part.mesh.vertices {
            let [x, y, z] = *point;
            *point = if p.print[0] > 0. {
                [y, z, x - lo[0]]
            } else {
                [-y, z, hi[0] - x]
            };
        }
        let slot = if p.color == v.parts[0].color { 3 } else { 4 };
        pieces.push(Piece {
            part,
            slot,
            brim: 0,
            walls: 5,
        });
    }
    for i in spacers {
        pieces.push(Piece {
            part: Part {
                name: i.name,
                mesh: i.mesh,
                color: v.parts[0].color.clone(),
                hardware: false,
                print: [0., 0., 1.],
            },
            slot: 3,
            brim: i.brim,
            walls: i.walls,
        });
    }
    pieces.sort_by(|a, b| {
        let area = |p: &Piece| {
            let [w, h] = p.size();
            w * h
        };
        area(b).total_cmp(&area(a))
    });
    let mut layouts: Vec<(Bed, Vec<Rect>)> = vec![];
    for mut p in pieces {
        let found = layouts
            .iter()
            .enumerate()
            .find_map(|(i, (_, rects))| p.place(rects).map(|pos| (i, pos)));
        let (i, (r, turn)) = if let Some(found) = found {
            found
        } else {
            let mut rects = if v.has_accent() { vec![TOWER] } else { vec![] };
            let pos=p.place(&rects).or_else(|| {rects.clear();p.place(&rects)})
                .ok_or("The vane exceeds the 260 mm usable width or depth. Shorten its outline and keep the attachment at full size.")?;
            // If a single large piece covers the tower area, isolate it on a
            // single-colour plate where no tool change can be requested.
            if v.has_accent() && rects.is_empty() {
                rects.push(Rect {
                    left: 0.,
                    bottom: 0.,
                    right: 271.,
                    top: 272.,
                });
            }
            let i = layouts.len();
            layouts.push((Bed::default(), rects));
            (i, pos)
        };
        let (bed, rects) = &mut layouts[i];
        if turn {
            p.part.mesh.position(90., 0.);
        }
        bed.add(
            p.part,
            [(r.left + r.right) * 0.5, (r.top + r.bottom) * 0.5],
            p.slot,
            p.brim,
            p.walls,
            false,
        )?;
        rects.push(r);
    }
    let many = layouts.len() > 1;
    Ok(layouts
        .into_iter()
        .enumerate()
        .map(|(i, (mut b, _))| {
            b.title = if with_spacers {
                "Custom vane and spacers".into()
            } else {
                "Custom vane".into()
            };
            if many {
                b.title.push_str(&format!(" - {}", i + 1));
            }
            if !with_spacers {
                b.title = format!("{:02} {}", i + 1, b.title);
            }
            b
        })
        .collect())
}
