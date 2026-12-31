//! Folders on the bar and in the Launchpad in the macOS style: the same folder as in Winder, with the colour and the emoji
//! the user gave it there (`winrust_common::folder_look`).
use super::*;
use i18n::folder_look::{self, Look};
use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_DIRECTORY;

thread_local! {
    static MSG: Cell<u32> = const { Cell::new(0) }; // Winder's notice that the list changed
    static SEEN: RefCell<Option<String>> = const { RefCell::new(None) }; // the list the icons were made from; the notice comes for its pins too
}

fn list() -> String { std::fs::read_to_string(folder_look::file()).unwrap_or_default() }

/// Lets Winder's notice through to the bar, which runs elevated.
pub(crate) unsafe fn listen(bar: HWND) {
    MSG.set(RegisterWindowMessageW(wide(folder_look::CHANGED).as_ptr()));
    SEEN.set(Some(list()));
    ChangeWindowMessageFilterEx(bar, MSG.get(), MSGFLT_ALLOW, null_mut());
}

/// Whether `msg` was Winder's notice; the icons are loaded again when a folder looks different now.
pub(crate) unsafe fn heard(msg: u32) -> bool {
    if msg == 0 || msg != MSG.get() { return false; }
    let now = list();
    if SEEN.with_borrow(|s| s.as_ref() != Some(&now)) {
        SEEN.set(Some(now));
        reload_icons();
    }
    true
}

/// The number of an icon in the system's image list. `any`: of a folder that need not exist.
unsafe fn number(path: &str, any: bool) -> i32 {
    let mut info: SHFILEINFOW = zeroed();
    let flags = SHGFI_SYSICONINDEX | if any { SHGFI_USEFILEATTRIBUTES } else { 0 };
    let ok = SHGetFileInfoW(wide(path).as_ptr(), if any { FILE_ATTRIBUTE_DIRECTORY } else { 0 }, &mut info, size_of::<SHFILEINFOW>() as u32, flags);
    if ok == 0 { -1 } else { info.iIcon }
}

/// The folder `path`, `px` large. Null: it is no folder, the style has none of its own, or the folder has an icon
/// (Downloads, a desktop.ini) and got no look from the user.
pub(super) unsafe fn icon(path: &str, px: i32) -> HICON {
    if i18n::style::style() != i18n::style::Style::Mac { return null_mut(); }
    let at = std::path::Path::new(path);
    if at.parent().is_none() || !at.is_absolute() || !at.is_dir() { return null_mut(); } // a drive is no folder
    let look = folder_look::find(&list(), path);
    if look.is_none() && number(path, false) != number("folder", true) { return null_mut(); }
    picture(px, &look.unwrap_or_default())
}

unsafe fn picture(px: i32, look: &Look) -> HICON {
    let pixels = folder_look::pixels(px, look);
    let color = CreateBitmap(px, px, 1, 32, pixels.as_ptr().cast());
    let clear = vec![0u8; (px as usize).div_ceil(16) * 2 * px as usize];
    let mask = CreateBitmap(px, px, 1, 1, clear.as_ptr().cast());
    let icon = CreateIconIndirect(&ICONINFO { fIcon: 1, xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color });
    DeleteObject(mask);
    DeleteObject(color);
    icon
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_becomes_an_icon_with_its_clear_corners() {
        unsafe {
            let icon = picture(48, &Look { tone: Some(3), emoji: "\u{1F44D}".into(), ..Look::default() });
            assert!(!icon.is_null());
            let mut info: ICONINFO = zeroed();
            assert_ne!(GetIconInfo(icon, &mut info), 0);
            let mut bits: BITMAPINFO = zeroed();
            bits.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: 48, biHeight: -48, biPlanes: 1, biBitCount: 32, ..zeroed() };
            let mut px = vec![0u32; 48 * 48];
            let dc = GetDC(null_mut());
            GetDIBits(dc, info.hbmColor, 0, 48, px.as_mut_ptr().cast(), &mut bits, DIB_RGB_COLORS);
            ReleaseDC(null_mut(), dc);
            DeleteObject(info.hbmColor);
            DeleteObject(info.hbmMask);
            DestroyIcon(icon);
            assert_eq!(px[0] >> 24, 0);
            let green = px[40 * 48 + 8]; // the front, beside the emoji
            assert!(green >> 24 == 255 && green >> 8 & 255 > green >> 16 & 255, "{green:x}");
        }
    }
}
