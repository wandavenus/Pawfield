use std::ops::Range;

const CLEAR: i16 = 16_383;

#[derive(Clone, Debug, Default)]
pub struct Contour {
    pub wide: usize,
    pub tall: usize,
    pub solid: Vec<u8>,
    pub fold: Vec<u8>,
    pub away: Vec<f32>,
    pub inside: Vec<f32>,
    pub crease: Vec<f32>,
    margin: usize,
    stride: usize,
    sums: Vec<i16>,
    squares: [Vec<i16>; 2],
    rows: Vec<f32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Plain,
    Empty,
    Edge,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reach {
    pub cell: usize,
    pub far: usize,
    pub round: usize,
}

impl Reach {
    pub fn new(ink: usize, outer: usize) -> Reach {
        let detail = if ink < 12 { 4 } else { 8 };
        let cell = ((ink + detail / 2) / detail).max(1);
        Reach { cell, far: outer.div_ceil(cell) + 2, round: (ink * 3 / (cell * 8)).clamp(1, 3) }
    }
}

impl Contour {
    pub fn fit(&mut self, wide: usize, tall: usize, reach: Reach) {
        self.wide = wide;
        self.tall = tall;
        self.margin = reach.far + reach.round * 2 + 1;
        self.stride = wide + self.margin * 2;
        let area = self.stride * (tall + self.margin * 2);
        for buffer in [&mut self.solid, &mut self.fold] {
            buffer.clear();
            buffer.resize(area, 0);
        }
    }

    pub fn spot(&self, x: usize, y: usize) -> usize {
        (y + self.margin) * self.stride + self.margin + x
    }

    pub fn around(&self, row: usize) -> [usize; 2] {
        let below = self.spot(0, row) - 1;
        [below - self.stride, below]
    }

    pub fn trace(&mut self, reach: Reach, ringed: bool) {
        for _ in 0..2 {
            blur(&mut self.solid, &mut self.sums, self.stride, reach.round);
        }
        blur(&mut self.fold, &mut self.sums, self.stride, reach.round);
        if ringed {
            self.spread(reach.far);
            self.away.clear();
            let far = (reach.far * reach.far) as i16;
            self.away.extend(self.squares[1].iter().map(|s| f32::from((*s).min(far)).sqrt()));
            for _ in 0..2 {
                soften(&mut self.away, &mut self.rows, self.stride);
            }
        }
        for (into, from) in [(&mut self.crease, &self.fold), (&mut self.inside, &self.solid)] {
            into.clear();
            into.extend(from.iter().map(|f| f32::from(*f) / 255.0));
        }
    }

    pub fn sort(&self, row: usize, gone: f32, across: &[(usize, f32)], runs: &mut Vec<(Kind, Range<usize>)>) {
        let [above, below] = self.around(row);
        runs.clear();
        for (x, (column, _)) in across.iter().enumerate() {
            let corners = [above + column, above + column + 1, below + column, below + column + 1];
            let kind = if corners.iter().all(|i| self.solid[*i] > 250 && self.fold[*i] < 5) {
                Kind::Plain
            } else if gone < f32::MAX && corners.iter().all(|i| self.away[*i] > gone) {
                Kind::Empty
            } else {
                Kind::Edge
            };
            match runs.last_mut() {
                Some((last, run)) if *last == kind => run.end = x + 1,
                _ => runs.push((kind, x..x + 1)),
            }
        }
    }

