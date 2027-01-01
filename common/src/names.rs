//! What WinTahoe's own programs are called for the person who reads it, in the language chosen: `rs-launcher.exe` is
//! "Search". The names of files, folders and shortcuts on disk stay as they are; every list of apps asks here first.
use crate::{Lang, t, tables, wintools::WtTool};

/// The folder and the file of each program, as the installer lays them down.
const PROGRAMS: [(&str, &str); 17] = [
    ("rs-search", "rs-launcher.exe"), ("rs-search", "rs.exe"), ("topbar", "topbar.exe"), ("topbar", "reshell.exe"),
    ("topbar", "oxid-settings.exe"), ("topbar", "view-bar-spotify.exe"), ("rust-explorer", "rust-explorer.exe"), ("winrust-files", "rs-files.exe"),
    ("rust-explorer", "rs-shell.exe"), ("rtaskmgr", "rs-du.exe"), ("wintahoe-monitor", "monitor.exe"), ("rust-settings", "rust-settings.exe"),
    ("rust-settings", "rs-wallpaper.exe"), ("rust-shortcuts", "rust-shortcuts.exe"), ("photoview", "photoview.exe"), ("winrust-disk", "wiztree.exe"),
    ("wintools", "wintools.exe"),
];

/// The name of the program at `path`, whatever its case; None for one that is not ours. A copy a build made counts too,
/// a program of the same name in another folder does not.
pub fn program(path: &str) -> Option<&'static str> {
    let low = path.to_lowercase();
    let mut parts = low.rsplit('\\');
    let file = parts.next()?;
    let folder = parts.next().unwrap_or("");
    let file = file.strip_suffix(".old").unwrap_or(file); // still running after an update
    if (folder, file) == ("winrust", "winrust.exe") || file == "plugin-launcher.exe" { return Some(crate::install::PRODUCT); }
    let ours = PROGRAMS.iter().any(|&(f, n)| n == file && (f == folder || matches!(folder, "release" | "debug")));
    if ours { of(file) } else { None }
}

fn of(file: &str) -> Option<&'static str> {
    Some(match file {
        "rs-launcher.exe" => search(),
        "rs.exe" => t!("Индекс поиска", "Search index", ar: "فهرس البحث", ja: "検索インデックス", pt: "Índice de pesquisa", zh: "搜索索引", es: "Índice de búsqueda", de: "Suchindex", fr: "Index de recherche", tr: "Arama dizini", tw: "搜尋索引", ko: "검색 색인", uk: "Індекс пошуку", pl: "Indeks wyszukiwania", cs: "Index hledání"),
        "topbar.exe" => bar(),
        "reshell.exe" => t!("Помощник WinTahoe", "WinTahoe Helper", ar: "مساعد WinTahoe", ja: "WinTahoe ヘルパー", pt: "Auxiliar do WinTahoe", zh: "WinTahoe 助手", es: "Asistente de WinTahoe", de: "WinTahoe-Helfer", fr: "Assistant WinTahoe", tr: "WinTahoe Yardımcısı", tw: "WinTahoe 輔助程式", ko: "WinTahoe 도우미", uk: "Помічник WinTahoe", pl: "Pomocnik WinTahoe", cs: "Pomocník WinTahoe"),
        "view-bar-spotify.exe" => t!("Сейчас играет", "Now Playing", ar: "قيد التشغيل الآن", ja: "再生中", pt: "Reproduzindo agora", zh: "正在播放", es: "En reproducción", de: "Aktuelle Wiedergabe", fr: "À l’écoute", tr: "Şimdi Çalıyor", tw: "正在播放", ko: "지금 재생 중", uk: "Зараз грає", pl: "Teraz odtwarzane", cs: "Právě hraje"),
        "rust-explorer.exe" | "rs-files.exe" => FILES,
        "rs-shell.exe" => t!("Рабочий стол", "Desktop", ar: "سطح المكتب", ja: "デスクトップ", pt: "Área de trabalho", zh: "桌面", es: "Escritorio", de: "Schreibtisch", fr: "Bureau", tr: "Masaüstü", tw: "桌面", ko: "바탕 화면", uk: "Робочий стіл", pl: "Pulpit", cs: "Plocha"),
        "rs-du.exe" => t!("Очистка диска", "Disk Cleanup", ar: "تنظيف القرص", ja: "ディスクの整理", pt: "Limpeza de disco", zh: "磁盘清理", es: "Limpieza de disco", de: "Datenträgerbereinigung", fr: "Nettoyage du disque", tr: "Disk Temizleme", tw: "磁碟清理", ko: "디스크 정리", uk: "Очищення диска", pl: "Oczyszczanie dysku", cs: "Vyčištění disku"),
        "monitor.exe" => crate::install::component_label("monitor"),
        "rust-settings.exe" | "oxid-settings.exe" => settings(),
        "rs-wallpaper.exe" => t!("Обои", "Wallpaper", ar: "خلفية الشاشة", ja: "壁紙", pt: "Papel de parede", zh: "壁纸", es: "Fondo de pantalla", de: "Hintergrundbild", fr: "Fond d’écran", tr: "Duvar kâğıdı", tw: "桌布", ko: "배경 화면", uk: "Шпалери", pl: "Tapeta", cs: "Tapeta"),
        "rust-shortcuts.exe" => shortcuts(),
        "photoview.exe" => photos(),
        "wiztree.exe" => disk(),
        "wintools.exe" => t!("Инструменты WinTahoe", "WinTahoe Tools", ar: "أدوات WinTahoe", ja: "WinTahoe ツール", pt: "Ferramentas do WinTahoe", zh: "WinTahoe 工具", es: "Herramientas de WinTahoe", de: "WinTahoe-Werkzeuge", fr: "Outils WinTahoe", tr: "WinTahoe Araçları", tw: "WinTahoe 工具", ko: "WinTahoe 도구", uk: "Інструменти WinTahoe", pl: "Narzędzia WinTahoe", cs: "Nástroje WinTahoe"),
        _ => return None,
    })
}

