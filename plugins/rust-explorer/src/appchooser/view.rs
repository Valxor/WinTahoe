//! Layout geometry and GDI painting for the app chooser window.
#![allow(unsafe_op_in_unsafe_fn)]
use super::{CH, Ch, HOT_ALWAYS, HOT_CLOSE, HOT_LINK, HOT_ONCE};
use crate::*;
use crate::openwith::icon_bitmap;
use crate::ui::{pal, sc};
use windows_sys::Win32::Graphics::Gdi::*;

pub(super) struct Lay { pub(super) pill: RECT, pub(super) list: RECT, pub(super) link: RECT, pub(super) always: RECT, pub(super) once: RECT, pub(super) close: RECT, pub(super) row: i32 }

pub(super) fn lay(w: i32, h: i32) -> Lay {
    let m = sc(16);
    let head = sc(if ui::own_head() { 84 } else { 52 });
    let pill = RECT { left: m, top: head, right: w - m, bottom: head + sc(34) };
    let (top, bottom) = (h - m - sc(34), h - m);
    let once = RECT { left: w - m - sc(128), top, right: w - m, bottom };
    let always = RECT { left: once.left - sc(8) - sc(104), top, right: once.left - sc(8), bottom };
    let link = RECT { left: m, top, right: m + sc(118), bottom };
    let close = if ui::own_head() { RECT { left: sc(18), top: sc(18), right: sc(34), bottom: sc(34) } } else { RECT { left: 0, top: 0, right: 0, bottom: 0 } };
    Lay { pill, list: RECT { left: sc(8), top: pill.bottom + sc(8), right: w - sc(8), bottom: top - sc(40) }, link, always, once, close, row: sc(42) }
}

pub(super) fn visible(l: &Lay) -> usize { ((l.list.bottom - l.list.top) / l.row).max(1) as usize }

pub(super) unsafe fn client(h: HWND) -> RECT {
    let mut r: RECT = std::mem::zeroed();
    GetClientRect(h, &mut r);
    r
}

pub(super) fn lay_of(h: HWND) -> Lay { let r = unsafe { client(h) }; ui::at_dpi_of(h, || lay(r.right, r.bottom)) }

pub(super) fn vis_of(h: HWND) -> usize { visible(&lay_of(h)) }

unsafe fn blit(dc: HDC, bmp: HBITMAP, slot: RECT) {
    let mut b: BITMAP = std::mem::zeroed();
    GetObjectW(bmp, size_of::<BITMAP>() as i32, &mut b as *mut _ as _);
    let src = CreateCompatibleDC(dc);
    let old = SelectObject(src, bmp);
    let (x, y) = ((slot.left + slot.right - b.bmWidth) / 2, (slot.top + slot.bottom - b.bmHeight) / 2);
    AlphaBlend(dc, x, y, b.bmWidth, b.bmHeight, src, 0, 0, b.bmWidth, b.bmHeight, BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 });
    SelectObject(src, old);
    DeleteDC(src);
}

fn browse_label() -> &'static str { t!("Обзор…", "Browse…", ar: "استعراض…", ja: "参照…", pt: "Procurar…", zh: "浏览…", es: "Examinar…", de: "Durchsuchen…", fr: "Parcourir…", tr: "Gözat…", tw: "瀏覽…", uk: "Огляд…", pl: "Przeglądaj…", ko: "찾아보기…", cs: "Procházet…") }

