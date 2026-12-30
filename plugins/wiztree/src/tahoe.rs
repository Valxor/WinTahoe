//! The disk map in WinTahoe: at the left the disks and the largest things of the open folder, on the window's edge; at the right
//! the head with the way back and the map as round tiles. What a click on the map does is in `ui.rs`, for every style.
use crate::{layout::{APP, App, OTHER, Tree, other, page, rgb, squarify}, ui::{fixed_drives, footer_text, rescan}, wide};
use std::{cell::{Cell, RefCell}, ptr::{null, null_mut}};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, Storage::FileSystem::{GetDiskFreeSpaceExW, GetVolumeInformationW}, UI::WindowsAndMessaging::*};
use winrust_common::{mft::{ROOT, path_of}, style::{mix, pal, style}, t, tf};
use winrust_window::{self as win, HEAD, Ink, inside, point};

const SIDE: i32 = 244;
const DRIVE_TOP: i32 = 84;
const DRIVE_H: i32 = 58;
const ROW_H: i32 = 30;
const LARGEST: usize = 9;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Part {
    Back,
    Again,
    Show,
    Drive(usize),
    Item(usize),
}

struct Drive {
    letter: char,
    name: String,
    used: u64,
    all: u64,
}

thread_local! {
    static HOT: Cell<Option<Part>> = const { Cell::new(None) };
    static DRIVES: RefCell<Vec<Drive>> = const { RefCell::new(Vec::new()) };
}

/// Bytes with the units of the interface language.
fn size(b: u64) -> String {
    use winrust_common::Lang::*;
    let units: Vec<&str> = t!("Б КБ МБ ГБ ТБ", "B KB MB GB TB", fr: "o Ko Mo Go To", uk: "Б КБ МБ ГБ ТБ", ja: "B KB MB GB TB", pt: "B KB MB GB TB", zh: "B KB MB GB TB", cs: "B kB MB GB TB", es: "B KB MB GB TB", de: "B KB MB GB TB", tr: "B KB MB GB TB", tw: "B KB MB GB TB", ko: "B KB MB GB TB", ar: "بايت كيلوبايت ميغابايت غيغابايت تيرابايت", pl: "B KB MB GB TB").split(' ').collect();
    let (mut v, mut i) = (b as f64, 0);
    while v >= 1024.0 && i + 1 < units.len() {
        (v, i) = (v / 1024.0, i + 1);
    }
    let digits = if i < 2 || v >= 100.0 { 0 } else { 1 };
    let v = format!("{v:.digits$}");
    let comma = !matches!(winrust_common::lang!(), En | Ja | Zh | ZhTw | Ko);
    format!("{} {}", if comma { v.replace('.', ",") } else { v }, units[i])
}

/// The disks again: asked when a scan starts, their free space changes.
pub(crate) fn read_drives() {
    let v = fixed_drives().into_iter().map(|letter| {
        let root = wide(&format!("{letter}:\\"));
        let (mut free, mut all, mut name) = (0u64, 0u64, [0u16; 64]);
        unsafe {
            GetDiskFreeSpaceExW(root.as_ptr(), null_mut(), &mut all, &mut free);
            GetVolumeInformationW(root.as_ptr(), name.as_mut_ptr(), 64, null_mut(), null_mut(), null_mut(), null_mut(), 0);
        }
        let n = name.iter().position(|&c| c == 0).unwrap_or(0);
        let name = if n == 0 { t!("Локальный диск", "Local disk", ar: "قرص محلي", ja: "ローカル ディスク", pt: "Disco local", zh: "本地磁盘", es: "Disco local", de: "Lokaler Datenträger", fr: "Disque local", tr: "Yerel disk", tw: "本機磁碟", uk: "Локальний диск", pl: "Dysk lokalny", cs: "Místní disk", ko: "로컬 디스크").into() } else { String::from_utf16_lossy(&name[..n]) };
        Drive { letter, name, used: all.saturating_sub(free), all }
    }).collect();
    DRIVES.set(v);
}

fn drive_rect(i: usize, dpi: i32) -> RECT {
    let px = |v: i32| v * dpi / 96;
    let top = px(DRIVE_TOP) + i as i32 * px(DRIVE_H);
    RECT { left: px(10), top, right: px(SIDE - 10), bottom: top + px(DRIVE_H - 4) }
}

