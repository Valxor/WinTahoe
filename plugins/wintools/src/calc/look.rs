//! The calculator in WinTahoe: round keys, the operators in orange at the right, the sum in large figures without a box.
use super::ui::*;
use crate::{frame, gui::*};

const GAP: i32 = 8;
const PAD: i32 = 14;
const HISTORY_W: i32 = 190;

/// How the key `k`, number `i` of the common keys, is painted.
pub(super) fn kind(k: &str, i: usize) -> usize {
    if !frame::on() {
        return if k == "=" { KIND_ACCENT } else if i >= BASE.len() { KIND_FLAT } else { 0 };
    }
    match k {
        "/" | "*" | "-" | "+" | "=" => KIND_OPER,
        _ if i >= BASE.len() => KIND_FLAT,
        k if k == "." || k == "±" || k.chars().all(|c| c.is_ascii_digit()) => KIND_DIGIT,
        _ => KIND_FUNC,
    }
}

/// The larger letters of a key.
pub(super) fn face(key: HWND, k: &str) {
    if frame::on() {
        let big = matches!(k, "/" | "*" | "-" | "+" | "=");
        send(key, WM_SETFONT, font("Segoe UI", if big { 17 } else { 13 }) as usize, 0);
        if k.is_empty() { set_kind(key, KIND_FUNC) }
    }
}

/// The window of a mode, logical px.
pub(super) fn size(mode: Mode) -> (i32, i32) {
    match mode {
        Mode::Standard => (530, 620),
        Mode::Scientific => (790, 620),
        Mode::Programmer => (790, 690),
        Mode::Converter => (470, 330),
    }
}

/// What a key shows for the sign it types.
pub fn sign(k: &str) -> &str {
    match k {
        "/" => "÷",
        "*" => "×",
        "-" => "−",
        "sqrt" => "√",
        "^" => "xʸ",
        "." => ",",
        k => k,
    }
}

pub(super) fn layout(h: HWND) {
    let (cx, cy) = client(h);
    let (gap, pad, mode) = (px(GAP), px(PAD), MODE.get());
    let history = if mode == Mode::Converter { 0 } else { px(HISTORY_W) };
    let width = cx - 2 * pad - history;
    place(item(FIELD), pad, px(4), width, px(58));
    let mut top = px(70);
    if mode == Mode::Converter {
        let half = (width - gap) / 2;
        place(item(CAT), pad, top, width, px(200));
        place(item(FROM), pad, top + px(40), half, px(240));
        place(item(TO), pad + half + gap, top + px(40), half, px(240));
        place(item(RESULT), pad, top + px(88), width, px(48));
        return;
    }
    if mode == Mode::Programmer {
        place(item(BASES), pad, top, width, px(76));
        top += px(84);
    }
    let columns = if mode == Mode::Standard { 4 } else { 7 };
    let memory = px(34);
    for i in 0..4 {
        let w = (width + gap) / 4;
        place(item(KEY0 + BASE.len() + i as usize), pad + i * w, top, w - gap, memory);
    }
    top += memory + gap;
    let (kw, kh) = ((width + gap) / columns, (cy - top - pad + gap) / 6);
    let key = |id: usize, col: i32, row: i32, wide: i32| place(item(id), pad + col * kw, top + row * kh, wide * kw - gap, kh - gap);
    let left = columns - 4;
    for i in 0..24 {
        key(KEY0 + i as usize, left + i % 4, i / 4, 1);
    }
    for i in 0..12 {
        key(EXTRA0 + i as usize, i % 3, i / 3, 1);
    }
    key(ANGLE, 0, 4, 3);
    place(item(HISTORY), cx - history, px(10), history - pad, cy - px(10) - pad);
}
