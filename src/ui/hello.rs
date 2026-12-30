//! The first and the last page: a greeting written by hand over the wallpaper, as a new Mac does. The words and their timing
//! are in `hello_time.rs`.
use super::*;
use hello_time::*;
use windows_sys::Win32::Graphics::GdiPlus::{
    CombineModeReplace, FillModeWinding, GdipAddPathString, GdipCreateFontFamilyFromName, GdipDeleteFontFamily, GdipGetPathWorldBounds, GdipResetClip, GdipResetWorldTransform, GdipSetClipRect, GdipTranslateWorldTransform, GpFontFamily, MatrixOrderPrepend,
};

pub(crate) const HELLO: u8 = 4; // PAGE: the greeting before the choice
const TIMER: usize = 2;
const FEATHER: i32 = 72; // px at 100 %: the soft end of the part that is written

/// How the job ended, when the last page says so in a word of its own.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum End {
    Plain, // the desktop with what worked and what did not
    Welcome,
    Farewell,
}
thread_local! {
    pub(crate) static END: Cell<End> = const { Cell::new(End::Plain) };
    static SINCE: Cell<Option<std::time::Instant>> = const { Cell::new(None) };
    static SHOWN: Cell<(usize, f32, f32)> = const { Cell::new((usize::MAX, 0.0, 0.0)) };
}

/// One of the two pages without the little desktop is open.
pub(crate) fn greeting() -> bool {
    PAGE.get() == HELLO || PAGE.get() == 3 && END.get() != End::Plain
}

pub(crate) unsafe fn begin(hwnd: HWND) {
    SINCE.set(Some(std::time::Instant::now()));
    SetTimer(hwnd, TIMER, 25, None);
    InvalidateRect(hwnd, null(), 0);
}

/// To look at a page that only comes after a job: `WINTAHOE_PAGE=welcome`, `bye` or `work`, in debug builds.
#[cfg(debug_assertions)]
pub(crate) fn preview() {
    let page = env::var("WINTAHOE_PAGE").unwrap_or_default();
    match page.as_str() {
        "welcome" | "bye" => {
            PAGE.set(3);
            END.set(if page == "bye" { End::Farewell } else { End::Welcome });
        }
        "work" => {
            PAGE.set(2);
            *STEPS.lock().unwrap() = rows().map(|i| (i, true)).collect();
            JOB.store(2, Relaxed);
        }
        _ => {}
    }
}

/// The pen moves on; nothing is painted again while the word only stands there.
pub(crate) unsafe fn tick(hwnd: HWND) {
    if !greeting() {
        KillTimer(hwnd, TIMER);
        return;
    }
    let now = frame();
    if SHOWN.get() != now {
        InvalidateRect(hwnd, null(), 0);
    } else if PAGE.get() == 3 && now.1 >= 1.0 {
        KillTimer(hwnd, TIMER);
    }
}

fn frame() -> (usize, f32, f32) {
    let ms = SINCE.get().map_or(0, |t| t.elapsed().as_millis() as u32);
    if PAGE.get() == HELLO { at(ms, code()) } else { (0, written(ms), 1.0) }
}

/// The language as `WORDS` has it.
fn code() -> &'static str {
    use i18n::Lang::*;
    match i18n::lang() {
        En => "en", Ru => "ru", Ja => "ja", Pt => "pt", Zh | ZhTw => "zh", Cs => "cs", Es => "es", De => "de", Fr => "fr", Tr => "tr", Ko => "ko", Uk => "uk", Ar => "ar", Pl => "pl",
    }
}

/// The last page is opened: what it says depends on what was done.
pub(crate) fn end_of_job() -> End {
    let results = RESULTS.lock().unwrap();
    if !MSG.lock().unwrap().1 {
        End::Plain
    } else if REMOVING_ALL.get() {
        End::Farewell
    } else if !UPD_ONLY.get() && !results.is_empty() && results.iter().all(|r| r.1 && r.2.is_none()) {
        End::Welcome
    } else {
        End::Plain
    }
}

pub(crate) fn button_box() -> Box4 {
    let t = if PAGE.get() == HELLO { 452.0 } else { 546.0 };
    [WIN_W / 2.0 - 110.0, t, WIN_W / 2.0 + 110.0, t + 46.0]
}

/// "Options" under the button of the welcome.
pub(crate) fn options_box() -> Box4 {
    let b = button_box();
    [b[0], b[3] + 10.0, b[2], b[3] + 36.0]
}

pub(crate) fn hello_lang_box() -> Box4 {
    [WIN_W / 2.0 - 80.0, WIN_H - 62.0, WIN_W / 2.0 + 80.0, WIN_H - 28.0]
}