fn item_rect(i: usize, drives: usize, dpi: i32) -> RECT {
    let px = |v: i32| v * dpi / 96;
    let top = px(DRIVE_TOP + 42) + drives as i32 * px(DRIVE_H) + i as i32 * px(ROW_H);
    RECT { left: px(10), top, right: px(SIDE - 10), bottom: top + px(ROW_H) }
}

/// The round buttons of the head: the way back at the left, the others at the right end.
fn button(p: Part, w: i32, dpi: i32) -> RECT {
    let px = |v: i32| v * dpi / 96;
    let left = match p {
        Part::Back => px(SIDE + 14),
        Part::Again => w - px(14 + 32),
        _ => w - px(14 + 32 + 38),
    };
    let top = px((HEAD - 32) / 2);
    RECT { left, top, right: left + px(32), bottom: top + px(32) }
}

/// The largest things of the open folder, without the rest that has no name.
fn largest(a: &App, t: &Tree) -> Vec<u32> {
    t.kids.get(&a.cur).map_or(vec![], |v| v.iter().copied().take(LARGEST).collect())
}

fn hit(h: HWND, p: (i32, i32)) -> Option<Part> {
    let mut rc = RECT::default();
    unsafe { GetClientRect(h, &mut rc) };
    APP.with_borrow(|a| {
        for b in [Part::Again, Part::Show, Part::Back] {
            if inside(&button(b, rc.right, a.dpi), p) {
                return (b != Part::Back || !a.history.is_empty()).then_some(b);
            }
        }
        let drives = DRIVES.with_borrow(Vec::len);
        if let Some(i) = (0..drives).find(|&i| inside(&drive_rect(i, a.dpi), p)) {
            return Some(Part::Drive(i));
        }
        let n = a.tree.as_ref().map_or(0, |t| largest(a, t).len());
        (0..n).find(|&i| inside(&item_rect(i, drives, a.dpi), p)).map(Part::Item)
    })
}

/// Sees every message first; Some = it was for the frame, the head or the sidebar.
pub(crate) unsafe fn message(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
    if !win::on() {
        return None;
    }
    let dpi = APP.with_borrow(|a| a.dpi);
    if let Some(r) = unsafe { win::message(h, msg, wp, lp, dpi, |p| hit(h, p).is_some()) } {
        return Some(r);
    }
    let redraw = || unsafe { InvalidateRect(h, null(), 0) };
    match msg {
        WM_GETMINMAXINFO => {
            unsafe { (*(lp as *mut MINMAXINFO)).ptMinTrackSize = POINT { x: 760 * dpi / 96, y: 480 * dpi / 96 } };
            return Some(0);
        }
        WM_MOUSEMOVE => {
            let hot = hit(h, point(lp));
            if HOT.replace(hot) != hot {
                redraw();
            }
        }
        WM_LBUTTONDOWN => {
            let part = hit(h, point(lp))?;
            let (drive, folder) = APP.with_borrow(|a| (a.drive, a.tree.as_ref().map(|t| path_of(&t.recs, a.cur, a.drive).0)));
            match part {
                Part::Back => APP.with_borrow_mut(App::back),
                Part::Again => rescan(h, drive),
                Part::Show => winrust_common::reveal(&folder.unwrap_or(format!("{drive}:\\"))),
                Part::Drive(i) => {
                    if let Some(d) = DRIVES.with_borrow(|v| v.get(i).map(|d| d.letter)) {
                        rescan(h, d);
                    }
                }
                Part::Item(i) => {
                    let file = APP.with_borrow_mut(|a| {
                        let t = a.tree.as_ref()?;
                        let id = *largest(a, t).get(i)?;
                        if t.recs[&id].dir {
                            a.enter(id);
                            return None;
                        }
                        Some(path_of(&t.recs, id, a.drive).0)
                    });
                    if let Some(p) = file {
                        winrust_common::reveal(&p);
                    }
                }
            }
            HOT.set(hit(h, point(lp)));
            redraw();
            return Some(0);
        }
        _ => {}
    }
    None
}

/// Apple's system colours; a name always gets the same one.
const HUES: [u32; 9] = [rgb(10, 132, 255), rgb(94, 92, 230), rgb(191, 90, 242), rgb(255, 69, 108), rgb(255, 105, 60), rgb(255, 159, 10), rgb(48, 209, 88), rgb(64, 200, 224), rgb(172, 142, 104)];

fn hue(name: &str, dir: bool) -> u32 {
    let key = if dir { name } else { name.rsplit_once('.').map_or("", |e| e.1) };
    HUES[key.bytes().fold(7usize, |a, b| a.wrapping_mul(31).wrapping_add(b.to_ascii_lowercase() as usize)) % HUES.len()]
}

