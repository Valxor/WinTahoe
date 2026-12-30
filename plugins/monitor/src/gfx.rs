//! Drawing on Direct2D, in logical px.
use crate::icons::Pic;
use std::collections::HashMap;
use windows::{Win32::{Foundation::HWND, Graphics::{Direct2D::{Common::*, *}, DirectWrite::*, Dxgi::Common::*}}, core::{HSTRING, Interface, Result}};
use windows_numerics::Vector2;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct R {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

pub(crate) const fn r(x: f32, y: f32, w: f32, h: f32) -> R {
    R { x, y, w, h }
}

impl R {
    pub fn right(&self) -> f32 { self.x + self.w }
    pub fn bottom(&self) -> f32 { self.y + self.h }
    pub fn has(&self, p: (f32, f32)) -> bool { p.0 >= self.x && p.0 < self.right() && p.1 >= self.y && p.1 < self.bottom() }
    pub fn inset(&self, dx: f32, dy: f32) -> R { r(self.x + dx, self.y + dy, self.w - 2.0 * dx, self.h - 2.0 * dy) }
}

/// A colour: red, green, blue, opacity, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct C(pub f32, pub f32, pub f32, pub f32);

impl C {
    pub fn hex(v: u32) -> C { C((v >> 16 & 255) as f32 / 255.0, (v >> 8 & 255) as f32 / 255.0, (v & 255) as f32 / 255.0, 1.0) }
    /// From a COLORREF (blue in the high byte).
    pub fn of(v: u32) -> C { C((v & 255) as f32 / 255.0, (v >> 8 & 255) as f32 / 255.0, (v >> 16 & 255) as f32 / 255.0, 1.0) }
    pub fn a(self, a: f32) -> C { C(self.0, self.1, self.2, self.3 * a) }
    fn d(self) -> D2D1_COLOR_F { D2D1_COLOR_F { r: self.0, g: self.1, b: self.2, a: self.3 } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum At { Left, Mid, Right }

pub(crate) const NORMAL: i32 = 400;
pub(crate) const SEMI: i32 = 600;

fn rf(q: R) -> D2D_RECT_F {
    D2D_RECT_F { left: q.x, top: q.y, right: q.right(), bottom: q.bottom() }
}

fn round(q: R, k: f32) -> D2D1_ROUNDED_RECT {
    let k = k.min(q.w / 2.0).min(q.h / 2.0);
    D2D1_ROUNDED_RECT { rect: rf(q), radiusX: k, radiusY: k }
}

fn v(x: f32, y: f32) -> Vector2 {
    Vector2 { X: x, Y: y }
}

struct Target {
    rt: ID2D1HwndRenderTarget,
    brush: ID2D1SolidColorBrush,
    pics: HashMap<String, ID2D1Bitmap>,
}

pub(crate) struct Gfx {
    d2: ID2D1Factory,
    dw: IDWriteFactory,
    t: Option<Target>,
    formats: HashMap<(i32, i32, At, bool), IDWriteTextFormat>,
    face: HSTRING,
    glyphs: HSTRING,
}

impl Gfx {
    pub fn new() -> Result<Gfx> {
        unsafe {
            Ok(Gfx {
                d2: D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?,
                dw: DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?,
                t: None,
                formats: HashMap::new(),
                face: winrust_common::style::ui_face().into(),
                glyphs: winrust_common::style::icon_face().into(),
            })
        }
    }

    /// Begins a frame over the whole window, `w` x `h` px at `dpi`. False: nothing can be drawn now.
    pub fn begin(&mut self, hwnd: isize, w: u32, h: u32, dpi: f32, ground: C) -> bool {
        if self.t.is_none() {
            self.t = unsafe { self.target(hwnd, w, h) }.ok();
        }
        let Some(t) = &self.t else { return false };
        unsafe {
            let size = D2D_SIZE_U { width: w, height: h };
            if t.rt.GetPixelSize() != size { let _ = t.rt.Resize(&size); }
            t.rt.SetDpi(dpi, dpi);
            t.rt.BeginDraw();
            t.rt.Clear(Some(&ground.d()));
        }
        true
    }

    unsafe fn target(&self, hwnd: isize, w: u32, h: u32) -> Result<Target> {
        unsafe {
            let hp = D2D1_HWND_RENDER_TARGET_PROPERTIES { hwnd: HWND(hwnd as *mut _), pixelSize: D2D_SIZE_U { width: w, height: h }, presentOptions: D2D1_PRESENT_OPTIONS_NONE };
            let rt = self.d2.CreateHwndRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES::default(), &hp)?;
            rt.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            let brush = rt.CreateSolidColorBrush(&C(0.0, 0.0, 0.0, 1.0).d(), None)?;
            Ok(Target { rt, brush, pics: HashMap::new() })
        }
    }

    /// Shows the frame. False: the graphics card was reset, the frame has to be drawn again.
    pub fn end(&mut self) -> bool {
        let ok = self.t.as_ref().is_none_or(|t| unsafe { t.rt.EndDraw(None, None) }.is_ok());
        if !ok { self.t = None; }
        ok
    }

    fn with(&self, c: C, f: impl FnOnce(&ID2D1HwndRenderTarget, &ID2D1SolidColorBrush)) {
        if let Some(t) = &self.t {
            unsafe { t.brush.SetColor(&c.d()) };
            f(&t.rt, &t.brush);
        }
    }

    pub fn fill(&self, q: R, radius: f32, c: C) {
        if q.w > 0.0 && q.h > 0.0 {
            self.with(c, |rt, b| unsafe { rt.FillRoundedRectangle(&round(q, radius), b) });
        }
    }

    pub fn stroke(&self, q: R, radius: f32, c: C, width: f32) {
        self.with(c, |rt, b| unsafe { rt.DrawRoundedRectangle(&round(q.inset(width / 2.0, width / 2.0), radius), b, width, None) });
    }

    pub fn line(&self, a: (f32, f32), z: (f32, f32), c: C, width: f32) {
        self.with(c, |rt, b| unsafe { rt.DrawLine(v(a.0, a.1), v(z.0, z.1), b, width, None) });
    }

    pub fn disc(&self, x: f32, y: f32, radius: f32, c: C) {
        self.with(c, |rt, b| unsafe { rt.FillEllipse(&D2D1_ELLIPSE { point: v(x, y), radiusX: radius, radiusY: radius }, b) });
    }

    pub fn clip(&self, q: R) {
        if let Some(t) = &self.t { unsafe { t.rt.PushAxisAlignedClip(&rf(q), D2D1_ANTIALIAS_MODE_ALIASED) }; }
    }

    pub fn unclip(&self) {
        if let Some(t) = &self.t { unsafe { t.rt.PopAxisAlignedClip() }; }
    }

    fn format(&mut self, size: f32, weight: i32, at: At, glyph: bool) -> Option<IDWriteTextFormat> {
        let key = ((size * 4.0) as i32, weight, at, glyph);
        if !self.formats.contains_key(&key) {
            let f = unsafe { self.make_format(size, weight, at, glyph) }.ok()?;
            self.formats.insert(key, f);
        }
        self.formats.get(&key).cloned()
    }

    unsafe fn make_format(&self, size: f32, weight: i32, at: At, glyph: bool) -> Result<IDWriteTextFormat> {
        unsafe {
            let face = if glyph { &self.glyphs } else { &self.face };
            let f = self.dw.CreateTextFormat(face, None, DWRITE_FONT_WEIGHT(weight), DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, size, &HSTRING::from("fr-fr"))?;
            f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
            f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
            f.SetTextAlignment(match at { At::Left => DWRITE_TEXT_ALIGNMENT_LEADING, At::Mid => DWRITE_TEXT_ALIGNMENT_CENTER, At::Right => DWRITE_TEXT_ALIGNMENT_TRAILING })?;
            if !glyph {
                let dots = self.dw.CreateEllipsisTrimmingSign(&f)?;
                f.SetTrimming(&DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, delimiter: 0, delimiterCount: 0 }, &dots)?;
            }
            Ok(f)
        }
    }

    /// One line in the middle of `q`'s height; what does not fit ends in "…".
    pub fn text(&mut self, s: &str, q: R, size: f32, weight: i32, at: At, c: C) {
        let Some(f) = self.format(size, weight, at, false) else { return };
        let s: Vec<u16> = s.encode_utf16().collect();
        self.with(c, |rt, b| unsafe { rt.DrawText(&s, &f, &rf(q), b, D2D1_DRAW_TEXT_OPTIONS_CLIP, DWRITE_MEASURING_MODE_NATURAL) });
    }

    /// A glyph of the icon font in the middle of `q`.
    pub fn glyph(&mut self, g: &str, q: R, size: f32, c: C) {
        let Some(f) = self.format(size, NORMAL, At::Mid, true) else { return };
        let s: Vec<u16> = g.encode_utf16().collect();
        self.with(c, |rt, b| unsafe { rt.DrawText(&s, &f, &rf(q), b, D2D1_DRAW_TEXT_OPTIONS_NONE, DWRITE_MEASURING_MODE_NATURAL) });
    }

    pub fn width(&mut self, s: &str, size: f32, weight: i32) -> f32 {
        let Some(f) = self.format(size, weight, At::Left, false) else { return 0.0 };
        let s: Vec<u16> = s.encode_utf16().collect();
        unsafe {
            let mut m = DWRITE_TEXT_METRICS::default();
            match self.dw.CreateTextLayout(&s, &f, 4000.0, 100.0) {
                Ok(l) if l.GetMetrics(&mut m).is_ok() => m.widthIncludingTrailingWhitespace,
                _ => 0.0,
            }
        }
    }

    pub fn picture(&mut self, key: &str, p: &Pic, q: R) {
        let Some(t) = &mut self.t else { return };
        unsafe {
            if !t.pics.contains_key(key) {
                let props = D2D1_BITMAP_PROPERTIES { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0 };
                let Ok(b) = t.rt.CreateBitmap(D2D_SIZE_U { width: p.size, height: p.size }, Some(p.px.as_ptr().cast()), p.size * 4, &props) else { return };
                t.pics.insert(key.to_string(), b);
            }
            t.rt.DrawBitmap(&t.pics[key], Some(&rf(q)), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
        }
    }

    /// The line of `vals` (0 to `max`, oldest first, `span` of them fill the width) over a fade of its colour.
    pub fn graph(&self, vals: &[f32], span: usize, max: f32, q: R, c: C, fade: bool) {
        if vals.len() >= 2 && span >= 2 && self.t.is_some() {
            let _ = unsafe { self.try_graph(vals, span, max.max(0.001), q, c, fade) };
        }
    }

    unsafe fn try_graph(&self, vals: &[f32], span: usize, max: f32, q: R, c: C, fade: bool) -> Result<()> {
        let Some(t) = &self.t else { return Ok(()) };
        let step = q.w / (span - 1) as f32;
        let x0 = q.right() - step * (vals.len() - 1) as f32;
        let pt = |i: usize| (x0 + step * i as f32, q.bottom() - (vals[i] / max).clamp(0.0, 1.0) * q.h);
        let path = |closed: bool| -> Result<ID2D1PathGeometry> {
            unsafe {
                let g = self.d2.CreatePathGeometry()?;
                let s = g.Open()?;
                let first = pt(0);
                s.BeginFigure(if closed { v(first.0, q.bottom()) } else { v(first.0, first.1) }, if closed { D2D1_FIGURE_BEGIN_FILLED } else { D2D1_FIGURE_BEGIN_HOLLOW });
                if closed { s.AddLine(v(first.0, first.1)); }
                for i in 1..vals.len() {
                    // level at both ends of each step: smooth, and never above or below the values
                    let ((ax, ay), (bx, by)) = (pt(i - 1), pt(i));
                    let mid = (ax + bx) / 2.0;
                    s.AddBezier(&D2D1_BEZIER_SEGMENT { point1: v(mid, ay), point2: v(mid, by), point3: v(bx, by) });
                }
                if closed { s.AddLine(v(q.right(), q.bottom())); }
                s.EndFigure(if closed { D2D1_FIGURE_END_CLOSED } else { D2D1_FIGURE_END_OPEN });
                s.Close()?;
                Ok(g)
            }
        };
        unsafe {
            if fade {
                let stops = [D2D1_GRADIENT_STOP { position: 0.0, color: c.a(0.42).d() }, D2D1_GRADIENT_STOP { position: 1.0, color: c.a(0.03).d() }];
                let stops = t.rt.CreateGradientStopCollection(&stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)?;
                let b = t.rt.CreateLinearGradientBrush(&D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: v(0.0, q.y), endPoint: v(0.0, q.bottom()) }, None, &stops)?;
                t.rt.FillGeometry(&path(true)?, &b.cast::<ID2D1Brush>()?, None);
            }
            t.brush.SetColor(&c.d());
            t.rt.DrawGeometry(&path(false)?, &t.brush, 1.8, None);
        }
        Ok(())
    }
}