    fn spread(&mut self, far: usize) {
        let [across, both] = &mut self.squares;
        across.clear();
        across.resize(self.solid.len(), CLEAR);
        both.clear();
        both.resize(self.solid.len(), CLEAR);
        let stride = self.stride;
        let seeds = &mut self.sums;
        seeds.clear();
        seeds.extend(self.solid.iter().map(|s| if *s > 140 { 0 } else { CLEAR }));
        let n = stride - far * 2;
        for (seed, out) in seeds.chunks_exact(stride).zip(across.chunks_exact_mut(stride)) {
            for k in 0..=far * 2 {
                let square = (k.abs_diff(far) * k.abs_diff(far)) as i16;
                lower(&mut out[far..far + n], &seed[k..k + n], square);
            }
        }
        for y in far..both.len() / stride - far {
            let out = &mut both[y * stride..(y + 1) * stride];
            for k in 0..=far * 2 {
                let from = (y + k - far) * stride;
                let square = (k.abs_diff(far) * k.abs_diff(far)) as i16;
                lower(out, &across[from..from + stride], square);
            }
        }
    }
}

fn lower(out: &mut [i16], from: &[i16], add: i16) {
    for (o, v) in out.iter_mut().zip(from) {
        *o = (*o).min(*v + add);
    }
}

fn blur(of: &mut [u8], sums: &mut Vec<i16>, stride: usize, round: usize) {
    let taps = round * 2 + 1;
    let share = (65_536 / (taps * taps)) as u32;
    sums.clear();
    sums.resize(of.len(), 0);
    let n = of.len() - round * 2;
    for k in 0..taps {
        for (s, v) in sums[round..round + n].iter_mut().zip(&of[k..k + n]) {
            *s += i16::from(*v);
        }
    }
    let rows = of.len() / stride;
    for y in round..rows - round {
        let out = &mut of[y * stride..(y + 1) * stride];
        let mut total = [0i16; 64];
        for (i, chunk) in out.chunks_mut(64).enumerate() {
            let m = chunk.len();
            total[..m].fill(0);
            for k in 0..taps {
                let from = (y + k - round) * stride + i * 64;
                for (t, s) in total[..m].iter_mut().zip(&sums[from..from + m]) {
                    *t += *s;
                }
            }
            for (o, t) in chunk.iter_mut().zip(&total) {
                *o = ((*t as u32 * share + 32_768) >> 16).min(255) as u8;
            }
        }
    }
}

fn soften(of: &mut [f32], rows: &mut Vec<f32>, stride: usize) {
    rows.clear();
    rows.extend_from_slice(of);
    let n = of.len() - 2;
    for (i, o) in rows[1..=n].iter_mut().enumerate() {
        *o = of[i] * 0.25 + of[i + 1] * 0.5 + of[i + 2] * 0.25;
    }
    let n = of.len() - stride * 2;
    for (((o, a), b), c) in
        of[stride..stride + n].iter_mut().zip(&rows[..n]).zip(&rows[stride..]).zip(&rows[stride * 2..])
    {
        *o = a * 0.25 + b * 0.5 + c * 0.25;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn traced(inside: impl Fn(f32, f32) -> bool) -> (Contour, Reach) {
        let reach = Reach::new(28, 48);
        let mut c = Contour::default();
        c.fit(80, 80, reach);
        for y in 0..80 {
            for x in 0..80 {
                let i = c.spot(x, y);
                c.solid[i] = if inside(x as f32 - 40.0, y as f32 - 40.0) { 255 } else { 0 };
            }
        }
        c.trace(reach, true);
        (c, reach)
    }

    #[test]
    fn outlines_keep_the_same_width_in_every_direction() {
        let (c, _) = traced(|x, y| x * x + y * y < 400.0);
        for step in 0..32 {
            let (s, k) = (step as f32 * std::f32::consts::TAU / 32.0).sin_cos();
            let at =
                |r: f32| c.away[c.spot((40.0 + k * r).round() as usize, (40.0 + s * r).round() as usize)];
            assert!(at(17.0) < 0.6, "{}", at(17.0));
            assert!((at(27.0) - 7.0).abs() < 1.3, "{}", at(27.0));
        }
    }

    #[test]
    fn sharp_corners_come_out_round() {
        let (c, _) = traced(|x, y| x.abs() < 15.0 && y.abs() < 15.0);
        let side = c.away[c.spot(40 + 20, 40)];
        let corner = c.away[c.spot(40 + 20, 40 + 20)];
        assert!(corner > side * 1.5, "side {side}, corner {corner}");
    }
}
