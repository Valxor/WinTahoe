//! The names under the icons of the desktop, which can be left out so that only the icons show. The switch is a marker file
//! like that of the shortcut arrows; Settings and this menu write the same one.
use std::{path::PathBuf, sync::{OnceLock, atomic::{AtomicBool, Ordering::Relaxed}}};
use windows_sys::Win32::{Foundation::HWND, UI::WindowsAndMessaging::*};
use winrust_common::t;
use crate::{ST, desk_alpha, desk_arrow, fences, w};

static SHOWN: AtomicBool = AtomicBool::new(true);

fn marker() -> PathBuf { crate::place_file().with_file_name("no-desktop-names") }

pub(crate) fn shown() -> bool { SHOWN.load(Relaxed) }

/// Reads the marker again; true when it says something new.
pub(crate) fn reload() -> bool {
    let now = desk_arrow::load_in(&marker());
    SHOWN.swap(now, Relaxed) != now
}

/// What Settings sends when its switch was pressed.
pub(crate) fn msg() -> u32 {
    static MSG: OnceLock<u32> = OnceLock::new();
    *MSG.get_or_init(|| unsafe { RegisterWindowMessageW(w("WinRustDesktopNamesChanged").as_ptr()) })
}

pub(crate) fn allow_broadcast(h: HWND) {
    if msg() != 0 && !h.is_null() { unsafe { ChangeWindowMessageFilterEx(h, msg(), MSGFLT_ALLOW, std::ptr::null_mut()); } }
}

/// Draws the desktop and its fences with or without the names. The icons keep their places.
pub(crate) fn apply(h: HWND) {
    let list = ST.with_borrow(|st| st.list);
    unsafe {
        if !list.is_null() { desk_alpha::invalidate_wallpaper(list); }
        crate::redraw_desktop(h);
    }
    fences::refresh_look();
}

/// The switch in the desktop's menu.
pub(crate) fn flip(h: HWND) {
    if desk_arrow::set_in(&marker(), !shown()) && reload() { apply(h); }
}

pub(crate) fn label() -> &'static str {
    t!("Имена под значками", "Names under the icons", ar: "الأسماء أسفل الأيقونات", ja: "アイコンの下の名前", pt: "Nomes sob os ícones", zh: "图标下方的名称", cs: "Názvy pod ikonami", es: "Nombres bajo los iconos", de: "Namen unter den Symbolen", fr: "Noms sous les icônes", tr: "Simgelerin altındaki adlar", tw: "圖示下方的名稱", ko: "아이콘 아래 이름", uk: "Назви під значками", pl: "Nazwy pod ikonami")
}
