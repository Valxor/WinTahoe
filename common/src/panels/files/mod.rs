//! The window to open a file, to save one or to choose a folder: places at the left, the folder's list, and what to do
//! below, as in the Finder. `ask` waits for the answer. This file is what can be said without a window; `wnd` is the
//! window, `acts` what a click and a key do, `paint` draws it, `places` are the folders at the left.
mod acts;
mod paint;
mod places;
mod texts;
mod wnd;

pub use wnd::preview;
use wnd::View;

use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mode { #[default] Open, Save, Folder }

#[derive(Clone, Copy, Default)]
pub struct Ask<'a> {
    pub mode: Mode,
    /// What the window is called; "" for "Open", "Save" or "Choose a folder".
    pub title: &'a str,
    /// Pairs of a label and its masks, as Windows' dialogs have them: "Pictures|*.png;*.jpg|All|*.*|", with | or a 0.
    pub filter: &'a str,
    /// The name to save under. A whole path also says where.
    pub name: &'a str,
    pub folder: Option<&'a Path>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Answer { Path(PathBuf), Cancelled, NotShown }

/// Shows the window over `owner` and waits. NotShown: there is no window to be had.
pub fn ask(owner: windows_sys::Win32::Foundation::HWND, a: &Ask) -> Answer { wnd::run(owner, a) }

/// `ask`, for who only wants the path.
pub fn pick(owner: windows_sys::Win32::Foundation::HWND, a: &Ask) -> Option<PathBuf> {
    match ask(owner, a) { Answer::Path(p) => Some(p), Answer::Cancelled | Answer::NotShown => None }
}

/// (label, masks in lower case) of a filter text.
fn filters(text: &str) -> Vec<(String, Vec<String>)> {
    let mut parts = text.split(['|', '\0']);
    let mut v = vec![];
    while let (Some(label), Some(masks)) = (parts.next(), parts.next()) {
        if label.is_empty() || masks.is_empty() { break; }
        v.push((label.to_string(), masks.split(';').map(|m| m.trim().to_lowercase()).filter(|m| !m.is_empty()).collect()));
    }
    v
}

/// Whether a name (in lower case) goes through the masks. No masks: everything does.
fn passes(name: &str, masks: &[String]) -> bool {
    masks.is_empty() || masks.iter().any(|m| match m.strip_prefix('*') {
        Some("" | ".*") => true,
        Some(end) => name.ends_with(end),
        None => name == m,
    })
}

/// The extension that goes behind a name typed without one: that of the first mask, unless it is "all".
fn extension(masks: &[String]) -> Option<&str> {
    masks.first()?.strip_prefix("*.").filter(|e| !e.is_empty() && !e.contains(['*', '?']))
}

/// Where a typed name leads from `folder`; None when Windows allows no such name.
fn target(folder: &Path, typed: &str, ext: Option<&str>) -> Option<PathBuf> {
    let typed = typed.trim().trim_matches('"');
    let last = typed.rsplit(['\\', '/']).next().unwrap_or("");
    let drive = typed.as_bytes().get(1) == Some(&b':');
    if last.trim_matches(['.', ' ']).is_empty() || last.contains(['<', '>', '|', '?', '*', ':']) || typed.chars().any(char::is_control) || (typed.contains(':') && !drive) { return None; }
    let mut p = folder.join(typed.replace('/', "\\"));
    if p.extension().is_none() && let Some(e) = ext { p.as_mut_os_string().push(format!(".{e}")); }
    Some(p)
}

/// Whether what stands in the search field is a place rather than a part of a name.
fn is_path(text: &str) -> bool {
    let t = text.trim();
    t.starts_with(r"\\") || (t.as_bytes().get(1) == Some(&b':') && t.as_bytes()[0].is_ascii_alphabetic())
}

#[derive(Clone, PartialEq, Eq, Debug)]
struct Item { name: String, lower: String, dir: bool, size: u64, time: u64 }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Sort { Name, Time, Size }

/// Folders first, then by the column; equal ones by name. Numbers in names count as numbers.
fn sort(v: &mut [Item], by: Sort, down: bool) {
    use windows_sys::Win32::UI::Shell::StrCmpLogicalW;
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let mut keyed: Vec<(Vec<u16>, Item)> = v.iter().map(|i| (wide(&i.lower), i.clone())).collect();
    keyed.sort_by(|(ka, a), (kb, b)| {
        let name = || unsafe { StrCmpLogicalW(ka.as_ptr(), kb.as_ptr()) }.cmp(&0);
        let o = match by { Sort::Name => name(), Sort::Time => a.time.cmp(&b.time).then_with(name), Sort::Size => a.size.cmp(&b.size).then_with(name) };
        b.dir.cmp(&a.dir).then(if down { o.reverse() } else { o })
    });
    for (to, (_, i)) in v.iter_mut().zip(keyed) { *to = i; }
}

/// What a folder holds, without what is hidden.
fn read(dir: &Path) -> std::io::Result<Vec<Item>> {
    use std::os::windows::fs::MetadataExt;
    Ok(std::fs::read_dir(dir)?.flatten().filter_map(|e| {
        let m = e.metadata().ok()?;
        if m.file_attributes() & 6 != 0 { return None; } // hidden or of the system
        let name = e.file_name().to_string_lossy().into_owned();
        // a link to a folder is one to go into
        let dir = m.is_dir() || (m.file_type().is_symlink() && e.path().is_dir());
        Some(Item { lower: name.to_lowercase(), name, dir, size: m.file_size(), time: m.last_write_time() })
    }).collect())
}

fn size_text(b: u64) -> String {
    match b {
        0..0x10_0000 => format!("{} KB", b.div_ceil(1024)),
        0x10_0000..0x4000_0000 => format!("{:.1} MB", b as f64 / (1u64 << 20) as f64),
        _ => format!("{:.2} GB", b as f64 / (1u64 << 30) as f64),
    }
}

/// A name for a new folder that is free in `dir`.
fn free_name(dir: &Path, base: &str) -> String {
    (1..).map(|n| if n == 1 { base.to_string() } else { format!("{base} ({n})") }).find(|n| !dir.join(n).exists()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_filter_comes_in_pairs() {
        let f = filters("Pictures|*.PNG;*.jpg|All|*.*|");
        assert_eq!(f, vec![("Pictures".into(), vec!["*.png".into(), "*.jpg".into()]), ("All".into(), vec!["*.*".into()])]);
        assert_eq!(filters("Text\0*.txt\0\0").len(), 1);
        assert!(filters("").is_empty());
        assert!(passes("a.png", &f[0].1) && !passes("a.txt", &f[0].1) && passes("a", &f[1].1) && passes("a", &[]));
        assert_eq!((extension(&f[0].1), extension(&f[1].1), extension(&[])), (Some("png"), None, None));
    }

    #[test]
    fn a_typed_name_gets_its_extension_and_its_place() {
        let d = Path::new(r"C:\Work");
        let t = |s, e| target(d, s, e).map(|p| p.display().to_string());
        assert_eq!(t("notes", Some("txt")).as_deref(), Some(r"C:\Work\notes.txt"));
        assert_eq!(t("notes.md", Some("txt")).as_deref(), Some(r"C:\Work\notes.md"));
        assert_eq!(t(r#""D:\a b\c.txt""#, None).as_deref(), Some(r"D:\a b\c.txt"));
        assert_eq!(t("in/there", None).as_deref(), Some(r"C:\Work\in\there"));
        for bad in ["", "  ", "..", "a?b", "a:b", "a<b", "x\u{7}"] { assert_eq!(t(bad, None), None, "{bad}"); }
    }

    #[test]
    fn a_place_is_told_from_a_part_of_a_name() {
        assert!(is_path(r"C:\Users") && is_path("d:") && is_path(r"\\server\share"));
        assert!(!is_path("report") && !is_path("a b: c") && !is_path(""));
    }

    #[test]
    fn folders_come_first_and_numbers_count_as_numbers() {
        let i = |name: &str, dir, size| Item { name: name.into(), lower: name.to_lowercase(), dir, size, time: 0 };
        let mut v = vec![i("b10", false, 1), i("B2", false, 5), i("z", true, 0), i("a", true, 0)];
        let names = |v: &[Item]| v.iter().map(|i| i.name.clone()).collect::<Vec<_>>().join(" ");
        sort(&mut v, Sort::Name, false);
        assert_eq!(names(&v), "a z B2 b10");
        sort(&mut v, Sort::Size, true);
        assert_eq!(names(&v), "z a B2 b10");
    }

    #[test]
    fn a_folder_is_read_and_a_new_one_gets_a_free_name() {
        let d = std::env::temp_dir().join(format!("wintahoe-files-{}", std::process::id()));
        std::fs::create_dir_all(d.join("New folder")).unwrap();
        std::fs::write(d.join("a.txt"), "x").unwrap();
        let mut v = read(&d).unwrap();
        sort(&mut v, Sort::Name, false);
        let free = free_name(&d, "New folder");
        std::fs::remove_file(d.join("a.txt")).unwrap();
        std::fs::remove_dir(d.join("New folder")).unwrap();
        std::fs::remove_dir(&d).unwrap();
        assert_eq!(v.iter().map(|i| (i.name.as_str(), i.dir)).collect::<Vec<_>>(), [("New folder", true), ("a.txt", false)]);
        assert_eq!(free, "New folder (2)");
        assert!(read(&d).is_err());
    }
}
