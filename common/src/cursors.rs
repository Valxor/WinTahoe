//! The pointers of the macOS look (drawn by scripts/make-cursors.py) in place of Windows'. The bar puts them there when it
//! starts in the macOS style, the switch in Settings takes them away. What was there before is written down first and comes
//! back with the switch, with another style and when the bar is uninstalled. Pointers the user picks in Windows meanwhile
//! are left alone and count as switching ours off.
use crate::{reg, user_fs};
use std::{io::{Cursor, Read}, path::{Path, PathBuf}};

const ALL: &[u8] = include_bytes!("../assets/cursors.zip");
const KEY: &str = r"HKCU\Control Panel\Cursors";

/// Windows' names of the pointers and our files. The pen and the two for picking a place or a person stay Windows' own.
const ROLES: [(&str, &str); 14] = [
    ("Arrow", "arrow.cur"), ("Help", "help.cur"), ("AppStarting", "starting.ani"), ("Wait", "wait.ani"), ("Crosshair", "cross.cur"),
    ("IBeam", "text.cur"), ("No", "no.cur"), ("SizeNS", "ns.cur"), ("SizeWE", "we.cur"), ("SizeNWSE", "nwse.cur"), ("SizeNESW", "nesw.cur"),
    ("SizeAll", "move.cur"), ("UpArrow", "up.cur"), ("Hand", "hand.cur"),
];
/// The scheme's name and where it is from.
const ABOUT: [&str; 2] = ["", "Scheme Source"];

/// Where everything is.
struct Place { key: String, files: PathBuf, before: PathBuf, off: PathBuf }

fn place() -> Place {
    let dir = |var: &str| PathBuf::from(std::env::var_os(var).unwrap_or_default()).join("WinRust");
    Place { key: KEY.into(), files: dir("LOCALAPPDATA").join("cursors"), before: dir("APPDATA").join("cursors-before.txt"), off: dir("APPDATA").join("cursors-off.txt") }
}

impl Place {
    fn ours(&self, file: &str) -> String { self.files.join(file).to_string_lossy().into_owned() }

    fn is_ours(&self, (name, file): (&str, &str)) -> bool {
        reg::get_text(&self.key, name).is_some_and(|v| v.eq_ignore_ascii_case(&self.ours(file)))
    }

    /// Writes the files that are not there yet, or are of an earlier version.
    fn unpack(&self) -> std::io::Result<()> {
        let (stamp, now) = (self.files.join("version.txt"), ALL.len().to_string());
        if std::fs::read_to_string(&stamp).is_ok_and(|s| s == now) && ROLES.iter().all(|r| self.files.join(r.1).is_file()) { return Ok(()); }
        user_fs::create_dir_all(&self.files)?;
        let mut zip = zip::ZipArchive::new(Cursor::new(ALL))?;
        for (_, file) in ROLES {
            let mut bytes = Vec::new();
            zip.by_name(file)?.read_to_end(&mut bytes)?;
            user_fs::write_atomic(self.files.join(file), bytes)?;
        }
        user_fs::write_atomic(stamp, now)
    }

    /// The values as they are: `name<TAB>type<TAB>data` a line, only the name when there is none.
    fn noted(&self) -> Option<String> {
        ROLES.iter().map(|r| r.0).chain(ABOUT).map(|name| Some(match reg::query_typed(&self.key, name).ok()? {
            Some((ty, data)) => format!("{name}\t{ty}\t{data}\r\n"),
            None => format!("{name}\r\n"),
        })).collect()
    }

    /// True: the pointers changed.
    fn put(&self) -> std::io::Result<bool> {
        if self.before.exists() && !self.is_ours(ROLES[0]) { // picked others in Windows
            user_fs::write(&self.off, "1")?;
            user_fs::remove_file(&self.before)?;
            return Ok(false);
        }
        self.unpack()?;
        if ROLES.iter().all(|&r| self.is_ours(r)) { return Ok(false); }
        if !self.before.exists() {
            let was = self.noted().ok_or(std::io::ErrorKind::InvalidData)?;
            user_fs::write_atomic(&self.before, was)?; // nothing is changed without the way back
        }
        for (name, file) in ROLES { reg::set_str_err(&self.key, name, &self.ours(file), false).map_err(|e| std::io::Error::from_raw_os_error(e as i32))?; }
        let _ = (reg::set_text(&self.key, ABOUT[0], crate::install::PRODUCT), reg::set_dword(&self.key, ABOUT[1], 1));
        Ok(true)
    }

    /// Puts back what was there, but not over what the user picked since. True: the pointers changed.
    fn give_back(&self) -> bool {
        let Ok(text) = std::fs::read_to_string(&self.before) else { return false };
        let (mut any, mut failed) = (false, false);
        let picked = !self.is_ours(ROLES[0]);
        for line in text.lines() {
            let mut parts = line.splitn(3, '\t');
            let name = parts.next().unwrap_or_default();
            let mine = match ROLES.iter().find(|r| r.0 == name) { Some(&r) => self.is_ours(r), None => ABOUT.contains(&name) && !picked };
            if !mine { continue; }
            let done = match (parts.next(), parts.next()) {
                (Some("REG_DWORD"), Some(v)) => v.parse().is_ok_and(|v| reg::set_dword(&self.key, name, v)),
                (Some(ty), Some(v)) => reg::set_str_err(&self.key, name, v, ty == "REG_EXPAND_SZ").is_ok(),
                _ => reg::delete_value(&self.key, name),
            };
            any |= done;
            failed |= !done;
        }
        if !failed { let _ = user_fs::remove_file(&self.before); } // else a later try has the way back still
        any
    }
}

