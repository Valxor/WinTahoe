//! The backdrop at several softnesses: a chain of pictures, each half the size of the one before, read with a smooth
//! filter. The same chain and filters as rust-glass's (gpu/blur.wgsl, `sample_bg` in glass.wgsl).

/// Red, green, blue and one unused lane (four lanes add up in one instruction).
pub(super) type Rgb = [f32; 4];

const LEVELS: usize = 5; // besides the picture itself

struct Level {
    w: i32,
    h: i32,
    px: Vec<Rgb>,
}

pub(super) struct Chain<'a> {
    w: i32,
    h: i32,
    base: &'a [u8],
    levels: Vec<Level>,
}

fn add(sum: &mut Rgb, c: Rgb, k: f32) {
    for (s, c) in sum.iter_mut().zip(c) {
        *s += c * k;
    }
}

/// `add` with a share for each colour.
pub(super) fn add_each(sum: &mut Rgb, c: Rgb, share: Rgb) {
    *sum = std::array::from_fn(|i| sum[i] + c[i] * share[i]);
}

pub(super) fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// The whole number below `v` and the rest, for a `v` over -1 (`floor` is a call into the C library on a plain x86-64).
fn split(v: f32) -> (i32, f32) {
    let i = (v + 1.0) as i32 - 1;
    (i, v - i as f32)
}

/// The next picture of the chain: every pixel of it is the weighted mean of 4 x 4 of `row(y)`, whose two middle ones
/// count six times. Each row is added up sideways once and used by two rows of the result.
fn halved(w: i32, h: i32, hands: usize, row: impl Fn(i32, i32) -> Rgb + Sync) -> Level {
    let (w, h) = (w / 2, h / 2);
    let sideways = |y: i32| -> Vec<(Rgb, Rgb)> {
        (0..w)
            .map(|x| {
                let (a, b, c, d) = (row(2 * x - 1, y), row(2 * x, y), row(2 * x + 1, y), row(2 * x + 2, y));
                let middle: Rgb = std::array::from_fn(|i| b[i] + c[i]);
                (std::array::from_fn(|i| (a[i] + middle[i] + d[i]) * 0.25), middle)
            })
            .collect()
    };
    let mut px = vec![[0.0; 4]; (w * h) as usize];
    // several rows at a time: the next one needs two of the last one's four sums again
    const ROWS: usize = 8;
    super::rows(&mut px, w as usize * ROWS, hands, |part, block| {
        let y = (part * ROWS) as i32;
        let (mut r0, mut r1) = (sideways(2 * y - 1), sideways(2 * y));
        for (y, out) in (y..).zip(block.chunks_mut(w as usize)) {
            let (r2, r3) = (sideways(2 * y + 1), sideways(2 * y + 2));
            for (x, o) in out.iter_mut().enumerate() {
                *o = std::array::from_fn(|i| (r0[x].0[i] + r1[x].0[i] + r2[x].0[i] + r3[x].0[i] + r1[x].1[i] + r2[x].1[i]) / 8.0);
            }
            (r0, r1) = (r2, r3);
        }
    });
    Level { w, h, px }
}

impl<'a> Chain<'a> {
    /// `base`: RGBA rows of a `w` x `h` picture. `softest`: the widest blur that will be read, px.
    pub(super) fn new(base: &'a [u8], w: usize, h: usize, softest: f32, hands: usize) -> Self {
        let mut c = Chain { w: w as i32, h: h as i32, base, levels: Vec::new() };
        let deepest = (level_of(softest).ceil() as usize).min(LEVELS);
        // a size that halves evenly all the way down; what is past the picture's edge repeats the edge
        let (mut lw, mut lh) = (w.next_multiple_of(1 << LEVELS) as i32, h.next_multiple_of(1 << LEVELS) as i32);
        for l in 0..deepest {
            let next = halved(lw, lh, if l < 2 { hands } else { 1 }, |x, y| c.texel(l, x, y));
            c.levels.push(next);
            (lw, lh) = (lw / 2, lh / 2);
        }
        c
    }

