//! What the button "Always" of the chooser remembers: the app of a file type for everything opened from this file manager, the
//! desktop and the Dock. `%APPDATA%\WinRust\open-with.txt`: one line per type, tab separated: type, "app" or "exe", name, program.
//!
//! Windows' own choice for a type is not touched: since 2024 a driver keeps programs from changing it, and working around that is
//! what malware does. A type nobody has claimed yet has no such choice: that one also gets the program for the rest of Windows, in
//! the user's own classes.
use super::*;
use crate::openwith::file_arg;
use std::sync::Mutex;
use winrust_common::reg;
use windows_sys::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHChangeNotify};

/// The entry of the list that forgets the choice.
pub(super) const WINDOWS: &str = "::windows";

static LOCK: Mutex<()> = Mutex::new(());

fn file() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join(r"WinRust\open-with.txt"))
}

fn kind(path: &Path) -> String {
    path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}

fn parse(text: &str) -> Vec<(String, App)> {
    text.lines().filter_map(|l| {
        let mut p = l.split('\t');
        let (ext, how, name, exe) = (p.next()?, p.next()?, p.next()?, p.next()?);
        Some((ext.to_string(), App { name: name.into(), exe: exe.into(), icon: None, program: how == "exe" }))
    }).collect()
}

/// `text` with the choice for `ext` replaced; None takes it out.
fn with(text: &str, ext: &str, app: Option<&App>) -> String {
    let mut all: Vec<(String, App)> = parse(text).into_iter().filter(|(e, _)| e != ext).collect();
    if let Some(a) = app { all.push((ext.to_string(), a.clone())); }
    let clean = |s: &str| s.replace(['\t', '\r', '\n'], " ");
    all.iter().map(|(e, a)| format!("{}\t{}\t{}\t{}\n", clean(e), if a.program { "exe" } else { "app" }, clean(&a.name), clean(&a.exe))).collect()
}

fn read() -> String { file().and_then(|f| fs::read_to_string(f).ok()).unwrap_or_default() }

/// The app remembered for the type of `path`.
pub(crate) fn chosen(path: &Path) -> Option<App> {
    let ext = kind(path);
    parse(&read()).into_iter().find(|(e, _)| *e == ext).map(|(_, a)| a)
}

fn is_program(ext: &str) -> bool { matches!(ext, "exe" | "com" | "scr" | "msi" | "msc" | "lnk" | "url") }

pub(super) fn remember(path: &Path, app: &App) -> std::io::Result<()> {
    let _one = LOCK.lock();
    let ext = kind(path);
    if is_program(&ext) { return Ok(()); } // every program would open in that app: once, never always
    let forget = app.exe == WINDOWS;
    let known = !ext.is_empty() && windows_knows(&ext);
    let f = file().ok_or(std::io::ErrorKind::NotFound)?;
    if let Some(d) = f.parent() { fs::create_dir_all(d)?; }
    winrust_common::style::write_atomic_bytes(&f, with(&read(), &ext, (!forget).then_some(app)).as_bytes())?;
    if forget || !app.program { release(&ext); } else if !ext.is_empty() && (!known || claimed(&ext)) { claim(&ext, &app.exe); }
    Ok(())
}

/// Nobody opens files like `path`: Windows would ask with its own window, which is not ours and may come up off the screen.
pub(crate) fn unknown(path: &Path) -> bool {
    let ext = kind(path);
    !is_program(&ext) && (ext.is_empty() || !windows_knows(&ext)) && path.is_file()
}

/// Opens `path` with the remembered app. false: there is none, or it is gone; Windows opens the file then.
pub(crate) unsafe fn open(h: HWND, path: &Path) -> bool {
    let Some(app) = chosen(path) else { return false };
    if app.program {
        if !Path::new(&app.exe).is_file() { return false; }
        run_exe(h, &app.exe, path);
        return true;
    }
    find_handler(path, &app).is_some_and(|x| run_handler(&x, path).is_ok())
}

/// Windows would open `path` with an app of its own that one of ours stands in for: ours opens it. Windows' choice for the
/// type is left as it is.
pub(crate) unsafe fn open_with_ours(h: HWND, path: &Path) -> bool {
    use windows_sys::Win32::UI::Shell::{SEE_MASK_CLASSNAME, SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, ShellExecuteExW};
    use winrust_common::apps::replaced::{enabled, instead_of};
    if !enabled() { return false; }
    let ext = kind(path);
    let Some(ours) = usual(&ext).into_iter().find_map(|a| instead_of(&a)).filter(|o| !o.class.is_empty()) else { return false };
    let (class, file, verb) = (w(ours.class), w(&path.to_string_lossy()), w("open"));
    let mut sei: SHELLEXECUTEINFOW = std::mem::zeroed();
    sei.cbSize = size_of::<SHELLEXECUTEINFOW>() as u32;
    sei.fMask = SEE_MASK_CLASSNAME | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI; // an error falls back to Windows' way, which tells it
    (sei.hwnd, sei.lpVerb, sei.lpFile, sei.lpClass, sei.nShow) = (h, verb.as_ptr(), file.as_ptr(), class.as_ptr(), SW_SHOWNORMAL);
    ShellExecuteExW(&mut sei) != 0
}

