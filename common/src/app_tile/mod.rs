//! Any app's icon as a Mac shows it: a rounded square, made here from the icon the app came with. Nothing is looked up or
//! downloaded, so it works for every program, also for one installed later. An icon that is a square is cut to the shape; a
//! disc of one colour grows into it; any other logo stays as it is, with nothing put behind it. A picture made for macOS
//! (`pack.rs`) comes before all this.
//! Pictures are straight 0xAARRGGBB, rows from the top. Windows' icon handles: `icon.rs`.
mod icon;
mod bundle;
mod pack;
pub mod tools;
pub(crate) use icon::forget;
pub use pack::{drawn, drawn_named};
pub use icon::{from_pixels, icon, is_app, pixels, set_shaped, shaped};

/// How much of the point (x, y), both -1..1 from the middle, is inside the shape: Apple's corners are a superellipse.
pub fn edge(x: f32, y: f32) -> f32 { (x.abs().powi(5) + y.abs().powi(5)).powf(0.2) }

/// Colour of a pixel as 0..1, alpha first.
type Px = [f32; 4];

fn open(p: u32) -> Px { [p >> 24, p >> 16 & 255, p >> 8 & 255, p & 255].map(|v| v as f32 / 255.0) }

fn close(p: Px) -> u32 { p.iter().fold(0, |a, v| a << 8 | (v.clamp(0.0, 1.0) * 255.0).round() as u32) }

fn mix(a: Px, b: Px, k: f32) -> Px { std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k) }

/// `top` over `under`, which is opaque.
fn over(top: Px, under: Px) -> Px { let m = mix(under, top, top[0]); [1.0, m[1], m[2], m[3]] }

struct Picture<'a> { px: &'a [u32], w: i32, h: i32 }

impl Picture<'_> {
    fn at(&self, x: i32, y: i32) -> Px {
        if x < 0 || y < 0 || x >= self.w || y >= self.h { return [0.0; 4]; }
        open(self.px[(y * self.w + x) as usize])
    }

    /// The average over a `size` px wide square around (x, y): sharp when made smaller, smooth when made larger.
    fn sample(&self, x: f32, y: f32, size: f32) -> Px {
        let r = size.max(1.0); // a tent as wide as one pixel of the result
        let (mut sum, mut all) = ([0.0f32; 4], 0.0);
        for j in (y - r).floor() as i32..=(y + r).ceil() as i32 {
            let ky = 1.0 - ((j as f32 + 0.5 - y) / r).abs();
            if ky <= 0.0 { continue; }
            for i in (x - r).floor() as i32..=(x + r).ceil() as i32 {
                let k = ky * (1.0 - ((i as f32 + 0.5 - x) / r).abs());
                if k <= 0.0 { continue; }
                let p = self.at(i, j);
                all += k;
                sum[0] += p[0] * k;
                (1..4).for_each(|c| sum[c] += p[c] * p[0] * k);
            }
        }
        if all <= 0.0 || sum[0] <= 0.0 { return [0.0; 4]; }
        [sum[0] / all, sum[1] / sum[0], sum[2] / sum[0], sum[3] / sum[0]]
    }

    /// The part that is not empty (left, top, width, height) and how much of it is solid.
    fn area(&self) -> Option<([i32; 4], f32)> {
        let (mut l, mut t, mut r, mut b, mut solid) = (self.w, self.h, -1, -1, 0i64);
        for (i, p) in self.px.iter().enumerate().filter(|(_, p)| *p >> 24 > 40) {
            let (x, y) = (i as i32 % self.w, i as i32 / self.w);
            (l, t, r, b) = (l.min(x), t.min(y), r.max(x), b.max(y));
            solid += i64::from(p >> 24 > 200);
        }
        if r < l { return None; }
        let (w, h) = (r - l + 1, b - t + 1);
        Some(([l, t, w, h], solid as f32 / (w as f32 * h as f32)))
    }
}

const RAYS: usize = 90;

/// The colours just inside the edge of a disc, all the way round, when it has one colour there (a gradient counts).
/// None: it is no disc, or one of many colours.
fn rim(p: &Picture, [l, t, w, h]: [i32; 4]) -> Option<[Px; RAYS]> {
    let (cx, cy, long) = (l as f32 + w as f32 / 2.0, t as f32 + h as f32 / 2.0, w.max(h) as f32 / 2.0);
    if (w - h).abs() as f32 > long * 0.12 { return None; }
    let mut out = [[0.0; 4]; RAYS];
    for (i, c) in out.iter_mut().enumerate() {
        let (sin, cos) = (i as f32 / RAYS as f32 * std::f32::consts::TAU).sin_cos();
        let end = (0..=(long * 1.45) as i32).rev().map(|r| r as f32).find(|r| p.sample(cx + cos * r, cy + sin * r, 1.0)[0] > 0.6)?;
        if (end / long - 1.0).abs() > 0.07 { return None; }
        let deep = p.sample(cx + cos * long * 0.92, cy + sin * long * 0.92, long * 0.03);
        if deep[0] < 0.95 { return None; }
        *c = deep;
    }
    let mean = out.iter().fold([0.0; 4], |a, c| std::array::from_fn(|i| a[i] + c[i] / RAYS as f32));
    let far = |a: &Px, b: &Px| (1..4).map(|i| (a[i] - b[i]).abs()).fold(0.0, f32::max);
    // neighbours alike and nothing far from the mean: one surface, perhaps shaded
    let smooth = (0..RAYS).filter(|&i| far(&out[i], &out[(i + 1) % RAYS]) > 0.10).count() <= 2;
    (smooth && out.iter().filter(|c| far(c, &mean) > 0.30).count() * 12 < RAYS).then_some(out)
}