pub(super) unsafe fn paint(ui: &Ui, hover: Option<usize>) {
    let now = frame();
    SHOWN.set(now);
    let hot = |id: usize| hover == Some(id);
    let mid = DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS;
    let line = |s: &str, y: f32, size: f32, weight: i32, c: u32| ui.text(s, [60.0, y, WIN_W - 60.0, y + size * 1.9], size, weight, c, mid);
    if PAGE.get() == HELLO {
        let (_, word, font) = WORDS[now.0];
        script(ui, word, font, 262.0, 124.0, now.1, now.2);
        line(t!("Новый облик для вашего Windows", "A new look for your Windows", ar: "مظهر جديد لنظام Windows لديك", ja: "あなたの Windows に新しい装いを", pt: "Um novo visual para o seu Windows", zh: "让 Windows 焕然一新", cs: "Nový vzhled pro váš Windows", es: "Un nuevo aspecto para tu Windows", de: "Ein neuer Look für Ihr Windows", fr: "Un nouveau visage pour votre Windows", tr: "Windows’unuz için yeni bir görünüm", tw: "讓 Windows 煥然一新", ko: "Windows를 새로운 모습으로", uk: "Новий вигляд для вашого Windows", pl: "Nowy wygląd Twojego Windows"), 376.0, 19.0, 400, ON_ACCENT);
        capsule(ui, button_box(), t!("Продолжить", "Continue", ar: "متابعة", ja: "続ける", pt: "Continuar", zh: "继续", cs: "Pokračovat", es: "Continuar", de: "Weiter", fr: "Continuer", tr: "Devam", tw: "繼續", ko: "계속", uk: "Продовжити", pl: "Dalej"), hot(ID_MAIN));
        let l = hello_lang_box();
        ui.shape(l, 17.0, argb(ON_ACCENT, if hot(ID_LANG) || LANG_OPEN.get().is_some() { 90 } else { 48 }));
        ui.text_in("\u{E774}", [l[0] + 14.0, l[1], l[0] + 34.0, l[3]], 14.0, 400, ON_ACCENT, mid, winrust_common::style::icon_face());
        ui.text(i18n::lang().name(), [l[0] + 34.0, l[1], l[2] - 14.0, l[3]], 13.0, 600, ON_ACCENT, mid);
        ui.text(&format!("{} {}", i18n::install::PRODUCT, i18n::install::PRODUCT_VERSION), [24.0, l[1], 240.0, l[3]], 12.0, 400, SOFT, DT_LEFT | DT_SINGLELINE | DT_VCENTER);
        return;
    }
    let welcome = END.get() == End::Welcome;
    let word = if welcome {
        t!("Добро пожаловать", "Welcome", ar: "أهلًا بك", ja: "ようこそ", pt: "Boas-vindas", zh: "欢迎", cs: "Vítejte", es: "Te damos la bienvenida", de: "Willkommen", fr: "Bienvenue", tr: "Hoş geldiniz", tw: "歡迎", ko: "환영합니다", uk: "Ласкаво просимо", pl: "Witamy")
    } else {
        t!("До встречи", "See you soon", ar: "إلى اللقاء", ja: "またね", pt: "Até logo", zh: "再见", cs: "Na shledanou", es: "Hasta pronto", de: "Bis bald", fr: "À bientôt", tr: "Görüşürüz", tw: "再見", ko: "또 만나요", uk: "До зустрічі", pl: "Do zobaczenia")
    };
    let font = WORDS.iter().find(|w| w.0 == code()).map_or(SCRIPT, |w| w.2);
    script(ui, word, font, 218.0, 112.0, now.1, now.2);
    let (msg, _) = MSG.lock().unwrap().clone();
    line(if welcome { desk_headline::running() } else { desk_headline::windows_is_back() }, 318.0, 16.0, 400, ON_ACCENT);
    if msg.contains("install.log") { // there were warnings
        ui.text(&msg, [120.0, 356.0, WIN_W - 120.0, 392.0], 12.0, 400, SOFT, DT_CENTER | DT_WORDBREAK | DT_END_ELLIPSIS);
    }
    if welcome { tips(ui) }
    capsule(ui, button_box(), &desk::primary().0, hot(ID_MAIN));
    if let Some((_, label)) = desk::secondary().filter(|_| welcome) {
        ui.text(label, options_box(), 13.0, 600, if hot(ID_BACK) { ON_ACCENT } else { SOFT }, mid);
    }
}

