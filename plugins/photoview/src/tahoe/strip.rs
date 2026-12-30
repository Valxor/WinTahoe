//! The strip under the picture: the folder's pictures in a row, the shown one in the middle. The small pictures come from the
//! Shell (it keeps them), made on a thread: only those in sight are asked for.
use crate::App;
use std::{cell::RefCell, collections::HashMap, os::windows::ffi::OsStrExt, path::PathBuf, sync::Mutex};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::DeleteObject, UI::WindowsAndMessaging::{PostMessageW, WM_APP}};
use winrust_common::style::{mix, pal};
use winrust_window::Ink;

pub(crate) const WM_THUMB: u32 = WM_APP + 9; // lparam = Box<(PathBuf, isize)>: the bitmap, 0 = none could be made
const SIDE: i32 = 56;
const STEP: i32 = 62;
const KEPT: usize = 400;

thread_local!(static THUMBS: RefCell<HashMap<PathBuf, isize>> = RefCell::new(HashMap::new()));
static WANTED: Mutex<(Vec<PathBuf>, bool)> = Mutex::new((Vec::new(), false)); // and whether the thread runs

/// The left edge of picture 0, px: the shown one is in the middle as far as the ends of the row allow.
fn origin(count: usize, idx: usize, cw: i32, dpi: i32) -> i32 {
    let step = STEP * dpi / 96;
    let (all, pad) = (count as i32 * step, 14 * dpi / 96);
    if all <= cw - 2 * pad {
        return (cw - all) / 2;
    }
    (cw / 2 - idx as i32 * step - step / 2).clamp(cw - pad - all, pad)
}

pub(super) fn hit(a: &App, cw: i32, _top: i32, x: i32) -> Option<usize> {
    let i = (x - origin(a.files.len(), a.idx, cw, a.dpi)).div_euclid(STEP * a.dpi / 96);
    usize::try_from(i).ok().filter(|&i| i < a.files.len())
}

/// Paints it and returns the pictures in sight without a small one, the nearest to the shown one last.
pub(super) fn paint(a: &App, ink: &Ink, cw: i32, top: i32, bottom: i32, hot: Option<usize>) -> Vec<PathBuf> {
    let p = pal();
    ink.fill(RECT { left: 0, top, right: cw, bottom }, p.bg);
    let (x0, step, side) = (origin(a.files.len(), a.idx, cw, a.dpi), ink.px(STEP), ink.px(SIDE));
    let first = ((-x0).max(0) / step) as usize;
    let mut missing = vec![];
    THUMBS.with_borrow(|thumbs| {
        for i in first..a.files.len() {
            let left = x0 + i as i32 * step + (step - side) / 2;
            if left > cw {
                break;
            }
            let y = top + (bottom - top - side) / 2;
            let r = RECT { left, top: y, right: left + side, bottom: y + side };
            match thumbs.get(&a.files[i]) {
                Some(&b) if b != 0 => ink.picture(b as _, r, ink.px(18)),
                Some(_) => ink.round(r, mix(p.bg, p.text, 0.10), ink.px(18)),
                None => {
                    ink.round(r, mix(p.bg, p.text, 0.06), ink.px(18));
                    missing.push((i.abs_diff(a.idx), a.files[i].clone()));
                }
            }
            if i == a.idx {
                ink.ring(RECT { left: r.left - ink.px(3), top: r.top - ink.px(3), right: r.right + ink.px(3), bottom: r.bottom + ink.px(3) }, p.accent, ink.px(24), ink.px(2).max(2));
            } else if hot == Some(i) {
                ink.ring(r, p.text, ink.px(18), ink.px(1).max(1));
            }
        }
    });
    missing.sort_by_key(|m| std::cmp::Reverse(m.0));
    missing.into_iter().map(|m| m.1).collect()
}

/// Asks for these and forgets what was asked before and is out of sight.
pub(super) fn want(h: HWND, paths: Vec<PathBuf>) {
    let mut w = WANTED.lock().unwrap_or_else(|e| e.into_inner());
    w.0 = paths;
    if w.0.is_empty() || w.1 {
        return;
    }
    w.1 = true;
    let h = h as isize;
    std::thread::spawn(move || {
        crate::decode::com_init();
        loop {
            let path = {
                let mut w = WANTED.lock().unwrap_or_else(|e| e.into_inner());
                match w.0.pop() {
                    Some(p) => p,
                    None => {
                        w.1 = false;
                        return;
                    }
                }
            };
            let b = make(&path).unwrap_or(0);
            let made = Box::into_raw(Box::new((path, b)));
            if unsafe { PostMessageW(h as HWND, WM_THUMB, 0, made as isize) } == 0 {
                drop(unsafe { Box::from_raw(made) }); // the window is gone, the program ends
                return;
            }
        }
    });
}

fn make(path: &std::path::Path) -> Option<isize> {
    use windows::{Win32::{Foundation::SIZE, UI::Shell::{IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK, SIIGBF_THUMBNAILONLY}}, core::PCWSTR};
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    unsafe {
        let item: IShellItemImageFactory = SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None).ok()?;
        item.GetImage(SIZE { cx: 96, cy: 96 }, SIIGBF_BIGGERSIZEOK | SIIGBF_THUMBNAILONLY).ok().map(|b| b.0 as isize)
    }
}

/// WM_THUMB: one is ready.
pub(super) fn arrived(lp: LPARAM) {
    let (path, b) = *unsafe { Box::from_raw(lp as *mut (PathBuf, isize)) };
    THUMBS.with_borrow_mut(|t| {
        if t.len() >= KEPT {
            t.drain().for_each(|(_, b)| unsafe { _ = DeleteObject(b as _) });
        }
        if let Some(old) = t.insert(path, b) {
            unsafe { DeleteObject(old as _) };
        }
    });
}

#[cfg(test)]
mod tests {
    use super::origin;

    #[test]
    fn a_short_row_is_centred_and_a_long_one_stops_at_its_ends() {
        assert_eq!(origin(3, 0, 1000, 96), (1000 - 3 * 62) / 2);
        assert_eq!(origin(100, 0, 1000, 96), 14);
        assert_eq!(origin(100, 99, 1000, 96), 1000 - 14 - 6200);
        assert_eq!(origin(100, 50, 1000, 96), 500 - 50 * 62 - 31);
    }
}
