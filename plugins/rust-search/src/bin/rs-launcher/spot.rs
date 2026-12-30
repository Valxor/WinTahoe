//! The card of the macOS style, as Spotlight: a bar of frosted glass in the middle of the screen that grows with what it
//! finds. Its window has an alpha of its own (`UpdateLayeredWindow`), so the round corners are smooth; the glass is one
//! blurred copy of the screen behind it, taken when it opens.
use crate::*;
use winrust_common::style::{Curve, coverage, mac_light};

const RADIUS: f32 = 26.0;
const STEP: i32 = 8; // the copy is averaged down by this much and stretched back: that is most of the blur

#[derive(Default)]
struct Glass {
    w: i32,
    h: i32,
    px: Vec<u32>, // 0x00RRGGBB
}

struct Frame {
    dc: HDC,
    bmp: HBITMAP,
    bits: *mut u32,
    w: i32,
    h: i32,
}

thread_local! {
    static GLASS: RefCell<Glass> = RefCell::default();
    static FRAME: Cell<Option<Frame>> = const { Cell::new(None) };
}

unsafe fn dib(w: i32, h: i32) -> Option<Frame> {
    let mut bi: BITMAPINFO = zeroed();
    bi.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..zeroed() };
    let mut bits = null_mut();
    let bmp = CreateDIBSection(null_mut(), &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
    if bmp.is_null() || bits.is_null() {
        return None;
    }
    let dc = CreateCompatibleDC(null_mut());
    SelectObject(dc, bmp);
    Some(Frame { dc, bmp, bits: bits as *mut u32, w, h })
}

unsafe fn drop_frame(f: Frame) {
    DeleteDC(f.dc); // first: a bitmap still selected is not deleted
    DeleteObject(f.bmp);
}

/// Where the card goes in the work area: its bar in the middle of the screen, or higher when a full list needs the room.
pub(crate) fn top(work: &RECT, scale: f32) -> i32 {
    let p = |v: i32| (v as f32 * scale).round() as i32;
    let high = work.bottom - work.top;
    let full = p(INPUT_H + PAD + MAX_ROWS as i32 * ROW_H + 2 * FOOT_H + 2 * PAD);
    work.top + ((high - p(INPUT_H)) / 2).min(high - full).max(high / 5)
}

/// Copies what is behind the card's place, before it shows there.
pub(crate) unsafe fn look(x: i32, y: i32, w: i32, h: i32) {
    if w <= 0 || h <= 0 {
        return;
    }
    let Some(f) = dib(w, h) else { return };
    let screen = GetDC(null_mut());
    BitBlt(f.dc, 0, 0, w, h, screen, x, y, SRCCOPY);
    ReleaseDC(null_mut(), screen);
    GdiFlush();
    let px = frost(std::slice::from_raw_parts(f.bits, (w * h) as usize), w, h, argb(c_bg()), if mac_light() { 0.72 } else { 0.62 });
    GLASS.set(Glass { w, h, px });
    drop_frame(f);
}

/// `src` out of focus, a little richer in colour, under a veil of `tint` as strong as `veil`.
fn frost(src: &[u32], w: i32, h: i32, tint: u32, veil: f32) -> Vec<u32> {
    let (sw, sh) = ((w + STEP - 1) / STEP, (h + STEP - 1) / STEP);
    let split = |p: u32| [16, 8, 0].map(|s| (p >> s & 255) as f32);
    let mut small: Vec<[f32; 3]> = Vec::with_capacity((sw * sh) as usize);
    for y in 0..sh {
        for x in 0..sw {
            let (mut sum, mut n) = ([0f32; 3], 0f32);
            for sy in y * STEP..((y + 1) * STEP).min(h) {
                for &p in &src[(sy * w + x * STEP) as usize..(sy * w + ((x + 1) * STEP).min(w)) as usize] {
                    let c = split(p);
                    (0..3).for_each(|k| sum[k] += c[k]);
                    n += 1.0;
                }
            }
            small.push(sum.map(|v| v / n));
        }
    }
    for _ in 0..2 {
        small = smooth(&small, sw, sh, (1, 0));
        small = smooth(&small, sw, sh, (0, 1));
    }
    let t = split(tint);
    for c in &mut small {
        let grey = c[0] * 0.3 + c[1] * 0.59 + c[2] * 0.11;
        *c = std::array::from_fn(|k| ((grey + (c[k] - grey) * 1.5) * (1.0 - veil) + t[k] * veil).clamp(0.0, 255.0));
    }
    let near = |v: i32, max: i32| {
        let u = ((v as f32 + 0.5) / STEP as f32 - 0.5).clamp(0.0, (max - 1) as f32);
        (u as usize, (u as usize + 1).min(max as usize - 1), u.fract())
    };
    let xs: Vec<_> = (0..w).map(|x| near(x, sw)).collect();
    let mut out = Vec::with_capacity(src.len());
    for y in 0..h {
        let (y0, y1, ty) = near(y, sh);
        let (r0, r1) = (&small[y0 * sw as usize..], &small[y1 * sw as usize..]);
        for &(x0, x1, tx) in &xs {
            let ch = |k: usize| {
                let (a, b) = (r0[x0][k] + (r0[x1][k] - r0[x0][k]) * tx, r1[x0][k] + (r1[x1][k] - r1[x0][k]) * tx);
                (a + (b - a) * ty + 0.5) as u32
            };
            out.push(ch(0) << 16 | ch(1) << 8 | ch(2));
        }
    }
    out
}

