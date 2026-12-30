//! The registry editor in WinTahoe: the keys in a sidebar that reaches the window's edges, the path in the head, the key itself
//! with what is in it above the values, a colour for every hive and every type of value.
use super::{SHOWN, current, list_h, split, tree_h, value::{ROOTS, open, readable}};
use crate::{anim::mix, draw, frame, gdip, gui::*, theme};
use std::cell::{Cell, RefCell};
use windows_sys::Win32::{
    Foundation::{FILETIME, SYSTEMTIME},
    Globalization::{DATE_SHORTDATE, GetDateFormatEx},
    Graphics::Gdi::*,
    System::{Registry::{KEY_QUERY_VALUE, RegQueryInfoKeyW}, Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime}},
};
use winrust_common::{style::{pal, rgb}, t, tf};

const HERO: i32 = 78; // the key and what is in it, above the values
const SEARCH: i32 = 46; // the search capsule and its air, above the keys
const HEAD_FIELD: i32 = 32;
const BLUE: u32 = rgb(10, 132, 255);
const ORANGE: u32 = rgb(255, 159, 10);
const PURPLE: u32 = rgb(191, 90, 242);
const TEAL: u32 = rgb(64, 200, 224);
const INDIGO: u32 = rgb(110, 108, 246);
const GREEN: u32 = rgb(48, 209, 88);
const GREY: u32 = rgb(142, 142, 147);
/// In the order of ROOTS: file types, this person, this PC, everybody, the hardware in use.
const HIVES: [(&str, u32); 5] = [("\u{E8B7}", ORANGE), ("\u{E77B}", BLUE), ("\u{E7F8}", INDIGO), ("\u{E716}", GREEN), ("\u{E950}", rgb(255, 69, 96))];

#[derive(Clone, Copy, PartialEq)]
enum Spot {
    Search,
    New,
}

thread_local! {
    static HOT: Cell<Option<Spot>> = const { Cell::new(None) };
    static ABOUT: RefCell<String> = const { RefCell::new(String::new()) }; // what is in the key
}

pub(super) fn on() -> bool {
    frame::on()
}

/// Before the controls are made.
pub(super) fn start(h: HWND) {
    if on() {
        theme::set_skin(theme::Skin { back: side, mark, cell });
        frame::decorate(h, head);
    }
}

fn side() -> u32 {
    mix(pal().bg, pal().text, 0.055)
}

/// Puts the controls in their places; false: in another look, they have theirs.
pub(super) fn layout(h: HWND, field: HWND) -> bool {
    if !on() {
        return false;
    }
    let (cx, cy) = client(h);
    let (left, top) = (split::left(cx), frame::head(h));
    let x = left + px(14);
    place(field, x, (top - px(HEAD_FIELD)) / 2 - top, frame::free_end(h) - x, px(HEAD_FIELD));
    place(tree_h(), 0, px(SEARCH), left - px(1), cy - px(SEARCH + 8));
    let x = left + split::gap();
    place(list_h(), x, px(HERO), cx - x, cy - px(HERO));
    columns();
    unsafe { InvalidateRect(h, std::ptr::null(), 0) };
    true
}

/// The last column takes what the others leave.
pub(super) fn columns() {
    if !on() {
        return;
    }
    let mut r: RECT = unsafe { std::mem::zeroed() };
    unsafe { GetClientRect(list_h(), &mut r) };
    let used = (0..2).map(|i| send(list_h(), LVM_GETCOLUMNWIDTH, i, 0) as i32).sum::<i32>();
    send(list_h(), LVM_SETCOLUMNWIDTH, 2, (r.right - used).max(px(160)) as isize);
}

/// Another key is shown, or what is in it changed.
pub(super) fn changed() {
    if !on() {
        return;
    }
    let (item, path) = current();
    ABOUT.set(if item == 0 { String::new() } else { about(&readable(&path)) });
    columns();
    unsafe { InvalidateRect(GetParent(list_h()), std::ptr::null(), 0) };
}

