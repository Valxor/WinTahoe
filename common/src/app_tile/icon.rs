//! The tiles as Windows' icon handles, for which files they are, and the switch.
use crate::style::{Style, read_file, style, write_file};
use std::{ptr::null_mut, sync::atomic::{AtomicU64, Ordering::Relaxed}, time::Instant};
use windows_sys::Win32::{
    Graphics::Gdi::{BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateBitmap, DIB_RGB_COLORS, DeleteObject, GetDC, GetDIBits, GetObjectW, HBITMAP, ReleaseDC},
    UI::WindowsAndMessaging::{CreateIconIndirect, GetIconInfo, HICON, ICONINFO},
};

const PLAIN: &str = "app-icons.txt"; // "plain": the apps keep the icons they came with

static KNOWN: AtomicU64 = AtomicU64::new(0); // (seconds since the first question + 1) * 2 + the answer

/// Reads the switch anew: the style was announced.
pub(crate) fn forget() { KNOWN.store(0, Relaxed); super::pack::forget(); }

/// Apps are shown as rounded squares: in the macOS style, unless Settings says otherwise.
pub fn shaped() -> bool {
    static FIRST: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    let now = FIRST.get_or_init(Instant::now).elapsed().as_secs();
    let was = KNOWN.load(Relaxed);
    if was >= 2 && was / 2 - 1 == now { return was & 1 == 1; }
    let on = style() == Style::Mac && read_file(PLAIN).is_none_or(|s| s.trim() != "plain");
    KNOWN.store((now + 1) * 2 + u64::from(on), Relaxed);
    on
}

/// The switch in Settings; the caller announces it with `style::broadcast()`.
pub fn set_shaped(on: bool) -> std::io::Result<()> {
    write_file(PLAIN, if on { "" } else { "plain" })?;
    forget();
    Ok(())
}

/// Whether `path` is a program, by its name alone: a file that starts something, an entry of the Apps folder, a link of a
/// program such as `steam://`. A shortcut is what it leads to, so ask for that.
pub fn is_app(path: &str) -> bool {
    let path = path.trim().trim_matches('"').to_ascii_lowercase();
    if path.starts_with(r"shell:appsfolder\") || path.split_once("://").is_some_and(|(kind, _)| kind.len() > 1 && kind != "file") { return true; }
    let file = path.rsplit(['\\', '/']).next().unwrap_or_default();
    file.rsplit_once('.').is_some_and(|(_, ext)| matches!(ext, "exe" | "com" | "scr" | "msc" | "cpl" | "appref-ms"))
}

/// An icon's pixels, straight, with its width and height. The icon stays the caller's.
///
/// # Safety
/// `ic` is an icon handle.
pub unsafe fn pixels(ic: HICON) -> Option<(Vec<u32>, i32, i32)> {
    unsafe {
        let mut info: ICONINFO = std::mem::zeroed();
        if ic.is_null() || GetIconInfo(ic, &mut info) == 0 { return None; }
        let read = |b: HBITMAP| {
            let mut bm: BITMAP = std::mem::zeroed();
            if b.is_null() || GetObjectW(b, size_of::<BITMAP>() as i32, (&raw mut bm).cast()) == 0 || bm.bmWidth <= 0 || !(1..=1024).contains(&bm.bmHeight) || bm.bmWidth > 1024 { return None; }
            let (w, h) = (bm.bmWidth, bm.bmHeight);
            let mut bi: BITMAPINFO = std::mem::zeroed();
            bi.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB, ..std::mem::zeroed() };
            let mut px = vec![0u32; (w * h) as usize];
            let dc = GetDC(null_mut());
            let got = GetDIBits(dc, b, 0, h as u32, px.as_mut_ptr().cast(), &mut bi, DIB_RGB_COLORS);
            ReleaseDC(null_mut(), dc);
            (got > 0).then_some((px, w, h))
        };
        let (color, mask) = (read(info.hbmColor), read(info.hbmMask));
        DeleteObject(info.hbmColor);
        DeleteObject(info.hbmMask);
        let (mut px, w, h) = color?;
        if px.iter().all(|p| p >> 24 == 0) { // an old icon: its second bitmap says what is there
            let (mask, mw, mh) = mask?;
            if (mw, mh) != (w, h) { return None; }
            px.iter_mut().zip(&mask).for_each(|(p, m)| *p = if m & 0xFF_FFFF == 0 { *p | 0xFF00_0000 } else { 0 });
        }
        Some((px, w, h))
    }
}

/// An icon of `n` x `n` straight pixels; the caller destroys it. Null when Windows gives none.
pub fn from_pixels(px: &[u32], n: i32) -> HICON {
    if n <= 0 || px.len() < (n * n) as usize { return null_mut(); }
    unsafe {
        let color = CreateBitmap(n, n, 1, 32, px.as_ptr().cast());
        let clear = vec![0u8; (n as usize).div_ceil(16) * 2 * n as usize];
        let mask = CreateBitmap(n, n, 1, 1, clear.as_ptr().cast());
        let ic = CreateIconIndirect(&ICONINFO { fIcon: 1, xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color });
        DeleteObject(mask);
        DeleteObject(color);
        ic
    }
}

/// The tile of `ic`, `n` px wide, as an icon of its own that the caller destroys; `ic` stays the caller's. Null: it has none.
///
/// # Safety
/// `ic` is an icon handle.
pub unsafe fn icon(ic: HICON, n: i32) -> HICON {
    unsafe { pixels(ic) }.and_then(|(px, w, h)| super::tile(&px, w, h, n)).map_or(null_mut(), |t| from_pixels(&t, n))
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::DestroyIcon;

    #[test]
    fn programs_are_told_from_documents_and_folders() {
        for yes in [r"C:\Program Files\Git\git-bash.EXE", r#""C:\a b\x.exe""#, r"shell:AppsFolder\Claude_1!App", "steam://rungameid/10", r"C:\Windows\System32\services.msc"] { assert!(is_app(yes), "{yes}"); }
        for no in [r"C:\Users\me\Documents", r"C:\notes.txt", r"D:\", "", "file://c/x", r"C:\a.exe\readme", r"C:\app.exe.config"] { assert!(!is_app(no), "{no}"); }
    }

    #[test]
    fn a_tile_goes_through_a_handle_and_back() {
        let red: Vec<u32> = vec![0xFFD0_2010; 32 * 32];
        unsafe {
            let (plain, mut t) = (from_pixels(&red, 32), null_mut());
            if !plain.is_null() { t = icon(plain, 40); }
            let (px, w, h) = pixels(t).unwrap();
            assert_eq!((w, h, px[0], px[20 * 40 + 20]), (40, 40, 0, 0xFFD0_2010));
            DestroyIcon(plain);
            DestroyIcon(t);
        }
    }
}