// ---------- the types no program has claimed ----------

/// The app Windows opens files ending in `.ext` with: its app id and its program, as far as there are any.
fn usual(ext: &str) -> Vec<String> {
    use windows::Win32::UI::Shell::{ASSOCSTR_APPID, ASSOCSTR_EXECUTABLE};
    [ASSOCSTR_APPID, ASSOCSTR_EXECUTABLE].into_iter().filter_map(|what| told(ext, what)).collect()
}

/// What Windows says about files ending in `.ext`.
fn told(ext: &str, what: windows::Win32::UI::Shell::ASSOCSTR) -> Option<String> {
    use windows::{Win32::UI::Shell::*, core::{HSTRING, PCWSTR, PWSTR}};
    let ext = HSTRING::from(format!(".{ext}"));
    let (mut buf, mut n) = ([0u16; 600], 600u32);
    let r = unsafe { AssocQueryStringW(ASSOCF_INIT_IGNOREUNKNOWN, what, &ext, PCWSTR::null(), Some(PWSTR(buf.as_mut_ptr())), &mut n) };
    r.is_ok().then(|| String::from_utf16_lossy(&buf[..buf.iter().position(|&c| c == 0).unwrap_or(buf.len())]))
}

/// Windows has a program for files ending in `.ext`.
pub(crate) fn windows_knows(ext: &str) -> bool {
    use windows::{Win32::UI::Shell::*, core::{HSTRING, PCWSTR}};
    let ext = HSTRING::from(format!(".{ext}"));
    [ASSOCSTR_COMMAND, ASSOCSTR_DELEGATEEXECUTE, ASSOCSTR_DROPTARGET, ASSOCSTR_APPID].into_iter().any(|what| unsafe {
        let mut n = 0u32;
        let r = AssocQueryStringW(ASSOCF_INIT_IGNOREUNKNOWN | ASSOCF_NOTRUNCATE, what, &ext, PCWSTR::null(), None, &mut n);
        r.is_ok() && n > 1
    })
}

/// The class this file manager makes for such a type; its name says whose it is, and removing it undoes everything.
fn class(ext: &str) -> String { format!("WinRust.OpenWith.{ext}") }

const CLASSES: &str = r"HKCU\Software\Classes";

/// The class the user's own part of the registry names for the type, whoever wrote it.
fn owner(ext: &str) -> Option<String> { reg::get_text(&format!(r"{CLASSES}\.{ext}"), "").filter(|v| !v.is_empty()) }

fn claimed(ext: &str) -> bool { !ext.is_empty() && owner(ext).is_some_and(|v| v == class(ext)) }

/// The rest of Windows opens the type with `exe` too, unless something else is written there already.
fn claim(ext: &str, exe: &str) {
    if owner(ext).is_some() && !claimed(ext) { return; }
    if reg::set_text(&format!(r"{CLASSES}\{}\shell\open\command", class(ext)), "", &format!("\"{exe}\" {}", file_arg("%1"))) {
        reg::set_text(&format!(r"{CLASSES}\.{ext}"), "", &class(ext));
    }
    changed();
}

fn release(ext: &str) {
    if !claimed(ext) { return; }
    reg::delete_value(&format!(r"{CLASSES}\.{ext}"), "");
    let _ = reg::delete_tree(&format!(r"{CLASSES}\{}", class(ext)));
    changed();
}

fn changed() { unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED as i32, 0, ptr::null(), ptr::null()) } }

#[cfg(test)]
mod tests {
    use super::*;

    fn app(name: &str, program: bool) -> App { App { name: name.into(), exe: format!(r"C:\{name}.exe"), icon: None, program } }

    #[test]
    fn a_type_has_one_choice_and_it_can_be_forgotten() {
        let one = with("", "txt", Some(&app("Notes", true)));
        let two = with(&one, "png", Some(&app("Photos", false)));
        let again = with(&two, "txt", Some(&app("Code", true)));
        let all = parse(&again);
        assert_eq!(all.iter().map(|(e, a)| (e.as_str(), a.name.as_str(), a.program)).collect::<Vec<_>>(), [("png", "Photos", false), ("txt", "Code", true)]);
        assert_eq!(parse(&with(&again, "txt", None)).len(), 1);
    }

    #[test]
    fn a_tab_in_a_name_does_not_shift_the_columns() {
        let v = parse(&with("", "x", Some(&app("a\tb", true))));
        assert_eq!(v[0].1.name, "a b");
        assert!(parse("broken line\nx\texe").is_empty());
    }

    #[test]
    fn the_type_is_what_follows_the_last_dot_in_lower_case() {
        assert_eq!(kind(Path::new(r"C:\a\B.TXT")), "txt");
        assert_eq!(kind(Path::new(r"C:\a\LICENSE")), "");
        assert!(is_program("exe") && !is_program("txt"));
    }

    #[test]
    fn windows_knows_text_files_and_not_invented_ones() {
        assert!(windows_knows("txt"));
        assert!(!windows_knows("wr-no-such-type"));
        assert!(!usual("txt").is_empty() && usual("wr-no-such-type").is_empty());
    }
}
