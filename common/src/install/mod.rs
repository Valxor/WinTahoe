//! Shared WinRust installation paths and metadata (`%ProgramFiles%\WinRust`, `version.txt`, and HKLM Uninstall metadata).
use crate::t;
use std::path::{Path, PathBuf};

mod close;
pub mod owned;
mod stale;
mod updates;

pub use stale::{
    component_exe_paths, is_running_stale, matches_exe_or_old, restart_all_stale_components, restart_stale_component,
    running_exe_snapshot, stale_components,
};
pub use updates::{friendly_update_error, is_fullscreen_or_busy, parse_ver};

/// This look's own name and version, for About, the installer and "Installed apps". The package version stays that of the
/// WinRust underneath.
pub const PRODUCT: &str = "WinTahoe";
pub const PRODUCT_VERSION: &str = "1.1.2";
/// The WinRust it is made from.
pub const BASE_VERSION: &str = "0.9.0";

/// The "Installed apps" entry in HKLM: WinRust can be removed from Windows Settings even when the downloaded exe is gone (#178).
pub const ARP_KEY: &str = r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\WinRust";

/// `%ProgramFiles%\WinRust`, where the installed `WinRust.exe` and its update markers live.
pub fn home() -> PathBuf {
    PathBuf::from(crate::launch::program_files_dir()).join("WinRust")
}

/// `%ProgramFiles%\WinRust\WinRust.exe`.
pub fn self_exe() -> PathBuf {
    home().join("WinRust.exe")
}

/// `%ProgramFiles%\rust-settings\rust-settings.exe`.
pub fn settings_exe() -> PathBuf {
    PathBuf::from(crate::launch::program_files_dir())
        .join("rust-settings")
        .join("rust-settings.exe")
}

/// True when WinRust Settings is installed.
pub fn settings_installed() -> bool {
    settings_exe().is_file()
}

/// The version of the installed WinTahoe; None when only this program is there, or a preview of it.
pub fn installed_version() -> Option<String> {
    self_exe().is_file().then(|| PRODUCT_VERSION.to_string())
}

