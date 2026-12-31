//! Liquid Glass worked out by the processor: rust-glass's own glass (gpu/glass.wgsl, material.rs, `Painter::glass`) for
//! the one shape a surface has, without a shadow, which the window would cut off anyway. The bar, Winder's menus and the
//! search card are made of it.
//!
//! The graphics card did this before. It was no faster for a picture as small as a menu, took seconds to be ready, and
//! its driver alone kept 130 MB of memory for as long as the bar ran.
mod blur;
pub mod corner;
pub mod screen;

use blur::{Chain, Rgb, mix as blend};
use crate::style::{Curve, coverage};

/// The glass of a surface; lengths in pixels of the frame.
#[derive(Clone, Copy, Debug)]
pub struct Glass {
    /// x, y, width, height, corner radius.
    shape: [f32; 5],
    ppp: f32,
    dark: f32, // 1: dark glass
    inner: (f32, f32), // how far the curved edge bends the backdrop inwards, and how wide it is
    outer: (f32, f32), // a thin opposite ring
    dispersion: f32,
    blur: f32,
    face: (f32, f32), // the backdrop's brightness is mapped to this range
    saturation: f32,
    rim: f32,
    rim_width: f32,
    glow: f32,
    shade: f32,
}

/// One look at the backdrop: this far along the way out, this soft, and how much of each colour it gives.
#[derive(Clone, Copy)]
struct Look {
    along: f32,
    blur: f32,
    share: Rgb,
}

const STEPS: usize = 8; // looks at most
const RIM_BASE: f32 = 0.34;
const DARK_EDGE: f32 = 0.22;
const PRESET_TINT: f32 = 0.35;

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Along a straight edge the light falls on it fully or not at all.
fn power(x: f32, n: f32) -> f32 {
    if x <= 0.0 || x >= 1.0 { x.clamp(0.0, 1.0) } else { x.powf(n) }
}

fn gauss(x: f32) -> f32 {
    (-x * x).exp()
}

/// A quarter circle's profile: 1 at the rim, falling steeply to 0 where the curved part ends.
fn bevel(t: f32) -> f32 {
    let u = 1.0 - t.clamp(0.0, 1.0);
    1.0 - (1.0 - u * u).max(0.0).sqrt()
}

fn luma(c: Rgb) -> f32 {
    c[0] * 0.299 + c[1] * 0.587 + c[2] * 0.114
}

fn vibrance(c: Rgb, s: f32) -> Rgb {
    let l = luma(c);
    c.map(|v| mix(l, v, s).max(0.0))
}

impl Glass {
    /// rust-glass's materials as its author tuned them: the bar is its regular glass, moving towards the clear one as
    /// `clarity` rises; a panel is the thick one. `tint`: from clear over the preset (0.35) to milky.
    pub fn new(bar: bool, light: bool, tint: f32, clarity: f32, shape: [f32; 5], ppp: f32) -> Self {
        let k = clarity.clamp(0.0, 1.0);
        let t = k * 0.85;
        let dark = if light { 0.0 } else { 1.0 };
        // refraction, depth, outer refraction, outer depth, dispersion, blur, light range, dark range, saturation, rim, glow, shade
        let (refraction, depth, outer, outer_depth, dispersion, blur, on_light, on_dark, saturation, rim, glow, shade) = if bar {
            (
                mix(17.0, 24.0, t), mix(13.0, 18.0, t), mix(3.0, 4.0, t), 4.0, mix(0.10, 0.20, t), mix(4.2 * 1.25, 0.5, t),
                (mix(0.62, 0.10, t), 1.0), (mix(0.06, 0.04, t), mix(0.52, 0.92, t * 0.6)), mix(1.45, 1.25, t), mix(0.75, 0.85, t),
                mix(0.16, 0.12, t), mix(0.05, 0.07, t),
            )
        } else {
            (34.0, 26.0, 4.0, 5.0, 0.10, 11.0 * (1.35 - 0.7 * k), (0.68, 1.0), (0.09, 0.44), 1.6, 0.75, 0.10, 0.05)
        };
        // a line thinner than this breaks into beads around a corner on a screen at 100 %
        let (rim_width, rim) = if 0.8 * ppp < 1.35 { (1.35 / ppp, rim * 0.88) } else { (0.8, rim) };
        // the curved part cannot be wider than the shape, and the bend shrinks with it
        let small = (shape[2].min(shape[3]).max(0.5) * 0.5 / ppp * 0.98 / depth).min(1.0);
        let tint = tint.clamp(0.0, 1.0);
        let frost = ((tint - PRESET_TINT) / (1.0 - PRESET_TINT)).max(0.0);
        let clear = ((PRESET_TINT - tint) / PRESET_TINT).max(0.0);
        let solid = frost * 0.72;
        let lo = mix(on_light.0, on_dark.0, dark) * (1.0 - 0.05 * clear);
        let hi = mix(mix(on_light.1, on_dark.1, dark), 1.0, 0.25 * clear);
        Glass {
            shape,
            ppp,
            dark,
            inner: (refraction * small.max(0.35) * ppp, depth * small * ppp),
            outer: (outer * small * ppp, outer_depth * small * ppp),
            dispersion,
            blur: blur * (1.0 + frost * 1.5) * (1.0 - 0.62 * clear) * ppp,
            face: (mix(lo, mix(0.97, 0.13, dark), solid), mix(hi, mix(1.0, 0.18, dark), solid)),
            saturation,
            rim: (rim * mix(1.0, 0.72, dark)).min(1.0),
            rim_width: (rim_width * ppp.max(1.0)).max(0.9),
            glow: glow * mix(1.0, 0.6, dark),
            shade,
        }
    }

