//! The blue folder of macOS in place of Windows' yellow one, in the macOS style. Only for the plain folder: a folder with
//! an icon of its own (Downloads, a project's desktop.ini) keeps it, until the user gives it a colour or an emoji
//! (`labels.rs`). Such a look has a number of its own past the system image list's, so it goes the way of any icon.
//! Likewise a program's icon, which is drawn as a rounded square (`winrust_common::app_tile`): its number in the system's
//! list with `APP` added. One that has a picture made for macOS (`app_tile::drawn`) is counted from `ART`.
#![allow(unsafe_op_in_unsafe_fn)]
use super::*;
use std::sync::{RwLock, atomic::AtomicI32};
pub(crate) use winrust_common::folder_look::{Look, pixels};
use winrust_common::style::{Style, style};

static PLAIN: AtomicI32 = AtomicI32::new(-1); // the plain folder's index in the system image list, once it is known

pub(crate) fn learn(icon: i32) { PLAIN.store(icon, Relaxed); }

/// The number of the first look; Windows' image list never gets that long.
const FIRST: i32 = 0x0100_0000;
/// Programs begin here.
const APP: i32 = 0x0200_0000;
/// Programs with a picture of their own begin here.
const ART: i32 = 0x0300_0000;
static ARTS: RwLock<Vec<(String, i32)>> = RwLock::new(Vec::new()); // the program, and the number the system has for its icon
static LOOKS: RwLock<Vec<Look>> = RwLock::new(Vec::new());

/// The icon number of a look.
pub(crate) fn index_of(look: &Look) -> i32 {
    let mut all = LOOKS.write().unwrap_or_else(|e| e.into_inner());
    let i = all.iter().position(|l| l == look).unwrap_or_else(|| { all.push(look.clone()); all.len() - 1 });
    FIRST + i as i32
}

/// The number of a program's icon, from the one the system has for it.
pub(crate) fn app_index(icon: i32) -> i32 { if (0..FIRST).contains(&icon) { APP + icon } else { icon } }

/// The number of the icon of the program or shortcut `path`, which leads to `target`; the system has `icon` for it.
pub(crate) fn program_index(icon: i32, path: &str, target: Option<&str>) -> i32 {
    let Some(name) = [Some(path), target].into_iter().flatten().find(|p| winrust_common::app_tile::drawn(p, 16).is_some()) else { return app_index(icon) };
    let mut all = ARTS.write().unwrap_or_else(|e| e.into_inner());
    let i = all.iter().position(|a| a.0 == name).unwrap_or_else(|| { all.push((name.to_string(), icon)); all.len() - 1 });
    ART + i as i32
}

/// The program whose own picture icon `idx` is.
pub(crate) fn art(idx: i32) -> Option<String> {
    if idx < ART { return None; }
    ARTS.read().unwrap_or_else(|e| e.into_inner()).get((idx - ART) as usize).map(|a| a.0.clone())
}

/// The system's number of a program's icon; None: it is no program's.
pub(crate) fn app(idx: i32) -> Option<i32> {
    if idx >= ART { return ARTS.read().unwrap_or_else(|e| e.into_inner()).get((idx - ART) as usize).map(|a| a.1); }
    (idx >= APP).then(|| idx - APP)
}

/// The look drawn for icon `idx`; None: it is one of Windows' own.
pub(crate) fn look(idx: i32) -> Option<Look> {
    if (FIRST..APP).contains(&idx) { return LOOKS.read().unwrap_or_else(|e| e.into_inner()).get((idx - FIRST) as usize).cloned(); }
    (idx >= 0 && idx == PLAIN.load(Relaxed) && style() == Style::Mac).then(Look::default)
}

/// Draws icon `icon` of `himl` at (x, y), `h` px high: the plain folder is the blue one, a customized one its own look.
pub(crate) unsafe fn draw(himl: isize, icon: i32, dc: HDC, x: i32, y: i32, h: i32) {
    let (look, tile) = (look(icon), app(icon).filter(|_| winrust_common::app_tile::shaped()));
    if h <= 0 || look.is_none() && tile.is_none() {
        ImageList_Draw(himl as _, app(icon).unwrap_or(icon), dc, x, y, ILD_TRANSPARENT);
        return;
    }
    thread_local!(static KEPT: RefCell<HashMap<(i32, i32), isize>> = RefCell::new(HashMap::new())); // (icon, size) -> its bitmap
    let bmp = KEPT.with_borrow_mut(|m| {
        if m.len() > 256 { m.drain().for_each(|(_, b)| _ = DeleteObject(b as HGDIOBJ)); }
        *m.entry((icon, h)).or_insert_with(|| {
            let Some(look) = &look else { return crate::desk_icons::icon_hbitmap(icon, h) as isize };
            let premultiplied: Vec<u32> = pixels(h, look).into_iter().map(|p| {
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
        assert_eq!((app(app_index(12)), app_index(-1), app(12), app(i), look(app_index(12))), (Some(12), -1, None, None, None));
    }
}