unsafe fn draw(dc: HDC, cr: RECT, c: &mut Ch) {
    let l = lay(cr.right, cr.bottom);
    ui::fill(dc, cr, pal().bg, 0);
    SetBkMode(dc, TRANSPARENT as i32);
    ui::fill(dc, l.pill, ui::pill(), if ui::own_head() { sc(34) } else { sc(8) });
    let (left, top) = if ui::own_head() {
        ui::fill(dc, l.close, 0x57_5F_FF, l.close.right - l.close.left);
        if c.hot == HOT_CLOSE {
            let cross = ui::kept_font(8, 600, winrust_common::style::icon_face());
            let old = SelectObject(dc, cross as _);
            ui::text(dc, "\u{E8BB}", l.close, 0x10_10_60, DT_CENTER);
            SelectObject(dc, old);
        }
        (sc(48), sc(14))
    } else { (sc(16), sc(4)) };
    let bold = ui::kept_font(15, 600, ui::ui_face());
    let was = SelectObject(dc, bold as _);
    let name = &c.file;
    let ask = tf!("Чем открыть «{name}»?", "Open “{name}” with", ar: "فتح «{name}» باستخدام", ja: "「{name}」を開くアプリ", pt: "Abrir “{name}” com", zh: "用什么打开“{name}”？", es: "Abrir «{name}» con", de: "„{name}“ öffnen mit", fr: "Ouvrir « {name} » avec", tr: "“{name}” şununla aç", tw: "用什麼開啟「{name}」？", uk: "Чим відкрити «{name}»?", pl: "Otwórz „{name}” za pomocą", cs: "Otevřít „{name}“ pomocí", ko: "“{name}” 열기에 사용할 앱");
    ui::text(dc, &ask, RECT { left, top, right: cr.right - sc(16), bottom: top + sc(24) }, pal().text, DT_LEFT);
    let small = ui::kept_font(12, 400, ui::ui_face());
    SelectObject(dc, small as _);
    ui::text(dc, t!("Выберите приложение из списка", "Pick an app from the list", ar: "اختر تطبيقًا من القائمة", ja: "リストからアプリを選択", pt: "Escolha um app da lista", zh: "从列表中选择应用", es: "Elige una aplicación de la lista", de: "Wähle eine App aus der Liste", fr: "Choisis une application dans la liste", tr: "Listeden bir uygulama seçin", tw: "從清單中選擇應用程式", uk: "Виберіть програму зі списку", pl: "Wybierz aplikację z listy", cs: "Vyberte aplikaci ze seznamu", ko: "목록에서 앱을 고르세요"), RECT { left, top: top + sc(24), right: cr.right - sc(16), bottom: top + sc(44) }, pal().dim, DT_LEFT);
    SelectObject(dc, was);
    let (font, glyphs) = (ui::kept_font(14, 400, ui::ui_face()), ui::kept_font(16, 400, winrust_common::style::icon_face()));
    let old = SelectObject(dc, glyphs as _);
    ui::text(dc, "\u{E721}", RECT { left: l.pill.left + sc(8), right: l.pill.left + sc(32), ..l.pill }, pal().dim, DT_CENTER);
    SelectObject(dc, font as _);
    let (vis, n) = (visible(&l), c.shown.len());
    if n == 0 {
        let msg = if c.loading { t!("Загрузка…", "Loading…", ar: "جارٍ التحميل…", ja: "読み込み中…", pt: "Carregando…", zh: "正在加载…", es: "Cargando…", de: "Wird geladen …", fr: "Chargement…", tr: "Yükleniyor…", tw: "載入中…", uk: "Завантаження…", pl: "Ładowanie…", cs: "Načítání…", ko: "불러오는 중…") } else { t!("Приложения не найдены", "No apps found", ar: "لم يتم العثور على تطبيقات", ja: "アプリが見つかりません", pt: "Nenhum aplicativo encontrado", zh: "未找到应用", es: "No se encontraron aplicaciones", de: "Keine Apps gefunden", fr: "Aucune application trouvée", tr: "Uygulama bulunamadı", tw: "找不到應用程式", uk: "Програми не знайдено", pl: "Nie znaleziono aplikacji", cs: "Žádné aplikace nenalezeny", ko: "앱을 찾을 수 없음") };
        ui::text(dc, msg, RECT { bottom: l.list.top + l.row * 2, ..l.list }, pal().dim, DT_CENTER);
    }
    IntersectClipRect(dc, l.list.left, l.list.top, l.list.right, l.list.bottom);
    for k in 0..vis.min(n.saturating_sub(c.top)) {
        let i = c.top + k;
        let app = &c.apps[c.shown[i]];
        let r = RECT { left: l.list.left, top: l.list.top + k as i32 * l.row, right: l.list.right - sc(10), bottom: l.list.top + (k as i32 + 1) * l.row };
        let shade = if i == c.sel { Some(pal().active) } else if c.hot == i as i32 { Some(pal().hover) } else { None };
        let box_ = RECT { left: r.left + sc(4), top: r.top + sc(2), right: r.right - sc(4), bottom: r.bottom - sc(2) };
        let own = ui::own_head();
        let (shade, ink) = if own && i == c.sel { (Some(pal().accent), 0xFF_FF_FF) } else { (shade, pal().text) };
        if let Some(s) = shade { ui::fill(dc, box_, s, if own { sc(16) } else { sc(8) }); }
        if i == c.sel && !own { ui::fill(dc, RECT { left: box_.left, top: box_.top + sc(10), right: box_.left + sc(3), bottom: box_.bottom - sc(10) }, pal().accent, sc(3)); }
        let bmp = *c.icons.entry(app.name.clone()).or_insert_with(|| app.icon.as_ref().map_or(ptr::null_mut(), |(f, ix)| icon_bitmap(f, *ix)));
        let slot = RECT { left: r.left + sc(14), top: r.top, right: r.left + sc(40), bottom: r.bottom };
        if bmp.is_null() {
            SelectObject(dc, glyphs as _);
            ui::text(dc, "\u{E7AC}", slot, pal().dim, DT_CENTER);
            SelectObject(dc, font as _);
        } else { blit(dc, bmp, slot); }
        let usual = c.usual.as_ref() == Some(&app.name);
        let fits = c.shown[i] < c.fits && c.fits < c.apps.len();
        let tag = if usual { t!("Всегда", "Always", ar: "دائمًا", ja: "常に", pt: "Sempre", zh: "始终", es: "Siempre", de: "Immer", fr: "Toujours", tr: "Her zaman", tw: "永遠", uk: "Завжди", pl: "Zawsze", cs: "Vždy", ko: "항상") } else if fits { t!("Подходит", "Suggested", fr: "Suggérée", ja: "おすすめ", pt: "Sugerido", zh: "建议", cs: "Doporučeno", es: "Sugerida", de: "Empfohlen", tr: "Önerilen", tw: "建議", ko: "추천", uk: "Рекомендована", ar: "مقترح", pl: "Sugerowana") } else { "" };
        ui::text(dc, tag, RECT { left: r.right - sc(90), right: r.right - sc(16), ..r }, if ink == pal().text { pal().dim } else { ink }, DT_RIGHT);
        ui::text(dc, &app.name, RECT { left: r.left + sc(50), right: r.right - sc(if tag.is_empty() { 10 } else { 96 }), ..r }, ink, DT_LEFT);
    }
    SelectClipRgn(dc, ptr::null_mut());
    if n > vis {
        let (th, thumb) = (l.list.bottom - l.list.top, ((l.list.bottom - l.list.top) * vis as i32 / n as i32).max(sc(24)));
        let y = l.list.top + (th - thumb) * c.top as i32 / (n - vis) as i32;
        ui::fill(dc, RECT { left: l.list.right - sc(7), top: y, right: l.list.right - sc(3), bottom: y + thumb }, pal().dim, sc(4));
    }
    // where the choice counts, over the buttons
    let small = ui::kept_font(12, 400, ui::ui_face());
    SelectObject(dc, small as _);
    ui::text(dc, t!("«Всегда» действует в файловом менеджере, на рабочем столе и в Dock", "“Always” counts in the file manager, on the desktop and in the Dock", ar: "تسري «دائمًا» في مدير الملفات وسطح المكتب وDock", ja: "「常に」はファイルマネージャー、デスクトップ、Dockで有効です", pt: "“Sempre” vale no gerenciador de arquivos, na área de trabalho e no Dock", zh: "“始终”适用于文件管理器、桌面和程序坞", es: "«Siempre» vale en el gestor de archivos, el escritorio y el Dock", de: "„Immer“ gilt im Dateimanager, auf dem Desktop und im Dock", fr: "« Toujours » vaut dans Winder, sur le bureau et dans le Dock", tr: "“Her zaman” dosya yöneticisi, masaüstü ve Dock için geçerlidir", tw: "「永遠」適用於檔案管理員、桌面和 Dock", uk: "«Завжди» діє у файловому менеджері, на робочому столі та в Dock", pl: "„Zawsze” działa w menedżerze plików, na pulpicie i w Docku", cs: "„Vždy“ platí ve správci souborů, na ploše a v Docku", ko: "‘항상’은 파일 관리자, 바탕 화면, Dock에 적용됩니다"), RECT { left: sc(18), top: l.once.top - sc(32), right: cr.right - sc(16), bottom: l.once.top - sc(10) }, pal().dim, DT_LEFT);
    SelectObject(dc, font as _);
    let round = if ui::own_head() { sc(34) } else { sc(8) };
    let button = |r: RECT, s: &str, hot: i32, main: bool| {
        let base = if main { pal().accent } else { ui::mix(pal().bg, pal().text, 0.11) };
        ui::fill(dc, r, if c.hot == hot { ui::mix(base, pal().text, 0.12) } else { base }, round);
        ui::text(dc, s, r, if n == 0 && hot != HOT_LINK { pal().dim } else if main { 0xFF_FF_FF } else { pal().text }, DT_CENTER);
    };
    button(l.link, browse_label(), HOT_LINK, false);
    button(l.always, t!("Всегда", "Always", ar: "دائمًا", ja: "常に", pt: "Sempre", zh: "始终", es: "Siempre", de: "Immer", fr: "Toujours", tr: "Her zaman", tw: "永遠", uk: "Завжди", pl: "Zawsze", cs: "Vždy", ko: "항상"), HOT_ALWAYS, false);
    button(l.once, t!("Только сейчас", "Just once", ar: "مرة واحدة فقط", ja: "1 回のみ", pt: "Só uma vez", zh: "仅一次", es: "Solo una vez", de: "Nur einmal", fr: "Une seule fois", tr: "Yalnızca bir kez", tw: "僅此一次", uk: "Лише зараз", pl: "Tylko raz", cs: "Jen jednou", ko: "한 번만"), HOT_ONCE, true);
    SelectObject(dc, old);
}

pub(super) unsafe fn paint(h: HWND) {
    let mut ps: PAINTSTRUCT = std::mem::zeroed();
    let wdc = BeginPaint(h, &mut ps);
    let cr = client(h);
    let (dc, bmp) = (CreateCompatibleDC(wdc), CreateCompatibleBitmap(wdc, cr.right, cr.bottom));
    let old = SelectObject(dc, bmp);
    CH.with_borrow_mut(|c| if let Some(c) = c { draw(dc, cr, c); });
    BitBlt(wdc, 0, 0, cr.right, cr.bottom, dc, 0, 0, SRCCOPY);
    SelectObject(dc, old);
    DeleteObject(bmp);
    DeleteDC(dc);
    EndPaint(h, &ps);
}