/// The mean of the five neighbours along `(dx, dy)`.
fn smooth(px: &[[f32; 3]], w: i32, h: i32, (dx, dy): (i32, i32)) -> Vec<[f32; 3]> {
    (0..w * h)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            let mut sum = [0f32; 3];
            for k in -2..=2 {
                let c = px[((y + dy * k).clamp(0, h - 1) * w + (x + dx * k).clamp(0, w - 1)) as usize];
                (0..3).for_each(|j| sum[j] += c[j] / 5.0);
            }
            sum
        })
        .collect()
}

/// Lays the glass under a frame `w` x `h` whose rows are `stride` px apart.
fn under(out: &mut [u32], stride: i32, w: i32, h: i32) {
    GLASS.with_borrow(|g| {
        let flat = argb(c_bg());
        for y in 0..h {
            let row = &mut out[(y * stride) as usize..(y * stride + w) as usize];
            if g.w == w && y < g.h {
                row.copy_from_slice(&g.px[(y * w) as usize..((y + 1) * w) as usize]);
            } else {
                row.fill(flat);
            }
        }
    });
}

/// Gives the painted frame its alpha: solid, a fine light line along the edge, soft round corners.
fn finish(out: &mut [u32], stride: i32, w: i32, h: i32, scale: f32, light: bool) {
    let curve = Curve::new(w as f32, h as f32, (RADIUS * scale).min(h as f32 / 2.0));
    let reach = curve.parts().0.ceil() as i32;
    let edge = 3;
    let strength = if light { 0.55 } else { 0.24 };
    for y in 0..h {
        let row = &mut out[(y * stride) as usize..(y * stride + w) as usize];
        row.iter_mut().for_each(|p| *p |= 0xFF00_0000);
        let side = if y < reach || y >= h - reach { reach } else { edge };
        let whole = y < edge || y >= h - edge;
        for x in 0..w {
            if !whole && x >= side && x < w - side {
                continue;
            }
            let d = curve.distance(x as f32 + 0.5, y as f32 + 0.5);
            let a = coverage(d);
            let line = strength * (-((d + 0.6) / 0.75).powi(2)).exp();
            let p = row[x as usize];
            let k = |s: u32| { let c = (p >> s & 255) as f32; ((c + (255.0 - c) * line) * a).round() as u32 };
            row[x as usize] = ((a * 255.0).round() as u32) << 24 | k(16) << 16 | k(8) << 8 | k(0);
        }
    }
}

/// Paints the card at its present size and strength and hands it to Windows.
pub(crate) unsafe fn present(h: HWND) {
    let (w, hgt, scale, alpha) = st(|s| ((W as f32 * s.scale) as i32, s.height.round() as i32, s.scale, s.alpha));
    if w <= 0 || hgt <= 0 {
        return;
    }
    let mut frame = FRAME.take();
    if frame.as_ref().is_none_or(|f| f.w != w || f.h < hgt) {
        if let Some(f) = frame.take() {
            drop_frame(f);
        }
        frame = dib(w, hgt.max(GLASS.with_borrow(|g| g.h)));
    }
    let Some(f) = frame else { return };
    paint_into(&f, hgt, scale, &view());
    let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: (alpha * 255.0).round() as u8, AlphaFormat: AC_SRC_ALPHA as u8 };
    UpdateLayeredWindow(h, null_mut(), null(), &SIZE { cx: w, cy: hgt }, f.dc, &POINT { x: 0, y: 0 }, 0, &blend, ULW_ALPHA);
    FRAME.set(Some(f));
}

