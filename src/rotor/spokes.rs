//! Branches and connecting swags use the exact side edges of each spoke.
//! Their joints need neither a boolean union nor a coincident shell.
use super::{mix, smooth, Pair, Rotor, Sheet, Station, HUB, ROOT_FRACTION};

fn shaft(
    p: &Rotor,
    s: &mut Sheet,
    angle: f64,
    stations: &[Station],
    cols: usize,
) -> Result<Vec<Vec<Pair>>, String> {
    let rows: Vec<Vec<Pair>> = stations
        .iter()
        .map(|q| {
            (0..=cols)
                .map(|i| {
                    let v = if p.pitch >= 50. {
                        let gauge = (p.thickness / (p.pitch.to_radians().sin() * q.r * q.arc))
                            .clamp(0.03, 0.70);
                        [-1., -0.8, -gauge, gauge, 0.8, 1.][i]
                    } else {
                        2.0 * i as f64 / cols as f64 - 1.0
                    };
                    q.vertex(s, angle, v)
                })
                .collect()
        })
        .collect();
    for pair in rows.windows(2) {
        for i in 0..cols {
            s.quad(pair[0][i], pair[1][i], pair[1][i + 1], pair[0][i + 1])?;
        }
    }
    if p.pitch >= 50. {
        s.louvre(p, &rows);
    }
    Ok(rows)
}

/// Join a pair of neighbouring spokes with strips following a sagged chord.
/// The camber transitions between opposite spoke edges on a smooth ramp.
pub(super) fn web(p: &Rotor, s: &mut Sheet) -> Result<Vec<Vec<Pair>>, String> {
    let count = (p.span() / 18.0).round().clamp(3.0, 5.0) as usize;
    let step = p.span() / count as f64;
    let band = (0.17 * step).clamp(2.6, 3.6);
    let sweep = (0.15 * p.sweep).to_radians();
    let cols = if p.pitch >= 50. {
        5
    } else if p.count <= 8 {
        8
    } else {
        4
    };
    let pieces = 64_usize.div_ceil(p.count).clamp(4, 14);
    let mut stations = vec![Station::new(p, 0.0, 0.0, 0.0, ROOT_FRACTION)];
    for i in 1..=count {
        let end = i as f64 * step;
        for d in [end - (step + band) * 0.5, end - band, end] {
            let u = d / p.span();
            let base = (0.22 + 1.8 / ((HUB + d) * p.sector())).min(0.44);
            let w = mix(ROOT_FRACTION, base, smooth(d / 5.0));
            stations.push(Station::new(p, u, sweep * u, sweep, w));
        }
    }
    let grid = (0..p.count)
        .map(|k| shaft(p, s, k as f64 * p.sector(), &stations, cols))
        .collect::<Result<Vec<_>, _>>()?;
    for k in 0..p.count {
        let angle = k as f64 * p.sector();
        let next = (k + 1) % p.count;
        for id in (2..stations.len()).step_by(3) {
            let mut last = [grid[k][id][cols], grid[k][id + 1][cols]];
            for i in 1..=pieces {
                let t = i as f64 / pieces as f64;
                let edge = [id, id + 1].map(|row| {
                    if i == pieces {
                        return grid[next][row][0];
                    }
                    let q = &stations[row];
                    let gap = p.sector() - q.arc;
                    let a = (t - 0.5) * gap;
                    let sag = (0.14 * gap * q.r).min(0.28 * step);
                    let r = q.r * (0.5 * gap).cos() / a.cos() - sag * (4.0 * t * (1.0 - t));
                    let phi = angle + 0.5 * p.sector() + a + sweep * (r - HUB) / p.span();
                    let z = mix(q.elevation(1.0), q.elevation(-1.0), smooth(t));
                    s.pair(r, phi, z, q.half_wall)
                });
                s.quad(last[0], last[1], edge[1], edge[0])?;
                last = edge;
            }
        }
    }
    Ok(grid.into_iter().map(|mut spoke| spoke.remove(0)).collect())
}

/// Coordinates in the unswept radial frame of one spoke. Construct straight
/// crystal branches in this frame, then twist the entire network together.
#[derive(Clone, Copy)]
struct Crystal {
    x: f64,
    y: f64,
}

impl Crystal {
    fn on_edge(q: &Station) -> Self {
        let (sin, cos) = (0.5 * q.arc).sin_cos();
        Self {
            x: q.r * cos,
            y: q.r * sin,
        }
    }

    fn offset(self, x: f64, y: f64) -> Self {
        Self {
            x: self.x + x,
            y: self.y + y,
        }
    }
}

struct Branch<'a> {
    p: &'a Rotor,
    angle: f64,
    sweep: f64,
    side: f64,
}

