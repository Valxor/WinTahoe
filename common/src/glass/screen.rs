//! Glass over what is on the screen right now, for a window that stays only for a moment (a menu, the search card): the
//! screen is copied before the window shows, and every pane is cut from that copy.
use super::{Glass, corner, render};
use crate::style::{Style, glass_cfg, high_contrast, mac_light, style};
use std::ptr::null_mut;
use windows_sys::Win32::Graphics::Gdi::*;

/// Whether windows are made of glass: the macOS style with its glass switched on.
pub fn on() -> bool {
    style() == Style::Mac && glass_cfg().liquid && !high_contrast()
}

/// A copy of a part of the screen. Pixels are 0x00RRGGBB, top row first.
#[derive(Default)]
pub struct Backdrop {
    left: i32,
    top: i32,
    w: i32,
    h: i32,
    px: Vec<u32>,
}

/// Where a pane goes on the screen, and its corner radius; px.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Place {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub radius: i32,
}

/// Room around a pane, DIP: its blur and its bend read the backdrop past its edge.
pub const ROOM: i32 = 28;

impl Backdrop {
    /// Copies the screen from (`left`, `top`) on. None when Windows gives no picture (a locked session).
    pub fn take(left: i32, top: i32, w: i32, h: i32) -> Option<Self> {
        if w <= 0 || h <= 0 {
            return None;
        }
        unsafe {
            let screen = GetDC(null_mut());
            let mut bi: BITMAPINFO = std::mem::zeroed();
            bi.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..std::mem::zeroed() };
            let (dc, mut bits) = (CreateCompatibleDC(screen), null_mut());
            let bmp = CreateDIBSection(screen, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            let mut px = None;
            if !dc.is_null() && !bmp.is_null() && !bits.is_null() {
                let old = SelectObject(dc, bmp);
                if BitBlt(dc, 0, 0, w, h, screen, left, top, SRCCOPY) != 0 {
                    GdiFlush();
                    px = Some(std::slice::from_raw_parts(bits as *const u32, (w * h) as usize).to_vec());
                }
                SelectObject(dc, old);
            }
            DeleteObject(bmp);
            DeleteDC(dc);
            ReleaseDC(null_mut(), screen);
            px.map(|px| Self { left, top, w, h, px })
        }
    }

    /// A picture that stands in for the screen (tests and previews).
    pub fn of(w: i32, h: i32, px: Vec<u32>) -> Self {
        assert_eq!(px.len(), (w * h) as usize);
        Self { left: 0, top: 0, w, h, px }
    }

    /// The copy around a pane as RGBA rows; past its edge the edge goes on.
    fn around(&self, at: &Place, room: i32) -> Vec<u8> {
        let (w, h) = (at.w + 2 * room, at.h + 2 * room);
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            let row = ((at.y - room + y - self.top).clamp(0, self.h - 1) * self.w) as usize;
            for x in 0..w {
                let p = self.px[row + (at.x - room + x - self.left).clamp(0, self.w - 1) as usize];
                out.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, p as u8, 255]);
            }
        }
        out
    }

    /// The panel glass of the bar's menus at `at`, as solid 0xFFRRGGBB pixels. The corners outside it show the backdrop,
    /// or with `cut` they are left out: their alpha falls to 0, premultiplied.
    pub fn pane(&self, at: Place, scale: f32, cut: bool) -> Vec<u32> {
        if at.w <= 0 || at.h <= 0 || self.px.is_empty() {
            return Vec::new();
        }
        let (cfg, room) = (glass_cfg(), (ROOM as f32 * scale).round() as i32);
        let (w, h) = ((at.w + 2 * room) as usize, (at.h + 2 * room) as usize);
        let bg = self.around(&at, room);
        let shape = [room as f32, room as f32, at.w as f32, at.h as f32, at.radius as f32];
        let glass = Glass::new(false, mac_light(), cfg.tint as f32 / 100.0, cfg.clarity as f32 / 100.0, shape, scale.max(0.5));
        let mut px = render(&bg, w, h, &glass);
        if cut {
            corner::lift(&mut px, &bg, w, shape);
        }
        let mut out = Vec::with_capacity((at.w * at.h) as usize);
        for y in 0..at.h as usize {
            let from = ((y + room as usize) * w + room as usize) * 4;
            out.extend(px[from..from + at.w as usize * 4].chunks_exact(4).map(|p| 0xFF00_0000 | u32::from(p[0]) << 16 | u32::from(p[1]) << 8 | u32::from(p[2])));
        }
        if cut {
            corner::cut(&mut out, at.w, at.h, at.radius);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pane(cut: bool) -> Vec<u32> {
        let (w, h) = (300, 200);
        let split = (0..w * h).map(|i| if i % w < 150 { 0x0030_60C0 } else { 0x00C0_6030 }).collect();
        Backdrop::of(w, h, split).pane(Place { x: 50, y: 40, w: 200, h: 120, radius: 14 }, 1.0, cut)
    }

    #[test]
    fn a_pane_takes_the_colour_of_what_is_behind_it() {
        let px = pane(false);
        let at = |x: usize, y: usize| { let p = px[y * 200 + x]; ((p >> 16 & 255) as i32, (p & 255) as i32) };
        let ((lr, lb), (rr, rb)) = (at(20, 60), at(180, 60));
        assert!(lb > lr + 20 && rr > rb + 20, "{:?} {:?}", at(20, 60), at(180, 60));
        assert_eq!(px[0] & 0xFF_FFFF, 0x0030_60C0, "outside the round corner is the screen");
        assert!(px.iter().all(|p| p >> 24 == 255));
    }

    #[test]
    fn cut_corners_are_clear_and_the_rest_is_solid() {
        let px = pane(true);
        assert_eq!((px[0], px[199], px[60 * 200] >> 24, px[60 * 200 + 100] >> 24), (0, 0, 255, 255));
    }

    #[test]
    fn a_pane_past_the_copy_goes_on_with_its_edge() {
        let b = Backdrop::of(10, 10, vec![0x0011_2233; 100]);
        assert_eq!(b.pane(Place { x: -20, y: 5, w: 60, h: 40, radius: 8 }, 1.0, false).len(), 2400);
        assert!(b.pane(Place { x: 0, y: 0, w: 0, h: 9, radius: 0 }, 1.0, true).is_empty());
    }
}