/// A tile: the colour of its name, sunk in the background, files more than folders.
fn tint(name: &str, dir: bool) -> u32 {
    mix(pal().bg, hue(name, dir), if style().light() { 0.62 } else if dir { 0.55 } else { 0.36 })
}

fn sidebar(ink: &Ink, a: &App, h: i32) {
    let (p, px) = (pal(), |v| ink.px(v));
    let side = mix(p.bg, p.text, 0.045);
    ink.fill(RECT { left: 0, top: 0, right: px(SIDE), bottom: h }, side);
    let caption = |s: &str, top: i32| ink.line(s, RECT { left: px(22), top, right: px(SIDE - 12), bottom: top + px(20) }, p.dim, 12, 600, DT_LEFT);
    caption(t!("Диски", "Disks", ar: "الأقراص", ja: "ディスク", pt: "Discos", zh: "磁盘", es: "Discos", de: "Datenträger", fr: "Disques", tr: "Diskler", tw: "磁碟", uk: "Диски", pl: "Dyski", cs: "Disky", ko: "디스크"), px(DRIVE_TOP - 24));
    let drives = DRIVES.with_borrow(|v| {
        for (i, d) in v.iter().enumerate() {
            let (r, on) = (drive_rect(i, a.dpi), d.letter == a.drive);
            if on || HOT.get() == Some(Part::Drive(i)) {
                ink.round(r, if on { p.accent } else { mix(side, p.text, 0.07) }, px(20));
            }
            let (fg, dim) = if on { (rgb(255, 255, 255), rgb(225, 236, 255)) } else { (p.text, p.dim) };
            ink.glyph("\u{EDA2}", RECT { left: r.left + px(6), right: r.left + px(38), bottom: r.bottom - px(10), ..r }, fg, 18);
            let text = RECT { left: r.left + px(42), top: r.top + px(5), right: r.right - px(12), bottom: r.top + px(24) };
            ink.line(&format!("{} ({}:)", d.name, d.letter), text, fg, 14, 600, DT_LEFT);
            let free = size(d.all - d.used);
            ink.line(&tf!("Свободно {free}", "{free} free", ar: "{free} متاحة", ja: "空き {free}", pt: "{free} livres", zh: "可用 {free}", es: "{free} libres", de: "{free} frei", fr: "{free} libres", tr: "{free} boş", tw: "可用 {free}", uk: "Вільно {free}", pl: "{free} wolne", cs: "{free} volných", ko: "{free} 사용 가능"), RECT { top: text.bottom - px(1), bottom: text.bottom + px(15), ..text }, dim, 12, 400, DT_LEFT);
            let track = RECT { left: text.left, right: text.right, top: r.bottom - px(9), bottom: r.bottom - px(5) };
            ink.round(track, mix(if on { p.accent } else { side }, if on { rgb(255, 255, 255) } else { p.text }, 0.25), px(4));
            let part = if d.all == 0 { 0.0 } else { d.used as f64 / d.all as f64 };
            let full = if on { rgb(255, 255, 255) } else if part > 0.9 { rgb(255, 69, 58) } else { p.accent };
            ink.round(RECT { right: track.left + ((track.right - track.left) as f64 * part) as i32, ..track }, full, px(4));
        }
        v.len()
    });
    let Some(t) = &a.tree else { return };
    let ids = largest(a, t);
    if !ids.is_empty() {
        caption(t!("Самое большое здесь", "Largest here", ar: "الأكبر هنا", ja: "ここで最大", pt: "Maiores aqui", zh: "此处最大", es: "Lo más grande aquí", de: "Größtes hier", fr: "Le plus gros ici", tr: "Buradaki en büyükler", tw: "此處最大", uk: "Найбільше тут", pl: "Największe tutaj", cs: "Největší zde", ko: "여기서 가장 큰 항목"), item_rect(0, drives, a.dpi).top - px(26));
    }
    for (i, id) in ids.iter().enumerate() {
        let r = item_rect(i, drives, a.dpi);
        if r.bottom > h - px(6) {
            break;
        }
        let rec = &t.recs[id];
        if HOT.get() == Some(Part::Item(i)) {
            ink.round(r, mix(side, p.text, 0.08), px(16));
        }
        let mid = (r.top + r.bottom) / 2;
        ink.round(RECT { left: r.left + px(12), top: mid - px(5), right: r.left + px(22), bottom: mid + px(5) }, hue(&rec.name, rec.dir), px(10));
        let bytes = size(t.tot[id]);
        let w = ink.width(&bytes, 12, 400);
        ink.line(&bytes, RECT { left: r.right - px(12) - w, right: r.right - px(12), ..r }, p.dim, 12, 400, DT_RIGHT);
        ink.line(&rec.name, RECT { left: r.left + px(32), right: r.right - px(20) - w, ..r }, p.text, 13, 400, DT_LEFT);
    }
}

