//! The battery of the menu bar with its percentage inside, as on a phone: the digits are cut out of the charge and drawn
//! over the empty part, so that they can be read at any level. Without the percentage it is the plain symbol.
use super::*;
use windows_sys::Win32::Graphics::GdiPlus::{FillModeAlternate, GdipFillPolygon, PointF};

const WHITE: u32 = 0x00FF_FFFF;
const EMPTY: u32 = 0x0060_6060; // the part with no charge, on the black layer
/// A bolt in a box of 1 x 1.
const BOLT: [(f32, f32); 6] = [(0.62, 0.0), (0.08, 0.58), (0.46, 0.58), (0.36, 1.0), (0.92, 0.4), (0.54, 0.4)];

/// The font of the digits.
unsafe fn font() -> HFONT {
    thread_local! { static KEPT: Cell<(HFONT, u64)> = const { Cell::new((null_mut(), 0)) }; }
    let key = key_of((SCALE.get().to_bits(), ui_face(), "battery"));
    let (old, k) = KEPT.get();
    if k == key {
        return old;
    }
    if !old.is_null() {
        DeleteObject(old);
    }
    // grey smoothing: how bright a pixel is becomes how much ink it gets
    let f = CreateFontW(-((11.0 * SCALE.get()).round() as i32).max(1), 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, ANTIALIASED_QUALITY as u32, 0, wide(ui_face()).as_ptr());
    KEPT.set((f, key));
    f
}

/// What stands inside: nothing with the percentage switched off.
fn digits() -> String {
    if opt(Opt::NoBatteryPct) != 0 { String::new() } else { BAT.get().0.clamp(0, 100).to_string() }
}

/// The body's width in px: `text` px of digits, and the bolt beside them.
fn body(text: i32, charging: bool, u: f32) -> f32 {
    if text == 0 { 22.0 * u } else { (text as f32 + if charging { 17.0 } else { 9.0 } * u).max(25.0 * u).round() }
}

/// How far the charge reaches in a body `w` px wide: a sliver even when it is nearly empty.
fn charge(pct: i32, w: f32, u: f32) -> f32 {
    (w * pct.clamp(0, 100) as f32 / 100.0).max(3.0 * u).round()
}

/// The width of the item in the bar.
pub(super) unsafe fn width(dc: HDC) -> i32 {
    let s = digits();
    let text = if s.is_empty() { 0 } else { text_size(dc, font(), &s).0 };
    body(text, BAT.get().1, SCALE.get()).ceil() as i32 + sc(16)
}

pub(super) unsafe fn draw(dc: HDC, left: i32, cy: f32) {
    let u = SCALE.get();
    let (pct, charging) = BAT.get();
    let s = digits();
    let number = font();
    let text = if s.is_empty() { 0 } else { text_size(dc, number, &s).0 };
    let x = left as f32 + (6.0 * u).round();
    let (w, h, round) = if text == 0 { (body(0, charging, u), 11.0 * u, 3.6 * u) } else { (body(text, charging, u), (14.0 * u).round(), 4.4 * u) };
    let y = if text == 0 { cy - h / 2.0 } else { (cy - h / 2.0).round() };
    let full = charge(pct, w, u);
    mac::fill_round(dc, x, y, w, h, round, EMPTY, 1.0);
    mac::fill_round(dc, x + w + 1.2 * u, cy - 2.0 * u, 1.6 * u, 4.0 * u, 0.8 * u, if pct >= 100 { WHITE } else { EMPTY }, 1.0);
    // the charge has the body's round corners on the left, and a straight edge where it ends
    let edge = (x + full) as i32;
    let saved = SaveDC(dc);
    GdiFlush();
    IntersectClipRect(dc, x as i32, y as i32 - 1, edge, (y + h) as i32 + 2);
    mac::fill_round(dc, x, y, w, h, round, WHITE, 1.0);
    RestoreDC(dc, saved);
    if text == 0 {
        if charging {
            mac::fill_round(dc, x + w / 2.0 - 0.9 * u, y + 2.0 * u, 1.8 * u, h - 4.0 * u, 0.9 * u, 0, 1.0);
        }
        return;
    }
    let bolt = if charging { 8.0 * u } else { 0.0 };
    let from = x + (w - text as f32 - bolt) / 2.0;
    let cell = |l: f32, wide: f32| RECT { left: l.round() as i32, top: y as i32, right: (l + wide).round() as i32, bottom: (y + h) as i32 };
    // black over the charge, white over the rest
    for (colour, l, r) in [(0, x as i32, edge), (WHITE, edge, (x + w) as i32 + 1)] {
        let saved = SaveDC(dc);
        IntersectClipRect(dc, l, y as i32, r, (y + h) as i32 + 1);
        SetTextColor(dc, colour);
        write(dc, number, &s, cell(from, text as f32));
        if charging {
            fill_bolt(dc, colour, from + text as f32 + 1.0 * u, y + 2.5 * u, 7.0 * u, h - 5.0 * u);
        }
        RestoreDC(dc, saved);
    }
}

unsafe fn fill_bolt(dc: HDC, colour: u32, x: f32, y: f32, w: f32, h: f32) {
    GdiFlush();
    let g = mac::canvas(dc);
    if g.is_null() {
        return;
    }
    let pts = BOLT.map(|(i, j)| PointF { X: x + i * w, Y: y + j * h });
    let mut brush: *mut GpSolidFill = null_mut();
    GdipCreateSolidFill(0xFF00_0000 | colour, &mut brush);
    GdipFillPolygon(g, brush as *mut GpBrush, pts.as_ptr(), pts.len() as i32, FillModeAlternate);
    GdipDeleteBrush(brush as *mut GpBrush);
    GdipDeleteGraphics(g);
}

unsafe fn write(dc: HDC, font: HFONT, s: &str, mut r: RECT) {
    SelectObject(dc, font);
    DrawTextW(dc, wide(s).as_ptr(), -1, &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_NOCLIP);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_body_grows_with_what_stands_in_it() {
        assert_eq!(body(0, true, 1.0), 22.0);
        assert_eq!(body(6, false, 1.0), body(13, false, 1.0), "one digit or two: the bar does not jump");
        assert!(body(19, false, 1.0) > body(13, false, 1.0));
        assert!(body(13, true, 1.0) > body(13, false, 1.0), "room for the bolt");
    }

    #[test]
    fn the_charge_is_never_nothing_and_never_too_much() {
        assert_eq!((charge(0, 25.0, 1.0), charge(50, 26.0, 1.0), charge(100, 25.0, 1.0), charge(140, 25.0, 1.0)), (3.0, 13.0, 25.0, 25.0));
    }
}