/// The file manager: a name of its own, the same in every language.
pub const FILES: &str = "Winder";

pub fn search() -> &'static str {
    t!("Поиск", "Search", ar: "بحث", ja: "検索", pt: "Pesquisar", zh: "搜索", es: "Buscar", de: "Suchen", fr: "Rechercher", tr: "Ara", tw: "搜尋", ko: "검색", uk: "Пошук", pl: "Szukaj", cs: "Hledat")
}

pub fn bar() -> &'static str {
    t!("Строка меню и Dock", "Menu Bar and Dock", ar: "شريط القوائم وDock", ja: "メニューバーと Dock", pt: "Barra de menus e Dock", zh: "菜单栏和 Dock", es: "Barra de menús y Dock", de: "Menüleiste und Dock", fr: "Barre des menus et Dock", tr: "Menü çubuğu ve Dock", tw: "選單列與 Dock", ko: "메뉴 막대와 Dock", uk: "Рядок меню та Dock", pl: "Pasek menu i Dock", cs: "Řádek nabídek a Dock")
}

/// Windows has a "Settings" of its own, listed beside this one.
pub fn settings() -> &'static str {
    t!("Параметры WinTahoe", "WinTahoe Settings", ar: "إعدادات WinTahoe", ja: "WinTahoe 設定", pt: "Configurações do WinTahoe", zh: "WinTahoe 设置", es: "Configuración de WinTahoe", de: "WinTahoe-Einstellungen", fr: "Paramètres WinTahoe", tr: "WinTahoe Ayarları", tw: "WinTahoe 設定", ko: "WinTahoe 설정", uk: "Параметри WinTahoe", pl: "Ustawienia WinTahoe", cs: "Nastavení WinTahoe")
}

pub fn shortcuts() -> &'static str {
    crate::install::component_label("rust-shortcuts")
}

pub fn photos() -> &'static str {
    t!("Фото", "Photos", ar: "الصور", ja: "写真", pt: "Fotos", zh: "照片", es: "Fotos", de: "Fotos", fr: "Photos", tr: "Fotoğraflar", tw: "相片", ko: "사진", uk: "Фото", pl: "Zdjęcia", cs: "Fotky")
}

pub fn disk() -> &'static str {
    t!("Диск", "Disk", ar: "القرص", ja: "ディスク", pt: "Disco", zh: "磁盘", es: "Disco", de: "Festplatte", fr: "Disque", tr: "Disk", tw: "磁碟", ko: "디스크", uk: "Диск", pl: "Dysk", cs: "Disk")
}

