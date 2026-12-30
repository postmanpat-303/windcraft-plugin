//! A point-up hexagonal tiling, mapped onto each vane in (theta, log r).
//! Increasing the cell height with radius keeps the hexagons proportional.
//! Neighbours share all outside edges. A ring of six quads defines each
//! aperture, with solid half cells and a reinforced border at free edges.
use super::{Pair, Rotor, Sheet, Station, HUB, ROOT_FRACTION};

const WIDTH: f64 = 0.84;
const START: f64 = HUB + 5.0;

struct Grid<'a> {
    p: &'a Rotor,
    columns: usize,
    rows: usize,
    scale: f64,
    sweep: f64,
}

impl<'a> Grid<'a> {
    fn new(p: &'a Rotor) -> Self {
        let columns = (23.0 / p.count as f64).round() as usize;
        let log_span = (p.diameter * 0.5 / START).ln();
        let ideal = log_span * columns as f64 / (0.866 * p.sector() * WIDTH) - 1.0 / 3.0;
        let rows = (2 * (ideal * 0.5).floor() as usize + 1).clamp(3, 9);
        let scale = log_span / (3 * rows + 1) as f64;
        let sweep = (0.2 * p.sweep).to_radians();
        Self {
            p,
            columns,
            rows,
            scale,
            sweep,
        }
    }

    fn vertex(&self, s: &mut Sheet, angle: f64, x: f64, y: f64) -> Pair {
        let u = (START * (y * self.scale).exp() - HUB) / self.p.span();
        let v = x / self.columns as f64 - 1.0;
        let q = Station::new(self.p, u, self.sweep * u, self.sweep, WIDTH);
        q.vertex(s, angle, v)
    }

    fn aperture(&self, x: usize, y: usize) -> f64 {
        let r = START * (self.scale * y as f64).exp();
        let stretch = (r * self.sweep / self.p.span()).hypot(1.0);
        let dx = r * self.p.sector() * WIDTH / self.columns as f64;
        let dy = 4.0 * r * self.scale;
        let width = dx.min(0.866 * dy) / stretch;
        // A cell touching the perimeter must supply its entire web itself.
        let outer = x == 1 || x + 1 == 2 * self.columns || y == 2 || y == 3 * self.rows - 1;
        let margin = if outer { 2.1 } else { 1.30 };
        if width < 2.0 * margin + 1.8 {
            return 0.0;
        }
        (1.0 - 2.0 * margin / width).min(0.82)
    }

    fn draw(&self, s: &mut Sheet, angle: f64) -> Result<Vec<Pair>, String> {
        let n = 2 * self.columns;
        let mut points = vec![vec![None; n + 1]; 3 * self.rows + 2];
        for j in 0..self.rows {
            let y = 2 + 3 * j;
            for x in ((j + 1) % 2..=n).step_by(2) {
                let mut outer = Vec::with_capacity(6);
                let mut inner = Vec::with_capacity(6);
                let f = self.aperture(x, y);
                for (dx, dy) in [(0, -2), (-1, -1), (-1, 1), (0, 2), (1, 1), (1, -1)] {
                    let Some(ix) = x.checked_add_signed(dx).filter(|&i| i <= n) else {
                        continue;
                    };
                    let iy = (y as isize + dy) as usize;
                    let point = points[iy][ix]
                        .get_or_insert_with(|| self.vertex(s, angle, ix as f64, iy as f64));
                    outer.push(*point);
                    if x != 0 && x != n && f > 0.0 {
                        inner.push(self.vertex(
                            s,
                            angle,
                            x as f64 + dx as f64 * f,
                            y as f64 + dy as f64 * f,
                        ));
                    }
                }
                if outer.len() == 4 {
                    s.quad(outer[0], outer[1], outer[2], outer[3])?;
                } else if inner.is_empty() {
                    let c = self.vertex(s, angle, x as f64, y as f64);
                    for i in 0..6 {
                        s.triangle(c, outer[i], outer[(i + 1) % 6])?;
                    }
                } else {
                    for i in 0..6 {
                        let j = (i + 1) % 6;
                        s.quad(outer[i], outer[j], inner[j], inner[i])?;
                    }
                }
            }
        }

        let start = Station::new(self.p, 0.0, 0.0, 0.0, ROOT_FRACTION);
        let root: Vec<_> = (0..=n)
            .map(|i| start.vertex(s, angle, i as f64 / self.columns as f64 - 1.0))
            .collect();
        let first = |i: usize| points[1 - i % 2][i].ok_or("Missing honeycomb vertex");
        for i in 0..n {
            s.quad(root[i], first(i)?, first(i + 1)?, root[i + 1])?;
        }
        Ok(root)
    }
}

pub(super) fn draw(p: &Rotor, s: &mut Sheet) -> Result<Vec<Vec<Pair>>, String> {
    let grid = Grid::new(p);
    (0..p.count)
        .map(|k| grid.draw(s, k as f64 * p.sector()))
        .collect()
}
