//! The rows of the lists in WinTahoe: taller, a round selection in the accent colour, every other row a shade lighter.
use super::{fill, ui_font};
use crate::{anim::mix, frame, gdip, gui::*};
use windows_sys::Win32::Graphics::Gdi::*;
use winrust_common::style::pal;

const ROW: i32 = 28;

/// What a tool adds to its tree and its list. The last argument of both is the text colour of a selected row.
#[derive(Clone, Copy)]
pub struct Skin {
    /// The colour behind the tree.
    pub back: fn() -> u32,
    /// The picture of a tree item: where, whether it is a root, its name.
    pub mark: fn(HDC, RECT, bool, &str, Option<u32>),
    /// A cell of the list: where, row, column, text. false: draw it as always.
    pub cell: fn(HDC, RECT, usize, usize, &str, Option<u32>) -> bool,
}

thread_local!(static SKIN: std::cell::Cell<Option<Skin>> = const { std::cell::Cell::new(None) });

pub fn set_skin(s: Skin) {
    SKIN.set(Some(s));
}

/// Only the tool's own window has it, not its dialogs.
fn skin(control: HWND) -> Option<Skin> {
    SKIN.get().filter(|_| frame::on() && frame::decor(unsafe { GetParent(control) }).is_some())
}

pub(super) fn tree_back(tree: HWND) -> u32 {
    skin(tree).map_or(pal().bg, |s| (s.back)())
}

fn is(h: HWND, class: &str) -> bool {
    let mut name = [0u16; 16];
    unsafe { GetClassNameW(h, name.as_mut_ptr(), 16) };
    from_w(&name).eq_ignore_ascii_case(class)
}

/// A list view's rows are as tall as its small pictures: an empty one a pixel wide makes them so.
pub(super) fn roomy(list: HWND) {
    if frame::on() && send(list, LVM_GETIMAGELIST, LVSIL_SMALL as usize, 0) == 0 {
        let pictures = unsafe { ImageList_Create(1, px(ROW), ILC_COLOR32, 1, 1) };
        send(list, LVM_SETIMAGELIST, LVSIL_SMALL as usize, pictures);
    }
}

pub(super) fn roomy_tree(tree: HWND) {
    if frame::on() {
        unsafe {
            let s = GetWindowLongW(tree, GWL_STYLE) as u32;
            SetWindowLongW(tree, GWL_STYLE, ((s & !TVS_HASLINES) | TVS_FULLROWSELECT) as i32);
        }
        send(tree, TVM_SETITEMHEIGHT, px(ROW) as usize, 0);
    }
}

/// NM_CUSTOMDRAW of a list; None = not ours to draw.
pub(super) fn draw(lp: LPARAM) -> Option<LRESULT> {
    let c = unsafe { &*(lp as *const NMCUSTOMDRAW) };
    if !frame::on() {
        return None;
    }
    if is(c.hdr.hwndFrom, "systreeview32") {
        return match c.dwDrawStage {
            CDDS_PREPAINT => Some(CDRF_NOTIFYITEMDRAW as LRESULT),
            CDDS_ITEMPREPAINT if send(c.hdr.hwndFrom, TVM_GETIMAGELIST, TVSIL_NORMAL as usize, 0) == 0 => {
                branch(c.hdr.hwndFrom, c.hdc, c.dwItemSpec as HTREEITEM);
                Some(CDRF_SKIPDEFAULT as LRESULT)
            }
            _ => None,
        };
    }
    if !is(c.hdr.hwndFrom, "syslistview32") {
        return None;
    }
    match c.dwDrawStage {
        CDDS_PREPAINT => Some((CDRF_NOTIFYITEMDRAW | CDRF_NOTIFYPOSTPAINT) as LRESULT),
        // Windows' dark theme draws lines between the columns all the way down
        CDDS_POSTPAINT => {
            below(c.hdr.hwndFrom, c.hdc);
            None
        }
        CDDS_ITEMPREPAINT => {
            row(c.hdr.hwndFrom, c.hdc, c.dwItemSpec);
            Some(CDRF_SKIPDEFAULT as LRESULT)
        }
        _ => None,
    }
}

fn below(list: HWND, dc: HDC) {
    let mut r: RECT = unsafe { std::mem::zeroed() };
    unsafe { GetClientRect(list, &mut r) };
    let header = send(list, LVM_GETHEADER, 0, 0) as HWND;
    let mut h: RECT = unsafe { std::mem::zeroed() };
    unsafe { GetClientRect(header, &mut h) };
    r.top = h.bottom;
    let count = send(list, LVM_GETITEMCOUNT, 0, 0);
    if count > 0 {
        let mut last: RECT = unsafe { std::mem::zeroed() };
        send(list, LVM_GETITEMRECT, count as usize - 1, &mut last as *mut _ as isize);
        r.top = last.bottom.max(r.top);
    }
    if r.top < r.bottom {
        fill(dc, &r, pal().bg);
    }
}

/// The colours of a selected row: behind it, its text.
fn chosen(focused: bool) -> (u32, u32) {
    let p = pal();
    if focused { (p.accent, crate::draw::on(p.accent)) } else { (mix(p.bg, p.text, 0.18), p.text) }
}