/// The colour of the rim in the direction of (x, y).
fn towards(rim: &[Px; RAYS], x: f32, y: f32) -> Px {
    let a = (y.atan2(x) / std::f32::consts::TAU).rem_euclid(1.0) * RAYS as f32;
    let i = a as usize % RAYS;
    mix(rim[i], rim[(i + 1) % RAYS], a.fract())
}

/// The mean colour just inside the edges of a square icon: it fills what the icon leaves open there.
fn border(p: &Picture, [l, t, w, h]: [i32; 4]) -> Px {
    let (mut sum, mut all) = ([0.0f32; 4], 0.0);
    for i in 0..RAYS {
        let k = (i as f32 + 0.5) / RAYS as f32;
        for (x, y) in [(k, 0.05), (k, 0.95), (0.05, k), (0.95, k)] {
            let c = p.sample(l as f32 + w as f32 * x, t as f32 + h as f32 * y, 1.0);
            if c[0] > 0.9 { (1..4).for_each(|j| sum[j] += c[j]); all += 1.0; }
        }
    }
    if all < 1.0 { open(PAPER) } else { [1.0, sum[1] / all, sum[2] / all, sum[3] / all] }
}

/// A pixel whose colour was multiplied by its alpha, as Windows' pictures have it, made straight.
pub fn straight(p: u32) -> u32 {
    let a = p >> 24;
    if a == 0 || a == 255 { return p; }
    [16, 8, 0].iter().fold(a << 24, |out, s| out | ((p >> s & 255) * 255 / a).min(255) << s)
}

/// The way back: what `AlphaBlend` and Direct2D want.
pub fn premultiplied(p: u32) -> u32 {
    let a = p >> 24;
    [16, 8, 0].iter().fold(a << 24, |out, s| out | ((p >> s & 255) * a / 255) << s)
}

/// The icon has the shape already: it was made here before.
fn made(p: &Picture, [l, t, w, h]: [i32; 4]) -> bool {
    if w != h || w < 12 { return false; }
    let half = w as f32 / 2.0;
    let off: f32 = (0..w * h).map(|i| {
        let (x, y) = ((i % w) as f32 + 0.5 - half, (i / w) as f32 + 0.5 - half);
        let inside = ((1.0 - edge(x / half, y / half)) * half + 0.5).clamp(0.0, 1.0);
        (p.at(l + i % w, t + i / w)[0] - inside).abs()
    }).sum();
    off < w as f32 * 0.35 // of the rim, 4w px long, less than a tenth
}

/// The shell has no picture this large and gives a small one in the middle of an empty frame.
pub fn framed(px: &[u32], w: i32, h: i32) -> bool {
    Picture { px, w, h }.area().is_some_and(|([_, _, aw, ah], solid)| solid < 0.2 && aw * 10 >= w * 9 && ah * 10 >= h * 9)
}

/// Fills the gaps at the edges of a square icon that shows no colour there.
const PAPER: u32 = 0xFFFF_FFFF;