fn about(path: &str) -> String {
    let Ok(key) = open(path, KEY_QUERY_VALUE) else {
        return t!("Нет доступа: перезапустите от администратора (меню «Файл»)", "Access denied: restart as administrator (File menu)", fr: "Accès refusé : relancez en administrateur (menu Fichier)", ja: "アクセスが拒否されました: 管理者として再起動してください ([ファイル] メニュー)", pt: "Acesso negado: reinicie como administrador (menu Arquivo)", zh: "拒绝访问：请以管理员身份重新启动（“文件”菜单）", cs: "Přístup odepřen: restartujte jako správce (nabídka Soubor)", es: "Acceso denegado: reinicie como administrador (menú Archivo)", de: "Zugriff verweigert: als Administrator neu starten (Menü Datei)", tr: "Erişim reddedildi: yönetici olarak yeniden başlatın (Dosya menüsü)", tw: "存取被拒：請以系統管理員身分重新啟動（「檔案」功能表）", ko: "액세스가 거부되었습니다. 관리자 권한으로 다시 시작하세요(파일 메뉴)", uk: "Доступ заборонено: перезапустіть від імені адміністратора (меню «Файл»)", ar: "تم رفض الوصول: أعد التشغيل كمسؤول (قائمة ملف)", pl: "Odmowa dostępu: uruchom ponownie jako administrator (menu Plik)").into();
    };
    let (mut keys, mut values, mut time) = (0u32, 0u32, FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 });
    let none = std::ptr::null_mut::<u32>;
    unsafe { RegQueryInfoKeyW(key.0, std::ptr::null_mut(), none(), std::ptr::null(), &mut keys, none(), none(), &mut values, none(), none(), none(), &mut time) };
    let s = tf!("Разделов: {keys}   ·   Значений: {values}", "Subkeys: {keys}   ·   Values: {values}", fr: "Sous-clés : {keys}   ·   Valeurs : {values}", ja: "サブキー: {keys}   ·   値: {values}", pt: "Subchaves: {keys}   ·   Valores: {values}", zh: "子项：{keys}   ·   值：{values}", cs: "Podklíče: {keys}   ·   Hodnoty: {values}", es: "Subclaves: {keys}   ·   Valores: {values}", de: "Unterschlüssel: {keys}   ·   Werte: {values}", tr: "Alt anahtarlar: {keys}   ·   Değerler: {values}", tw: "子機碼：{keys}   ·   值：{values}", ko: "하위 키: {keys}   ·   값: {values}", uk: "Підрозділів: {keys}   ·   Значень: {values}", ar: "المفاتيح الفرعية: {keys}   ·   القيم: {values}", pl: "Podklucze: {keys}   ·   Wartości: {values}");
    match day(&time) {
        Some(d) => s + &tf!("   ·   Изменён {d}", "   ·   Changed on {d}", fr: "   ·   Modifiée le {d}", ja: "   ·   変更日 {d}", pt: "   ·   Alterada em {d}", zh: "   ·   修改于 {d}", cs: "   ·   Změněno {d}", es: "   ·   Modificada el {d}", de: "   ·   Geändert am {d}", tr: "   ·   Değiştirilme: {d}", tw: "   ·   修改於 {d}", ko: "   ·   수정한 날짜 {d}", uk: "   ·   Змінено {d}", ar: "   ·   تاريخ التغيير {d}", pl: "   ·   Zmieniono {d}"),
        None => s,
    }
}

/// The date in the person's own format; None: the hives themselves have none.
fn day(t: &FILETIME) -> Option<String> {
    if t.dwHighDateTime == 0 {
        return None;
    }
    let (mut utc, mut here): (SYSTEMTIME, SYSTEMTIME) = unsafe { std::mem::zeroed() };
    let mut b = [0u16; 80];
    let n = unsafe {
        FileTimeToSystemTime(t, &mut utc);
        SystemTimeToTzSpecificLocalTime(std::ptr::null(), &utc, &mut here);
        GetDateFormatEx(std::ptr::null(), DATE_SHORTDATE, &here, std::ptr::null(), b.as_mut_ptr(), 80, std::ptr::null())
    };
    (n > 0).then(|| from_w(&b))
}