    fn half(&self) -> f32 {
        self.shape[2].min(self.shape[3]) * 0.5
    }

    /// How far a ray that enters `depth` px inside the outline is moved outwards.
    fn lens(&self, depth: f32) -> f32 {
        self.outer.0 * bevel(depth / self.outer.1.max(0.5)) - self.inner.0 * bevel(depth / self.inner.1.max(0.5))
    }

    /// From here on inwards the glass is flat: the backdrop is only blurred.
    fn flat_from(&self) -> f32 {
        self.inner.1.max(self.outer.1).max(1.0) + 0.5
    }

    /// From here on inwards neither the light nor the rim shows (less than half a step of brightness).
    fn calm_from(&self) -> f32 {
        (34.0 * self.ppp).max(self.rim_width * 3.2 * 6.0).max(self.inner.1)
    }

    /// Where the curved edge shows the backdrop from, `depth` px inside the outline; `far`: how much the place faces away
    /// from the light. Rays of a colour are bent more or less than the others: a look for each, or for several shades.
    fn looks(&self, depth: f32, far: f32) -> ([Look; STEPS], usize) {
        let mut all = [Look { along: 0.0, blur: 0.0, share: [1.0; 4] }; STEPS];
        let shift = self.lens(depth);
        let dispersion = self.dispersion * mix(1.0, -0.55, smoothstep(0.0, 0.5, far));
        // how many pixels of the backdrop one pixel covers: many at the rim, where it is looked at several times
        let foot = (1.0 - self.lens(depth + 0.5) + self.lens((depth - 0.5).max(0.0))).abs();
        let blur = self.blur * mix(0.45, 1.0, smoothstep(0.0, self.inner.1.max(1.0), depth));
        let spread = (shift * dispersion).abs();
        if blur < 3.0 && (spread > 0.35 || foot > 1.3) {
            let blur = (if blur < 1.2 { 0.0 } else { blur }).max((foot * 0.09).min(2.0));
            let mut sum = [0.0; 3];
            for (i, l) in all.iter_mut().enumerate() {
                let t = (i as f32 + 0.5) / STEPS as f32;
                let sub = (((i * 5 + 2) % STEPS) as f32 + 0.5) / STEPS as f32 - 0.5;
                let share = [0.0, 0.5, 1.0].map(|middle| (1.0 - (t - middle).abs() * 1.9f32).max(0.0));
                sum = std::array::from_fn(|c| sum[c] + share[c]);
                *l = Look { along: self.lens((depth + sub).max(0.0)) * (1.0 + dispersion * (1.0 - 2.0 * t)) - sub, blur, share: [share[0], share[1], share[2], 0.0] };
            }
            for l in &mut all {
                (0..3).for_each(|c| l.share[c] /= sum[c]);
            }
            return (all, STEPS);
        }
        let blur = blur.max(((foot - 1.0) * 0.4).min(6.0));
        if spread <= 0.35 {
            all[0] = Look { along: shift, blur, share: [1.0; 4] };
            return (all, 1);
        }
        for (c, along) in [shift * (1.0 + dispersion), shift, shift * (1.0 - dispersion)].into_iter().enumerate() {
            let mut share = [0.0; 4];
            share[c] = 1.0;
            all[c] = Look { along, blur, share };
        }
        (all, 3)
    }

