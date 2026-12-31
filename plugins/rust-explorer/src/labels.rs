//! rust-explorer: the colour and the emoji a user gave a folder (#2191), chosen in the window of `folder_look/`. In the macOS
//! style the folder itself wears them (`ui/folder_icon.rs`). Such a folder is a favorite, listed in the left pane.
//! The file and the drawing are in `winrust_common::folder_look`: the dock shows its folders the same way.

use super::*;
use std::sync::RwLock;
use ui::folder_icon::Look;
pub(crate) use winrust_common::folder_look::rgb;
use winrust_common::folder_look::{COLORS, LARGEST, entries, file};

#[derive(Clone, PartialEq, Debug)]
struct Label { look: Look, folder: PathBuf } // the look's tone is a place in COLORS

thread_local! { static LABELS: RefCell<Vec<Label>> = const { RefCell::new(Vec::new()) }; } // as this window last read them, for painting
static LOOKS: RwLock<Option<Vec<Label>>> = RwLock::new(None); // the same for the threads that read icons; None = not read yet

pub(crate) const TONES: usize = COLORS.len();

pub(crate) fn menu_label() -> &'static str {
    t!("Настроить папку…", "Customize folder…", ja: "フォルダーをカスタマイズ…", pt: "Personalizar pasta…", zh: "自定义文件夹…", cs: "Přizpůsobit složku…", es: "Personalizar carpeta…", de: "Ordner anpassen…", fr: "Personnaliser le dossier…", tr: "Klasörü özelleştir…", tw: "自訂資料夾…", ko: "폴더 사용자화…", uk: "Налаштувати папку…", ar: "تخصيص المجلد…", pl: "Dostosuj folder…")
}

pub(crate) fn favorites_label() -> &'static str {
    t!("Избранное", "Favorites", ar: "المفضلة", ja: "お気に入り", pt: "Favoritos", zh: "收藏", es: "Favoritos", de: "Favoriten", fr: "Favoris", tr: "Sık kullanılanlar", tw: "我的最愛", ko: "즐겨찾기", uk: "Вибране", pl: "Ulubione", cs: "Oblíbené")
}

fn parse(text: &str) -> Vec<Label> {
    let mut v: Vec<Label> = Vec::new();
    for (look, path) in entries(text) {
        let Some(folder) = pins::normalize(Path::new(path)) else { continue };
        if !v.iter().any(|l| pins::same_path(&l.folder, &folder)) { v.push(Label { look, folder }); }
    }
    v
}

fn format(v: &[Label]) -> String {
    v.iter().map(|l| {
        let name = l.look.tone.map_or("-", |t| COLORS[t].0);
        let tail = match l.look.size {
            _ if l.look.emoji.is_empty() => String::new(),
            LARGEST => format!("\t{}", l.look.emoji),
            size => format!("\t{}\t{size}", l.look.emoji),
        };
        format!("{name}\t{}{tail}\r\n", l.folder.display())
    }).collect()
}

/// `folder` (normalized) gets the look; the usual one takes it off the list. It keeps its place there.
fn put_look(v: &mut Vec<Label>, folder: PathBuf, look: Look) {
    match (v.iter().position(|l| pins::same_path(&l.folder, &folder)), look == Look::default()) {
        (Some(i), false) => v[i].look = look,
        (Some(i), true) => { v.remove(i); }
        (None, false) => v.push(Label { look, folder }),
        (None, true) => {}
    }
}

/// The folder `from` is `to` now: it and the folders in it keep their looks. False: none of them has one.
fn follow(v: &mut [Label], from: &Path, to: &Path) -> bool {
    let depth = from.components().count();
    let mut any = false;
    for l in v {
        let head: PathBuf = l.folder.components().take(depth).collect();
        if !pins::same_path(&head, from) { continue; }
        let rest: PathBuf = l.folder.components().skip(depth).collect();
        l.folder = if rest.as_os_str().is_empty() { to.into() } else { to.join(rest) };
        any = true;
    }
    any
}

