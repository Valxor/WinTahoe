//! The changelog on its white card: laid out once in lines, then only moved.
use super::*;

pub(super) const CARD: Box4 = [392.0, 62.0, 944.0, 606.0];
/// The part of the card where the text moves.
pub(super) const VIEW: Box4 = [CARD[0] + 4.0, CARD[1] + 60.0, CARD[2] - 4.0, CARD[3] - 10.0];
const L: f32 = CARD[0] + 30.0;
const R: f32 = CARD[2] - 34.0;
const INK: u32 = rgb(29, 29, 31);
const GREY: u32 = rgb(110, 110, 118);

enum What {
    Version(String, String), // "1.1", its date
    Title(String),
    Tag(&'static str, u32),
    Point(String, u32),
    Line,
}

struct Piece {
    top: f32,
    h: f32,
    what: What,
}

thread_local! {
    static LAID: std::cell::RefCell<(String, Vec<Piece>, f32)> = const { std::cell::RefCell::new((String::new(), Vec::new(), 0.0)) };
    pub(super) static SCROLL: Cell<f32> = const { Cell::new(0.0) };
}

/// Height of `s` broken into lines `w` wide, logical px.
unsafe fn tall(ui: &Ui, s: &str, w: f32, size: f32, weight: i32) -> f32 {
    let f = ui.font(size, weight, winrust_common::style::sans_face());
    let old = SelectObject(ui.dc, f);
    let mut r = RECT { left: 0, top: 0, right: ui.px(w), bottom: 0 };
    DrawTextW(ui.dc, wide(s).as_ptr(), -1, &mut r, DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX);
    SelectObject(ui.dc, old);
    DeleteObject(f);
    r.bottom as f32 / ui.s
}

/// `2026-12-30` as the region writes it; anything else as it is.
fn day(date: &str) -> String {
    use windows_sys::Win32::Foundation::SYSTEMTIME;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetDateFormatW(locale: u32, flags: u32, date: *const SYSTEMTIME, format: *const u16, out: *mut u16, len: i32) -> i32;
    }
    let n: Vec<u16> = date.split('-').filter_map(|p| p.parse().ok()).collect();
    let [y, m, d] = n[..] else { return date.into() };
    let t = SYSTEMTIME { wYear: y, wMonth: m, wDayOfWeek: 0, wDay: d, wHour: 12, wMinute: 0, wSecond: 0, wMilliseconds: 0 };
    let mut b = [0u16; 80];
    let n = unsafe { GetDateFormatW(0x0400, 0, &t, wide("d MMMM yyyy").as_ptr(), b.as_mut_ptr(), 80) };
    if n < 2 { date.into() } else { String::from_utf16_lossy(&b[..n as usize - 1]) }
}

unsafe fn lay(ui: &Ui, feed: &Feed) -> (Vec<Piece>, f32) {
    let (mut v, mut y) = (Vec::new(), 6.0);
    for (i, r) in feed.changelog.iter().enumerate() {
        if i > 0 {
            v.push(Piece { top: y + 8.0, h: 1.0, what: What::Line });
            y += 26.0;
        }
        v.push(Piece { top: y, h: 26.0, what: What::Version(r.version.clone(), day(&r.date)) });
        y += 30.0;
        if !r.title.is_empty() {
            let h = tall(ui, &r.title, R - L, 13.5, 400);
            v.push(Piece { top: y, h, what: What::Title(r.title.clone()) });
            y += h + 6.0;
        }
        for (name, colour, list) in [
            (t!("Новое", "New", ar: "جديد", ja: "新機能", pt: "Novo", zh: "新增", es: "Novedades", de: "Neu", fr: "Nouveau", tr: "Yeni", tw: "新增", uk: "Нове", pl: "Nowości", cs: "Nové", ko: "새 기능"), rgb(40, 167, 69), &r.new),
            (t!("Улучшено", "Improved", ar: "تحسينات", ja: "改善", pt: "Melhorado", zh: "改进", es: "Mejorado", de: "Verbessert", fr: "Amélioré", tr: "İyileştirildi", tw: "改進", uk: "Покращено", pl: "Ulepszono", cs: "Vylepšeno", ko: "개선됨"), rgb(10, 132, 255), &r.improved),
            (t!("Исправлено", "Fixed", ar: "إصلاحات", ja: "修正", pt: "Corrigido", zh: "修复", es: "Corregido", de: "Behoben", fr: "Corrigé", tr: "Düzeltildi", tw: "修正", uk: "Виправлено", pl: "Poprawiono", cs: "Opraveno", ko: "수정됨"), rgb(255, 149, 0), &r.fixed),
        ] {
            if list.is_empty() {
                continue;
            }
            v.push(Piece { top: y + 6.0, h: 22.0, what: What::Tag(name, colour) });
            y += 34.0;
            for p in list {
                let h = tall(ui, p, R - L - 20.0, 13.0, 400);
                v.push(Piece { top: y, h, what: What::Point(p.clone(), colour) });
                y += h + 6.0;
            }
        }
    }
    (v, y + 14.0)
}

fn room() -> f32 {
    VIEW[3] - VIEW[1]
}

/// Moves the text by `by` px; true when it moved.
pub(super) fn scroll(by: f32) -> bool {
    let most = (LAID.with_borrow(|l| l.2) - room()).max(0.0);
    let to = (SCROLL.get() + by).clamp(0.0, most);
    SCROLL.replace(to) != to
}