    /// The backdrop as it is seen through the curved edge at `p`; `n`: the way out.
    fn bent(&self, bg: &Chain, p: (f32, f32), n: (f32, f32), depth: f32) -> Rgb {
        let (all, many) = self.looks(depth, n.1.max(0.0));
        let mut sum = [0.0; 4];
        for l in &all[..many] {
            blur::add_each(&mut sum, bg.at(p.0 + n.0 * l.along, p.1 + n.1 * l.along, l.blur), l.share);
        }
        sum
    }

    /// The same for a run of pixels along the top (`up` -1) or the bottom edge (1), from `p` on.
    fn bent_run(&self, bg: &Chain, p: (f32, f32), up: f32, depth: f32, out: &mut [Rgb]) {
        let (all, many) = self.looks(depth, up.max(0.0));
        out.fill([0.0; 4]);
        for l in &all[..many] {
            bg.row(p.0, 1.0, p.1 + up * l.along, l.blur, l.share, out);
        }
    }

    /// Everything that is laid on the backdrop's colour `c`: the face, the light, the dark line and the rim.
    fn lit(&self, bg: &Chain, mut c: Rgb, p: (f32, f32), n: (f32, f32), sd: f32) -> Rgb {
        const WHITE: Rgb = [1.0; 4];
        let depth = sd.max(0.0);
        let (near, far) = ((-n.1).max(0.0), n.1.max(0.0)); // the light stands above
        let (lo, hi) = self.face;
        c = vibrance(c, self.saturation).map(|v| lo + v * (hi - lo));
        if depth > self.calm_from() {
            return c;
        }
        let body = (self.half() * 0.95).min(34.0 * self.ppp).max(1.0);
        let e = 1.0 - smoothstep(0.0, body, depth);
        c = c.map(|v| v * (1.0 - self.shade * e * e * near));
        c = blend(c, WHITE, self.glow * e * e * far);
        // a dark line just inside the outline, in the colour of the whole body
        let edge = gauss((sd - 0.18 * self.ppp).max(0.0) / (0.40 * self.ppp).max(0.7));
        if edge > 0.01 {
            let half = self.half();
            let middle = (self.shape[0] + self.shape[2] * 0.5, self.shape[1] + self.shape[3] * 0.5);
            let q = (mix(p.0 - n.0 * half, middle.0, 0.8), mix(p.1 - n.1 * half, middle.1, 0.8));
            let line = vibrance(bg.wide(q.0, q.1, (half * 0.85).max(6.0 * self.ppp)), 10.0).map(|v| v * 0.5);
            c = blend(c, line, DARK_EDGE * edge * (1.0 - 0.92 * smoothstep(0.1, 0.8, far)));
        }
        // the end of the glass: a soft shade where light glass curves away
        let band = 1.0 - smoothstep(0.0, (self.inner.1 * 0.55).min(self.half() * 0.5).max(2.0 * self.ppp), depth);
        c = blend(c, [self.dark; 4], band * band * mix(0.05, 0.0, self.dark));
        // the rim: a fine line that fades into the body
        let rw = self.rim_width;
        let profile = 0.55 * gauss((sd - rw * 0.55) / (rw * 0.68)) + 0.45 * (-depth / (rw * 3.2)).exp() * (1.0 - 0.5 * self.dark);
        let halo = (-depth / (2.0 * self.ppp).max(0.8)).exp() * (self.glow * 2.4).min(0.6) * smoothstep(0.0, 0.5, far);
        let dir = (1.0 - 0.9 * DARK_EDGE) * power(near, 1.6) + power(far, 1.2);
        let key = RIM_BASE + (1.0 - RIM_BASE) * dir.min(1.0);
        let shine = blend(WHITE, vibrance(c, 1.4).map(|v| (v * 1.5 + 0.15).min(1.0)), 0.25);
        blend(c, shine, (self.rim * (key * profile + dir * halo)).clamp(0.0, 1.0))
    }
}

/// The way out of the shape at (x, y) from its top left corner.
fn normal(curve: &Curve, (w, h): (f32, f32), (x, y): (f32, f32)) -> (f32, f32) {
    let (dx, dy) = (x - w * 0.5, y - h * 0.5);
    let (sx, sy) = (if dx >= 0.0 { 1.0 } else { -1.0 }, if dy >= 0.0 { 1.0 } else { -1.0 });
    let (r, n) = curve.parts();
    let (qx, qy) = (dx.abs() - (w * 0.5 - r), dy.abs() - (h * 0.5 - r));
    if qx > 0.0 && qy > 0.0 {
        let (gx, gy) = ((qx / r).powf(n - 1.0), (qy / r).powf(n - 1.0));
        let l = gx.hypot(gy).max(1e-5);
        return (sx * gx / l, sy * gy / l);
    }
    if qx > qy { (sx, 0.0) } else { (0.0, sy) }
}