/// (what the shortcut of a tool is called in Russian and in English); the other languages are in `tables`.
const TOOLS: [(WtTool, &str, &str); 8] = [
    (WtTool::Notepad, "Блокнот WinRust", "WinRust Notepad"),
    (WtTool::Calc, "Калькулятор WinRust", "WinRust Calculator"),
    (WtTool::Regedit, "Редактор реестра WinRust", "WinRust Registry Editor"),
    (WtTool::Events, "Просмотр событий WinRust", "WinRust Event Viewer"),
    (WtTool::Devices, "Диспетчер устройств WinRust", "WinRust Device Manager"),
    (WtTool::Disks, "Управление дисками WinRust", "WinRust Disk Management"),
    (WtTool::Player, "Плеер WinRust", "WinRust Player"),
    (WtTool::Notify, "Уведомления WinRust", "WinRust Notifications"),
];

/// A tool of wintools.exe by its id ("notepad"): "WinTahoe Notepad", beside the one of Windows.
pub fn tool(id: &str) -> Option<String> {
    let &(_, ru, en) = TOOLS.iter().find(|t| t.0.id() == id)?;
    Some(tables::extra(en, t!(ru, en)).replace("WinRust", crate::install::PRODUCT))
}

/// The tool behind an app id its windows and pins carry: "WinRust.notepad", in any case.
pub fn app_id(id: &str) -> Option<String> {
    tool(id.to_lowercase().strip_prefix("winrust.")?)
}

/// What to show for one of our Start menu shortcuts, by its file name without ".lnk". They were made in the language of
/// the installer, or carry a name of an earlier version. None for any other.
pub fn shortcut(stem: &str) -> Option<String> {
    Some(match stem {
        "Rust Explorer" | "WinRust Explorer" => FILES,
        "WinRust Settings" => settings(),
        "Shortcuts" | "Raccourcis" | "WinRust Shortcuts" => shortcuts(),
        "Disk" | "Disque" | "WinRust Disk" => disk(),
        "Photos" | "Photo viewer" => photos(),
        "Monitor" => crate::install::component_label("monitor"),
        _ if !stem.contains("WinRust") => return None,
        _ => return TOOLS.iter().find(|(_, ru, en)| *ru == stem || *en == stem || every(en).any(|n| n == stem)).and_then(|t| tool(t.0.id())),
    }.to_string())
}

/// `en` in each language the tables have it in.
fn every(en: &str) -> impl Iterator<Item = &'static str> + '_ {
    let mut lang = Lang::En;
    std::iter::from_fn(move || {
        lang = lang.next();
        (lang != Lang::En).then_some(lang)
    }).filter_map(move |l| tables::text(l, en))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_program_has_a_name() {
        for (folder, file) in PROGRAMS {
            assert!(program(&format!(r"C:\Program Files\{folder}\{file}")).is_some_and(|n| !n.is_empty() && !n.contains("WinRust")), "{file}");
        }
        assert_eq!(program(r"C:\PROGRAM FILES\rs-search\RS-Launcher.exe"), Some("Поиск"));
        assert_eq!(program(r"C:\Program Files\WinRust\WinRust.exe"), Some("WinTahoe"));
    }

    #[test]
    fn another_program_of_the_same_name_keeps_its_own() {
        assert_eq!(program(r"C:\Program Files\Some Vendor\monitor.exe"), None);
        assert_eq!(program(r"C:\Windows\explorer.exe"), None);
        assert_eq!(program("monitor.exe"), None);
    }

    #[test]
    fn shortcuts_of_any_language_are_known() {
        assert_eq!(shortcut("WinRust Bloc-notes").as_deref(), Some("Блокнот WinTahoe"));
        assert_eq!(shortcut("مفكرة WinRust").as_deref(), Some("Блокнот WinTahoe"));
        assert_eq!(shortcut("Rust Explorer").as_deref(), Some("Winder"));
        assert_eq!((shortcut("WinRust something"), shortcut("Google Chrome")), (None, None));
        assert_eq!(app_id("WinRust.calc").as_deref(), Some("Калькулятор WinTahoe"));
        assert_eq!(app_id("Microsoft.calc"), None);
    }
}