fn font(pt: i32, weight: i32) -> draw::Font {
    draw::Font::new(theme::ui_face(), pt, weight)
}

const LINE: u32 = DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS;

// ---- the sidebar's part of the head, the search and the key ----

fn head(h: HWND, dc: HDC, r: RECT) {
    let left = split::left(r.right);
    let bar = RECT { right: left, ..r };
    draw::fill(dc, &bar, side());
    draw::fill(dc, &RECT { left: left - px(1), right: left, ..r }, pal().line);
    draw::text(dc, &text(h), RECT { left: px(frame::LEFT), right: left - px(8), ..r }, pal().text, &font(10, 600), DT_LEFT | LINE);
}

/// Where the two things to click are, in the window.
fn spots(h: HWND) -> [(Spot, RECT); 2] {
    let ((cx, _), top) = (client(h), frame::head(h));
    let left = split::left(cx);
    let y = top + px((HERO - 32) / 2 - 2);
    [
        (Spot::Search, RECT { left: px(12), right: left - px(13), top: top + px(4), bottom: top + px(36) }),
        (Spot::New, RECT { left: cx - px(14 + 112), right: cx - px(14), top: y, bottom: y + px(32) }),
    ]
}

pub(super) fn paint(h: HWND) {
    let mut ps: PAINTSTRUCT = unsafe { std::mem::zeroed() };
    let dc = unsafe { BeginPaint(h, &mut ps) };
    let mut r: RECT = unsafe { std::mem::zeroed() };
    unsafe { GetClientRect(h, &mut r) };
    r.top = frame::head(h);
    draw::buffered(dc, r, |dc, r| {
        let p = pal();
        let left = split::left(r.right);
        draw::fill(dc, &r, p.bg);
        draw::fill(dc, &RECT { right: left, ..r }, side());
        draw::fill(dc, &RECT { left: left - px(1), right: left, ..r }, p.line);
        let [(_, search), (_, new)] = spots(h);
        let hot = HOT.get();
        gdip::round_fill(dc, search, mix(side(), p.text, if hot == Some(Spot::Search) { 0.15 } else { 0.08 }), px(32));
        draw::glyph(dc, "\u{E721}", RECT { left: search.left + px(8), right: search.left + px(32), ..search }, p.dim, 9);
        draw::text(dc, t!("Найти", "Search", fr: "Rechercher", ja: "検索", zh: "搜索", cs: "Hledat", es: "Buscar", tr: "Ara", tw: "搜尋", ko: "검색", uk: "Пошук", ar: "البحث", pl: "Szukaj", pt: "Pesquisar", de: "Suchen"), RECT { left: search.left + px(36), right: search.right - px(10), ..search }, p.dim, &font(9, 400), DT_LEFT | LINE);
        if search.right - search.left > px(200) {
            draw::text(dc, "Ctrl+F", RECT { right: search.right - px(14), ..search }, mix(side(), p.text, 0.35), &font(8, 400), DT_RIGHT | LINE);
        }
        key(dc, RECT { left: left + px(18), right: new.left - px(14), top: r.top, bottom: r.top + px(HERO - 4) });
        gdip::round_fill(dc, new, if hot == Some(Spot::New) { mix(p.accent, 0xFF_FFFF, 0.14) } else { p.accent }, px(32));
        let ink = 0xFF_FFFF;
        draw::glyph(dc, "\u{E710}", RECT { left: new.left + px(12), right: new.left + px(30), ..new }, ink, 8);
        draw::text(dc, t!("Создать", "New", fr: "Nouveau", ja: "新規作成", pt: "Novo", zh: "新建", cs: "Nové", es: "Nuevo", de: "Neu", tr: "Yeni", tw: "新增", ko: "새로 만들기", uk: "Створити", ar: "جديد", pl: "Nowy"), RECT { left: new.left + px(36), ..new }, ink, &font(10, 600), DT_LEFT | LINE);
    });
    unsafe { EndPaint(h, &ps) };
}