impl Branch<'_> {
    fn point(&self, s: &mut Sheet, pt: Crystal) -> Pair {
        let u = (pt.x.hypot(pt.y) - HUB) / self.p.span();
        let w = 2.0 * pt.y.atan2(pt.x) / self.p.sector();
        let q = Station::new(self.p, u, self.sweep * u, self.sweep, w);
        q.vertex(s, self.angle, self.side)
    }

    fn quad(&self, s: &mut Sheet, a: Pair, b: Pair, c: Pair, d: Pair) -> Result<(), String> {
        if self.side > 0.0 {
            s.quad(a, b, c, d)
        } else {
            s.quad(a, d, c, b)
        }
    }

    fn draw(
        &self,
        s: &mut Sheet,
        root: [Pair; 2],
        base: [Crystal; 2],
        level: usize,
    ) -> Result<(), String> {
        let limit = (0.43 * self.p.sector()).tan();
        let slope = 0.8;
        let available = (limit * base[0].x - base[0].y) / (1.0 - limit * slope);
        let length = ((0.15 + 0.03 * level as f64) * self.p.span()).min(available);
        let steps = if length >= 5.0 { 3 } else { 2 };
        let mut last = root;
        let mut last_xy = base;
        for i in 1..=steps {
            let d = length * i as f64 / steps as f64;
            let mut xy = base.map(|pt| pt.offset(slope * d, d));
            if i == steps {
                let delta = slope * (base[1].x - base[0].x) + base[1].y - base[0].y;
                let trim = (0.7 * delta / (1.0 + slope * slope)).min(0.18 * d);
                xy[1] = base[1].offset(slope * (d - trim), d - trim);
            }
            let edge = xy.map(|pt| self.point(s, pt));
            self.quad(s, last[0], last[1], edge[1], edge[0])?;
            if length >= 11.0 && i == 2 {
                // Fork long branches with a radial prong and a transverse
                // prong. Both pick up existing edges of the main stem.
                let dx = (0.09 * self.p.span()).min(0.5 * length);
                let dy = (0.44 * length).min(limit * xy[0].x - xy[0].y);
                let upper0 = self.point(s, last_xy[1].offset(dx, 0.0));
                let upper = self.point(s, xy[1].offset(dx * 0.78, 0.0));
                self.quad(s, last[1], upper0, upper, edge[1])?;
                let lower0 = self.point(s, last_xy[0].offset(0.0, dy));
                let lower = self.point(s, xy[0].offset(0.0, dy * 0.78));
                self.quad(s, last[0], edge[0], lower, lower0)?;
            }
            last = edge;
            last_xy = xy;
        }
        Ok(())
    }
}

/// Six repeats are traditional. Other counts remain fully editable.
pub(super) fn snowflake(p: &Rotor, s: &mut Sheet) -> Result<Vec<Vec<Pair>>, String> {
    let sweep = (0.09 * p.sweep).to_radians();
    let cols = if p.pitch >= 50. {
        5
    } else if p.count <= 10 {
        6
    } else {
        4
    };
    let arm = (0.052 * p.span()).clamp(3.2, 5.2) / p.span();
    let shaft_width = |u: f64| {
        let arc = (HUB + u * p.span()) * p.sector();
        (0.24 * arc).clamp(3.8, 8.5).min(0.46 * arc) / arc
    };
    let mut stations = vec![Station::new(p, 0.0, 0.0, 0.0, ROOT_FRACTION)];
    for start in [0.14, 0.36, 0.58] {
        for u in [start - 0.07, start, start + arm] {
            stations.push(Station::new(p, u, sweep * u, sweep, shaft_width(u)));
        }
    }
    let crown = (p.span() * 0.31).clamp(11.0, 26.0);
    let tip = 2.6 / (p.diameter * 0.5 * p.sector());
    for (u, w) in [
        (0.72, shaft_width(0.72)),
        (0.79, shaft_width(0.79)),
        (
            0.89,
            (crown / ((HUB + 0.89 * p.span()) * p.sector())).min(0.61),
        ),
        (1.0, tip),
    ] {
        stations.push(Station::new(p, u, sweep * u, sweep, w));
    }
    let mut roots = Vec::new();
    for k in 0..p.count {
        let angle = k as f64 * p.sector();
        let grid = shaft(p, s, angle, &stations, cols)?;
        roots.push(grid[0].clone());
        for (level, id) in [2, 5, 8].into_iter().enumerate() {
            let base = [id, id + 1].map(|i| Crystal::on_edge(&stations[i]));
            for side in [-1.0, 1.0] {
                let col = if side < 0.0 { 0 } else { cols };
                let root = [grid[id][col], grid[id + 1][col]];
                Branch {
                    p,
                    angle,
                    sweep,
                    side,
                }
                .draw(s, root, base, level)?;
            }
        }
    }
    Ok(roots)
}
