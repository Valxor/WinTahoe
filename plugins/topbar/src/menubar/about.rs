//! "About WinTahoe" of the logo's menu: what this look is, what it is built on, and what it is not.
use super::*;
use winrust_common::dialog::{self, BTN_PRIMARY, BTN_SECONDARY, ButtonLayout, DialogButton, DialogSpec, Tone};

const NAME: &str = "WinTahoe";
const SOURCE: &str = "https://github.com/HuhDept/WinRust";

pub(super) fn title() -> &'static str {
    t!("О WinTahoe", "About WinTahoe", fr: "À propos de WinTahoe", de: "Über WinTahoe", es: "Acerca de WinTahoe", pt: "Sobre o WinTahoe", ja: "WinTahoeについて", zh: "关于 WinTahoe", pl: "O WinTahoe", uk: "Про WinTahoe", cs: "O WinTahoe", tr: "WinTahoe Hakkında", tw: "關於 WinTahoe", ko: "WinTahoe 정보", ar: "حول WinTahoe")
}

fn spec(build: u32) -> DialogSpec {
    DialogSpec {
        title: title().into(),
        brand: title().into(),
        heading: NAME.into(),
        body: t!("Облик macOS Tahoe для Windows 11.", "The look of macOS Tahoe on Windows 11.", fr: "L’apparence de macOS Tahoe sur Windows 11.", de: "Das Aussehen von macOS Tahoe unter Windows 11.", es: "El aspecto de macOS Tahoe en Windows 11.", ja: "Windows 11 に macOS Tahoe の外観を。", pt: "O visual do macOS Tahoe no Windows 11.", zh: "在 Windows 11 上呈现 macOS Tahoe 的外观。", cs: "Vzhled macOS Tahoe ve Windows 11.", tr: "Windows 11'de macOS Tahoe görünümü.", tw: "在 Windows 11 上呈現 macOS Tahoe 的外觀。", ko: "Windows 11에서 만나는 macOS Tahoe의 모습.", uk: "Вигляд macOS Tahoe у Windows 11.", ar: "مظهر macOS Tahoe على Windows 11.", pl: "Wygląd macOS Tahoe w Windows 11.").into(),
        bullets: vec![
            t!("Форк WinRust от HuhDept", "A fork of WinRust by HuhDept", fr: "Un fork de WinRust, créé par HuhDept", de: "Ein Fork von WinRust von HuhDept", es: "Un fork de WinRust, de HuhDept", ja: "HuhDept による WinRust のフォーク", pt: "Um fork do WinRust, criado por HuhDept", zh: "HuhDept 所创 WinRust 的分支", cs: "Fork projektu WinRust od HuhDept", tr: "HuhDept'in WinRust projesinin bir çatalı", tw: "HuhDept 所創 WinRust 的分支", ko: "HuhDept가 만든 WinRust의 포크", uk: "Форк WinRust від HuhDept", ar: "نسخة مشتقة من WinRust من إنشاء HuhDept", pl: "Fork projektu WinRust autorstwa HuhDept").into(),
            tf!("Windows, сборка {}", "Windows build {}", fr: "Windows, build {}", de: "Windows-Build {}", es: "Windows, compilación {}", ja: "Windows ビルド {}", pt: "Windows, compilação {}", zh: "Windows 内部版本 {}", cs: "Windows, build {}", tr: "Windows derlemesi {}", tw: "Windows 組建 {}", ko: "Windows 빌드 {}", uk: "Windows, збірка {}", ar: "Windows، البنية {}", pl: "Windows, kompilacja {}", build),
            t!("Не связано с Apple и Microsoft", "Not affiliated with Apple or Microsoft", fr: "Sans lien avec Apple ni Microsoft", de: "Nicht mit Apple oder Microsoft verbunden", es: "Sin relación con Apple ni Microsoft", ja: "Apple および Microsoft とは関係ありません", pt: "Sem vínculo com a Apple ou a Microsoft", zh: "与 Apple 或 Microsoft 无关联", cs: "Bez spojení s Apple nebo Microsoftem", tr: "Apple veya Microsoft ile bağlantılı değildir", tw: "與 Apple 或 Microsoft 無關聯", ko: "Apple 또는 Microsoft와 관련이 없습니다", uk: "Не пов’язано з Apple чи Microsoft", ar: "لا صلة له بشركة Apple أو Microsoft", pl: "Bez powiązania z Apple ani Microsoft").into(),
        ],
        icon: "\u{E770}",
        icon_tone: Tone::Accent,
        layout: ButtonLayout::Row,
        default_id: BTN_PRIMARY,
        buttons: vec![
            DialogButton::new(BTN_SECONDARY, t!("WinRust на GitHub", "WinRust on GitHub", fr: "WinRust sur GitHub", de: "WinRust auf GitHub", es: "WinRust en GitHub", ja: "GitHub の WinRust", pt: "WinRust no GitHub", zh: "GitHub 上的 WinRust", cs: "WinRust na GitHubu", tr: "GitHub'da WinRust", tw: "GitHub 上的 WinRust", ko: "GitHub의 WinRust", uk: "WinRust на GitHub", ar: "WinRust على GitHub", pl: "WinRust w serwisie GitHub"), None),
            DialogButton::new(BTN_PRIMARY, "OK", Some(Tone::Accent)),
        ],
    }
}

/// Shows it in the middle of the screen. The menu bar stays usable meanwhile, so a second one is not opened.
pub(super) unsafe fn show() {
    thread_local! { static UP: Cell<bool> = const { Cell::new(false) }; }
    if UP.replace(true) {
        return;
    }
    // over the desktop's window: centred on the main monitor, at its scale
    let answer = dialog::ask(GetDesktopWindow(), &spec(winrust_common::windows_build()));
    UP.set(false);
    if answer == BTN_SECONDARY {
        crate::open(&wide(SOURCE));
    }
}

/// `topbar --preview about`.
pub(super) fn picture(file: &std::path::Path) {
    let (w, h, px) = dialog::paint_preview(&spec(winrust_common::windows_build()), 96, BTN_PRIMARY, 0);
    let px: Vec<u32> = px.as_chunks::<4>().0.iter().map(|p| u32::from_le_bytes(*p) | 0xFF00_0000).collect();
    liquid::save_picture(file, &px, w, h);
    println!("about 0 0 {w} {h}");
}