/// The keys that open what was installed.
unsafe fn tips(ui: &Ui) {
    let keys = [("rust-search", "Win"), ("monitor", t!("Ctrl + Shift + Esc", "Ctrl + Shift + Esc", fr: "Ctrl + Maj + Échap", de: "Strg + Umschalt + Esc", es: "Ctrl + Mayús + Esc", ja: "Ctrl + Shift + Esc", pt: "Ctrl + Shift + Esc", zh: "Ctrl + Shift + Esc", cs: "Ctrl + Shift + Esc", tr: "Ctrl + Shift + Esc", tw: "Ctrl + Shift + Esc", ko: "Ctrl + Shift + Esc", uk: "Ctrl + Shift + Esc", ar: "Ctrl + Shift + Esc", pl: "Ctrl + Shift + Esc")), ("rust-settings", "Win + I")];
    let shown: Vec<(usize, &str)> = keys.iter().filter_map(|k| Some((PLUGINS.iter().position(|p| p.name == k.0 && (p.installed)())?, k.1))).collect();
    let (w, gap) = (230.0, 16.0);
    let mut x = (WIN_W - shown.len() as f32 * (w + gap) + gap) / 2.0;
    let mid = DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS;
    for (i, key) in shown {
        ui.shape([x, 412.0, x + w, 500.0], 20.0, argb(ON_ACCENT, 44));
        ui.text(PLUGINS[i].title.get(), [x + 12.0, 424.0, x + w - 12.0, 448.0], 14.0, 600, ON_ACCENT, mid);
        let kw = ui.width(key, 13.0, 600) + 28.0;
        let k = [x + (w - kw) / 2.0, 456.0, x + (w + kw) / 2.0, 484.0];
        ui.shape(k, 8.0, argb(ON_ACCENT, 235));
        ui.text(key, k, 13.0, 600, rgb(20, 60, 130), mid);
        x += w + gap;
    }
}

/// The one button of the page.
unsafe fn capsule(ui: &Ui, b: Box4, label: &str, hot: bool) {
    ui.shape([b[0], b[1] + 3.0, b[2], b[3] + 4.0], 24.0, argb(0, 34));
    ui.shape(b, 23.0, argb(ON_ACCENT, if hot { 255 } else { 232 }));
    ui.text(label, b, 15.0, 600, rgb(10, 78, 190), DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
}

/// `word` in the middle of the window, its middle at `cy`: the part `reveal` (0..1) of it from the left, with a soft end.
unsafe fn script(ui: &Ui, word: &str, font: &str, cy: f32, size: f32, reveal: f32, strength: f32) {
    let mut family = null_mut::<GpFontFamily>();
    if GdipCreateFontFamilyFromName(wide(font).as_ptr(), null_mut(), &mut family) != 0 && GdipCreateFontFamilyFromName(wide("Segoe UI").as_ptr(), null_mut(), &mut family) != 0 {
        return;
    }
    let outline = |size: f32| {
        let (mut path, mut b): (*mut GpPath, RectF) = (null_mut(), zeroed());
        GdipCreatePath(FillModeWinding, &mut path); // the letters of a script run into each other
        GdipAddPathString(path, wide(word).as_ptr(), -1, family, 0, size * ui.s, &zeroed(), null());
        GdipGetPathWorldBounds(path, &mut b, null(), null());
        (path, b)
    };
    let (mut path, mut b) = outline(size);
    let room = (WIN_W - 140.0) * ui.s;
    if b.Width > room {
        GdipDeletePath(path);
        (path, b) = outline(size * room / b.Width);
    }
    let soft = FEATHER as f32 * ui.s;
    let front = reveal * (b.Width + soft);
    let (left, step) = (b.X.floor(), (soft / 12.0).ceil());
    // whole px, so that the strips of the soft end meet
    let (dx, dy) = ((WIN_W * ui.s / 2.0 - b.X - b.Width / 2.0).round(), (cy * ui.s - b.Y - b.Height / 2.0).round());
    for (off, color, most) in [((3.0 * ui.s).round(), 0, 46.0), (0.0, ON_ACCENT, 255.0)] {
        GdipTranslateWorldTransform(ui.g, dx, dy + off, MatrixOrderPrepend);
        let fill = |x: f32, w: f32, k: f32| {
            if w <= 0.0 || k <= 0.0 { return; }
            let mut br = null_mut::<GpSolidFill>();
            GdipSetClipRect(ui.g, x, b.Y - 4.0, w, b.Height + 8.0, CombineModeReplace);
            GdipCreateSolidFill(argb(color, (most * strength * k) as u8), &mut br);
            GdipFillPath(ui.g, br as *mut GpBrush, path);
            GdipDeleteBrush(br as *mut GpBrush);
        };
        let solid = (front - soft).floor().max(0.0);
        fill(left, solid, 1.0);
        let mut x = solid;
        while x < front && x < b.Width + 2.0 {
            fill(left + x, step, ((front - x - step / 2.0) / soft).clamp(0.0, 1.0));
            x += step;
        }
        GdipResetClip(ui.g);
        GdipResetWorldTransform(ui.g);
    }
    GdipDeletePath(path);
    GdipDeleteFontFamily(family);
}

