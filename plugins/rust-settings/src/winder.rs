//! The Winder page: what the file manager (rust-explorer) opens with, shows and does with files. It keeps its options as
//! marker files, a text file and two values of Windows; this page writes the same ones its own menu does, and tells the
//! open windows to read them again.
use super::*;
use std::path::{Path, PathBuf};
use winrust_common::{reg, user_fs};

const ADVANCED: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const ICONS_ONLY: u8 = 11;
const ARROWS: u8 = 12;
const NAMES: u8 = 13; // on the Personalization page, with the desktop icons

/// The switches kept as a marker file: id, the file under %APPDATA%, whether the switch is on while the file is there.
const MARKERS: [(u8, &str, bool); 13] = [
    (0, r"rust-explorer\single-window", true),
    (1, r"rust-explorer\zip-default-app", true),
    (2, r"rust-explorer\folders-mixed", false),
    (3, r"rust-explorer\show-hidden", true),
    (4, r"rust-explorer\show-system", true),
    (5, r"WinRust\folder-compact", true),
    (6, r"WinRust\folder-checks", true),
    (7, r"rust-explorer\no-hover-preview", false),
    (8, r"WinRust\quick-access-onedrive-hidden.txt", false),
    (9, r"rust-explorer\auto-folder-sizes", true),
    (10, r"rust-explorer\full-menu", true),
    (ARROWS, r"rust-explorer\no-shortcut-arrows", false),
    (NAMES, r"rust-explorer\no-desktop-names", false),
];

fn appdata() -> Option<PathBuf> {
    std::env::var_os("APPDATA").filter(|v| !v.is_empty()).map(PathBuf::from)
}

fn marker_state(dir: &Path, id: u8) -> Option<bool> {
    let &(_, file, there) = MARKERS.iter().find(|m| m.0 == id)?;
    Some(dir.join(file).exists() == there)
}