fn head(ink: &Ink, a: &App, w: i32) {
    let (p, px) = (pal(), |v| ink.px(v));
    for (b, sign) in [(Part::Back, "\u{E76B}"), (Part::Show, "\u{E838}"), (Part::Again, "\u{E72C}")] {
        let r = button(b, w, a.dpi);
        let ok = b != Part::Back || !a.history.is_empty();
        ink.round(r, mix(p.bg, p.text, if ok && HOT.get() == Some(b) { 0.20 } else { 0.09 }), r.bottom - r.top);
        ink.glyph(sign, r, if ok { p.text } else { mix(p.bg, p.text, 0.30) }, 13);
    }
    let (left, right) = (px(SIDE + 14 + 32 + 14), button(Part::Show, w, a.dpi).left - px(12));
    let drive = format!("{}:", a.drive);
    let (name, about) = match &a.tree {
        Some(t) => {
            let bytes = size(t.tot.get(&a.cur).copied().unwrap_or(0));
            let name = if a.cur == ROOT { DRIVES.with_borrow(|v| v.iter().find(|d| d.letter == a.drive).map(|d| format!("{} ({}:)", d.name, d.letter))).unwrap_or(drive) } else { t.recs[&a.cur].name.clone() };
            (name, format!("{bytes}   {}", path_of(&t.recs, a.cur, a.drive).0))
        }
        None => (drive, String::new()),
    };
    if about.is_empty() {
        ink.line(&name, RECT { left, top: 0, right, bottom: px(HEAD) }, p.text, 15, 600, DT_LEFT);
    } else {
        ink.line(&name, RECT { left, top: px(7), right, bottom: px(28) }, p.text, 14, 600, DT_LEFT);
        ink.line(&about, RECT { left, top: px(27), right, bottom: px(45) }, p.dim, 12, 400, DT_LEFT | DT_PATH_ELLIPSIS);
    }
}

