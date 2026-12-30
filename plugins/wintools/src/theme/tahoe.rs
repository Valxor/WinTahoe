//! The buttons of WinTahoe: capsules without an outline, tabs as capsules, the calculator's round keys.
use super::{fill, label, tab_cross};
use crate::{anim::mix, draw, gdip, gui::*};
use windows_sys::Win32::{Graphics::Gdi::*, UI::Shell::{DefSubclassProc, SetWindowSubclass}};
use winrust_common::style::pal;

const ORANGE: u32 = 0x00_0A_9F_FF; // the operators of the calculator

/// Paints a push button whole; None leaves it to the other styles' drawing.
pub(super) fn button(c: &NMCUSTOMDRAW, kind: usize, caption: &str, level: f32, pressed: bool, active: bool) -> Option<LRESULT> {
    let p = pal();
    let (r, tall) = (c.rc, c.rc.bottom - c.rc.top);
    let off = c.uItemState & CDIS_DISABLED != 0;
    let shade = |k: f32| mix(p.bg, p.text, k);
    let centre = DT_CENTER | DT_NOPREFIX | DT_END_ELLIPSIS;
    fill(c.hdc, &r, p.bg);
    match kind {
        KIND_TAB => {
            if active || level > 0.0 {
                gdip::round_fill(c.hdc, r, shade(if active { 0.13 } else { 0.07 * level }), tall);
            }
            let cross = tab_cross(r.right - r.left, active);
            let ink = if active { p.text } else { mix(p.dim, p.text, level) };
            label(c.hdc, caption, RECT { left: r.left + px(14), right: r.right - px(if cross { 30 } else { 8 }), ..r }, ink, DT_LEFT | DT_NOPREFIX | DT_END_ELLIPSIS);
            if cross && (active || level > 0.0) {
                draw::glyph(c.hdc, "\u{E8BB}", RECT { left: r.right - px(30), right: r.right - px(10), ..r }, p.dim, 6);
            }
        }
        KIND_MENU => {
            gdip::round_fill(c.hdc, r, shade(0.10 + 0.07 * level), tall);
            label(c.hdc, caption, RECT { left: r.left + px(16), ..r }, p.text, DT_LEFT | DT_NOPREFIX);
            draw::glyph(c.hdc, "\u{E70D}", RECT { left: r.right - px(26), right: r.right - px(10), ..r }, p.dim, 6);
        }
        KIND_FLAT | KIND_FLAT_STRIP => {
            let t = if pressed { 1.0 } else { level };
            if t > 0.0 {
                gdip::round_fill(c.hdc, r, shade(0.12 * t), tall);
            }
            label(c.hdc, caption, r, if off { shade(0.35) } else { p.text }, centre);
        }
        KIND_DIGIT | KIND_FUNC | KIND_OPER => {
            let rest = match kind {
                KIND_DIGIT => shade(0.22),
                KIND_FUNC => shade(0.11),
                _ => ORANGE,
            };
            let back = mix(rest, p.text, if pressed { 0.35 } else { 0.12 * level });
            gdip::round_fill(c.hdc, r, back, tall);
            label(c.hdc, crate::calc::sign(caption), r, if kind == KIND_OPER { 0xFF_FFFF } else { p.text }, centre);
        }
        KIND_ACCENT => {
            gdip::round_fill(c.hdc, r, mix(p.accent, p.text, if pressed { 0.25 } else { 0.12 * level }), tall);
            label(c.hdc, caption, r, draw::on(p.accent), centre);
        }
        _ => {
            let back = shade(if pressed { 0.24 } else { 0.11 + 0.06 * level });
            if c.uItemState & CDIS_FOCUS != 0 {
                gdip::panel(c.hdc, r, back, Some(p.accent), tall);
            } else {
                gdip::round_fill(c.hdc, r, back, tall);
            }
            label(c.hdc, caption, r, if off { shade(0.35) } else { p.text }, centre);
        }
    }
    Some(CDRF_SKIPDEFAULT as LRESULT)
}

/// A drop-down list becomes a capsule with an arrow; one that takes typed text stays as it is.
pub(super) fn combo(h: HWND) {
    if crate::frame::on() && unsafe { GetWindowLongW(h, GWL_STYLE) } & 3 == CBS_DROPDOWNLIST {
        send(h, CB_SETITEMHEIGHT, usize::MAX, px(24) as isize); // -1: the box itself, not its rows
        unsafe { SetWindowSubclass(h, Some(combo_proc), 3, 0) };
    }
}

unsafe extern "system" fn combo_proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM, _: usize, _: usize) -> LRESULT {
    match msg {
        WM_ERASEBKGND => return 1,
        WM_PAINT => {
            draw::paint(h, |dc, r| {
                let p = pal();
                fill(dc, &r, p.bg);
                let back = mix(p.bg, p.text, 0.11);
                let tall = r.bottom - r.top;
                if unsafe { GetFocus() } == h {
                    gdip::panel(dc, r, back, Some(mix(p.bg, p.accent, 0.7)), tall);
                } else {
                    gdip::round_fill(dc, r, back, tall);
                }
                unsafe { SelectObject(dc, super::ui_font()) };
                label(dc, &text(h), RECT { left: r.left + px(14), right: r.right - px(28), ..r }, p.text, DT_LEFT | DT_NOPREFIX | DT_END_ELLIPSIS);
                draw::glyph(dc, "\u{E70D}", RECT { left: r.right - px(28), right: r.right - px(10), ..r }, p.dim, 6);
            });
            return 0;
        }
        CB_SETCURSEL | WM_SETFOCUS | WM_KILLFOCUS | WM_COMMAND => {
            let done = unsafe { DefSubclassProc(h, msg, wp, lp) };
            unsafe { InvalidateRect(h, std::ptr::null(), 0) }; // Windows paints it at once in its own look
            return done;
        }
        _ => {}
    }
    unsafe { DefSubclassProc(h, msg, wp, lp) }
}