fn hive(root: &str) -> Option<(&'static str, u32)> {
    ROOTS.iter().position(|r| r.0 == root).map(|i| HIVES[i])
}

fn tile(dc: HDC, r: RECT, (glyph, colour): (&str, u32), pt: i32) {
    let side = r.bottom - r.top;
    gdip::round_fill(dc, r, colour, side * 9 / 16);
    draw::glyph(dc, glyph, r, 0xFF_FFFF, pt);
}

/// The blue folder of Winder in `r`.
fn folder(dc: HDC, r: RECT, colour: u32) {
    let (w, tall) = (r.right - r.left, r.bottom - r.top);
    let back = mix(colour, 0, 0.2);
    gdip::round_fill(dc, RECT { right: r.left + w * 9 / 20, bottom: r.top + tall / 2, ..r }, back, tall / 4);
    gdip::round_fill(dc, RECT { top: r.top + tall / 8, bottom: r.bottom - tall / 8, ..r }, back, tall / 4);
    gdip::round_fill(dc, RECT { top: r.top + tall * 5 / 16, ..r }, colour, tall / 3);
}

fn key(dc: HDC, r: RECT) {
    let p = pal();
    let (item, path) = current();
    if item == 0 {
        return;
    }
    let name = path.rsplit('\\').next().unwrap_or_default();
    let y = (r.top + r.bottom) / 2;
    let picture = RECT { left: r.left, right: r.left + px(42), top: y - px(21), bottom: y + px(21) };
    match hive(&path) {
        Some(h) => tile(dc, picture, h, 16),
        None => folder(dc, RECT { top: y - px(17), bottom: y + px(17), ..picture }, BLUE),
    }
    let text = RECT { left: picture.right + px(14), ..r };
    draw::text(dc, name, RECT { top: y - px(24), bottom: y + px(3), ..text }, p.text, &font(14, 600), DT_LEFT | LINE);
    ABOUT.with_borrow(|s| draw::text(dc, s, RECT { top: y + px(3), bottom: y + px(22), ..text }, p.dim, &font(9, 400), DT_LEFT | LINE));
}

// ---- the rows ----

/// Left of a key's name. `over`: the text colour of a selected row.
fn mark(dc: HDC, r: RECT, root: bool, name: &str, over: Option<u32>) {
    match hive(name).filter(|_| root) {
        Some(h) => tile(dc, r, h, 8),
        None => {
            let y = (r.top + r.bottom) / 2;
            folder(dc, RECT { left: r.left + px(1), right: r.right - px(1), top: y - px(7), bottom: y + px(7) }, over.map_or(BLUE, |c| mix(pal().accent, c, 0.85)));
        }
    }
}

/// The colour of a type and the sign on its picture.
fn sort(ty: u32) -> (u32, &'static str) {
    match ty {
        1 | super::UNSET => (BLUE, "ab"),
        2 => (TEAL, "%"),
        7 => (INDIGO, "≡"),
        4 | 5 | 11 => (ORANGE, "12"),
        3 => (PURPLE, "01"),
        _ => (GREY, "?"),
    }
}

