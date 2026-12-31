//! The blue folder of macOS in place of Windows' yellow one, in the macOS style. Only for the plain folder: a folder with
//! an icon of its own (Downloads, a project's desktop.ini) keeps it, until the user gives it a colour or an emoji
//! (`labels.rs`). Such a look has a number of its own past the system image list's, so it goes the way of any icon.
#![allow(unsafe_op_in_unsafe_fn)]
use super::*;
use std::sync::{RwLock, atomic::AtomicI32};
pub(crate) use winrust_common::folder_look::{Look, pixels};
use winrust_common::style::{Style, style};

static PLAIN: AtomicI32 = AtomicI32::new(-1); // the plain folder's index in the system image list, once it is known

pub(crate) fn learn(icon: i32) { PLAIN.store(icon, Relaxed); }

/// The number of the first look; Windows' image list never gets that long.
const FIRST: i32 = 0x0100_0000;
static LOOKS: RwLock<Vec<Look>> = RwLock::new(Vec::new());

/// The icon number of a look.
pub(crate) fn index_of(look: &Look) -> i32 {
    let mut all = LOOKS.write().unwrap_or_else(|e| e.into_inner());
    let i = all.iter().position(|l| l == look).unwrap_or_else(|| { all.push(look.clone()); all.len() - 1 });
    FIRST + i as i32
}

/// The look drawn for icon `idx`; None: it is one of Windows' own.
pub(crate) fn look(idx: i32) -> Option<Look> {
    if idx >= FIRST { return LOOKS.read().unwrap_or_else(|e| e.into_inner()).get((idx - FIRST) as usize).cloned(); }
    (idx >= 0 && idx == PLAIN.load(Relaxed) && style() == Style::Mac).then(Look::default)
}

/// Draws icon `icon` of `himl` at (x, y), `h` px high: the plain folder is the blue one, a customized one its own look.
pub(crate) unsafe fn draw(himl: isize, icon: i32, dc: HDC, x: i32, y: i32, h: i32) {
    let Some(look) = look(icon).filter(|_| h > 0) else {
        ImageList_Draw(himl as _, icon, dc, x, y, ILD_TRANSPARENT);
        return;
    };
    thread_local!(static KEPT: RefCell<HashMap<(i32, i32), isize>> = RefCell::new(HashMap::new())); // (icon, size) -> its bitmap
    let bmp = KEPT.with_borrow_mut(|m| {
        if m.len() > 64 { m.drain().for_each(|(_, b)| _ = DeleteObject(b as HGDIOBJ)); }
        *m.entry((icon, h)).or_insert_with(|| {
            let premultiplied: Vec<u32> = pixels(h, &look).into_iter().map(|p| {
                let a = p >> 24;
                a << 24 | [16, 8, 0].iter().map(|&s| ((p >> s & 255) * a / 255) << s).sum::<u32>()
            }).collect();
            crate::desk_icons::pixels_to_hbitmap(&premultiplied, h) as isize
        })
    });
    let mem = CreateCompatibleDC(dc);
    let old = SelectObject(mem, bmp as HGDIOBJ);
    AlphaBlend(dc, x, y, h, h, mem, 0, 0, h, h, BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 });
    SelectObject(mem, old);
    DeleteDC(mem);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_look_keeps_its_number_and_never_meets_a_system_icon() {
        let a = Look { tone: Some(2), emoji: "\u{1F980}".into(), size: 40 };
        let i = index_of(&a);
        assert!(i >= FIRST);
        assert_eq!((index_of(&a), look(i)), (i, Some(a)));
        assert_eq!(look(-1), None);
    }
}