unsafe fn paint_into(f: &Frame, h: i32, scale: f32, v: &View) {
    GdiFlush();
    let px = std::slice::from_raw_parts_mut(f.bits, (f.w * f.h) as usize);
    under(px, f.w, f.w, h);
    draw(f.dc, f.w, h, v);
    GdiFlush();
    finish(px, f.w, f.w, h, scale, mac_light());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_is_in_the_middle_unless_a_full_list_needs_the_room() {
        let screen = |h: i32| RECT { left: 0, top: 28, right: 2560, bottom: 28 + h };
        assert_eq!(top(&screen(1300), 1.0), 28 + (1300 - INPUT_H) / 2);
        let small = screen(813);
        let y = top(&small, 1.0);
        assert!(y > 28 + 813 / 5 && y < 28 + 813 / 2);
        let mut s = St { scale: 1.0, spot: true, text: vec![97], results: vec![String::new(); 20], missing: vec!['D'], ..St::default() };
        s.room = small.bottom - y;
        assert!(target_height(&s) <= s.room as f32);
    }

    #[test]
    fn frost_keeps_a_plain_colour_and_hides_detail() {
        let grey = frost(&[0x0080_8080; 64 * 40], 64, 40, 0, 0.5);
        assert!(grey.len() == 64 * 40 && grey.iter().all(|&p| p == 0x0040_4040));
        let checks: Vec<u32> = (0..64 * 40).map(|i| if (i % 64 + i / 64) % 2 == 0 { 0x00FF_FFFF } else { 0 }).collect();
        let out = frost(&checks, 64, 40, 0, 0.0);
        assert!(out.iter().all(|p| (p & 255).abs_diff(127) <= 2));
    }

    #[test]
    fn the_frame_is_solid_inside_and_clear_at_the_corners() {
        let (w, h) = (200, 64);
        let mut px = vec![0x0020_2020u32; (w * h) as usize];
        finish(&mut px, w, w, h, 1.0, false);
        let at = |x: i32, y: i32| px[(y * w + x) as usize];
        assert_eq!((at(0, 0), at(100, 32)), (0, 0xFF20_2020));
        assert!(at(100, 0) >> 24 > 230 && at(100, 0) & 255 > 0x30); // the light line
        assert!(px.iter().all(|p| p & 255 <= p >> 24)); // premultiplied
    }

    /// RS_SPOT_SHOT=<file.bmp>, RS_SPOT_ROWS=<n>: the card over a colourful ground, to look at.
    #[test]
    #[ignore = "writes a picture"]
    fn picture() {
        let Some(file) = std::env::var_os("RS_SPOT_SHOT") else { return };
        let rows: usize = std::env::var("RS_SPOT_ROWS").ok().and_then(|n| n.parse().ok()).unwrap_or(0);
        unsafe {
            let (mut token, mut input): (usize, GdiplusStartupInput) = (0, zeroed());
            input.GdiplusVersion = 1;
            GdiplusStartup(&mut token, &input, null_mut());
            st(|s| {
                (s.scale, s.spot, s.caret) = (1.0, true, true);
                s.results = (0..rows).map(|i| format!(r"C:\Users\Me\Documents\File {i}.txt")).collect();
                if rows > 0 { s.text = "file".encode_utf16().collect(); s.reset_edit(false); }
                s.height = target_height(s);
            });
            apply_style(null_mut());
            let (w, h) = (W, st(|s| s.height as i32));
            let ground: Vec<u32> = (0..w * h).map(|i| { let (x, y) = (i % w, i / w); ((x * 90 / w) as u32) << 16 | ((40 + y * 60 / h.max(1)) as u32) << 8 | (120 + x * 120 / w) as u32 }).collect();
            GLASS.set(Glass { w, h, px: frost(&ground, w, h, argb(c_bg()), 0.62) });
            let f = dib(w, h).unwrap();
            paint_into(&f, h, 1.0, &view());
            let px = std::slice::from_raw_parts(f.bits, (w * h) as usize);
            let bytes = (w * h * 4) as u32;
            let mut out = b"BM".to_vec();
            for v in [54 + bytes, 0, 54, 40, w as u32, (-h) as u32] { out.extend_from_slice(&v.to_le_bytes()); }
            out.extend_from_slice(&[1, 0, 32, 0]);
            for v in [0u32, bytes, 2835, 2835, 0, 0] { out.extend_from_slice(&v.to_le_bytes()); }
            for (&p, &g) in px.iter().zip(&ground) {
                let a = p >> 24;
                let c = |s: u32| (p >> s & 255) + (g >> s & 255) * (255 - a) / 255;
                out.extend_from_slice(&(0xFF00_0000 | c(16) << 16 | c(8) << 8 | c(0)).to_le_bytes());
            }
            fs::write(file, out).unwrap();
            drop_frame(f);
            st(|s| *s = St::default());
        }
    }
}