/// An item of a tree without pictures: the arrow, the name and the round selection.
fn branch(tree: HWND, dc: HDC, item: HTREEITEM) {
    let (p, mut b) = (pal(), [0u16; 512]);
    let rect = |text: usize| {
        let mut r: RECT = unsafe { std::mem::zeroed() };
        unsafe { *(&mut r as *mut RECT as *mut HTREEITEM) = item }; // the message takes the item where it puts the rectangle
        send(tree, TVM_GETITEMRECT, text, &mut r as *mut _ as isize);
        r
    };
    let (line, name) = (rect(0), rect(1));
    let mut it: TVITEMW = unsafe { std::mem::zeroed() };
    (it.mask, it.hItem, it.pszText, it.cchTextMax) = (TVIF_TEXT | TVIF_CHILDREN | TVIF_STATE, item, b.as_mut_ptr(), 512);
    it.stateMask = TVIS_SELECTED | TVIS_EXPANDED;
    send(tree, TVM_GETITEMW, 0, &mut it as *mut _ as isize);
    fill(dc, &line, tree_back(tree));
    let (mut ink, mut arrow, mut over) = (p.text, p.dim, None);
    if it.state & TVIS_SELECTED != 0 {
        let (back, on) = chosen(unsafe { GetFocus() } == tree);
        gdip::round_fill(dc, RECT { left: line.left + px(6), right: line.right - px(6), ..line }, back, px(14));
        (ink, arrow, over) = (on, on, Some(on));
    }
    if it.cChildren != 0 {
        let sign = if it.state & TVIS_EXPANDED != 0 { "\u{E70D}" } else { "\u{E76C}" };
        crate::draw::glyph(dc, sign, RECT { left: name.left - px(18), right: name.left - px(2), ..line }, arrow, 7);
    }
    let (name_is, mut x) = (from_w(&b), name.left + px(4));
    if let Some(s) = skin(tree) {
        let y = (line.top + line.bottom) / 2;
        let root = tree_next(tree, TVGN_PARENT, item) == 0;
        (s.mark)(dc, RECT { left: x - px(2), right: x + px(18), top: y - px(10), bottom: y + px(10) }, root, &name_is, over);
        x += px(26);
    }
    unsafe { SelectObject(dc, ui_font()) };
    super::label(dc, &name_is, RECT { left: x, right: line.right - px(12), ..line }, ink, DT_LEFT | DT_NOPREFIX | DT_END_ELLIPSIS);
}

fn row(list: HWND, dc: HDC, i: usize) {
    let p = pal();
    let mut r: RECT = unsafe { std::mem::zeroed() };
    r.left = LVIR_BOUNDS as i32;
    send(list, LVM_GETITEMRECT, i, &mut r as *mut _ as isize);
    let mut all: RECT = unsafe { std::mem::zeroed() };
    unsafe { GetClientRect(list, &mut all) };
    let band = RECT { left: all.left + px(6), right: all.right - px(6), top: r.top, bottom: r.bottom };
    let picked = send(list, LVM_GETITEMSTATE, i, LVIS_SELECTED as isize) != 0;
    let focused = unsafe { GetFocus() } == list;
    fill(dc, &RECT { left: all.left, right: all.right, ..r }, p.bg);
    let (ink, dim) = if picked {
        let (back, ink) = chosen(focused);
        gdip::round_fill(dc, band, back, px(14));
        (ink, mix(back, ink, 0.85))
    } else {
        if i % 2 == 1 {
            gdip::round_fill(dc, band, mix(p.bg, p.text, 0.035), px(14));
        }
        (p.text, mix(p.bg, p.text, 0.68))
    };
    let header = send(list, LVM_GETHEADER, 0, 0) as HWND;
    unsafe { SelectObject(dc, ui_font()) };
    for col in 0..send(header, HDM_GETITEMCOUNT, 0, 0).max(0) {
        let mut b = [0u16; 512];
        let mut it: LVITEMW = unsafe { std::mem::zeroed() };
        (it.iSubItem, it.pszText, it.cchTextMax) = (col as i32, b.as_mut_ptr(), 512);
        send(list, LVM_GETITEMTEXTW, i, &mut it as *mut _ as isize);
        // the whole column, not the label only: from the header, moved as far as the list is
        let mut h: RECT = unsafe { std::mem::zeroed() };
        send(header, HDM_GETITEMRECT, col as usize, &mut h as *mut _ as isize);
        let scrolled = all.left - unsafe { offset(header, list) };
        let cell = RECT { left: h.left - scrolled + px(14), right: h.right - scrolled - px(6), ..r };
        let s = from_w(&b);
        if skin(list).is_some_and(|k| (k.cell)(dc, cell, i, col as usize, &s, picked.then_some(ink))) {
            unsafe { SelectObject(dc, ui_font()) };
            continue;
        }
        super::label(dc, &s, cell, if col == 0 { ink } else { dim }, DT_LEFT | DT_NOPREFIX | DT_END_ELLIPSIS);
    }
}

/// Where the left edge of `child` is in `parent`: a list scrolled sideways moves its header.
unsafe fn offset(child: HWND, parent: HWND) -> i32 {
    unsafe {
        let mut p = POINT { x: 0, y: 0 };
        MapWindowPoints(child, parent, &mut p, 1);
        p.x
    }
}
