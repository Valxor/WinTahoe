//! The blue folder of macOS in place of Windows' yellow one, in the macOS style. Only for the plain folder: a folder with
//! an icon of its own (Downloads, a project's desktop.ini) keeps it.
#![allow(unsafe_op_in_unsafe_fn)]
use super::*;
use std::sync::atomic::AtomicI32;
use winrust_common::style::{Style, style};

static PLAIN: AtomicI32 = AtomicI32::new(-1); // the plain folder's index in the system image list, once it is known

pub(crate) fn learn(icon: i32) { PLAIN.store(icon, Relaxed); }

/// Whether the system icon `idx` is drawn as a blue folder.
pub(crate) fn is(idx: i32) -> bool { idx >= 0 && idx == PLAIN.load(Relaxed) && style() == Style::Mac }

/// Whether (x, y) lies in the rounded box (l, t, r, b), all in shares of the icon.
fn boxed(x: f32, y: f32, [l, t, r, b]: [f32; 4], rad: f32) -> bool {
    let (dx, dy) = ((l + rad - x).max(x - r + rad).max(0.0), (t + rad - y).max(y - b + rad).max(0.0));
    dx * dx + dy * dy <= rad * rad
}

/// The colour (r, g, b) of the folder at a point; None beside it.
fn at(x: f32, y: f32) -> Option<[f32; 3]> {
    const FRONT: [f32; 4] = [0.04, 0.30, 0.96, 0.87];
    if boxed(x, y, FRONT, 0.09) {
        let k = (y - FRONT[1]) / (FRONT[3] - FRONT[1]);
        if k < 0.035 { return Some([172.0, 224.0, 255.0]); } // the light on its upper edge
        let mix = |a: f32, b: f32| a + (b - a) * k;
        return Some([mix(122.0, 66.0), mix(202.0, 163.0), mix(252.0, 238.0)]);
    }
    let back = boxed(x, y, [0.04, 0.19, 0.96, 0.80], 0.09) || boxed(x, y, [0.04, 0.12, 0.45, 0.40], 0.07);
    back.then_some([52.0, 143.0, 222.0])
}

/// The folder as `px` x `px` straight 0xAARRGGBB pixels, top down.
pub(crate) fn pixels(px: i32) -> Vec<u32> {
    let n = if px <= 64 { 5 } else { 3 };
    (0..px * px).map(|i| {
        let (mut sum, mut on) = ([0.0f32; 3], 0);
        for k in 0..n * n {
            let p = |v: i32, s: i32| (v as f32 + (s as f32 + 0.5) / n as f32) / px as f32;
            if let Some(c) = at(p(i % px, k % n), p(i / px, k / n)) {
                on += 1;
                for j in 0..3 { sum[j] += c[j]; }
            }
        }
        if on == 0 { return 0; }
        let c = sum.map(|v| (v / on as f32).round() as u32);
        ((on * 255 / (n * n)) as u32) << 24 | c[0] << 16 | c[1] << 8 | c[2]
    }).collect()
}

/// Draws system icon `icon` of `himl` at (x, y), `h` px high: the plain folder is the blue one.
pub(crate) unsafe fn draw(himl: isize, icon: i32, dc: HDC, x: i32, y: i32, h: i32) {
    if !is(icon) || h <= 0 {
        ImageList_Draw(himl as _, icon, dc, x, y, ILD_TRANSPARENT);
        return;
    }
    thread_local!(static KEPT: Cell<(i32, isize)> = const { Cell::new((0, 0)) }); // the size drawn last and its bitmap
    let (size, mut bmp) = KEPT.get();
    if size != h || bmp == 0 {
        if bmp != 0 { DeleteObject(bmp as HGDIOBJ); }
        let premultiplied: Vec<u32> = pixels(h).into_iter().map(|p| {
            let a = p >> 24;
            a << 24 | [16, 8, 0].iter().map(|&s| ((p >> s & 255) * a / 255) << s).sum::<u32>()
        }).collect();
        bmp = crate::desk_icons::pixels_to_hbitmap(&premultiplied, h) as isize;
        KEPT.set((h, bmp));
    }
    let mem = CreateCompatibleDC(dc);
    let old = SelectObject(mem, bmp as HGDIOBJ);
    AlphaBlend(dc, x, y, h, h, mem, 0, 0, h, h, BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 });
    SelectObject(mem, old);
    DeleteDC(mem);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_folder_is_blue_and_leaves_the_corners_clear() {
        for px in [16, 20, 32, 96] {
            let v = pixels(px);
            assert_eq!(v.len(), (px * px) as usize);
            assert_eq!((v[0], v[(px * px - 1) as usize]), (0, 0));
            let mid = v[(px / 2 * px + px / 2) as usize];
            assert_eq!(mid >> 24, 255);
            assert!((mid & 255) > (mid >> 16 & 255), "{mid:x}");
        }
    }
}