/// The whole window; `real` is the window's own context, which knows what needs painting.
pub(crate) fn paint(h: HWND, real: HDC, mem: HDC, w: i32, bottom: i32) {
    APP.with_borrow_mut(|a| {
        let (ink, p) = (Ink::new(mem, a.dpi), pal());
        let px = |v| ink.px(v);
        ink.fill(RECT { left: 0, top: 0, right: w, bottom }, p.bg);
        let foot = RECT { left: px(SIDE + 16), top: bottom - a.bars().1, right: w - px(14), bottom };
        a.cells.clear();
        let mut words = a.status.clone();
        if let Some(t) = &a.tree {
            let view = a.page.get_or_insert_with(|| page(t, a.cur, a.offset));
            let label = other(view.count);
            let (x, y) = (px(SIDE + 12), px(HEAD + 2));
            for (id, r) in squarify(&view.items, (x as f64, y as f64, (w - x - px(10)) as f64, (foot.top - y) as f64)) {
                a.cells.push((RECT { left: r[0] as i32, top: r[1] as i32, right: r[2] as i32, bottom: r[3] as i32 }, id));
            }
            for (n, (c, id)) in a.cells.iter().enumerate() {
                if unsafe { RectVisible(real, c) } == 0 {
                    continue;
                }
                let (name, bytes, back) = if *id == OTHER {
                    (label.as_str(), view.rest, mix(p.bg, p.text, 0.14))
                } else {
                    let rec = &t.recs[id];
                    (rec.name.as_str(), t.tot[id], tint(&rec.name, rec.dir))
                };
                let g = px(2).min((c.right - c.left) / 6).min((c.bottom - c.top) / 6);
                let r = RECT { left: c.left + g, top: c.top + g, right: c.right - g, bottom: c.bottom - g };
                let hot = a.hot == Some(n);
                ink.round(r, if hot { mix(back, rgb(255, 255, 255), 0.22) } else { back }, px(18));
                if r.right - r.left > px(64) && r.bottom - r.top > px(44) {
                    let fg = if style().light() { p.text } else { rgb(255, 255, 255) };
                    let row = RECT { left: r.left + px(10), top: r.top + px(7), right: r.right - px(8), bottom: r.top + px(25) };
                    ink.line(name, row, fg, 13, 600, DT_LEFT);
                    ink.line(&size(bytes), RECT { top: row.bottom, bottom: row.bottom + px(16), ..row }, mix(back, fg, 0.75), 12, 400, DT_LEFT);
                }
            }
            let hover = a.hot.and_then(|n| a.cells.get(n)).map(|(_, id)| {
                if *id == OTHER { format!("{label}    {}", size(view.rest)) } else { format!("{}    {}", path_of(&t.recs, *id, a.drive).0, size(t.tot[id])) }
            });
            words = footer_text(&a.status, hover, || t!("Щелчок по папке открывает её, по файлу показывает его", "Click a folder to open it, a file to show it", ar: "انقر على مجلد لفتحه أو على ملف لإظهاره", ja: "フォルダーをクリックして開き、ファイルをクリックして表示", pt: "Clique numa pasta para abri-la, num arquivo para mostrá-lo", zh: "单击文件夹将其打开，单击文件将其显示", es: "Haz clic en una carpeta para abrirla o en un archivo para mostrarlo", de: "Klick auf einen Ordner öffnet ihn, auf eine Datei zeigt sie", fr: "Clique sur un dossier pour l’ouvrir, sur un fichier pour le montrer", tr: "Açmak için klasöre, göstermek için dosyaya tıklayın", tw: "按一下資料夾將其開啟，按一下檔案將其顯示", uk: "Клацніть теку, щоб відкрити її, або файл, щоб показати його", pl: "Kliknij folder, aby go otworzyć, plik, aby go pokazać", cs: "Kliknutím složku otevřete, soubor zobrazíte", ko: "폴더를 클릭하면 열리고 파일을 클릭하면 위치가 표시됩니다").into());
        } else {
            let mid = (px(SIDE) + w) / 2;
            let y = bottom / 2 - px(50);
            ink.round(RECT { left: mid - px(38), top: y, right: mid + px(38), bottom: y + px(76) }, mix(p.bg, p.accent, 0.22), px(38));
            ink.glyph("\u{EDA2}", RECT { left: mid - px(38), top: y, right: mid + px(38), bottom: y + px(76) }, p.accent, 36);
            ink.line(&a.status, RECT { left: px(SIDE + 20), top: y + px(90), right: w - px(20), bottom: y + px(116) }, p.dim, 14, 400, DT_CENTER);
            words.clear();
        }
        ink.line(&words, foot, p.dim, 12, 400, DT_LEFT);
        sidebar(&ink, a, bottom);
        head(&ink, a, w);
        win::lights(h, mem, a.dpi);
    });
}

/// A made-up disk, to look at the window without the rights a real one needs (debug builds, `--sample`).
#[cfg(debug_assertions)]
pub(crate) fn sample() -> Tree {
    use winrust_common::mft::Rec;
    let names = [("Users", 92), ("Windows", 41), ("Program Files", 33), ("Jeux", 28), ("Program Files (x86)", 14), ("ProgramData", 11), ("pagefile.sys", 9), ("hiberfil.sys", 6), ("Vidéos.mkv", 4), ("Sauvegarde.zip", 3), ("Pilotes", 2), ("Perso", 1)];
    let recs = names.iter().enumerate().flat_map(|(i, &(name, gb))| {
        let (id, dir) = (100 + i as u32, !name.contains('.'));
        let rec = |parent, name: String, dir, gb: f64| Rec { parent, name, dir, alloc: if dir { 0 } else { (gb * 1e9) as u64 }, logical: 0 };
        let mut v = vec![(id, rec(ROOT, name.into(), dir, gb as f64))];
        if dir {
            v.extend((0..14u32).map(|k| (1000 + id * 20 + k, rec(id, format!("{name} {k}.{}", ["dll", "png", "mp4", "exe"][k as usize % 4]), false, gb as f64 / (2.0 + k as f64 * k as f64)))));
        }
        v
    }).collect();
    crate::layout::build(recs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_are_short() {
        assert_eq!(size(0), "0 Б");
        assert_eq!(size(1536 * 1024), "1,5 МБ");
        assert_eq!(size(250 << 30), "250 ГБ");
    }

    #[test]
    fn a_name_keeps_its_colour() {
        assert_eq!(hue("a.mp4", false), hue("b.MP4", false));
        assert_eq!(hue("Users", true), hue("users", true));
    }
}