/// Windows reads the pointers anew.
fn tell() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_SETCURSORS, SPIF_SENDCHANGE, SystemParametersInfoW};
    unsafe { SystemParametersInfoW(SPI_SETCURSORS, 0, std::ptr::null_mut(), SPIF_SENDCHANGE) };
}

/// Our pointers are the ones on screen.
pub fn on() -> bool { place().is_ours(ROLES[0]) }

/// The switch in Settings.
pub fn set(on: bool) -> std::io::Result<()> {
    let p = place();
    if on {
        if p.off.exists() { user_fs::remove_file(&p.off)?; }
        if !p.is_ours(ROLES[0]) && p.before.exists() { user_fs::remove_file(&p.before)?; } // an old note: what is there now is what comes back
        if p.put()? { tell(); }
    } else {
        user_fs::create_dir_all(p.off.parent().unwrap_or(Path::new("")))?;
        user_fs::write(&p.off, "1")?;
        restore();
    }
    Ok(())
}

/// The bar has started or its style changed: ours in the macOS style, unless they are switched off.
pub fn follow() {
    use crate::style::{Style, style};
    let p = place();
    if style() != Style::Mac { restore(); } else if !p.off.exists() && p.put().unwrap_or(false) { tell(); }
}

/// The pointers from before, if ours are there. Also for the uninstaller, with the rights and the registry of the user.
pub fn restore() { if place().give_back() { tell(); } }

/// The way back is still noted: `restore` has not run, or could not.
pub fn pending(roaming: &Path) -> bool { roaming.join(r"WinRust\cursors-before.txt").exists() }

#[cfg(test)]
mod tests {
    use super::*;

    struct Test(Place, PathBuf);
    impl Test {
        fn new(name: &str) -> Test {
            let dir = std::env::temp_dir().join(format!("winrust-cursors-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let key = format!(r"HKCU\Software\WinRustTest\cursors-{name}-{}", std::process::id());
            reg::set_str_err(&key, "Arrow", r"%SystemRoot%\a.cur", true).unwrap();
            assert!(reg::set_text(&key, "", "Theirs") && reg::set_dword(&key, "Scheme Source", 2) && reg::set_text(&key, "Hand", ""));
            Test(Place { key, files: dir.join("files"), before: dir.join("before.txt"), off: dir.join("off.txt") }, dir)
        }
    }
    impl Drop for Test { fn drop(&mut self) { let _ = (reg::delete_tree(&self.0.key), std::fs::remove_dir_all(&self.1)); } }

    #[test]
    fn everything_comes_back_as_it_was() {
        let t = Test::new("back");
        let was = t.0.noted();
        assert!(t.0.put().unwrap());
        assert!(ROLES.iter().all(|&r| t.0.is_ours(r) && t.0.files.join(r.1).is_file()));
        assert!(!t.0.put().unwrap(), "nothing to do the second time");
        assert!(t.0.give_back() && !t.0.before.exists());
        assert_eq!(t.0.noted(), was);
        assert_eq!(reg::query_typed(&t.0.key, "Arrow").unwrap().unwrap().0, "REG_EXPAND_SZ");
        assert!(!t.0.give_back());
    }

    #[test]
    fn pointers_the_user_picks_meanwhile_stay() {
        let t = Test::new("picked");
        t.0.put().unwrap();
        assert!(reg::set_text(&t.0.key, "Arrow", r"C:\mine.cur"));
        t.0.give_back();
        assert_eq!(reg::get_text(&t.0.key, "Arrow").as_deref(), Some(r"C:\mine.cur"));
        assert_eq!(reg::get_text(&t.0.key, "Hand").as_deref(), Some(""), "ours do not stay among them");
        let t = Test::new("off");
        t.0.put().unwrap();
        assert!(reg::set_text(&t.0.key, "Arrow", r"C:\mine.cur"));
        assert!(!t.0.put().unwrap() && t.0.off.exists() && !t.0.before.exists());
        assert_eq!(reg::get_text(&t.0.key, "Arrow").as_deref(), Some(r"C:\mine.cur"));
    }

    #[test]
    fn windows_can_load_every_one_of_them() {
        use windows_sys::Win32::UI::WindowsAndMessaging::{DestroyCursor, LoadCursorFromFileW};
        let t = Test::new("load");
        t.0.unpack().unwrap();
        for (_, file) in ROLES {
            let path: Vec<u16> = t.0.ours(file).encode_utf16().chain([0]).collect();
            let c = unsafe { LoadCursorFromFileW(path.as_ptr()) };
            assert!(!c.is_null(), "{file}");
            unsafe { DestroyCursor(c) };
        }
    }
}