    /// Level 0 is the picture itself.
    fn texel(&self, level: usize, x: i32, y: i32) -> Rgb {
        if level == 0 {
            let i = (y.clamp(0, self.h - 1) * self.w + x.clamp(0, self.w - 1)) as usize * 4;
            let p = &self.base[i..i + 4];
            return [p[0], p[1], p[2], 0].map(|v| v as f32 * (1.0 / 255.0));
        }
        let l = &self.levels[level - 1];
        l.px[(y.clamp(0, l.h - 1) * l.w + x.clamp(0, l.w - 1)) as usize]
    }

    fn linear(&self, level: usize, x: f32, y: f32) -> Rgb {
        let ((i, u), (j, v)) = (split(x - 0.5), split(y - 0.5));
        let row = |j: i32| mix(self.texel(level, i, j), self.texel(level, i + 1, j), u);
        mix(row(j), row(j + 1), v)
    }

    /// A cubic B-spline over 4 x 4 pixels: no squares show in a picture blown up 32 times.
    fn cubic(&self, level: usize, x: f32, y: f32) -> Rgb {
        let scale = 1.0 / (1 << level) as f32;
        let ((i, u), (j, v)) = (split(x * scale - 0.5), split(y * scale - 0.5));
        let (wx, wy) = (weights(u), weights(v));
        let mut sum = [0.0; 4];
        // away from the picture's edges the pixels are read straight from their rows
        let whole = level.checked_sub(1).map(|l| &self.levels[l]).filter(|l| i >= 1 && i + 2 < l.w && j >= 1 && j + 2 < l.h);
        for (n, wy) in (-1..).zip(wy) {
            let mut row = [0.0; 4];
            if let Some(l) = whole {
                let at = ((j + n) * l.w + i - 1) as usize;
                for (p, wx) in l.px[at..at + 4].iter().zip(wx) {
                    add(&mut row, *p, wx);
                }
            } else {
                for (m, wx) in (-1..).zip(wx) {
                    add(&mut row, self.texel(level, i + m, j + n), wx);
                }
            }
            add(&mut sum, row, wy);
        }
        sum
    }

    /// `cubic` at `out.len()` places of one row, from `x` on and `step` px apart: the four rows are put together once.
    fn cubic_row(&self, level: usize, x: f32, step: f32, y: f32, share: Rgb, out: &mut [Rgb]) {
        let scale = 1.0 / (1 << level) as f32;
        let (j, v) = split(y * scale - 0.5);
        let wy = weights(v);
        let (first, _) = split(x * scale - 0.5);
        let (last, _) = split((x + step * out.len() as f32) * scale - 0.5);
        let line: Vec<Rgb> = (first - 1..=last + 2)
            .map(|i| {
                let mut sum = [0.0; 4];
                for (n, wy) in (-1..).zip(wy) {
                    add(&mut sum, self.texel(level, i, j + n), wy);
                }
                sum
            })
            .collect();
        for (n, o) in out.iter_mut().enumerate() {
            let (i, u) = split((x + step * n as f32) * scale - 0.5);
            let at = (i - first) as usize;
            let mut sum = [0.0; 4];
            for (p, wx) in line[at..at + 4].iter().zip(weights(u)) {
                add(&mut sum, *p, wx);
            }
            add_each(o, sum, share);
        }
    }

    /// `at` for a whole row (see `cubic_row`), all of it inside the picture; `share` of it is added to `out`.
    pub(super) fn row(&self, x: f32, step: f32, y: f32, r: f32, share: Rgb, out: &mut [Rgb]) {
        let (_, y) = self.inside(x, y);
        let lod = if r < 0.35 { 0.0 } else { level_of(r).min(self.levels.len() as f32) };
        let l = lod as usize;
        let part = if lod - (l as f32) < 0.02 { 0.0 } else { lod - l as f32 };
        let first = share.map(|s| s * (1.0 - part));
        if l > 0 {
            self.cubic_row(l, x, step, y, first, out);
        } else {
            for (n, o) in out.iter_mut().enumerate() {
                add_each(o, self.linear(0, x + step * n as f32, y), first);
            }
        }
        if part > 0.0 {
            self.cubic_row((l + 1).min(self.levels.len()), x, step, y, share.map(|s| s * part), out);
        }
    }

