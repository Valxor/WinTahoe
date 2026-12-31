//! The macOS folder as pixels, with its colour and its emoji.
use super::Look;
use std::ptr;
use windows_sys::Win32::{Foundation::RECT, Graphics::Gdi::*};

/// The folder's four colours: the light on its edge, its front from top to bottom, its back.
type Paint = [[f32; 3]; 4];
const BLUE: Paint = [[172.0, 224.0, 255.0], [122.0, 202.0, 252.0], [66.0, 163.0, 238.0], [52.0, 143.0, 222.0]];

/// The colours made from tone `t`, in the order of `COLORS` (4 is the usual blue).
fn paint_of(t: Option<usize>) -> Paint {
    let Some(c) = t.filter(|&t| t != 4).and_then(super::rgb) else { return BLUE };
    let to = |goal: f32, k: f32| c.map(|v| v + (goal - v) * k);
    [to(255.0, 0.62), to(255.0, 0.34), to(255.0, 0.06), to(0.0, 0.16)]
}

/// Whether (x, y) lies in the rounded box (l, t, r, b), all in shares of the icon.
fn boxed(x: f32, y: f32, [l, t, r, b]: [f32; 4], rad: f32) -> bool {
    let (dx, dy) = ((l + rad - x).max(x - r + rad).max(0.0), (t + rad - y).max(y - b + rad).max(0.0));
    dx * dx + dy * dy <= rad * rad
}

/// The colour (r, g, b) of the folder at a point; None beside it.
fn at(x: f32, y: f32, [edge, top, bottom, behind]: &Paint) -> Option<[f32; 3]> {
    const FRONT: [f32; 4] = [0.04, 0.30, 0.96, 0.87];
    if boxed(x, y, FRONT, 0.09) {
        let k = (y - FRONT[1]) / (FRONT[3] - FRONT[1]);
        if k < 0.035 { return Some(*edge); } // the light on its upper edge
        return Some(std::array::from_fn(|i| top[i] + (bottom[i] - top[i]) * k));
    }
    let back = boxed(x, y, [0.04, 0.19, 0.96, 0.80], 0.09) || boxed(x, y, [0.04, 0.12, 0.45, 0.40], 0.07);
    back.then_some(*behind)
}

/// `emoji` in the middle of a clear `px` x `px` picture, `size` px high: premultiplied 0xAARRGGBB pixels, top down.
fn emoji_pixels(emoji: &str, px: i32, size: i32, middle: f32) -> Vec<u32> {
    let mut out = vec![0u32; (px * px) as usize];
    let face: Vec<u16> = "Segoe UI Emoji\0".encode_utf16().collect();
    unsafe {
        let mut bi: BITMAPINFO = std::mem::zeroed();
        bi.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: px, biHeight: -px, biPlanes: 1, biBitCount: 32, ..std::mem::zeroed() };
        let mut bits = ptr::null_mut();
        let (dc, bmp) = (CreateCompatibleDC(ptr::null_mut()), CreateDIBSection(ptr::null_mut(), &bi, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0));
        if !dc.is_null() && !bmp.is_null() && !bits.is_null() {
            let font = CreateFontW(-size, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr());
            let (old, was) = (SelectObject(dc, bmp), SelectObject(dc, font));
            let mid = (px as f32 * middle).round() as i32;
            let _alpha = crate::dwrite::premultiplied_scope(true);
            crate::dwrite::draw_text(dc, emoji, RECT { left: 0, top: mid - size, right: px, bottom: mid + size }, 0x00FF_FFFF, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOCLIP | DT_NOPREFIX);
            GdiFlush();
            ptr::copy_nonoverlapping(bits as *const u32, out.as_mut_ptr(), out.len());
            SelectObject(dc, was);
            SelectObject(dc, old);
            DeleteObject(font);
        }
        DeleteObject(bmp);
        DeleteDC(dc);
    }
    out
}

/// The folder as `px` x `px` straight 0xAARRGGBB pixels, top down.
pub fn pixels(px: i32, look: &Look) -> Vec<u32> {
    let mut out = folder(px, &paint_of(look.tone));
    if look.emoji.is_empty() { return out; }
    let size = (px as f32 * if px <= 24 { 0.50 } else { 0.42 } * f32::from(look.size) / 100.0).round().max(1.0) as i32;
    for (o, e) in out.iter_mut().zip(emoji_pixels(&look.emoji, px, size, 0.585)) {
        let a = e >> 24;
        if a == 0 || *o >> 24 == 0 { continue; } // only on the folder itself
        let c = |s: u32| ((e >> s & 255) + (*o >> s & 255) * (255 - a) / 255).min(255) << s;
        *o = *o & 0xFF00_0000 | c(16) | c(8) | c(0);
    }
    out
}

fn folder(px: i32, paint: &Paint) -> Vec<u32> {
    let n = if px <= 64 { 5 } else { 3 };
    (0..px * px).map(|i| {
        let (mut sum, mut on) = ([0.0f32; 3], 0);
        for k in 0..n * n {
            let p = |v: i32, s: i32| (v as f32 + (s as f32 + 0.5) / n as f32) / px as f32;
            if let Some(c) = at(p(i % px, k % n), p(i / px, k / n), paint) {
                on += 1;
                for j in 0..3 { sum[j] += c[j]; }
            }
        }
        if on == 0 { return 0; }
        let c = sum.map(|v| (v / on as f32).round() as u32);
        ((on * 255 / (n * n)) as u32) << 24 | c[0] << 16 | c[1] << 8 | c[2]
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_folder_is_blue_and_leaves_the_corners_clear() {
        for px in [16, 20, 32, 96] {
            let v = pixels(px, &Look::default());
            assert_eq!(v.len(), (px * px) as usize);
            assert_eq!((v[0], v[(px * px - 1) as usize]), (0, 0));
            let mid = v[(px / 2 * px + px / 2) as usize];
            assert_eq!(mid >> 24, 255);
            assert!((mid & 255) > (mid >> 16 & 255), "{mid:x}");
        }
    }

    #[test]
    fn a_tone_colours_the_folder_and_an_emoji_changes_only_its_front() {
        let look = |tone, emoji: &str| Look { tone, emoji: emoji.into(), ..Look::default() };
        let mid = |v: &[u32]| v[(80 * 96 + 12) as usize];
        let red = pixels(96, &look(Some(0), ""));
        assert!((mid(&red) >> 16 & 255) > (mid(&red) & 255) + 60, "{:x}", mid(&red));
        assert_eq!(pixels(32, &look(Some(4), "")), pixels(32, &Look::default()));
        let with = pixels(96, &look(Some(0), "\u{1F680}"));
        assert_eq!(with[..96 * 24], red[..96 * 24], "the back and the clear part stay");
        assert!(with.iter().zip(&red).all(|(a, b)| a >> 24 == b >> 24));
        let changed = |size| pixels(96, &Look { size, ..look(Some(0), "\u{1F680}") }).iter().zip(&red).filter(|(a, b)| a != b).count();
        let [full, half, least] = [100, 50, 5].map(changed);
        assert!(full > half * 3 && half > least * 9 && least > 0, "{full} {half} {least}");
    }
}