fn set_marker(dir: &Path, id: u8, on: bool) -> std::io::Result<()> {
    let Some(&(_, file, there)) = MARKERS.iter().find(|m| m.0 == id) else { return Ok(()) };
    let path = dir.join(file);
    if on == there {
        if let Some(d) = path.parent() { user_fs::create_dir_all(d)?; }
        return user_fs::write(path, "1");
    }
    match user_fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

fn state(id: u8) -> Option<bool> {
    if id == ICONS_ONLY { return Some(reg::get_dword(ADVANCED, "IconsOnly") == Some(1)); }
    marker_state(&appdata()?, id)
}

pub(crate) fn toggle(id: u8) {
    let Some(on) = state(id) else { return };
    let done = if id == ICONS_ONLY {
        reg::set_dword(ADVANCED, "IconsOnly", u32::from(!on))
    } else {
        appdata().is_some_and(|d| set_marker(&d, id, !on).is_ok())
    };
    if !done { return failed(); }
    tell(match id {
        ICONS_ONLY => "WinRustIconsOnlyChanged",
        ARROWS => "WinRustShortcutArrowsChanged",
        NAMES => "WinRustDesktopNamesChanged",
        _ => OPTIONS,
    });
}

const OPTIONS: &str = "WinRustWinderOptionsChanged";

/// The open windows of Winder read their options again.
pub(crate) fn changed() { tell(OPTIONS); }

fn tell(name: &str) {
    unsafe {
        let m = RegisterWindowMessageW(wide(name).as_ptr());
        if m != 0 { PostMessageW(HWND_BROADCAST, m, 0, 0); }
    }
}

fn failed() {
    note(t!("Не удалось сохранить параметр", "Could not save setting", es: "No se pudo guardar el ajuste", ar: "تعذّر حفظ الإعداد", zh: "无法保存设置", tw: "無法儲存設定", fr: "Impossible d’enregistrer le réglage", de: "Einstellung konnte nicht gespeichert werden", tr: "Ayar kaydedilemedi", pl: "Nie udało się zapisać ustawienia", ja: "設定を保存できませんでした", pt: "Não foi possível salvar a configuração", cs: "Nastavení se nepodařilo uložit", ko: "설정을 저장할 수 없습니다", uk: "Не вдалося зберегти параметр").into());
}

// ---------- the folder a new window opens ----------

const THIS_PC: &str = "shell:MyComputerFolder";
const HOME: &str = "::{F874310E-B6B7-47DC-BC84-B9E6B38F5903}";

/// What start-dir.txt says for each choice: nothing for C:\, which is where Winder opens without the file.
fn places() -> Vec<(String, String)> {
    use winrust_common::launch::{desktop_dir, downloads_dir};
    let mut v = vec![
        (r"C:\".to_string(), String::new()),
        (t!("Этот компьютер", "This PC", ja: "PC", pt: "Este Computador", zh: "此电脑", es: "Este equipo", de: "Dieser PC", fr: "Ce PC", tr: "Bu Bilgisayar", tw: "本機", ko: "내 PC", uk: "Цей ПК", ar: "هذا الكمبيوتر", pl: "Ten komputer", cs: "Tento počítač").into(), THIS_PC.into()),
        (t!("Главная", "Home", ja: "ホーム", pt: "Início", zh: "主文件夹", es: "Inicio", de: "Start", fr: "Accueil", tr: "Giriş", tw: "常用", ko: "홈", uk: "Головна", ar: "الصفحة الرئيسية", pl: "Strona główna", cs: "Domů").into(), HOME.into()),
        (t!("Рабочий стол", "Desktop", ja: "デスクトップ", pt: "Área de trabalho", zh: "桌面", es: "Escritorio", de: "Desktop", fr: "Bureau", tr: "Masaüstü", tw: "桌面", ko: "바탕 화면", uk: "Робочий стіл", ar: "سطح المكتب", pl: "Pulpit", cs: "Plocha").into(), desktop_dir()),
        (t!("Загрузки", "Downloads", ja: "ダウンロード", pt: "Downloads", zh: "下载", es: "Descargas", de: "Downloads", fr: "Téléchargements", tr: "İndirilenler", tw: "下載", ko: "다운로드", uk: "Завантаження", ar: "التنزيلات", pl: "Pobrane", cs: "Stažené soubory").into(), downloads_dir()),
    ];
    let mut first = true;
    v.retain(|p| std::mem::take(&mut first) || !p.1.is_empty()); // a folder Windows does not name is not offered
    v
}

/// The choices with the one in effect; a folder picked in Winder itself is offered under its own path.
fn with_saved(mut list: Vec<(String, String)>, saved: &str) -> (Vec<(String, String)>, usize) {
    let bare = |s: &str| s.trim_end_matches('\\').to_lowercase();
    let saved = saved.trim_start_matches('\u{feff}').lines().map(|l| l.trim().trim_matches('"').trim()).find(|l| !l.is_empty()).unwrap_or("");
    if bare(saved) == "c:" { return (list, 0); }
    let at = list.iter().position(|p| bare(&p.1) == bare(saved)).unwrap_or_else(|| {
        list.push((saved.into(), saved.into()));
        list.len() - 1
    });
    (list, at)
}

fn start_file() -> Option<PathBuf> { appdata().map(|d| d.join(r"rust-explorer\start-dir.txt")) }

fn start_places() -> (Vec<(String, String)>, usize) {
    with_saved(places(), &start_file().and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default())
}

pub(crate) fn start_choices() -> (Vec<String>, Option<usize>) {
    let (list, at) = start_places();
    (list.into_iter().map(|p| p.0).collect(), Some(at))
}

fn start_value() -> String {
    let (mut list, at) = start_places();
    list.swap_remove(at).0
}

pub(crate) fn pick_start(i: usize) {
    let (list, at) = start_places();
    let (Some((_, to)), Some(file)) = (list.get(i).filter(|_| i != at), start_file()) else { return };
    let done = if to.is_empty() {
        user_fs::remove_file(&file)
    } else {
        file.parent().map_or(Ok(()), user_fs::create_dir_all).and_then(|()| user_fs::write(&file, to))
    };
    if done.is_err_and(|e| e.kind() != std::io::ErrorKind::NotFound) { failed(); }
}

// ---------- the page ----------

/// The names under the icons of the desktop.
pub(crate) fn desktop_names() -> Row {
    let row = sw::<NAMES>(t!("Имена под значками", "Names under the icons", ar: "الأسماء أسفل الأيقونات", ja: "アイコンの下の名前", pt: "Nomes sob os ícones", zh: "图标下方的名称", cs: "Názvy pod ikonami", es: "Nombres bajo los iconos", de: "Namen unter den Symbolen", fr: "Noms sous les icônes", tr: "Simgelerin altındaki adlar", tw: "圖示下方的名稱", ko: "아이콘 아래 이름", uk: "Назви під значками", pl: "Nazwy pod ikonami"));
    hint(row, t!("Отключите, чтобы на рабочем столе остались только значки", "Turn off to leave only the icons on the desktop", ar: "أوقف التشغيل لإبقاء الأيقونات فقط على سطح المكتب", ja: "オフにするとデスクトップにアイコンだけを表示します", pt: "Desative para deixar só os ícones na área de trabalho", zh: "关闭后桌面只显示图标", cs: "Vypněte, aby na ploše zůstaly jen ikony", es: "Desactívelo para dejar solo los iconos en el escritorio", de: "Ausschalten, um auf dem Desktop nur die Symbole zu lassen", fr: "Désactivez pour ne laisser que les icônes sur le bureau", tr: "Masaüstünde yalnızca simgeleri bırakmak için kapatın", tw: "關閉後桌面只顯示圖示", ko: "끄면 바탕 화면에 아이콘만 표시됩니다", uk: "Вимкніть, щоб на робочому столі залишилися лише значки", pl: "Wyłącz, aby na pulpicie zostały tylko ikony"))
}

fn sw<const ID: u8>(label: &str) -> Row { Row::Switch(label.into(), || state(ID), Op::Winder(ID)) }
fn hint(row: Row, text: &str) -> Row { Row::Hint(Box::new(row), text.into()) }

pub(crate) fn rows() -> Vec<Row> {
    let mut rows = vec![
        Row::Header(t!("Открытие", "Opening", fr: "Ouverture", de: "Öffnen", es: "Apertura", pt: "Abertura", ja: "開く", zh: "打开", tw: "開啟", ko: "열기", tr: "Açılış", uk: "Відкриття", pl: "Otwieranie", ar: "الفتح", cs: "Otevírání").into()),
        Row::Cycle(t!("Новое окно открывает", "New windows open", fr: "Les nouvelles fenêtres ouvrent", de: "Neue Fenster öffnen", es: "Las ventanas nuevas abren", pt: "Novas janelas abrem", ja: "新しいウィンドウで開く場所", zh: "新窗口打开", tw: "新視窗開啟", ko: "새 창에서 열기", tr: "Yeni pencereler şunu açar", uk: "Нове вікно відкриває", pl: "Nowe okna otwierają", ar: "تفتح النوافذ الجديدة", cs: "Nová okna se otevírají").into(), start_value, Op::WinderStart),
        hint(sw::<0>(t!("Все папки в одном окне", "All folders in one window", fr: "Tous les dossiers dans une fenêtre", de: "Alle Ordner in einem Fenster", es: "Todas las carpetas en una ventana", pt: "Todas as pastas em uma janela", ja: "すべてのフォルダーを 1 つのウィンドウで開く", zh: "所有文件夹在一个窗口中打开", tw: "所有資料夾在同一視窗", ko: "모든 폴더를 한 창에서", tr: "Tüm klasörler tek pencerede", uk: "Усі папки в одному вікні", pl: "Wszystkie foldery w jednym oknie", ar: "كل المجلدات في نافذة واحدة", cs: "Všechny složky v jednom okně")),
            t!("Каждая новая папка открывается вкладкой", "Each new folder opens as a tab", fr: "Chaque nouveau dossier s’ouvre dans un onglet", de: "Jeder neue Ordner öffnet sich als Tab", es: "Cada carpeta nueva se abre en una pestaña", pt: "Cada nova pasta abre em uma guia", ja: "新しいフォルダーはタブで開きます", zh: "每个新文件夹以标签页打开", tw: "每個新資料夾以分頁開啟", ko: "새 폴더는 탭으로 열립니다", tr: "Her yeni klasör sekmede açılır", uk: "Кожна нова папка відкривається вкладкою", pl: "Każdy nowy folder otwiera się w karcie", ar: "يُفتح كل مجلد جديد في علامة تبويب", cs: "Každá nová složka se otevře jako karta")),
        sw::<1>(t!("Открывать .zip приложением по умолчанию", "Open .zip files with the default app", fr: "Ouvrir les .zip avec l’app par défaut", de: ".zip mit der Standard-App öffnen", es: "Abrir .zip con la aplicación predeterminada", pt: "Abrir .zip com o app padrão", ja: ".zip を既定のアプリで開く", zh: "用默认应用打开 .zip", tw: "用預設應用程式開啟 .zip", ko: ".zip을 기본 앱으로 열기", tr: ".zip dosyalarını varsayılan uygulamayla aç", uk: "Відкривати .zip типовою програмою", pl: "Otwieraj .zip w domyślnej aplikacji", ar: "فتح ملفات .zip بالتطبيق الافتراضي", cs: "Otevírat soubory .zip ve výchozí aplikaci")),
        Row::Header(t!("Отображение", "Display", fr: "Affichage", de: "Anzeige", es: "Visualización", pt: "Exibição", ja: "表示", zh: "显示", tw: "顯示", ko: "표시", tr: "Görünüm", uk: "Відображення", pl: "Wyświetlanie", ar: "العرض", cs: "Displej").into()),
        sw::<2>(t!("Папки сверху", "Folders first", fr: "Dossiers en premier", de: "Ordner zuerst", es: "Carpetas primero", pt: "Pastas primeiro", ja: "フォルダーを先頭に表示", zh: "文件夹优先", tw: "資料夾優先", ko: "폴더 먼저", tr: "Önce klasörler", uk: "Папки спочатку", pl: "Najpierw foldery", ar: "المجلدات أولًا", cs: "Nejprve složky")),
        sw::<3>(t!("Скрытые элементы", "Hidden items", fr: "Éléments masqués", de: "Ausgeblendete Elemente", es: "Elementos ocultos", pt: "Itens ocultos", ja: "隠しファイル", zh: "隐藏的项目", tw: "隱藏的項目", ko: "숨긴 항목", tr: "Gizli öğeler", uk: "Приховані елементи", pl: "Ukryte elementy", ar: "العناصر المخفية", cs: "Skryté položky")),
        hint(sw::<4>(t!("Защищённые системные файлы", "Protected operating system files", fr: "Fichiers système protégés", de: "Geschützte Systemdateien", es: "Archivos protegidos del sistema", pt: "Arquivos protegidos do sistema", ja: "保護されたオペレーティング システム ファイル", zh: "受保护的操作系统文件", tw: "受保護的作業系統檔案", ko: "보호된 운영 체제 파일", tr: "Korunan işletim sistemi dosyaları", uk: "Захищені системні файли", pl: "Chronione pliki systemowe", ar: "ملفات نظام التشغيل المحمية", cs: "Chráněné soubory operačního systému")),
            t!("Видны, только когда показаны скрытые элементы", "Shown only while hidden items are", fr: "Visibles seulement avec les éléments masqués", de: "Nur zusammen mit ausgeblendeten Elementen sichtbar", es: "Solo se ven junto con los elementos ocultos", pt: "Visíveis apenas com os itens ocultos", ja: "隠しファイルの表示中のみ表示されます", zh: "仅在显示隐藏项目时可见", tw: "僅在顯示隱藏項目時可見", ko: "숨긴 항목을 표시할 때만 보입니다", tr: "Yalnızca gizli öğeler gösterilirken görünür", uk: "Видно лише разом із прихованими елементами", pl: "Widoczne tylko razem z ukrytymi elementami", ar: "تظهر فقط عند إظهار العناصر المخفية", cs: "Zobrazí se, jen když jsou vidět skryté položky")),
        sw::<5>(t!("Компактный вид", "Compact view", fr: "Affichage compact", de: "Kompakte Ansicht", es: "Vista compacta", pt: "Exibição compacta", ja: "コンパクト ビュー", zh: "紧凑视图", tw: "精簡檢視", ko: "간단히 보기", tr: "Sıkışık görünüm", uk: "Компактний вигляд", pl: "Widok kompaktowy", ar: "عرض مضغوط", cs: "Kompaktní zobrazení")),
        sw::<6>(t!("Флажки элементов", "Item check boxes", fr: "Cases à cocher des éléments", de: "Elementkontrollkästchen", es: "Casillas de elementos", pt: "Caixas de seleção de item", ja: "項目チェック ボックス", zh: "项目复选框", tw: "項目核取方塊", ko: "항목 확인란", tr: "Öğe onay kutuları", uk: "Прапорці елементів", pl: "Pola wyboru elementów", ar: "خانات اختيار العناصر", cs: "Zaškrtávací políčka položek")),
        sw::<7>(t!("Предпросмотр при наведении", "Preview on hover", fr: "Aperçu au survol", de: "Vorschau beim Daraufzeigen", es: "Vista previa al pasar el cursor", pt: "Pré-visualizar ao passar o mouse", ja: "ポイントしてプレビュー", zh: "悬停时预览", tw: "停留時預覽", ko: "가리키면 미리 보기", tr: "Üzerine gelince önizleme", uk: "Попередній перегляд при наведенні", pl: "Podgląd po najechaniu", ar: "معاينة عند التمرير", cs: "Náhled po najetí myší")),
        sw::<11>(t!("Значки вместо эскизов", "Icons instead of thumbnails", fr: "Icônes au lieu des miniatures", de: "Symbole statt Miniaturansichten", es: "Iconos en lugar de miniaturas", pt: "Ícones em vez de miniaturas", ja: "縮小版の代わりにアイコンを表示", zh: "显示图标而非缩略图", tw: "顯示圖示而非縮圖", ko: "미리 보기 대신 아이콘", tr: "Küçük resim yerine simge", uk: "Значки замість ескізів", pl: "Ikony zamiast miniatur", ar: "الرموز بدلًا من الصور المصغرة", cs: "Ikony místo miniatur")),
        sw::<12>(t!("Стрелки ярлыков", "Shortcut arrows", fr: "Flèches des raccourcis", de: "Verknüpfungspfeile", es: "Flechas de acceso directo", pt: "Setas de atalho", ja: "ショートカットの矢印", zh: "快捷方式箭头", tw: "捷徑箭頭", ko: "바로 가기 화살표", tr: "Kısayol okları", uk: "Стрілки ярликів", pl: "Strzałki skrótów", ar: "أسهم الاختصارات", cs: "Šipky zástupců")),
        sw::<8>(t!("OneDrive в боковой панели", "OneDrive in the sidebar", fr: "OneDrive dans la barre latérale", de: "OneDrive in der Seitenleiste", es: "OneDrive en la barra lateral", pt: "OneDrive na barra lateral", ja: "サイドバーに OneDrive を表示", zh: "在边栏中显示 OneDrive", tw: "在側邊欄顯示 OneDrive", ko: "사이드바에 OneDrive 표시", tr: "Kenar çubuğunda OneDrive", uk: "OneDrive на бічній панелі", pl: "OneDrive na pasku bocznym", ar: "OneDrive في الشريط الجانبي", cs: "OneDrive v postranním panelu")),
        Row::Header(t!("Меню и размеры", "Menu and sizes", fr: "Menu et tailles", de: "Menü und Größen", es: "Menú y tamaños", pt: "Menu e tamanhos", ja: "メニューとサイズ", zh: "菜单与大小", tw: "選單與大小", ko: "메뉴 및 크기", tr: "Menü ve boyutlar", uk: "Меню та розміри", pl: "Menu i rozmiary", ar: "القائمة والأحجام", cs: "Nabídka a velikosti").into()),
        sw::<10>(t!("Полное меню Windows по правому клику", "Full Windows menu on right-click", fr: "Menu Windows complet au clic droit", de: "Vollständiges Windows-Menü bei Rechtsklick", es: "Menú completo de Windows con clic derecho", pt: "Menu completo do Windows no botão direito", ja: "右クリックで Windows の完全なメニュー", zh: "右键显示完整的 Windows 菜单", tw: "按右鍵顯示完整的 Windows 選單", ko: "우클릭 시 전체 Windows 메뉴", tr: "Sağ tıklamada tam Windows menüsü", uk: "Повне меню Windows за правим клацанням", pl: "Pełne menu Windows po kliknięciu prawym przyciskiem", ar: "قائمة Windows الكاملة عند النقر بالزر الأيمن", cs: "Úplná nabídka Windows po kliknutí pravým tlačítkem")),
        sw::<9>(t!("Считать размеры папок автоматически", "Calculate folder sizes automatically", fr: "Calculer la taille des dossiers automatiquement", de: "Ordnergrößen automatisch berechnen", es: "Calcular el tamaño de las carpetas automáticamente", pt: "Calcular tamanhos de pastas automaticamente", ja: "フォルダーのサイズを自動計算", zh: "自动计算文件夹大小", tw: "自動計算資料夾大小", ko: "폴더 크기 자동 계산", tr: "Klasör boyutlarını otomatik hesapla", uk: "Обчислювати розміри папок автоматично", pl: "Automatycznie obliczaj rozmiary folderów", ar: "حساب أحجام المجلدات تلقائيًا", cs: "Počítat velikosti složek automaticky")),
    ];
    rows.extend(topbar_opts::enhancements::winder_rows());
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_switch_writes_the_marker_its_window_reads() {
        let dir = std::env::temp_dir().join(format!("winder-page-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (id, file, there) in MARKERS {
            assert_eq!(marker_state(&dir, id), Some(!there), "nothing written yet: {file}");
            for on in [true, false, false, true] {
                set_marker(&dir, id, on).unwrap();
                assert_eq!((marker_state(&dir, id), dir.join(file).exists()), (Some(on), on == there));
            }
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn every_switch_is_on_the_page_once() {
        let mut ids: Vec<u8> = rows()
            .into_iter()
            .map(|r| if let Row::Hint(r, _) = r { *r } else { r })
            .filter_map(|r| if let Row::Switch(_, _, Op::Winder(id)) = r { Some(id) } else { None })
            .collect();
        ids.sort_unstable();
        assert_eq!(ids, (0..=12).collect::<Vec<_>>());
    }

    #[test]
    fn the_folder_in_effect_is_marked_even_when_it_is_one_of_the_users_own() {
        let list = || vec![(r"C:\".to_string(), String::new()), ("PC".into(), THIS_PC.into()), ("Desk".into(), r"C:\Users\a\Desktop".into())];
        let at = |s: &str| { let (l, i) = with_saved(list(), s); (l.len(), l[i].0.clone()) };
        assert_eq!(at(""), (3, r"C:\".into()));
        assert_eq!(at("C:\\\r\n"), (3, r"C:\".into()));
        assert_eq!(at("\u{feff}\"shell:mycomputerfolder\"\r\n"), (3, "PC".into()));
        assert_eq!(at(r"c:\users\A\desktop\"), (3, "Desk".into()));
        assert_eq!(at(r"D:\Work"), (4, r"D:\Work".into()));
    }
}