/// The icon as a Mac would show it, `n` px wide. None: the icon is empty.
pub fn tile(px: &[u32], w: i32, h: i32, n: i32) -> Option<Vec<u32>> {
    if w <= 0 || h <= 0 || n <= 0 || px.len() < (w * h) as usize { return None; }
    let p = Picture { px, w, h };
    let (area, solid) = p.area()?;
    let [l, t, aw, ah] = area.map(|v| v as f32);
    let long = aw.max(ah);
    let (cx, cy, half) = (l + aw / 2.0, t + ah / 2.0, n as f32 / 2.0);
    let square = (aw - ah).abs() <= long * 0.07 && solid >= 0.88;
    let done = square && made(&p, area);
    let rim = if square { None } else { rim(&p, area) };
    let sides = square.then(|| border(&p, area));
    let bare = !square && rim.is_none();
    // a square one runs a little over the edges: its own rounded corners are then outside the shape. A bare logo keeps a hair
    // of air for its soft edge
    let size = if square && !done { 1.07 } else if bare { 0.96 } else { 1.0 };
    let step = long / (n as f32 * size); // px of the icon in one of the tile
    let line = (n as f32 / 52.0).max(1.0);
    Some((0..n * n).map(|i| {
        let (x, y) = ((i % n) as f32 + 0.5 - half, (i / n) as f32 + 0.5 - half);
        if bare { return close(p.sample(cx + x * step, cy + y * step, step)); }
        let (u, v) = (x / half, y / half);
        let deep = (1.0 - edge(u, v)) * half; // px from the edge inwards
        let inside = (deep + 0.5).clamp(0.0, 1.0);
        if inside <= 0.0 { return 0; }
        let own = p.sample(cx + x * step, cy + y * step, step);
        let under = match &rim {
            Some(r) => towards(r, u, v),
            None => sides.unwrap_or(own),
        };
        // the soft edge of a disc would show as a ring
        let top = if rim.is_some() && u.hypot(v) > 0.93 { [0.0; 4] } else { own };
        let mut c = over(top, under);
        // a rim of light along the upper left and lower right edge, as if the tile were glass
        let shine = (1.0 - (deep - 0.3).abs() / line).clamp(0.0, 1.0) * ((u * 0.5 + v * 0.87).abs() / 1.1).clamp(0.0, 1.0).powi(2) * 0.42;
        if !done { (1..4).for_each(|k| c[k] += (1.0 - c[k]) * shine); }
        c[0] *= inside;
        close(c)
    }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An icon of 64 px, `c` where `inside` says so.
    fn drawn(inside: impl Fn(f32, f32) -> Option<u32>) -> Vec<u32> {
        (0..64 * 64).map(|i| inside(((i % 64) as f32 + 0.5) / 32.0 - 1.0, ((i / 64) as f32 + 0.5) / 32.0 - 1.0).unwrap_or(0)).collect()
    }

    fn at(t: &[u32], n: i32, x: f32, y: f32) -> u32 { t[((y * n as f32) as i32 * n + (x * n as f32) as i32) as usize] }

    #[test]
    fn a_disc_of_one_colour_fills_the_square_with_it() {
        let t = tile(&drawn(|x, y| (x.hypot(y) < 1.0).then_some(if x.hypot(y) < 0.4 { 0xFFFF_FFFF } else { 0xFF20_40E0 })), 64, 64, 48).unwrap();
        assert_eq!((at(&t, 48, 0.13, 0.13), at(&t, 48, 0.5, 0.5)), (0xFF20_40E0, 0xFFFF_FFFF));
        assert_eq!((t[0], t[47]), (0, 0), "the corners are cut");
    }

    #[test]
    fn a_logo_gets_nothing_behind_it() {
        let disc = |x: f32, y: f32| (x.hypot(y) < 1.0).then_some(if x < 0.0 { 0xFFE0_3020 } else { 0xFF20_A040 });
        let star = |x: f32, y: f32| (x.abs() + y.abs() < 1.0).then_some(0xFFFF_FFFF);
        for t in [tile(&drawn(disc), 64, 64, 48).unwrap(), tile(&drawn(star), 64, 64, 48).unwrap()] {
            assert!(at(&t, 48, 0.1, 0.1) >> 24 == 0 && at(&t, 48, 0.5, 0.5) >> 24 == 255);
        }
    }

    #[test]
    fn a_square_is_cut_and_its_gaps_are_filled() {
        let t = tile(&drawn(|_, y| (y < 0.9 || y > 0.99).then_some(0xFF10_70C0)), 64, 64, 48).unwrap();
        assert_eq!((t[0], at(&t, 48, 0.5, 0.5), at(&t, 48, 0.5, 0.95) >> 24), (0, 0xFF10_70C0, 255));
    }

    #[test]
    fn a_tile_stays_as_it_is() {
        let once = tile(&drawn(|x, y| (x.hypot(y) < 0.9 || y > 0.0).then_some(0xFFC0_5010)), 64, 64, 48).unwrap();
        let twice = tile(&once, 48, 48, 48).unwrap();
        let off = |a: u32, b: u32| (0..4).map(|k| (a >> (k * 8) & 255).abs_diff(b >> (k * 8) & 255)).max().unwrap();
        assert!(once.iter().zip(&twice).filter(|(a, b)| *a >> 24 == 255 && off(**a, **b) > 3).count() < 48);
    }

    #[test]
    fn an_empty_icon_has_no_tile_and_a_small_one_in_a_frame_is_seen() {
        assert!(tile(&[0; 64 * 64], 64, 64, 48).is_none() && tile(&[], 64, 64, 48).is_none());
        assert!(framed(&drawn(|x, y| (x.abs().max(y.abs()) > 0.96 || x.abs().max(y.abs()) < 0.2).then_some(0xFF80_8080)), 64, 64));
        assert!(!framed(&drawn(|x, y| (x.hypot(y) < 1.0).then_some(0xFF80_8080)), 64, 64));
    }
}