/// The flat middle of a soft glass, read at every second pixel: a blur has nothing finer in it.
struct Middle {
    left: usize,
    top: usize,
    w: usize,
    px: Vec<Rgb>,
}

impl Middle {
    fn at(&self, x: usize, y: usize) -> Rgb {
        // the samples stand on whole pixels, two apart
        let (dx, dy) = (x - self.left, y - self.top);
        let row = |j: usize| {
            let i = j * self.w + dx / 2;
            if dx % 2 == 0 { self.px[i] } else { blend(self.px[i], self.px[i + 1], 0.5) }
        };
        if dy % 2 == 0 { row(dy / 2) } else { blend(row(dy / 2), row(dy / 2 + 1), 0.5) }
    }
}

/// How many threads share a picture of `px` pixels: a small one is done before a second thread has started.
fn hands(px: usize) -> usize {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    (px / 30_000 + 1).min(cores.div_ceil(2)).min(6)
}

/// Does the rows of `out` (`row` items each) on several threads; `f` gets a row's number and the row. They are handed out
/// a few at a time: those along the edges take far longer than those in the middle.
fn rows<T: Send>(out: &mut [T], row: usize, hands: usize, f: impl Fn(usize, &mut [T]) + Sync) {
    const FEW: usize = 6;
    if hands < 2 {
        return out.chunks_mut(row).enumerate().for_each(|(i, r)| f(i, r));
    }
    let left = std::sync::Mutex::new(out.chunks_mut(row * FEW).enumerate());
    let next = || left.lock().unwrap_or_else(|e| e.into_inner()).next();
    let work = || {
        while let Some((part, some)) = next() {
            some.chunks_mut(row).enumerate().for_each(|(i, r)| f(part * FEW + i, r));
        }
    };
    std::thread::scope(|s| {
        (1..hands).for_each(|_| _ = s.spawn(work));
        work();
    });
}

