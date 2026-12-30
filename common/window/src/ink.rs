//! Drawing on a device context: anti-aliased shapes through GDI+, text through the common renderer.
use std::{ptr::null_mut, sync::Once};
use windows_sys::Win32::{Foundation::RECT, Graphics::{Gdi::*, GdiPlus::*}};
use winrust_common::style;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn argb(c: u32) -> u32 {
    0xFF00_0000 | ((c & 255) << 16) | (c & 0xFF00) | (c >> 16 & 255)
}

/// A device context and the DPI it is painted for. Sizes of text are logical px, rectangles device px.
#[derive(Clone, Copy)]
pub struct Ink {
    pub dc: HDC,
    pub dpi: i32,
}

impl Ink {
    pub fn new(dc: HDC, dpi: i32) -> Self {
        static ONCE: Once = Once::new();
        ONCE.call_once(|| unsafe {
            let (mut token, mut input): (usize, GdiplusStartupInput) = (0, std::mem::zeroed());
            input.GdiplusVersion = 1;
            GdiplusStartup(&mut token, &input, null_mut());
        });
        Ink { dc, dpi }
    }

    pub fn px(&self, v: i32) -> i32 {
        v * self.dpi / 96
    }

    pub fn fill(&self, r: RECT, colour: u32) {
        unsafe {
            let b = CreateSolidBrush(colour);
            FillRect(self.dc, &r, b);
            DeleteObject(b);
        }
    }

    /// `f` gets a graphics and the path of a rectangle with corners of diameter `d`.
    fn path(&self, r: RECT, d: i32, f: impl FnOnce(*mut GpGraphics, *mut GpPath)) {
        let (w, h) = ((r.right - r.left) as f32, (r.bottom - r.top) as f32);
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        unsafe {
            let mut g: *mut GpGraphics = null_mut();
            if GdipCreateFromHDC(self.dc, &mut g) != 0 || g.is_null() {
                return;
            }
            GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
            GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
            let mut p: *mut GpPath = null_mut();
            GdipCreatePath(FillModeAlternate, &mut p);
            let (x, y, d) = (r.left as f32, r.top as f32, (d as f32).min(w).min(h));
            if d < 1.0 {
                GdipAddPathRectangle(p, x, y, w, h);
            } else {
                GdipAddPathArc(p, x, y, d, d, 180.0, 90.0);
                GdipAddPathArc(p, x + w - d, y, d, d, 270.0, 90.0);
                GdipAddPathArc(p, x + w - d, y + h - d, d, d, 0.0, 90.0);
                GdipAddPathArc(p, x, y + h - d, d, d, 90.0, 90.0);
                GdipClosePathFigure(p);
            }
            f(g, p);
            GdipDeletePath(p);
            GdipDeleteGraphics(g);
        }
    }

    /// A rectangle with round corners; `d` is their diameter.
    pub fn round(&self, r: RECT, colour: u32, d: i32) {
        self.path(r, d, |g, p| unsafe {
            let mut b: *mut GpSolidFill = null_mut();
            GdipCreateSolidFill(argb(colour), &mut b);
            GdipFillPath(g, b.cast(), p);
            GdipDeleteBrush(b.cast());
        });
    }

    /// The outline of such a rectangle, `t` px thick, inside its bounds.
    pub fn ring(&self, r: RECT, colour: u32, d: i32, t: i32) {
        let i = t / 2;
        self.path(RECT { left: r.left + i, top: r.top + i, right: r.right - i, bottom: r.bottom - i }, d - t, |g, p| unsafe {
            let mut pen: *mut GpPen = null_mut();
            GdipCreatePen1(argb(colour), t as f32, UnitPixel, &mut pen);
            GdipDrawPath(g, pen, p);
            GdipDeletePen(pen);
        });
    }

    /// The middle of a bitmap, as large as fits, in `r` with round corners.
    pub fn picture(&self, bmp: HBITMAP, r: RECT, d: i32) {
        self.path(r, d, |g, p| unsafe {
            let mut image: *mut GpBitmap = null_mut();
            if GdipCreateBitmapFromHBITMAP(bmp, null_mut(), &mut image) != 0 || image.is_null() {
                return;
            }
            let (mut w, mut h) = (0u32, 0u32);
            GdipGetImageWidth(image.cast(), &mut w);
            GdipGetImageHeight(image.cast(), &mut h);
            let mut t: *mut GpTexture = null_mut();
            if w > 0 && h > 0 && GdipCreateTexture(image.cast(), WrapModeTileFlipXY, &mut t) == 0 {
                let (rw, rh) = ((r.right - r.left) as f32, (r.bottom - r.top) as f32);
                let k = (rw / w as f32).max(rh / h as f32);
                GdipSetInterpolationMode(g, InterpolationModeHighQualityBilinear);
                GdipTranslateTextureTransform(t, r.left as f32 + (rw - w as f32 * k) / 2.0, r.top as f32 + (rh - h as f32 * k) / 2.0, MatrixOrderPrepend);
                GdipScaleTextureTransform(t, k, k, MatrixOrderPrepend);
                GdipFillPath(g, t.cast(), p);
                GdipDeleteBrush(t.cast());
            }
            GdipDisposeImage(image.cast());
        });
    }

    fn font<R>(&self, face: &str, size: i32, weight: i32, f: impl FnOnce() -> R) -> R {
        unsafe {
            let font = CreateFontW(-self.px(size), 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 5, 0, wide(face).as_ptr());
            let old = SelectObject(self.dc, font);
            SetBkMode(self.dc, TRANSPARENT as i32);
            let v = f();
            SelectObject(self.dc, old);
            DeleteObject(font);
            v
        }
    }

    /// Text of `size` logical px; `format` is DrawText's.
    pub fn text(&self, s: &str, r: RECT, colour: u32, size: i32, weight: i32, format: u32) {
        self.font(style::ui_face(), size, weight, || unsafe { winrust_common::dwrite::draw_text(self.dc, s, r, colour, format | DT_NOPREFIX) });
    }

    /// One line, cut with an ellipsis, in the middle of the height of `r`.
    pub fn line(&self, s: &str, r: RECT, colour: u32, size: i32, weight: i32, align: u32) {
        self.text(s, r, colour, size, weight, align | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
    }

    pub fn width(&self, s: &str, size: i32, weight: i32) -> i32 {
        self.font(style::ui_face(), size, weight, || unsafe {
            let mut r = RECT::default();
            DrawTextW(self.dc, wide(s).as_ptr(), -1, &mut r, DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX);
            r.right + self.px(2) // the renderer draws a little wider than GDI measures
        })
    }

    /// A sign of the icon font in the middle of `r`.
    pub fn glyph(&self, sign: &str, r: RECT, colour: u32, size: i32) {
        self.font(style::icon_face(), size, 400, || unsafe { winrust_common::dwrite::draw_text(self.dc, sign, r, colour, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX) });
    }
}