/// `v` with the entry at `from` moved to place `to` of the list without it; false when nothing moved.
fn reorder(v: &mut Vec<Label>, from: usize, to: usize) -> bool {
    if from >= v.len() { return false; }
    let item = v.remove(from);
    let to = to.min(v.len());
    v.insert(to, item);
    to != from
}

/// Where place `to` among the shown entries is in the whole list, both without the entry at `from`.
fn place(v: &[Label], from: usize, to: usize, shown: fn(&Label) -> bool) -> usize {
    v.iter().enumerate().filter(|(i, _)| *i != from).map(|(_, l)| l).enumerate().filter(|(_, l)| shown(l)).nth(to).map_or(v.len(), |(i, _)| i)
}

/// An error: the file is there but cannot be read now, so it must not be replaced.
fn read() -> std::io::Result<Vec<Label>> {
    match fs::read_to_string(file()) {
        Ok(text) => Ok(parse(&text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e),
    }
}

/// Reads the labels again; true when they changed since this window last read them.
pub(crate) fn reload() -> bool {
    let Ok(new) = read() else { return false };
    *LOOKS.write().unwrap_or_else(|e| e.into_inner()) = Some(new.clone());
    LABELS.with_borrow_mut(|v| *v != new && { *v = new; true })
}

/// Folders wear their looks themselves: the macOS style, on the desktop too.
fn worn() -> bool { use winrust_common::style::{Style, style}; !cfg!(test) && style() == Style::Mac }

fn find(v: &[Label], folder: &Path) -> Option<Look> {
    if v.is_empty() { return None; }
    let folder = pins::normalize(folder)?;
    v.iter().find(|l| pins::same_path(&l.folder, &folder)).map(|l| l.look.clone())
}

/// The look the user gave exactly this folder, not the folders in it. For any thread; None outside the macOS style.
pub(crate) fn look(folder: &Path) -> Option<Look> {
    if !worn() { return None; }
    if let Some(v) = &*LOOKS.read().unwrap_or_else(|e| e.into_inner()) { return find(v, folder); }
    let v = read().unwrap_or_default();
    let found = find(&v, folder);
    *LOOKS.write().unwrap_or_else(|e| e.into_inner()) = Some(v);
    found
}

/// The colour to paint for a folder.
pub(crate) fn color(folder: &Path) -> Option<u32> { LABELS.with_borrow(|v| find(v, folder)).and_then(|l| l.tone).map(|i| COLORS[i].1) }

/// Whether a folder is one of the favorites: with a colour, or in the macOS style with an emoji alone too.
fn favorite(l: &Label) -> bool { l.look.tone.is_some() || worn() }

/// The favorites of the left pane.
pub(crate) fn folders() -> Vec<PathBuf> { LABELS.with_borrow(|v| v.iter().filter(|l| favorite(l)).map(|l| l.folder.clone()).collect()) }

fn update(change: impl FnOnce(&mut Vec<Label>) -> bool) -> std::io::Result<()> {
    // two windows must not read the same old list and each overwrite the other's edit
    let _guard = pins::EditLock::acquire()?;
    let mut v = read()?;
    if !change(&mut v) { return Ok(()); }
    let (file, temp) = (file(), file().with_extension("tmp"));
    if let Some(d) = file.parent() { fs::create_dir_all(d)?; }
    fs::write(&temp, format(&v))?;
    fs::rename(&temp, &file) // readers see either the complete old list or the complete new one
}

/// Gives `folder` a look, in every window.
pub(crate) fn set_look(h: HWND, folder: &Path, look: Look) {
    let done = pins::normalize(folder).ok_or_else(|| std::io::ErrorKind::InvalidInput.into())
        .and_then(|folder| update(|v| { put_look(v, folder, look); true }));
    saved(h, done);
}

/// A folder got another name in this window: its look goes along.
pub(crate) fn renamed(h: HWND, from: &Path, to: &Path) {
    let (Some(from), Some(to)) = (pins::normalize(from), pins::normalize(to)) else { return };
    let mut moved = false;
    if LABELS.with_borrow(Vec::is_empty) { return; }
    let done = update(|v| { moved = follow(v, &from, &to); moved });
    if moved || done.is_err() { saved(h, done); }
}

/// Moves the labelled folder `folder` to place `to` of the Favorites list without it (dragged in the left pane, #2715).
fn move_to(folder: &Path, to: usize) -> std::io::Result<()> {
    let folder = pins::normalize(folder).ok_or(std::io::ErrorKind::InvalidInput)?;
    update(|v| match v.iter().position(|l| pins::same_path(&l.folder, &folder)) {
        Some(from) => { let to = place(v, from, to, favorite); reorder(v, from, to) }
        None => false, // another window removed its label meanwhile
    })
}

/// "Favorites" in the left pane is folded: a marker file, kept across restarts.
fn folded_marker() -> PathBuf { file().with_file_name("folder-labels-folded.txt") }
pub(crate) fn folded() -> bool { folded_marker().exists() }
pub(crate) fn flip_folded() {
    flip_marker(&folded_marker());
    ui::nav_refresh();
}

fn saved(h: HWND, result: std::io::Result<()>) {
    if let Err(e) = result {
        return warn(h, &tf!("Не удалось сохранить метку: {}", "Couldn't save the label: {}", ar: "تعذر حفظ التسمية: {}", ja: "ラベルを保存できませんでした: {}", pt: "Não foi possível salvar a etiqueta: {}", zh: "无法保存标签：{}", es: "No se pudo guardar la etiqueta: {}", de: "Markierung konnte nicht gespeichert werden: {}", fr: "Impossible d’enregistrer l’étiquette : {}", tr: "Etiket kaydedilemedi: {}", tw: "無法儲存標籤：{}", ko: "라벨을 저장할 수 없습니다: {}", uk: "Не вдалося зберегти мітку: {}", pl: "Nie udało się zapisać etykiety: {}", cs: "Štítek nelze uložit: {}", e));
    }
    if desk() { follow_desktop(h); } else { ui::nav_refresh_pins(); }
    let message = pins::changed_msg();
    if message != 0 { unsafe { PostMessageW(HWND_BROADCAST, message, h as usize, 0); } }
}

/// The looks changed: the desktop's folders are painted anew.
pub(crate) fn follow_desktop(h: HWND) {
    if !reload() { return; }
    rowicons::folders_changed();
    let list = ST.with_borrow(|st| st.list);
    if !list.is_null() { unsafe { desk_alpha::request_render(list) }; }
    unsafe { InvalidateRect(h, ptr::null(), 0) };
}

/// A favorite folder dragged to place `to` of the Favorites list without it.
pub(crate) fn move_item(h: HWND, folder: &Path, to: usize) {
    saved(h, move_to(folder, to));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn label(tone: Option<usize>, folder: &str, emoji: &str) -> Label { Label { look: Look { tone, emoji: emoji.into(), ..Look::default() }, folder: folder.into() } }

    #[test]
    fn looks_survive_the_file_and_the_labels_of_before_are_read() {
        let v = parse("red\tC:\\Work\r\npink\tC:\\Nope\r\nno tab\r\n-\tC:\\Bare\r\n-\tC:\\Games\t\u{1F3AE}\r\nblue\t\\\\nas\\leo\\Pictures\t\u{1F5BC}\u{FE0F}\r\ngreen\tc:/work/\r\n");
        // the first line of a folder counts
        assert_eq!(v, [label(Some(0), r"C:\Work", ""), label(None, r"C:\Games", "\u{1F3AE}"), label(Some(4), r"\\nas\leo\Pictures", "\u{1F5BC}\u{FE0F}")]);
        assert_eq!(parse(&format(&v)), v);
        let small = parse("-\tC:\\a\tx\t35\nred\tC:\\b\t\t35\n");
        assert_eq!((small[0].look.size, small[1].look.size, format(&small).as_str()), (35, LARGEST, "-\tC:\\a\tx\t35\r\nred\tC:\\b\r\n"));
    }

    #[test]
    fn a_folder_has_one_look_and_keeps_its_place() {
        let mut v = parse("red\tC:\\a\nblue\tC:\\b\n");
        let look = |tone, emoji: &str| Look { tone, emoji: emoji.into(), ..Look::default() };
        put_look(&mut v, r"c:\A".into(), look(Some(3), "x"));
        put_look(&mut v, r"C:\c".into(), look(None, "y"));
        assert_eq!(v, [label(Some(3), r"C:\a", "x"), label(Some(4), r"C:\b", ""), label(None, r"C:\c", "y")]);
        put_look(&mut v, r"C:\b".into(), Look::default());
        put_look(&mut v, r"C:\gone".into(), Look::default());
        assert_eq!(v.len(), 2);
        assert_eq!(find(&v, Path::new(r"C:\A\")), Some(look(Some(3), "x")));
        assert_eq!(find(&v, Path::new(r"C:\a\inside")), None);
    }

    #[test]
    fn a_renamed_folder_takes_its_look_and_those_inside_along() {
        let mut v = vec![label(Some(0), r"C:\Work", ""), label(None, r"C:\Work\Old\Deep", "x"), label(Some(1), r"C:\Workshop", "")];
        assert!(follow(&mut v, Path::new(r"C:\work"), Path::new(r"C:\Job")));
        assert_eq!(v, [label(Some(0), r"C:\Job", ""), label(None, r"C:\Job\Old\Deep", "x"), label(Some(1), r"C:\Workshop", "")]);
        assert!(!follow(&mut v, Path::new(r"D:\"), Path::new(r"E:\")));
    }

    #[test]
    fn a_place_in_the_pane_counts_only_what_is_shown_there() {
        let v = parse("red\tC:\\a\n-\tC:\\b\tx\ngreen\tC:\\c\nblue\tC:\\d\n");
        let coloured = |l: &Label| l.look.tone.is_some();
        assert_eq!([0, 1, 2].map(|to| place(&v, 0, to, coloured)), [1, 2, 4]); // left: b (hidden), c, d
        assert_eq!([0, 1, 2, 3].map(|to| place(&v, 3, to, |_| true)), [0, 1, 2, 4]);
    }

    #[test]
    fn favorites_reorder_preserves_colors_and_drops_into_the_chosen_gap() {
        let base = || parse("red\tC:\\a\norange\tC:\\b\ngreen\tC:\\c\nblue\tC:\\d\n");
        let dropped = |from: usize, gap: usize| {
            let mut v = base();
            let moved = reorder(&mut v, from, pins::drop_place(from, gap));
            let order: Vec<(usize, String)> = v.into_iter().map(|l| (l.look.tone.unwrap(), l.folder.file_name().unwrap().to_string_lossy().into_owned())).collect();
            (order, moved)
        };
        assert_eq!(dropped(0, 4), (vec![(1, "b".into()), (3, "c".into()), (4, "d".into()), (0, "a".into())], true));
        assert_eq!(dropped(3, 0), (vec![(4, "d".into()), (0, "a".into()), (1, "b".into()), (3, "c".into())], true));
        assert_eq!(dropped(1, 3), (vec![(0, "a".into()), (3, "c".into()), (1, "b".into()), (4, "d".into())], true));
        assert_eq!(dropped(2, 1), (vec![(0, "a".into()), (3, "c".into()), (1, "b".into()), (4, "d".into())], true));
        assert!(!dropped(1, 1).1);
        assert!(!dropped(1, 2).1);
        let mut v = base();
        assert!(!reorder(&mut v, 9, 0));
        assert!(reorder(&mut v, 0, 99) && v.last() == Some(&label(Some(0), r"C:\a", "")));
    }
}