/// `bg`: RGBA rows, `w` x `h`. Returns the same picture with the glass over it.
pub fn render(bg: &[u8], w: usize, h: usize, g: &Glass) -> Vec<u8> {
    let mut out = bg.to_vec();
    let [x0, y0, sw, sh, radius] = g.shape.map(f32::round);
    if w == 0 || h == 0 || bg.len() != w * h * 4 || sw < 1.0 || sh < 1.0 {
        return out;
    }
    let hands = hands(w * h);
    let chain = Chain::new(bg, w, h, g.blur.max(6.0).max(g.half() * 0.85).max(6.0 * g.ppp), hands);
    let curve = Curve::new(sw, sh, radius);
    let flat = g.flat_from();
    let (left, top) = (x0.max(0.0) as usize, y0.max(0.0) as usize);
    let middle = (g.blur >= 3.0).then(|| {
        let (mw, mh) = (sw as usize / 2 + 2, sh as usize / 2 + 2);
        let mut px = vec![[0.0; 4]; mw * mh];
        rows(&mut px, mw, hands, |j, row| {
            let y = (top + 2 * j) as f32 + 0.5;
            let inside = y - y0 >= flat - 2.0 && y0 + sh - y >= flat - 2.0;
            if inside {
                chain.row(left as f32 + 0.5, 2.0, y, g.blur, [1.0; 4], row);
            }
        });
        Middle { left, top, w: mw, px }
    });
    rows(&mut out, w * 4, hands, |y, row| {
        let py = y as f32 + 0.5;
        if py < y0 - 1.0 || py > y0 + sh + 1.0 {
            return;
        }
        // along the top and the bottom edge every pixel looks as far as its neighbour: they are read together
        let near = (py - y0).min(y0 + sh - py);
        let inset = curve.parts().0.max(near + 1.0).ceil() as usize;
        let run = (left + inset)..(left + sw as usize).saturating_sub(inset);
        let up = if py - y0 < sh * 0.5 { -1.0 } else { 1.0 };
        let mut bent = Vec::new();
        if near < flat && !run.is_empty() && run.end < w {
            bent.resize(run.len(), [0.0; 4]);
            g.bent_run(&chain, (run.start as f32 + 0.5, py), up, near.max(0.0), &mut bent);
        }
        for (x, o) in row.chunks_exact_mut(4).enumerate() {
            let p = (x as f32 + 0.5, py);
            let from = (p.0 - x0, p.1 - y0);
            let d = curve.distance(from.0, from.1);
            let cov = coverage(d);
            if cov <= 0.0 {
                continue;
            }
            let n = normal(&curve, (sw, sh), from);
            let depth = (-d).max(0.0);
            let c = match &middle {
                Some(m) if depth >= flat => m.at(x, y),
                _ if !bent.is_empty() && run.contains(&x) => bent[x - run.start],
                _ => g.bent(&chain, p, n, depth),
            };
            let c = g.lit(&chain, c, p, n, -d);
            // a dither finer than one step of brightness: a wide soft blur shows no bands
            let rest = |v: f32| v - v as i32 as f32;
            let noise = rest(52.982_918 * rest(p.0 * 0.067_110_56 + p.1 * 0.005_837_15)); // half of it is the rounding
            for (o, c) in o.iter_mut().zip(&c[..3]) {
                *o = (*o as f32 + (c.clamp(0.0, 1.0) * 255.0 - *o as f32) * cov + noise * cov + (1.0 - cov) * 0.5) as u8;
            }
        }
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: usize = 260;
    const H: usize = 140;

    fn over(bg: &[u8], bar: bool, light: bool) -> Vec<u8> {
        render(bg, W, H, &Glass::new(bar, light, 0.35, 0.4, [20.0, 20.0, 220.0, 100.0, 24.0], 1.0))
    }

    fn at(px: &[u8], x: usize, y: usize) -> i32 {
        px[(y * W + x) * 4 + 1] as i32
    }

    #[test]
    fn glass_covers_its_shape_and_nothing_else() {
        let bg = [90u8, 90, 90, 255].repeat(W * H);
        for (bar, light) in [(true, true), (true, false), (false, true), (false, false)] {
            let px = over(&bg, bar, light);
            for (x, y) in [(5, 5), (130, 17), (17, 70), (21, 21), (238, 118), (243, 70)] {
                assert_eq!(at(&px, x, y), 90, "{x},{y}");
            }
            let middle = at(&px, 130, 70);
            assert!(if light { middle > 160 } else { middle < 90 }, "{bar} {light}: {middle}");
            assert!(px.chunks(4).all(|p| p[3] == 255));
        }
    }

    #[test]
    fn a_grey_backdrop_gives_the_same_glass_on_both_sides_and_a_lit_rim() {
        let px = over(&[120u8, 120, 120, 255].repeat(W * H), false, false);
        for y in 20..120 {
            for x in 20..130 {
                assert!((at(&px, x, y) - at(&px, W - 1 - x, y)).abs() <= 2, "{x},{y}");
            }
        }
        assert!(at(&px, 130, 21) > at(&px, 130, 60) + 10, "the light catches the top edge");
    }

    #[test]
    fn a_line_behind_a_panel_melts_away_and_shows_through_the_dock() {
        let bg: Vec<u8> = (0..W * H).flat_map(|i| [if (i % W).abs_diff(130) < 3 { 0 } else { 255 }; 4]).collect();
        let contrast = |bar| {
            let px = over(&bg, bar, true);
            at(&px, 90, 70) - at(&px, 130, 70)
        };
        assert!(contrast(false) < 25 && contrast(true) > contrast(false));
    }

    #[test]
    fn a_shape_as_small_as_a_dot_is_no_trouble() {
        for (w, h, shape) in [(1, 1, [0.0, 0.0, 1.0, 1.0, 9.0]), (40, 30, [10.0, 10.0, 3.0, 2.0, 8.0]), (40, 30, [0.0, 0.0, 40.0, 30.0, 15.0]), (0, 5, [0.0; 5])] {
            let bg = vec![77u8; w * h * 4];
            assert_eq!(render(&bg, w, h, &Glass::new(false, true, 0.0, 1.0, shape, 1.25)).len(), bg.len());
        }
    }

    #[test]
    fn many_threads_do_every_row_once() {
        for hands in [1, 4] {
            let mut v = vec![0u32; 7 * 50];
            rows(&mut v, 7, hands, |i, r| r.iter_mut().for_each(|x| *x += i as u32 + 1));
            assert!(v.chunks(7).enumerate().all(|(i, r)| r.iter().all(|&x| x == i as u32 + 1)));
        }
    }
}