/// The name with a picture of its type, and the type as a coloured capsule. false: the list draws the cell.
fn cell(dc: HDC, r: RECT, i: usize, col: usize, s: &str, over: Option<u32>) -> bool {
    let Some(ty) = SHOWN.with_borrow(|v| v.get(i).map(|v| v.1)) else { return false };
    let (p, (colour, sign), y) = (pal(), sort(ty), (r.top + r.bottom) / 2);
    match col {
        0 => {
            let b = RECT { left: r.left, right: r.left + px(22), top: y - px(9), bottom: y + px(9) };
            gdip::round_fill(dc, b, if over.is_some() { mix(p.accent, 0xFF_FFFF, 0.28) } else { colour }, px(10));
            draw::text(dc, sign, b, 0xFF_FFFF, &font(7, 700), DT_CENTER | DT_SINGLELINE | DT_VCENTER);
            draw::text(dc, s, RECT { left: b.right + px(10), ..r }, over.unwrap_or(p.text), &font(9, 600), DT_LEFT | LINE);
        }
        1 => {
            let f = font(8, 600);
            let wide = (draw::width(dc, s, &f) + px(18)).min(r.right - r.left);
            let b = RECT { right: r.left + wide, top: y - px(10), bottom: y + px(10), ..r };
            gdip::round_fill(dc, b, if over.is_some() { mix(p.accent, 0xFF_FFFF, 0.22) } else { mix(p.bg, colour, 0.2) }, px(20));
            draw::text(dc, s, b, over.unwrap_or(mix(colour, p.text, 0.35)), &f, DT_CENTER | LINE);
        }
        _ => return false,
    }
    true
}

// ---- the mouse ----

fn at(h: HWND, p: (i32, i32)) -> Option<Spot> {
    spots(h).into_iter().find(|s| draw::inside(&s.1, p)).map(|s| s.0)
}

fn heat(h: HWND, now: Option<Spot>) {
    if HOT.replace(now) != now {
        unsafe { InvalidateRect(h, std::ptr::null(), 0) };
    }
}

/// The mouse on the window itself. None: another look, or the line between the two sides.
pub(super) fn mouse(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
    const WM_MOUSELEAVE: u32 = 0x02A3;
    if !on() || !matches!(msg, WM_SETCURSOR | WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_MOUSELEAVE) || unsafe { GetCapture() } == h {
        return None;
    }
    let mut p = POINT { x: draw::point(lp).0, y: draw::point(lp).1 };
    if msg == WM_SETCURSOR {
        if wp as HWND != h || (lp & 0xffff) as u32 != HTCLIENT { return None; }
        unsafe {
            GetCursorPos(&mut p);
            ScreenToClient(h, &mut p);
        }
    }
    let left = split::left(client(h).0);
    let line = p.x >= left - px(2) && p.x < left + split::gap() && p.y >= frame::head(h);
    match msg {
        WM_MOUSELEAVE => heat(h, None),
        WM_MOUSEMOVE => {
            heat(h, at(h, (p.x, p.y)));
            draw::track_leave(h);
        }
        _ if line => return None,
        WM_SETCURSOR => return Some(unsafe { DefWindowProcW(h, msg, wp, lp) }),
        _ => match at(h, (p.x, p.y)) {
            Some(Spot::Search) => _ = send(h, WM_COMMAND, 21, 0),
            Some(Spot::New) => new(h),
            None => {}
        },
    }
    Some(0)
}

fn new(h: HWND) {
    if current().0 == 0 {
        return;
    }
    let r = spots(h)[1].1;
    let mut pt = POINT { x: r.left, y: r.bottom + px(4) };
    unsafe { ClientToScreen(h, &mut pt) };
    let cmd = popup(h, &[12, 0, 13, 14, 15, 16, 17, 18], pt);
    if cmd != 0 {
        send(h, WM_COMMAND, cmd, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hives_and_types_have_their_own_colours() {
        assert!(hive("HKEY_CURRENT_CONFIG").is_some() && hive(r"HKEY_USERS\x").is_none());
        assert_eq!(sort(4), sort(11));
        assert_ne!(sort(1).0, sort(4).0);
        assert_eq!(sort(99).1, "?");
    }

    #[test]
    fn a_key_tells_when_it_changed_and_a_hive_does_not() {
        assert_eq!(day(&FILETIME { dwLowDateTime: 5, dwHighDateTime: 0 }), None);
        assert!(day(&FILETIME { dwLowDateTime: 0, dwHighDateTime: 31_000_000 }).is_some_and(|d| d.contains(|c: char| c.is_ascii_digit())));
    }
}