    fn inside(&self, x: f32, y: f32) -> (f32, f32) {
        (x.clamp(0.5, self.w as f32 - 0.5), y.clamp(0.5, self.h as f32 - 0.5))
    }

    /// The picture at (x, y), blurred with a radius of about `r` px.
    pub(super) fn at(&self, x: f32, y: f32, r: f32) -> Rgb {
        let (x, y) = self.inside(x, y);
        if r < 0.35 {
            return self.linear(0, x, y);
        }
        let lod = level_of(r).min(self.levels.len() as f32);
        let l = lod as usize;
        let part = lod - l as f32;
        if part < 0.02 {
            return self.cubic(l, x, y);
        }
        let first = if l == 0 { self.linear(0, x, y) } else { self.cubic(l, x, y) };
        mix(first, self.cubic((l + 1).min(self.levels.len()), x, y), part)
    }

    /// The same for a very soft look: one level is enough.
    pub(super) fn wide(&self, x: f32, y: f32, r: f32) -> Rgb {
        let (x, y) = self.inside(x, y);
        self.cubic((level_of(r).round() as usize).min(self.levels.len()), x, y)
    }
}

fn level_of(r: f32) -> f32 {
    (1.0 + r * 0.75).log2().clamp(0.0, LEVELS as f32)
}

fn weights(f: f32) -> [f32; 4] {
    let g = 1.0 - f;
    let (a, b, d) = (g * g * g / 6.0, (4.0 - 6.0 * f * f + 3.0 * f * f * f) / 6.0, f * f * f / 6.0);
    [a, b, 1.0 - a - b - d, d]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_colour_stays_that_colour_at_every_softness() {
        let px = [200u8, 100, 50, 255].repeat(70 * 40);
        let c = Chain::new(&px, 70, 40, 60.0, 1);
        assert_eq!(c.levels.len(), LEVELS);
        for r in [0.0, 1.0, 4.0, 11.0, 60.0] {
            for (x, y) in [(0.0, 0.0), (35.0, 20.0), (70.0, 40.0), (-9.0, 99.0)] {
                for got in [c.at(x, y, r), c.wide(x, y, r)] {
                    assert!((got[0] * 255.0 - 200.0).abs() < 0.1 && (got[1] * 255.0 - 100.0).abs() < 0.1 && (got[2] * 255.0 - 50.0).abs() < 0.1, "{r} {got:?}");
                }
            }
        }
    }

    #[test]
    fn a_wider_blur_softens_an_edge_more() {
        let px: Vec<u8> = (0..64 * 64).flat_map(|i| [if i % 64 < 32 { 0 } else { 255 }; 4]).collect();
        let c = Chain::new(&px, 64, 64, 20.0, 1);
        let step = |r: f32| c.at(36.0, 32.0, r)[0] - c.at(28.0, 32.0, r)[0];
        assert!(step(0.0) > 0.99 && step(2.0) > step(6.0) && step(6.0) > step(18.0) && step(18.0) > 0.0);
    }

    #[test]
    fn a_whole_row_is_the_same_as_its_places_one_by_one() {
        let px: Vec<u8> = (0..160 * 90u32).flat_map(|i| (i.wrapping_mul(2_654_435_761) >> 8).to_le_bytes()).collect();
        let c = Chain::new(&px, 160, 90, 40.0, 3);
        for r in [0.0, 0.8, 3.0, 5.2, 11.0, 30.0] {
            let mut row = [[0.0; 4]; 70];
            c.row(10.5, 2.0, 44.5, r, [1.0; 4], &mut row);
            for (i, got) in row.iter().enumerate() {
                let one = c.at(10.5 + 2.0 * i as f32, 44.5, r);
                assert!((0..3).all(|k| (got[k] - one[k]).abs() < 0.004), "{r} {i} {got:?} {one:?}");
            }
        }
    }

    #[test]
    fn the_filter_keeps_the_brightness() {
        for f in [0.0, 0.3, 0.5, 0.99] {
            assert!((weights(f).iter().sum::<f32>() - 1.0).abs() < 1e-6);
        }
    }
}
