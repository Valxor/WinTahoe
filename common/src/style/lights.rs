//! The window buttons of macOS ("traffic lights") for windows that draw their own caption: where they are, how they look.
use super::rgb;
use std::ptr::null_mut;
use windows_sys::Win32::{
    Foundation::RECT,
    Graphics::Gdi::*,
    UI::WindowsAndMessaging::{HTCLOSE, HTMAXBUTTON, HTMINBUTTON},
};

const SIZE: i32 = 14;
const STEP: i32 = 23;
/// The width of the three buttons (logical px).
pub const LIGHTS_W: i32 = STEP * 2 + SIZE;

/// The state the buttons are painted in.
#[derive(Clone, Copy, Default)]
pub struct Lights {
    /// The pointer is over one of them: all three show their marks.
    pub hot: bool,
    /// The HT* code of the one held down, 0: none.
    pub held: u32,
    /// The window is the active one: otherwise they are grey.
    pub active: bool,
    pub light: bool,
}

/// Hit codes and discs from the left: close, minimize, zoom. `left` and `cy` (their middle) are device px.
pub fn light_rects(left: i32, cy: i32, dpi: i32) -> [(u32, RECT); 3] {
    let (d, step) = ((SIZE * dpi / 96).max(8), STEP * dpi / 96);
    [HTCLOSE, HTMINBUTTON, HTMAXBUTTON].map(|h| {
        let k = match h {
            HTCLOSE => 0,
            HTMINBUTTON => 1,
            _ => 2,
        };
        let l = left + k * step;
        (h, RECT { left: l, top: cy - d / 2, right: l + d, bottom: cy - d / 2 + d })
    })
}

/// The button at a point; a little around the discs counts too, as on a Mac.
pub fn light_at(rects: &[(u32, RECT); 3], x: i32, y: i32) -> Option<u32> {
    rects.iter().find(|(_, r)| {
        let m = (r.right - r.left) / 4;
        x >= r.left - m && x < r.right + m && y >= r.top - m && y < r.bottom + m
    }).map(|(h, _)| *h)
}

/// Whether the mark of button `h` covers the point (u, v) of a disc of radius 1.
fn mark(h: u32, u: f32, v: f32) -> bool {
    match h {
        HTCLOSE => u.abs() < 0.5 && v.abs() < 0.5 && (u - v).abs().min((u + v).abs()) < 0.17,
        HTMINBUTTON => u.abs() < 0.58 && v.abs() < 0.12,
        // two corners pointing away from each other
        _ => (u > -0.46 && v > -0.46 && u + v < -0.14) || (u < 0.46 && v < 0.46 && u + v > 0.14),
    }
}

fn base(h: u32, s: &Lights) -> u32 {
    if !s.active && !s.hot {
        return if s.light { rgb(206, 206, 208) } else { rgb(84, 84, 87) };
    }
    let c = match h {
        HTCLOSE => (255, 95, 87),
        HTMINBUTTON => (254, 188, 46),
        _ => (40, 200, 64),
    };
    if s.held == h { rgb(c.0 * 3 / 4, c.1 * 3 / 4, c.2 * 3 / 4) } else { rgb(c.0, c.1, c.2) }
}

/// One disc of `d` x `d` px as premultiplied BGRA, top down.
fn disc(h: u32, d: i32, s: &Lights) -> Vec<u32> {
    const N: i32 = 5;
    let c = base(h, s);
    let rgb_of = |k: f32| [(c >> 16) & 0xff, (c >> 8) & 0xff, c & 0xff].map(|v| v as f32 * k); // b, g, r
    let (body, ink) = (rgb_of(1.0), rgb_of(0.42));
    let r = d as f32 / 2.0;
    (0..d * d).map(|i| {
        let (mut on, mut marked) = (0, 0);
        for k in 0..N * N {
            let at = |p: i32, q: i32| (p as f32 + (q as f32 + 0.5) / N as f32 - r) / r;
            let (u, v) = (at(i % d, k % N), at(i / d, k / N));
            if u * u + v * v <= 1.0 {
                on += 1;
                marked += i32::from(s.hot && mark(h, u, v));
            }
        }
        let (a, m) = (on as f32 / (N * N) as f32, marked as f32 / (N * N) as f32);
        let ch = |j: usize| (body[j] * (a - m) + ink[j] * m).round() as u32;
        ((a * 255.0).round() as u32) << 24 | ch(2) << 16 | ch(1) << 8 | ch(0)
    }).collect()
}

/// Paints the buttons over what `dc` shows.
///
/// # Safety
/// `dc` must be a valid device context.
pub unsafe fn paint_lights(dc: HDC, rects: &[(u32, RECT); 3], s: &Lights) {
    for (h, r) in rects {
        let d = r.right - r.left;
        if d <= 0 {
            continue;
        }
        let px = disc(*h, d, s);
        unsafe {
            let mem = CreateCompatibleDC(dc);
            let mut bi: BITMAPINFO = std::mem::zeroed();
            bi.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: d, biHeight: -d, biPlanes: 1, biBitCount: 32, ..std::mem::zeroed() };
            let mut bits = null_mut();
            let bmp = CreateDIBSection(mem, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if !bmp.is_null() && !bits.is_null() {
                std::ptr::copy_nonoverlapping(px.as_ptr(), bits.cast(), px.len());
                let old = SelectObject(mem, bmp);
                AlphaBlend(dc, r.left, r.top, d, d, mem, 0, 0, d, d, BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 });
                SelectObject(mem, old);
            }
            if !bmp.is_null() {
                DeleteObject(bmp);
            }
            DeleteDC(mem);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn close_comes_first_and_the_discs_do_not_touch() {
        for dpi in [96, 120, 144, 192] {
            let r = light_rects(20 * dpi / 96, 26 * dpi / 96, dpi);
            assert_eq!(r.map(|x| x.0), [HTCLOSE, HTMINBUTTON, HTMAXBUTTON]);
            assert!(r.windows(2).all(|p| p[0].1.right < p[1].1.left));
            assert!((r[2].1.right - r[0].1.left - LIGHTS_W * dpi / 96).abs() <= 2);
            for (h, q) in &r {
                assert_eq!(light_at(&r, (q.left + q.right) / 2, (q.top + q.bottom) / 2), Some(*h));
            }
            assert_eq!(light_at(&r, r[2].1.right + 20, 26 * dpi / 96), None);
        }
    }

    #[test]
    fn marks_show_under_the_pointer_and_an_inactive_window_is_grey() {
        let s = Lights { active: true, ..Lights::default() };
        let mid = |s: &Lights| disc(HTCLOSE, 15, s)[7 * 15 + 7];
        assert_eq!(mid(&s), 0xFFFF_5F57);
        assert_ne!(mid(&Lights { hot: true, ..s }), mid(&s));
        assert_eq!(disc(HTCLOSE, 15, &s)[0], 0, "the corner is clear");
        assert_eq!(mid(&Lights::default()), 0xFF54_5457);
    }
}
