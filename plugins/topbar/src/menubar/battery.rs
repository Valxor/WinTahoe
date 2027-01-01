//! The battery of the menu bar as on a Mac: a thin outline with the charge inside it, a bolt over it while it charges, and the
//! percentage beside it in the bar's own font.
use super::*;
use i18n::Lang;
use windows_sys::Win32::Graphics::GdiPlus::{FillModeAlternate, GdipFillPolygon, PointF};

const WHITE: u32 = 0x00FF_FFFF;
const LINE: u32 = 0x007A_7A7A; // the outline and the contact, on the black layer: brighter is more ink
/// A bolt in a box of 1 x 1.
const BOLT: [(f32, f32); 6] = [(0.62, 0.0), (0.08, 0.58), (0.46, 0.58), (0.36, 1.0), (0.92, 0.4), (0.54, 0.4)];
const BODY: (f32, f32) = (24.0, 12.0); // logical px, without the contact
const INSET: f32 = 2.0; // from the outside of the outline to the charge

/// The percentage as it is written in `lang`.
fn written(pct: i32, lang: Lang) -> String {
    let n = pct.clamp(0, 100);
    match lang {
        Lang::Tr => format!("%{n}"),
        Lang::Fr | Lang::De | Lang::Es | Lang::Cs | Lang::Ru | Lang::Uk => format!("{n}\u{A0}%"),
        _ => format!("{n}%"),
    }
}

/// What stands beside it: nothing with the percentage switched off.
fn label() -> String {
    if opt(Opt::NoBatteryPct) != 0 { String::new() } else { written(BAT.get().0, i18n::lang()) }
}

/// How far the charge reaches in the `w` px there are for it: a sliver even when it is nearly empty.
fn charge(pct: i32, w: f32, u: f32) -> f32 {
    (w * pct.clamp(0, 100) as f32 / 100.0).max(2.0 * u).round()
}

unsafe fn text_px(dc: HDC, font: HFONT) -> i32 {
    let s = label();
    if s.is_empty() { 0 } else { text_size(dc, font, &s).0 + sc(5) }
}

/// The width of the item in the bar, its text in `font`.
pub(super) unsafe fn width(dc: HDC, font: HFONT) -> i32 {
    text_px(dc, font) + (BODY.0 * SCALE.get()).ceil() as i32 + sc(18)
}

/// Draws it `h` px high from `left` on.
pub(super) unsafe fn draw(dc: HDC, left: i32, h: i32, font: HFONT) {
    let u = SCALE.get();
    let (pct, charging) = BAT.get();
    let text_w = text_px(dc, font);
    let from = left + sc(7);
    if text_w > 0 {
        SelectObject(dc, font);
        text(dc, &label(), RECT { left: from, top: 0, right: from + text_w, bottom: h }, WHITE, DT_LEFT | DT_NOCLIP);
    }
    // whole pixels: the thin outline stays sharp
    let (w, tall) = ((BODY.0 * u).round(), (BODY.1 * u).round());
    let (x, y) = ((from + text_w) as f32, ((h as f32 - tall) / 2.0).round());
    let line = u.round().max(1.0);
    mac::fill_round(dc, x, y, w, tall, 3.8 * u, LINE, 1.0);
    mac::fill_round(dc, x + line, y + line, w - 2.0 * line, tall - 2.0 * line, 3.8 * u - line, 0, 1.0);
    mac::fill_round(dc, x + w + line, y + tall / 2.0 - 2.0 * u, 1.5 * u, 4.0 * u, 0.75 * u, LINE, 1.0);
    let gap = (INSET * u).round().max(line + 1.0);
    let full = charge(pct, w - 2.0 * gap, u);
    mac::fill_round(dc, x + gap, y + gap, full, tall - 2.0 * gap, (3.8 * u - gap).max(1.0).min(full / 2.0), WHITE, 1.0);
    if charging {
        // a dark edge around the bolt, so that it is seen over the charge as well as beside it
        let (bw, bh) = (8.5 * u, tall + 2.0 * u);
        let (bx, by) = (x + (w - bw) / 2.0, y - u);
        for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (-0.7, -0.7), (0.7, 0.7), (-0.7, 0.7), (0.7, -0.7)] {
            fill_bolt(dc, 0, bx + dx * 1.3 * u, by + dy * 1.3 * u, bw, bh);
        }
        fill_bolt(dc, WHITE, bx, by, bw, bh);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_percentage_is_written_as_the_language_does() {
        assert_eq!([Lang::En, Lang::Fr, Lang::Tr, Lang::Ja].map(|l| written(78, l)), ["78%", "78\u{A0}%", "%78", "78%"]);
        assert_eq!((written(-1, Lang::En), written(140, Lang::En)), ("0%".into(), "100%".into()));
    }

    #[test]
    fn the_charge_is_never_nothing_and_never_too_much() {
        assert_eq!((charge(0, 20.0, 1.0), charge(50, 20.0, 1.0), charge(100, 20.0, 1.0), charge(140, 20.0, 1.0)), (2.0, 10.0, 20.0, 20.0));
    }
}