/// Localized display label for a component id (`topbar`, `rust-explorer`, ...).
pub fn component_label(id: &str) -> &'static str {
    match id {
        "topbar" => t!("Панель задач (topbar)", "Taskbar (topbar)", ar: "شريط المهام (topbar)", ja: "タスクバー (topbar)", pt: "Barra de tarefas (topbar)", zh: "任务栏 (topbar)", es: "Barra de tareas (topbar)", de: "Taskleiste (topbar)", fr: "Barre des tâches (topbar)", tr: "Görev çubuğu (topbar)", tw: "工作列 (topbar)", ko: "작업 표시줄 (topbar)", uk: "Панель завдань (topbar)", pl: "Pasek zadań (topbar)", cs: "Hlavní panel (topbar)"),
        "rust-explorer" => t!("Замена Проводника", "Explorer replacement", ar: "بديل Explorer", ja: "エクスプローラーの置き換え", pt: "Substituir o Explorer", zh: "替换资源管理器", es: "Reemplazo del Explorador", de: "Explorer-Ersatz", fr: "Remplacement de l’Explorateur", tr: "Explorer değişimi", tw: "檔案總管取代程式", ko: "탐색기 대체", uk: "Заміна Провідника", pl: "Zamiennik Eksploratora", cs: "Náhrada Průzkumníka"),
        "rust-explorer-app" => t!("Файловый менеджер", "File manager", ar: "مدير الملفات", ja: "ファイル マネージャー", pt: "Gerenciador de arquivos", zh: "文件管理器", es: "Administrador de archivos", de: "Dateimanager", fr: "Gestionnaire de fichiers", tr: "Dosya yöneticisi", tw: "檔案管理員", ko: "파일 관리자", uk: "Файловий менеджер", pl: "Menedżer plików", cs: "Správce souborů"),
        "rust-search" => t!("Поиск файлов", "File search", ar: "بحث الملفات", ja: "ファイル検索", pt: "Pesquisa de arquivos", zh: "文件搜索", es: "Búsqueda de archivos", de: "Dateisuche", fr: "Recherche de fichiers", tr: "Dosya arama", tw: "檔案搜尋", ko: "파일 검색", uk: "Пошук файлів", pl: "Wyszukiwanie plików", cs: "Hledání souborů"),
        "rtaskmgr-win32" => t!("Диспетчер задач", "Task Manager", ar: "إدارة المهام", ja: "タスク マネージャー", pt: "Gerenciador de Tarefas", zh: "任务管理器", es: "Administrador de tareas", de: "Task-Manager", fr: "Gestionnaire des tâches", tr: "Görev Yöneticisi", tw: "工作管理員", ko: "작업 관리자", uk: "Диспетчер завдань", pl: "Menedżer zadań", cs: "Správce úloh"),
        "monitor" => t!("Монитор", "Monitor", ar: "المراقب", ja: "モニター", pt: "Monitor", zh: "监视器", es: "Monitor", de: "Monitor", fr: "Moniteur", tr: "Monitör", tw: "監視器", uk: "Монітор", pl: "Monitor", cs: "Monitor", ko: "모니터"),
        "rust-settings" => t!("Параметры", "Settings", ar: "الإعدادات", ja: "設定", pt: "Configurações", zh: "设置", es: "Configuración", de: "Einstellungen", fr: "Paramètres", tr: "Ayarlar", tw: "設定", ko: "설정", uk: "Параметри", pl: "Ustawienia", cs: "Nastavení"),
        "rust-shortcuts" => t!("Горячие клавиши", "Shortcuts", ar: "الاختصارات", ja: "ショートカット", pt: "Atalhos", zh: "快捷键", es: "Atajos", de: "Tastenkürzel", fr: "Raccourcis", tr: "Kısayollar", tw: "快速鍵", ko: "단축키", uk: "Гарячі клавіші", pl: "Skróty klawiszowe", cs: "Zkratky"),
        "photoview" => t!("Просмотр фото", "Photo viewer", ar: "عارض الصور", ja: "フォト ビューアー", pt: "Visualizador de fotos", zh: "图片查看器", es: "Visor de fotos", de: "Fotoanzeige", fr: "Visionneuse photo", tr: "Fotoğraf görüntüleyici", tw: "相片檢視器", ko: "사진 뷰어", uk: "Перегляд фото", pl: "Przeglądarka zdjęć", cs: "Prohlížeč fotografií"),
        "wiztree" => t!("Анализ диска", "Disk analysis", ar: "تحليل القرص", ja: "ディスク分析", pt: "Análise de disco", zh: "磁盘分析", es: "Análisis de disco", de: "Datenträgeranalyse", fr: "Analyse de disque", tr: "Disk analizi", tw: "磁碟分析", ko: "디스크 분석", uk: "Аналіз диска", pl: "Analiza dysku", cs: "Analýza disku"),
        "wintools" => t!("Блокнот, Калькулятор и др.", "Notepad, Calculator & co.", ar: "المفكرة والحاسبة وغيرها.", ja: "メモ帳、電卓など", pt: "Bloco de Notas, Calculadora e mais", zh: "记事本、计算器等", es: "Bloc de notas, Calculadora y más", de: "Editor, Rechner & Co.", fr: "Bloc-notes, Calculatrice, etc.", tr: "Not Defteri, Hesap Makinesi vb.", tw: "記事本、小算盤等", ko: "메모장, 계산기 등", uk: "Блокнот, Калькулятор та ін.", pl: "Notatnik, Kalkulator i inne", cs: "Poznámkový blok, Kalkulačka a další"),
        "debloat" => t!("Отключить лишнее", "Debloat", ar: "إزالة الزوائد", ja: "不要な機能をオフ", pt: "Desativar o lixo", zh: "精简优化", es: "Desactivar extras", de: "Entfernen unnötiger Extras", fr: "Allègement", tr: "Gereksizleri kapat", tw: "停用多餘功能", ko: "불필요한 기능 끄기", uk: "Вимкнути зайве", pl: "Wyłączanie zbędnych funkcji", cs: "Vypnutí zbytečností"),
        "purge" => t!("Удалить приложения", "Purge", ar: "التطهير", ja: "アプリを削除", pt: "Remover apps", zh: "移除应用", es: "Eliminar apps", de: "Apps entfernen", fr: "Suppression d’apps", tr: "Uygulamaları kaldır", tw: "移除應用程式", ko: "앱 제거", uk: "Видалити програми", pl: "Usuwanie aplikacji", cs: "Odstranění aplikací"),
        _ => "WinRust",
    }
}