pub(super) unsafe fn paint(ui: &Ui, s: &State) {
    for (d, a) in [(10.0, 10), (6.0, 14), (2.0, 20)] {
        ui.shape([CARD[0] - d, CARD[1] - d + 6.0, CARD[2] + d, CARD[3] + d + 6.0], 22.0 + d, argb(0, a));
    }
    ui.shape(CARD, 22.0, argb(rgb(255, 255, 255), 250));
    ui.text(t!("Что нового", "What's New", ar: "ما الجديد", ja: "新着情報", pt: "Novidades", zh: "新变化", es: "Novedades", de: "Was ist neu", fr: "Nouveautés", tr: "Yenilikler", tw: "新變更", uk: "Що нового", pl: "Co nowego", cs: "Novinky", ko: "새로운 기능"), [L, CARD[1] + 16.0, R, CARD[1] + 50.0], 19.0, 700, INK, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    ui.shape([CARD[0], CARD[1] + 58.0, CARD[2], CARD[1] + 59.0], 0.0, argb(0, 24));
    let Some(feed) = s.feed.as_ref().filter(|f| !f.changelog.is_empty()) else {
        let said = match &s.step {
            Step::Looking => t!("Загрузка списка изменений…", "Loading the changelog…", ar: "جارٍ تحميل سجل التغييرات…", ja: "変更履歴を読み込み中…", pt: "Carregando as novidades…", zh: "正在加载更新日志…", es: "Cargando las novedades…", de: "Änderungen werden geladen …", fr: "Chargement des nouveautés…", tr: "Yenilikler yükleniyor…", tw: "正在載入更新記錄…", uk: "Завантаження списку змін…", pl: "Wczytywanie listy zmian…", cs: "Načítání seznamu změn…", ko: "변경 내역 불러오는 중…"),
            _ => t!("Список изменений недоступен.", "The changelog is not available.", ar: "سجل التغييرات غير متاح.", ja: "変更履歴は利用できません。", pt: "As novidades não estão disponíveis.", zh: "更新日志不可用。", es: "Las novedades no están disponibles.", de: "Die Änderungen sind nicht verfügbar.", fr: "Les nouveautés ne sont pas disponibles.", tr: "Yenilikler kullanılamıyor.", tw: "更新記錄無法使用。", uk: "Список змін недоступний.", pl: "Lista zmian jest niedostępna.", cs: "Seznam změn není k dispozici.", ko: "변경 내역을 볼 수 없습니다."),
        };
        return ui.text(said, VIEW, 13.5, 400, GREY, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    };
    let key = format!("{} {} {}", feed.version, feed.changelog.len(), ui.s);
    if LAID.with_borrow(|l| l.0 != key) {
        let (pieces, h) = lay(ui, feed);
        LAID.set((key, pieces, h));
    }
    scroll(0.0);
    let saved = SaveDC(ui.dc);
    IntersectClipRect(ui.dc, ui.px(VIEW[0]), ui.px(VIEW[1]), ui.px(VIEW[2]), ui.px(VIEW[3]));
    GdipSetClipRect(ui.g, VIEW[0] * ui.s, VIEW[1] * ui.s, (VIEW[2] - VIEW[0]) * ui.s, room() * ui.s, CombineModeReplace);
    LAID.with_borrow(|(_, pieces, h)| {
        let up = VIEW[1] - SCROLL.get();
        for p in pieces.iter().filter(|p| p.top + p.h + up > VIEW[1] && p.top + up < VIEW[3]) {
            piece(ui, p, p.top + up);
        }
        if *h > room() {
            let bar = (room() * room() / h).max(36.0);
            let t = VIEW[1] + (room() - bar - 8.0) * SCROLL.get() / (h - room()) + 4.0;
            ui.shape([CARD[2] - 13.0, t, CARD[2] - 7.0, t + bar], 3.0, argb(0, 70));
        }
    });
    GdipResetClip(ui.g);
    RestoreDC(ui.dc, saved);
}

unsafe fn piece(ui: &Ui, p: &Piece, y: f32) {
    let one = DT_LEFT | DT_VCENTER | DT_SINGLELINE;
    match &p.what {
        What::Version(v, date) => {
            let name = format!("{} {v}", i18n::install::PRODUCT);
            let w = ui.width(&name, 17.0, 700);
            ui.text(&name, [L, y, R, y + p.h], 17.0, 700, INK, one);
            if v == own() {
                let word = t!("установлена", "installed", ar: "مثبّت", ja: "インストール済み", pt: "instalada", zh: "已安装", es: "instalada", de: "installiert", fr: "installée", tr: "yüklü", tw: "已安裝", uk: "встановлено", pl: "zainstalowana", cs: "nainstalováno", ko: "설치됨");
                let b = [L + w + 12.0, y + 4.0, L + w + 30.0 + ui.width(word, 11.0, 600), y + 22.0];
                ui.shape(b, 9.0, argb(0, 22));
                ui.text(word, b, 11.0, 600, GREY, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            }
            ui.text(date, [L, y, R, y + p.h], 12.0, 400, GREY, DT_RIGHT | DT_VCENTER | DT_SINGLELINE);
        }
        What::Title(s) => ui.text(s, [L, y, R, y + p.h + 4.0], 13.5, 400, GREY, DT_LEFT | DT_WORDBREAK),
        What::Tag(s, colour) => {
            let b = [L, y, L + ui.width(s, 11.5, 700) + 20.0, y + p.h];
            ui.shape(b, 11.0, argb(*colour, 34));
            ui.text(s, b, 11.5, 700, lerp(*colour, 0, 0.25), DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        }
        What::Point(s, colour) => {
            ui.shape([L + 5.0, y + 6.5, L + 10.0, y + 11.5], 2.5, argb(*colour, 255));
            ui.text(s, [L + 20.0, y, R, y + p.h + 4.0], 13.0, 400, INK, DT_LEFT | DT_WORDBREAK);
        }
        What::Line => ui.shape([L, y, R, y + 1.0], 0.0, argb(0, 24)),
    }
}
