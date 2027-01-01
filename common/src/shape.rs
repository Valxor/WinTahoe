//! Smooth shapes with GDI+, for the windows that draw themselves.
use crate::style::argb_u8;
use std::ptr::null_mut;
use windows_sys::Win32::{Foundation::RECT, Graphics::{Gdi::HDC, GdiPlus::*}};

/// GDI+ for as long as it lives.
pub struct Plus(usize);

impl Plus {
    pub fn start() -> Self {
        let mut token = 0;
        let input = GdiplusStartupInput { GdiplusVersion: 1, ..Default::default() };
        let ok = unsafe { GdiplusStartup(&mut token, &input, null_mut()) } == 0;
        Self(if ok { token } else { 0 })
    }
}

impl Drop for Plus {
    fn drop(&mut self) { if self.0 != 0 { unsafe { GdiplusShutdown(self.0) } } }
}

/// A box with round corners on `dc`: filled, or with `ring` px only its line. `color` is a COLORREF.
///
/// # Safety
/// GDI+ is started and `dc` is one to draw on.
pub unsafe fn round(dc: HDC, r: RECT, radius: f32, color: u32, alpha: u8, ring: f32) {
    unsafe {
        let mut g = null_mut();
        GdipCreateFromHDC(dc, &mut g);
        GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
        round_on(g, r, radius, color, alpha, ring);
        GdipDeleteGraphics(g);
    }
}

/// The same on a GDI+ surface.
///
/// # Safety
/// `g` is one.
pub unsafe fn round_on(g: *mut GpGraphics, r: RECT, radius: f32, color: u32, alpha: u8, ring: f32) {
    let half = ring / 2.0;
    let (x, y) = (r.left as f32 + half, r.top as f32 + half);
    let (w, h) = ((r.right - r.left) as f32 - ring, (r.bottom - r.top) as f32 - ring);
    if w <= 0.0 || h <= 0.0 { return; }
    let d = (radius * 2.0).min(w).min(h).max(0.1);
    unsafe {
        let mut path = null_mut();
        GdipCreatePath(FillModeAlternate, &mut path);
        for (ax, ay, from) in [(x, y, 180.0), (x + w - d, y, 270.0), (x + w - d, y + h - d, 0.0), (x, y + h - d, 90.0)] {
            GdipAddPathArc(path, ax, ay, d, d, from, 90.0);
        }
        GdipClosePathFigure(path);
        if ring > 0.0 {
            let mut pen = null_mut();
            GdipCreatePen1(argb_u8(color, alpha), ring, UnitPixel, &mut pen);
            GdipDrawPath(g, pen, path);
            GdipDeletePen(pen);
        } else {
            let mut br = null_mut();
            GdipCreateSolidFill(argb_u8(color, alpha), &mut br);
            GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
            GdipFillPath(g, br.cast(), path);
            GdipSetPixelOffsetMode(g, PixelOffsetModeNone);
            GdipDeleteBrush(br.cast());
        }
        GdipDeletePath(path);
    }
}