/// Returns `(id, localized label)` for every WinRust component currently installed under `pf` (`%ProgramFiles%`).
/// Paths must match `src/install/*.rs` (`bar_dir`, `rx_dir`, `files_dir`/`FILES_EXE`, `prog_dir`, `tm_dir`,
/// `mn_dir`, `st_dir`, `ks_dir`, `pv_dir`, `wz_dir`, `wt_dir`, `db_dir`, `pu_dir`).
pub fn installed_components_in(pf: &Path) -> Vec<(&'static str, &'static str)> {
    let checks: &[(&str, &str)] = &[
        ("topbar", r"topbar\topbar.exe"),
        ("rust-explorer", r"rust-explorer\rust-explorer.exe"),
        ("rust-explorer-app", r"winrust-files\rs-files.exe"),
        ("rust-search", r"rs-search\rs.exe"),
        ("rtaskmgr-win32", r"rtaskmgr\rtaskmgr-win32.exe"),
        ("monitor", r"wintahoe-monitor\monitor.exe"),
        ("rust-settings", r"rust-settings\rust-settings.exe"),
        ("rust-shortcuts", r"rust-shortcuts\rust-shortcuts.exe"),
        ("photoview", r"photoview\photoview.exe"),
        ("wiztree", r"winrust-disk\wiztree.exe"),
        ("wintools", r"wintools\wintools.exe"),
        ("debloat", r"debloat\debloat.exe"),
        ("purge", r"purge\purge.exe"),
    ];
    checks
        .iter()
        .filter(|(_, rel)| pf.join(rel).is_file())
        .map(|(id, _)| (*id, component_label(id)))
        .collect()
}

/// Returns `(id, label)` for every WinRust component currently installed under `%ProgramFiles%`.
pub fn installed_components() -> Vec<(&'static str, &'static str)> {
    let pf = PathBuf::from(crate::launch::program_files_dir());
    installed_components_in(&pf)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn installed_components_matches_real_program_files_layout() {
        let dir = std::env::temp_dir().join(format!("winrust-components-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        for rel in [
            r"rs-search\rs.exe",
            r"rtaskmgr\rtaskmgr-win32.exe",
            r"winrust-disk\wiztree.exe",
            r"winrust-files\rs-files.exe",
            r"wintools\wintools.exe",
            r"debloat\debloat.exe",
        ] {
            let p = dir.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, b"").unwrap();
        }
        let ids: Vec<&str> = installed_components_in(&dir).into_iter().map(|(id, _)| id).collect();
        assert_eq!(ids, vec!["rust-explorer-app", "rust-search", "rtaskmgr-win32", "wiztree", "wintools", "debloat"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn friendly_update_errors_map_rate_limit_and_network_cases() {
        assert!(friendly_update_error("GitHub HTTP 429 Too Many Requests").contains("GitHub"));
        assert!(friendly_update_error("GitHub HTTP 429 Too Many Requests").contains("лимит"));
        assert!(friendly_update_error("curl: (22) The requested URL returned error: 403").contains("лимит"));
        assert!(friendly_update_error("curl: (6) Could not resolve host: github.com").contains("интернет"));
        assert!(friendly_update_error("curl: (28) Operation timed out").contains("ожидания"));
        assert!(friendly_update_error("curl: (7) Failed to connect").contains("подключиться"));
        assert!(friendly_update_error("HTTP 503 Service Unavailable").contains("недоступны"));
    }

    #[test]
    fn running_stale_detects_old_image_and_older_start_time() {
        assert!(is_running_stale(r"c:\program files\topbar\topbar.exe.old", r"c:\program files\topbar\topbar.exe", None, None));
        assert!(is_running_stale(r"c:\program files\topbar\topbar.exe.old123", r"c:\program files\topbar\topbar.exe", None, None));
        assert!(is_running_stale(r"c:\program files\topbar\topbar.exe", r"c:\program files\topbar\topbar.exe", Some(100), Some(20_000_000)));
        assert!(!is_running_stale(r"c:\program files\topbar\topbar.exe", r"c:\program files\topbar\topbar.exe", Some(20_000_000), Some(100)));
        assert!(!is_running_stale(r"c:\other\topbar.exe", r"c:\program files\topbar\topbar.exe", Some(100), Some(20_000_000)));
    }

    #[test]
    fn parse_ver_accepts_only_strict_numeric_versions() {
        assert_eq!(parse_ver("v0.8.9"), Some(vec![0, 8, 9]));
        assert_eq!(parse_ver("V1.2.3"), Some(vec![1, 2, 3]));
        assert_eq!(parse_ver("0.9.0"), Some(vec![0, 9, 0]));
        assert_eq!(parse_ver("1.2.3.4"), Some(vec![1, 2, 3, 4]));

        for bad in [
            "",
            "v",
            "V",
            "vv0.8.9",
            " v0.8.9",
            "v0.8.9 ",
            "v0.8.9\t",
            "v0.8.9\n",
            "v0.8.9\r",
            "v0.8.9\0",
            "v9.9.9 --lang=en",
            "--lang=en",
            "\"v0.8.9\"",
            "'v0.8.9'",
            "+0.8.9",
            "v+0.8.9",
            "0.+8.9",
            "-0.8.9",
            "0..9",
            ".0.9",
            "0.9.",
            "v0.8.9-rc1",
            "v0.8.9;calc",
            "../../calc",
            "v999999999999999999999999.0.0",
        ] {
            assert_eq!(parse_ver(bad), None, "expected None for {bad:?}");
        }
    }
}
