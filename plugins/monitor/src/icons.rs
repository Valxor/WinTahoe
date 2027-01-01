//! The icon and the name each program's file carries, read by a thread of its own and kept.
use winrust_common::app_tile;
use std::{collections::HashMap, ptr::null_mut, sync::{Arc, Mutex, mpsc}};
use windows_sys::Win32::{Graphics::Gdi::*, Storage::FileSystem::*, UI::WindowsAndMessaging::*};

/// A picture as premultiplied BGRA, `size` px wide and high.
pub(crate) struct Pic {
    pub size: u32,
    pub px: Vec<u32>,
}

#[derive(Clone, Default)]
pub(crate) struct About {
    pub name: String,
    pub company: String,
    pub icon: Option<Arc<Pic>>,
}

pub(crate) struct Library {
    known: Arc<Mutex<HashMap<String, Option<About>>>>, // None: asked for
    ask: mpsc::Sender<String>,
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// `icon` as pixels; it is destroyed.
unsafe fn pixels(icon: HICON, size: i32) -> Option<Pic> {
    unsafe {
        let dc = CreateCompatibleDC(null_mut());
        let mut bi: BITMAPINFO = std::mem::zeroed();
        bi.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: size, biHeight: -size, biPlanes: 1, biBitCount: 32, ..std::mem::zeroed() };
        let mut bits = null_mut();
        let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        let mut pic = None;
        if !bmp.is_null() && !bits.is_null() {
            let old = SelectObject(dc, bmp);
            DrawIconEx(dc, 0, 0, icon, size, size, 0, null_mut(), DI_NORMAL);
            GdiFlush();
            let mut px = std::slice::from_raw_parts(bits as *const u32, (size * size) as usize).to_vec();
            // an old icon without alpha: what was drawn is opaque
            if px.iter().all(|p| p >> 24 == 0) {
                px.iter_mut().filter(|p| **p != 0).for_each(|p| *p |= 0xFF00_0000);
            }
            SelectObject(dc, old);
            pic = Some(Pic { size: size as u32, px });
        }
        DeleteObject(bmp);
        DeleteDC(dc);
        DestroyIcon(icon);
        pic
    }
}

fn icon(path: &str, size: i32) -> Option<Pic> {
    let mut file = [0u16; 260];
    let w = wide(path);
    if w.len() > file.len() {
        return None;
    }
    file[..w.len()].copy_from_slice(&w);
    unsafe {
        if app_tile::shaped() && let Some(t) = app_tile::drawn(path, size) {
            return Some(Pic { size: size as u32, px: t.into_iter().map(app_tile::premultiplied).collect() });
        }
        let mut ic: HICON = null_mut();
        // a logo gets smaller on its tile: made from a larger picture it stays sharp
        let tiled = app_tile::shaped();
        let from = if tiled { size * 2 } else { size };
        PrivateExtractIconsW(file.as_ptr(), 0, from, from, &mut ic, null_mut(), 1, 0);
        if tiled && let Some((px, w, h)) = app_tile::pixels(ic) && let Some(tile) = app_tile::tile(&px, w, h, size) {
            DestroyIcon(ic);
            return Some(Pic { size: size as u32, px: tile.into_iter().map(app_tile::premultiplied).collect() });
        }
        if ic.is_null() { None } else { pixels(ic, size) }
    }
}

/// One text of a version resource, in the first language the file has.
unsafe fn version(buf: &[u8], key: &str) -> String {
    unsafe {
        let (mut p, mut n) = (null_mut(), 0u32);
        let mut lang = "040904b0".to_string();
        if VerQueryValueW(buf.as_ptr().cast(), wide(r"\VarFileInfo\Translation").as_ptr(), &mut p, &mut n) != 0 && n >= 4 {
            let v = p as *const u16;
            lang = format!("{:04x}{:04x}", *v, *v.add(1));
        }
        for l in [lang.as_str(), "040904b0", "040904e4"] {
            if VerQueryValueW(buf.as_ptr().cast(), wide(&format!(r"\StringFileInfo\{l}\{key}")).as_ptr(), &mut p, &mut n) != 0 && n > 1 {
                let s = String::from_utf16_lossy(std::slice::from_raw_parts(p as *const u16, n as usize));
                let s = s.trim_end_matches('\0').trim();
                if !s.is_empty() && !s.chars().any(|c| c.is_control() || c == '\u{FFFD}') { return s.to_string(); }
            }
        }
        String::new()
    }
}

fn read(path: &str, size: i32) -> About {
    let mut a = About { icon: icon(path, size).map(Arc::new), ..About::default() };
    unsafe {
        let w = wide(path);
        let n = GetFileVersionInfoSizeW(w.as_ptr(), null_mut());
        if n > 0 {
            let mut b = vec![0u8; n as usize];
            if GetFileVersionInfoW(w.as_ptr(), 0, n, b.as_mut_ptr().cast()) != 0 {
                (a.name, a.company) = (version(&b, "FileDescription"), version(&b, "CompanyName"));
            }
        }
    }
    a
}

impl Library {
    /// `size`: of the icons, px. `ready` is called when something new was read.
    pub fn new(size: i32, ready: impl Fn() + Send + 'static) -> Self {
        let known: Arc<Mutex<HashMap<String, Option<About>>>> = Arc::default();
        let (ask, asked) = mpsc::channel::<String>();
        let k = known.clone();
        std::thread::spawn(move || {
            for path in asked {
                let a = read(&path, size);
                k.lock().unwrap().insert(path.to_lowercase(), Some(a));
                ready();
            }
        });
        Library { known, ask }
    }

    /// What the file says about itself; None while it is being read.
    pub fn get(&self, path: &str) -> Option<About> {
        if path.is_empty() {
            return None;
        }
        let key = path.to_lowercase();
        let mut k = self.known.lock().unwrap();
        if let Some(a) = k.get(&key) {
            return a.clone();
        }
        k.insert(key, None);
        let _ = self.ask.send(path.to_string());
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_of_windows_has_a_name_a_maker_and_an_icon() {
        let a = read(&format!(r"{}\explorer.exe", std::env::var("WINDIR").unwrap()), 32);
        assert!(!a.name.is_empty() && a.company.contains("Microsoft"));
        let p = a.icon.unwrap();
        assert_eq!((p.size, p.px.len()), (32, 1024));
        assert!(p.px.iter().any(|p| p >> 24 == 255));
    }

    #[test]
    fn a_missing_file_is_no_trouble() {
        let a = read(r"C:\no\such\file.exe", 32);
        assert!(a.name.is_empty() && a.icon.is_none());
    }
}
