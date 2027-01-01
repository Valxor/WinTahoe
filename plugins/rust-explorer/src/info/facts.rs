//! What the "Properties" window tells about files and folders, and what it can change on them.
#![allow(unsafe_op_in_unsafe_fn)]
use super::texts;
use crate::{actions::is_lnk, appchooser::always, details, exact, openwith, w, *};
use std::{os::windows::fs::MetadataExt, sync::{Arc, atomic::{AtomicBool, AtomicU64, Ordering::Relaxed}}};
use windows_sys::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_NORMAL, FILE_ATTRIBUTE_READONLY, FILE_ATTRIBUTE_REPARSE_POINT, GetCompressedFileSizeW, GetDiskFreeSpaceW, GetFileVersionInfoSizeW, GetFileVersionInfoW, INVALID_FILE_ATTRIBUTES, SetFileAttributesW, VerQueryValueW};

/// What a line's button or switch does.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Act { Customize, Choose, Show, ReadOnly, Hidden, Blocked }

/// A line of the window: a caption, what it says, and a button (its words) or a switch (on or off).
pub(super) struct Line { pub(super) cap: &'static str, pub(super) val: String, pub(super) act: Option<Act>, pub(super) on: Option<bool> }

fn line(cap: &'static str, val: impl Into<String>) -> Line { Line { cap, val: val.into(), act: None, on: None } }
fn switch(cap: &'static str, act: Act, on: bool) -> Line { Line { cap, val: String::new(), act: Some(act), on: Some(on) } }

/// Everything about the selection. `cards`: groups of lines; the running total goes into the first two of the first one.
pub(super) struct Facts { pub(super) name: String, pub(super) kind: String, pub(super) icon: i32, pub(super) cards: Vec<Vec<Line>>, pub(super) target: Option<PathBuf> }

/// The files under some folders, counted on a thread of its own.
#[derive(Default)]
pub(super) struct Total { files: AtomicU64, folders: AtomicU64, bytes: AtomicU64, pub(super) done: AtomicBool, pub(super) stop: AtomicBool }

impl Total {
    /// The size and the contents as text.
    pub(super) fn texts(&self) -> [String; 2] {
        let wait = if self.done.load(Relaxed) { "" } else { " …" };
        let n = |v: &AtomicU64| grouped(v.load(Relaxed));
        [size(self.bytes.load(Relaxed)) + wait, texts::inside(&n(&self.files), &n(&self.folders)) + wait]
    }

    fn add(&self, dir: &Path) {
        let mut rest = vec![dir.to_path_buf()]; // no recursion: a tree can be deeper than the stack
        while let Some(dir) = rest.pop() {
            let Ok(list) = exact::read_dir(&dir) else { continue }; // no right to look inside
            for e in list.flatten() {
                if self.stop.load(Relaxed) { return; }
                let Ok(m) = e.metadata() else { continue };
                if m.is_dir() {
                    self.folders.fetch_add(1, Relaxed);
                    if m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0 { rest.push(e.path()); } // a link leads elsewhere, maybe round
                } else {
                    self.files.fetch_add(1, Relaxed);
                    self.bytes.fetch_add(m.len(), Relaxed);
                }
            }
        }
    }

    /// Counts `paths`; what is one of them itself counts only when there are several.
    pub(super) fn count(self: Arc<Self>, paths: Vec<PathBuf>) {
        std::thread::spawn(move || {
            for p in &paths {
                let Ok(m) = exact::symlink_metadata(p) else { continue };
                if m.is_dir() {
                    if paths.len() > 1 { self.folders.fetch_add(1, Relaxed); }
                    self.add(p);
                } else {
                    self.files.fetch_add(1, Relaxed);
                    self.bytes.fetch_add(m.len(), Relaxed);
                }
            }
            self.done.store(true, Relaxed);
        });
    }
}

/// 1234567 as "1 234 567" (a space that does not break).
fn grouped(n: u64) -> String {
    let s = n.to_string();
    s.char_indices().flat_map(|(i, c)| (i > 0 && (s.len() - i).is_multiple_of(3)).then_some('\u{A0}').into_iter().chain([c])).collect()
}

/// "1.2 MB (1 234 567 bytes)".
fn size(n: u64) -> String { format!("{} ({})", size_text(n), texts::bytes(&grouped(n))) }

/// What the file takes on its drive.
fn on_disk(p: &Path) -> Option<u64> {
    let mut high = 0u32;
    let low = unsafe { GetCompressedFileSizeW(w(&exact::exact(p).to_string_lossy()).as_ptr(), &mut high) };
    if low == u32::MAX { return None; }
    let root = p.ancestors().last()?.to_string_lossy().into_owned();
    let (mut sectors, mut bytes, mut free, mut all) = (0u32, 0u32, 0u32, 0u32);
    let ok = unsafe { GetDiskFreeSpaceW(w(&root).as_ptr(), &mut sectors, &mut bytes, &mut free, &mut all) } != 0;
    let cluster = if ok { u64::from(sectors) * u64::from(bytes) } else { 1 }.max(1);
    Some(((u64::from(high) << 32) | u64::from(low)).div_ceil(cluster) * cluster)
}

/// The type as Windows calls it.
fn kind(p: &Path) -> String {
    let mut info: SHFILEINFOW = unsafe { std::mem::zeroed() };
    if unsafe { SHGetFileInfoW(w(&p.to_string_lossy()).as_ptr(), 0, &mut info, size_of::<SHFILEINFOW>() as u32, SHGFI_TYPENAME) } == 0 { return String::new(); }
    let n = info.szTypeName.iter().position(|&c| c == 0).unwrap_or(info.szTypeName.len());
    String::from_utf16_lossy(&info.szTypeName[..n])
}

/// The texts of a program's version block that are not empty, in the order of `want`.
fn version(p: &Path, want: [&str; 4]) -> [Option<String>; 4] {
    let file = w(&p.to_string_lossy());
    unsafe {
        let len = GetFileVersionInfoSizeW(file.as_ptr(), ptr::null_mut());
        if len == 0 { return Default::default(); }
        let mut block = vec![0u8; len as usize];
        if GetFileVersionInfoW(file.as_ptr(), 0, len, block.as_mut_ptr().cast()) == 0 { return Default::default(); }
        let ask = |key: &str| -> Option<(*const u16, u32)> {
            let (mut at, mut n) = (ptr::null_mut(), 0u32);
            (VerQueryValueW(block.as_ptr().cast(), w(key).as_ptr(), &mut at, &mut n) != 0 && n > 0 && !at.is_null()).then_some((at as *const u16, n))
        };
        // the language it is written in; without the list, US English
        let lang = ask(r"\VarFileInfo\Translation").filter(|t| t.1 >= 4).map_or((0x0409, 0x04B0), |t| (t.0.read_unaligned(), t.0.add(1).read_unaligned()));
        want.map(|name| {
            let (at, n) = ask(&format!(r"\StringFileInfo\{:04x}{:04x}\{name}", lang.0, lang.1))?;
            let text = String::from_utf16_lossy(std::slice::from_raw_parts(at, n as usize));
            Some(text.trim_end_matches('\0').trim().to_string()).filter(|t| !t.is_empty())
        })
    }
}

/// Where a shortcut leads, with which arguments and in which folder.
fn shortcut(p: &Path) -> Option<[String; 3]> {
    use windows::{core::{Interface, PCWSTR}, Win32::{System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, IPersistFile, STGM_READ}, UI::Shell::{IShellLinkW, ShellLink}}};
    let text = |b: &[u16]| String::from_utf16_lossy(&b[..b.iter().position(|&c| c == 0).unwrap_or(b.len())]);
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        l.cast::<IPersistFile>().ok()?.Load(PCWSTR(w(&p.to_string_lossy()).as_ptr()), STGM_READ).ok()?;
        let mut b = [[0u16; 2048]; 3];
        let _ = l.GetPath(&mut b[0], ptr::null_mut(), 0);
        let _ = l.GetArguments(&mut b[1]);
        let _ = l.GetWorkingDirectory(&mut b[2]);
        Some(b.map(|b| text(&b)))
    }
}

fn mark(p: &Path) -> PathBuf { let mut s = p.as_os_str().to_owned(); s.push(":Zone.Identifier"); s.into() }

/// The name of the app a double click opens the file in.
fn opener(p: &Path) -> Option<String> {
    if let Some(a) = always::chosen(p) { return Some(a.name); }
    unsafe { openwith::enum_handlers(p, windows::Win32::UI::Shell::ASSOC_FILTER_RECOMMENDED) }.into_iter().map(|(a, _)| a).find(|a| !winrust_common::apps::replaced::hidden(&a.exe)).map(|a| a.name)
}

/// The facts of one file or folder; None: it cannot be read.
fn one(p: &Path) -> Option<Facts> {
    let m = exact::symlink_metadata(p).ok()?;
    let (dir, link) = (m.is_dir(), is_lnk(p));
    let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    let program = matches!(ext.as_str(), "exe" | "dll" | "com" | "scr" | "sys" | "msi");
    let kind = kind(p);
    let mut first = vec![line(details::size_label(), if dir { String::new() } else { size(m.len()) })];
    if dir { first.push(line(texts::contains(), "")); } else if let Some(n) = on_disk(p) { first.push(line(texts::on_disk(), size_text(n))); }
    first.push(line(details::location_label(), details::location_of(p)));
    for (cap, time) in [(texts::created(), m.creation_time()), (details::modified_label(), m.last_write_time()), (texts::opened(), m.last_access_time())] {
        if time > 0 { first.push(line(cap, date_text(time))); }
    }
    let (mut more, mut target) = (vec![], None);
    if link && let Some([to, args, start]) = shortcut(p) {
        target = Some(PathBuf::from(&to)).filter(|t| !to.is_empty() && t.exists());
        if !to.is_empty() { more.push(Line { act: target.is_some().then_some(Act::Show), ..line(texts::target(), to) }); }
        for (cap, val) in [(texts::arguments(), args), (texts::start_in(), start)] { if !val.is_empty() { more.push(line(cap, val)); } }
    }
    // a shortcut to a program tells about the program
    let about = if program { Some(p) } else { target.as_deref().filter(|t| t.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe"))) };
    if let Some(about) = about {
        let [name, version, publisher, rights] = version(about, ["FileDescription", "FileVersion", "CompanyName", "LegalCopyright"]);
        let name = winrust_common::names::program(&about.to_string_lossy()).map(String::from).or(name);
        for (cap, val) in [(texts::product(), name), (texts::version(), version), (texts::publisher(), publisher), (texts::rights(), rights)] {
            if let Some(val) = val { more.push(line(cap, val)); }
        }
    }
    if dir { more.push(Line { act: Some(Act::Customize), ..line(texts::look(), "") }); }
    if !dir && !link && !program { more.push(Line { act: Some(Act::Choose), ..line(texts::opens_with(), opener(p).unwrap_or_default()) }); }
    let mut last = vec![];
    if !dir { last.push(switch(texts::read_only(), Act::ReadOnly, m.file_attributes() & FILE_ATTRIBUTE_READONLY != 0)); }
    last.push(switch(texts::hidden(), Act::Hidden, m.file_attributes() & FILE_ATTRIBUTE_HIDDEN != 0));
    if !dir && mark(p).exists() { last.push(switch(texts::blocked(), Act::Blocked, true)); }
    let name = p.file_name().unwrap_or(p.as_os_str()).to_string_lossy().into_owned();
    Some(Facts { name, kind, icon: icon_of(&p.to_path_buf(), dir), cards: [first, more, last].into_iter().filter(|c| !c.is_empty()).collect(), target })
}

/// The facts of the selection.
pub(super) fn of(paths: &[PathBuf]) -> Option<Facts> {
    if let [p] = paths { return one(p); }
    let p = paths.first()?;
    let mut first = vec![line(details::size_label(), ""), line(texts::contains(), "")];
    if paths.iter().all(|o| o.parent() == p.parent()) { first.push(line(details::location_label(), details::location_of(p))); }
    Some(Facts { name: details::selected_title(paths.len()), kind: String::new(), icon: icon_of(p, p.is_dir()), cards: vec![first], target: None })
}

/// Switches a property of `p` on or off.
pub(super) fn set(p: &Path, act: Act, on: bool) -> std::io::Result<()> {
    let bit = match act {
        Act::ReadOnly => FILE_ATTRIBUTE_READONLY,
        Act::Hidden => FILE_ATTRIBUTE_HIDDEN,
        Act::Blocked if !on => return fs::remove_file(mark(p)),
        _ => return Ok(()),
    };
    let was = exact::symlink_metadata(p)?.file_attributes();
    // only what may be set; the rest (a folder, a link, compressed) Windows keeps by itself
    let new = (if on { was | bit } else { was & !bit }) & 0x31A7;
    let ok = unsafe { SetFileAttributesW(w(&exact::exact(p).to_string_lossy()).as_ptr(), if new == 0 { FILE_ATTRIBUTE_NORMAL } else { new }) } != 0;
    if ok && was != INVALID_FILE_ATTRIBUTES { Ok(()) } else { Err(std::io::Error::last_os_error()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = env::temp_dir().join(format!("rx-info-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn numbers_are_in_groups_of_three() {
        assert_eq!([0, 12, 999, 1000, 1234567].map(grouped), ["0", "12", "999", "1\u{A0}000", "1\u{A0}234\u{A0}567"]);
    }

    #[test]
    fn a_folder_counts_everything_inside_it() {
        let d = scratch("count");
        fs::create_dir_all(d.join(r"a\b")).unwrap();
        fs::write(d.join("one"), [0; 10]).unwrap();
        fs::write(d.join(r"a\b\two"), [0; 5]).unwrap();
        let sum = |paths: Vec<PathBuf>| {
            let t = Arc::new(Total::default());
            t.clone().count(paths);
            while !t.done.load(Relaxed) { std::thread::sleep(std::time::Duration::from_millis(2)); }
            (t.files.load(Relaxed), t.folders.load(Relaxed), t.bytes.load(Relaxed))
        };
        assert_eq!(sum(vec![d.clone()]), (2, 2, 15));
        assert_eq!(sum(vec![d.join("a"), d.join("one")]), (2, 2, 15), "of several the folders themselves count too");
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn switches_change_the_file_and_only_that() {
        let d = scratch("set");
        let f = d.join("x.txt");
        fs::write(&f, "x").unwrap();
        let has = |bit: u32| fs::metadata(&f).unwrap().file_attributes() & bit != 0;
        set(&f, Act::Hidden, true).unwrap();
        set(&f, Act::ReadOnly, true).unwrap();
        assert!(has(FILE_ATTRIBUTE_HIDDEN) && has(FILE_ATTRIBUTE_READONLY));
        set(&f, Act::ReadOnly, false).unwrap();
        assert!(has(FILE_ATTRIBUTE_HIDDEN) && !has(FILE_ATTRIBUTE_READONLY));
        fs::write(mark(&f), "[ZoneTransfer]\r\nZoneId=3\r\n").unwrap();
        let blocked = || of(std::slice::from_ref(&f)).unwrap().cards.iter().flatten().any(|l| l.act == Some(Act::Blocked));
        assert!(blocked());
        set(&f, Act::Blocked, false).unwrap();
        assert!(!blocked() && fs::read_to_string(&f).unwrap() == "x");
        assert!(set(&d.join("none"), Act::Hidden, true).is_err() && of(&[d.join("none")]).is_none());
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_program_tells_its_publisher() {
        let exe = Path::new(&env::var("WINDIR").unwrap()).join(r"System32\notepad.exe");
        let [name, version, publisher, _] = version(&exe, ["FileDescription", "FileVersion", "CompanyName", "LegalCopyright"]);
        assert!(name.is_some() && version.is_some() && publisher.unwrap().contains("Microsoft"));
        assert_eq!(super::version(Path::new(r"C:\none.exe"), ["a", "b", "c", "d"]), [None, None, None, None]);
    }
}
