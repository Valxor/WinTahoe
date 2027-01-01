// WinTahoe installer (plugin-launcher.exe), made from the one of WinRust: a small Win32 window and a command line that install / remove the components.
// The plugin exes are embedded (payload.txt, build.rs); a cargo target\release build reads payload\ two levels up in the repository. Needs admin (see app.manifest).
//   main.rs     the plugin table (PLUGINS) and shared state
//   install/    what each plugin changes in the system and how it is undone
//   cli.rs      the command line;  ui.rs  the window
#![windows_subsystem = "windows"]
#![allow(unsafe_op_in_unsafe_fn)]
#[macro_use]
extern crate winrust_common;
use winrust_common as i18n;
mod cli;
mod install;
mod selection;
mod task;
mod ui;
mod update;
mod update_ui;
use {cli::*, install::*, selection::*, ui::*, update::*};
use std::{
    cell::Cell,
    env, fs,
    io::Write,
    mem::{size_of, zeroed},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    ptr::{null, null_mut},
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed},
    },
    thread,
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{
        Dwm::DwmSetWindowAttribute,
        Gdi::*,
        GdiPlus::{
            FillModeAlternate, GdipAddPathArc, GdipClosePathFigure, GdipCreateFromHDC, GdipCreateLineBrushFromRect, GdipCreatePath, GdipCreateSolidFill, GdipDeleteBrush, GdipDeleteGraphics, GdipDeletePath, GdipFillPath, GdipFillPolygon, GdipFillRectangle,
            GdipSetSmoothingMode, GdiplusStartup, GdiplusStartupInput, GpBrush, GpGraphics, GpLineGradient, GpPath, GpSolidFill, LinearGradientModeForwardDiagonal, PointF, RectF, SmoothingModeAntiAlias, WrapModeTileFlipXY,
        },
    },
    System::{Console::{ATTACH_PARENT_PROCESS, AttachConsole, GetStdHandle, STD_OUTPUT_HANDLE}, LibraryLoader::GetModuleHandleW},
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

const BG: u32 = rgb(32, 32, 32); // the dialogs, charcoal
const PANEL: u32 = rgb(40, 40, 40);
const BORDER: u32 = rgb(62, 62, 62);
const TEXT: u32 = rgb(240, 240, 240);
const DIM: u32 = rgb(160, 160, 160);
const BAD: u32 = winrust_common::style::BAD;
const WM_DONE: u32 = WM_APP + 1;
const WM_MOUSELEAVE: u32 = 0x02A3; // not exported by windows-sys under the enabled features

const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    r as u32 | (g as u32) << 8 | (b as u32) << 16
}

/// A text in all languages (ru, en, ja, pt, zh) for static tables: `.get()` picks the current one.
#[derive(Clone, Copy)]
struct Tr(&'static str, &'static str, &'static str, &'static str, &'static str);
impl Tr {
    fn get(&self) -> &'static str {
        i18n::tables::extra(self.1, t!(self.0, self.1, ja: self.2, pt: self.3, zh: self.4))
    }
}

/// A text of the component table, in the current language.
struct Text(fn() -> &'static str);
impl Text {
    fn get(&self) -> &'static str {
        (self.0)()
    }
}

struct Plugin {
    name: &'static str, // for the command line and the log
    title: Text, // what the window shows
    desc: Text,
    warn: Text, // shown in a confirmation box before install
    installed: fn() -> bool,
    install: fn() -> Result<(), String>,
    uninstall: fn() -> Result<(), String>,
    settings: bool, // shows a gear button that opens the component's settings panel
    offered: bool, // part of WinTahoe; false = an old WinRust component, which can only be removed
}

/// A component of WinRust that WinTahoe does not ship: known here so that one already installed can still be removed.
const fn legacy(name: &'static str, title: Text, installed: fn() -> bool, uninstall: fn() -> Result<(), String>) -> Plugin {
    Plugin { name, title, desc: Text(|| ""), warn: Text(|| ""), installed, install: not_offered, uninstall, settings: false, offered: false }
}

fn not_offered() -> Result<(), String> {
    Err(t!("не входит в WinTahoe: можно только удалить", "not part of WinTahoe: it can only be removed", ar: "ليس جزءًا من WinTahoe: يمكن إزالته فقط", ja: "WinTahoe には含まれません: 削除のみ可能です", pt: "não faz parte do WinTahoe: só pode ser removido", zh: "不属于 WinTahoe：只能移除", cs: "není součástí WinTahoe: lze jen odebrat", es: "no forma parte de WinTahoe: solo se puede quitar", de: "gehört nicht zu WinTahoe: kann nur entfernt werden", fr: "ne fait pas partie de WinTahoe : on peut seulement le supprimer", tr: "WinTahoe'nun parçası değil: yalnızca kaldırılabilir", tw: "不屬於 WinTahoe：只能移除", ko: "WinTahoe에 포함되지 않음: 제거만 가능", uk: "не входить до WinTahoe: можна лише видалити", pl: "nie jest częścią WinTahoe: można tylko usunąć").into())
}

// In install order: rust-explorer needs topbar, removal runs backwards.
const PLUGINS: &[Plugin] = &[
    Plugin {
        name: "rust-search",
        title: Text(|| t!("Строка поиска", "Search bar", ar: "شريط البحث", ja: "検索バー", pt: "Barra de pesquisa", zh: "搜索栏", cs: "Vyhledávací lišta", es: "Barra de búsqueda", de: "Suchleiste", fr: "Barre de recherche", tr: "Arama çubuğu", tw: "搜尋列", ko: "검색 막대", uk: "Рядок пошуку", pl: "Pasek wyszukiwania")),
        desc: Text(|| t!("Поиск посреди экрана: клавиша Win или Alt+Space. Заменяет поиск Windows.", "Search in the middle of the screen: the Windows key or Alt+Space. Replaces Windows Search.", ar: "بحث في وسط الشاشة: مفتاح Windows أو Alt+Space. يحل محل بحث Windows.", ja: "画面中央の検索: Windows キーまたは Alt+Space。Windows 検索を置き換えます。", pt: "Pesquisa no meio da tela: tecla Windows ou Alt+Space. Substitui a Pesquisa do Windows.", zh: "屏幕中央的搜索：Windows 键或 Alt+Space。替换 Windows 搜索。", cs: "Hledání uprostřed obrazovky: klávesa Windows nebo Alt+Space. Nahrazuje Windows Search.", es: "Búsqueda en el centro de la pantalla: tecla Windows o Alt+Space. Reemplaza la búsqueda de Windows.", de: "Suche in der Bildschirmmitte: Windows-Taste oder Alt+Space. Ersetzt die Windows-Suche.", fr: "La recherche au milieu de l’écran : touche Windows ou Alt+Espace. Remplace la recherche Windows.", tr: "Ekranın ortasında arama: Windows tuşu veya Alt+Space. Windows Search'ün yerini alır.", tw: "螢幕中央的搜尋：Windows 鍵或 Alt+Space。取代 Windows 搜尋。", ko: "화면 가운데의 검색: Windows 키 또는 Alt+Space. Windows 검색을 대체합니다.", uk: "Пошук посеред екрана: клавіша Win або Alt+Space. Замінює пошук Windows.", pl: "Wyszukiwanie na środku ekranu: klawisz Windows lub Alt+Space. Zastępuje wyszukiwanie Windows.")),
        warn: Text(|| Tr("Служба поиска Windows (WSearch) будет ОТКЛЮЧЕНА, SearchHost.exe заблокирован, строка поиска на панели задач скрыта: поиск в Пуске, Проводнике и Outlook перестанет работать.", "The Windows Search service (WSearch) will be DISABLED, SearchHost.exe blocked and the taskbar search box hidden: search in Start, Explorer and Outlook will stop working.", "Windows Search サービス (WSearch) が無効になり、SearchHost.exe がブロックされ、タスクバーの検索ボックスが非表示になります。スタート、エクスプローラー、Outlook での検索は動作しなくなります。", "O serviço Pesquisa do Windows (WSearch) será DESATIVADO, o SearchHost.exe bloqueado e a caixa de pesquisa da barra de tarefas ocultada: a pesquisa no Iniciar, no Explorer e no Outlook vai parar de funcionar.", "Windows 搜索服务（WSearch）将被停用，SearchHost.exe 被拦截，任务栏搜索框被隐藏：开始菜单、资源管理器和 Outlook 里的搜索将不再可用。").get()),
        installed: || prog_dir().join("rs.exe").is_file(),
        install,
        uninstall,
        settings: true,
        offered: true,
    },
    Plugin {
        name: "topbar",
        title: Text(|| t!("Строка меню и Dock", "Menu bar and Dock", ar: "شريط القوائم والـ Dock", ja: "メニューバーと Dock", pt: "Barra de menus e Dock", zh: "菜单栏和 Dock", cs: "Řádek nabídek a Dock", es: "Barra de menús y Dock", de: "Menüleiste und Dock", fr: "Barre de menus et Dock", tr: "Menü çubuğu ve Dock", tw: "選單列與 Dock", ko: "메뉴 막대와 Dock", uk: "Рядок меню та Dock", pl: "Pasek menu i Dock")),
        desc: Text(|| t!("Строка меню сверху, Dock снизу, пункт управления и Spotify вместо панели задач Windows.", "The menu bar on top, the Dock at the bottom, the control centre and Spotify, instead of the Windows taskbar.", ar: "شريط القوائم في الأعلى والـ Dock في الأسفل ومركز التحكم وSpotify بدلًا من شريط مهام Windows.", ja: "上のメニューバー、下の Dock、コントロールセンター、Spotify を Windows タスクバーの代わりに表示します。", pt: "A barra de menus em cima, o Dock embaixo, a central de controle e o Spotify, no lugar da barra de tarefas do Windows.", zh: "顶部菜单栏、底部 Dock、控制中心和 Spotify，取代 Windows 任务栏。", cs: "Řádek nabídek nahoře, Dock dole, ovládací centrum a Spotify místo hlavního panelu Windows.", es: "La barra de menús arriba, el Dock abajo, el centro de control y Spotify, en lugar de la barra de tareas de Windows.", de: "Oben die Menüleiste, unten das Dock, dazu Kontrollzentrum und Spotify statt der Windows-Taskleiste.", fr: "La barre de menus en haut, le Dock en bas, le centre de contrôle et Spotify, à la place de la barre des tâches Windows.", tr: "Windows görev çubuğu yerine üstte menü çubuğu, altta Dock, denetim merkezi ve Spotify.", tw: "上方選單列、下方 Dock、控制中心與 Spotify，取代 Windows 工作列。", ko: "Windows 작업 표시줄 대신 위쪽 메뉴 막대, 아래쪽 Dock, 제어 센터, Spotify.", uk: "Рядок меню зверху, Dock знизу, центр керування та Spotify замість панелі завдань Windows.", pl: "Pasek menu u góry, Dock na dole, centrum sterowania i Spotify zamiast paska zadań Windows.")),
        warn: Text(|| t!("Панель задач Windows будет СКРЫТА: вместо неё строка меню и Dock. Удаление возвращает её.", "The Windows taskbar will be HIDDEN: the menu bar and the Dock take its place. Uninstalling brings it back.", ar: "سيُخفى شريط مهام Windows: ويحل محله شريط القوائم والـ Dock. إلغاء التثبيت يعيده.", ja: "Windows のタスクバーは非表示になり、メニューバーと Dock に置き換わります。アンインストールすると元に戻ります。", pt: "A barra de tarefas do Windows será OCULTADA: a barra de menus e o Dock ficam no lugar. Desinstalar a traz de volta.", zh: "Windows 任务栏将被隐藏，由菜单栏和 Dock 取代。卸载后即可恢复。", cs: "Hlavní panel Windows bude SKRYT: nahradí ho řádek nabídek a Dock. Odinstalace ho vrátí.", es: "La barra de tareas de Windows se OCULTARÁ: la barra de menús y el Dock ocupan su lugar. Al desinstalar vuelve.", de: "Die Windows-Taskleiste wird AUSGEBLENDET: Menüleiste und Dock treten an ihre Stelle. Das Entfernen bringt sie zurück.", fr: "La barre des tâches Windows sera MASQUÉE : la barre de menus et le Dock prennent sa place. La désinstallation la ramène.", tr: "Windows görev çubuğu GİZLENECEK: yerini menü çubuğu ve Dock alır. Kaldırınca geri gelir.", tw: "Windows 工作列將被隱藏，由選單列與 Dock 取代。解除安裝後即可恢復。", ko: "Windows 작업 표시줄이 숨겨지고 메뉴 막대와 Dock이 대신합니다. 제거하면 다시 돌아옵니다.", uk: "Панель завдань Windows буде СХОВАНО: замість неї рядок меню та Dock. Видалення повертає її.", pl: "Pasek zadań Windows zostanie UKRYTY: zastąpią go pasek menu i Dock. Odinstalowanie przywraca go.")),
        installed: || bar_dir().join("topbar.exe").is_file(),
        install: bar_install,
        uninstall: bar_uninstall,
        settings: true,
        offered: true,
    },
    Plugin {
        name: RUST_EXPLORER,
        title: Text(|| "Winder"),
        desc: Text(|| t!("Окна папок и рабочий стол в стиле Tahoe вместо Проводника Windows. Нужны строка меню и Dock.", "Folder windows and the desktop in the Tahoe look, instead of Windows Explorer. Needs the menu bar and Dock.", ar: "نوافذ المجلدات وسطح المكتب بمظهر Tahoe بدلًا من مستكشف Windows. يحتاج إلى شريط القوائم والـ Dock.", ja: "エクスプローラーの代わりに Tahoe 風のフォルダーウィンドウとデスクトップを使います。メニューバーと Dock が必要です。", pt: "Janelas de pastas e área de trabalho no visual Tahoe, no lugar do Explorador do Windows. Precisa da barra de menus e do Dock.", zh: "以 Tahoe 外观的文件夹窗口和桌面取代 Windows 资源管理器。需要菜单栏和 Dock。", cs: "Okna složek a plocha ve vzhledu Tahoe místo Průzkumníka Windows. Potřebuje řádek nabídek a Dock.", es: "Ventanas de carpetas y escritorio con el aspecto Tahoe en lugar del Explorador de Windows. Necesita la barra de menús y el Dock.", de: "Ordnerfenster und Desktop im Tahoe-Look statt des Windows-Explorers. Braucht Menüleiste und Dock.", fr: "Les fenêtres de dossiers et le bureau façon Tahoe, à la place de l’Explorateur Windows. A besoin de la barre de menus et du Dock.", tr: "Windows Gezgini yerine Tahoe görünümlü klasör pencereleri ve masaüstü. Menü çubuğu ve Dock gerekir.", tw: "以 Tahoe 外觀的資料夾視窗與桌面取代 Windows 檔案總管。需要選單列與 Dock。", ko: "Windows 탐색기 대신 Tahoe 모양의 폴더 창과 바탕 화면. 메뉴 막대와 Dock이 필요합니다.", uk: "Вікна папок і робочий стіл у стилі Tahoe замість Провідника Windows. Потрібні рядок меню та Dock.", pl: "Okna folderów i pulpit w stylu Tahoe zamiast Eksploratora Windows. Wymaga paska menu i Docka.")),
        warn: Text(|| Tr("ОБЫЧНЫЙ Explorer будет ОТКЛЮЧЁН: после установки панель задач, рабочий стол и окна папок дают Dock и Winder. Сначала установите Dock, без него не будет панели. Ещё для экономии RAM отключается служба InventorySvc, службы svchost объединяются (полностью после перезагрузки); удаление плагина вернёт их. Если что-то пойдёт не так: Ctrl+Alt+Del, Диспетчер задач, Запустить новую задачу, explorer.exe; затем удалите плагин.", "The REGULAR Explorer will be DISABLED: after install, Dock and Winder provide the taskbar, the desktop and folder windows. Install Dock first, without it there will be no bar. To save RAM the InventorySvc service is also disabled, and svchost services are merged (fully after a reboot); uninstalling the plugin restores them. If something goes wrong: Ctrl+Alt+Del, Task Manager, Run new task, explorer.exe; then uninstall the plugin.", "通常のエクスプローラーが無効になります: インストール後は Dock と Winder がタスクバー、デスクトップ、フォルダー ウィンドウを提供します。先に Dock をインストールしてください。ないとバーが表示されません。メモリ節約のため、サービス InventorySvc も無効になり、svchost のサービスは統合されます (完全に反映されるのは再起動後)。プラグインをアンインストールすると元に戻ります。問題が起きたら: Ctrl+Alt+Del、タスク マネージャー、新しいタスクの実行、explorer.exe の順に操作し、その後プラグインをアンインストールしてください。", "O Explorer COMUM será DESATIVADO: depois da instalação, o Dock e o Winder fornecem a barra de tarefas, a área de trabalho e as janelas de pastas. Instale o Dock primeiro; sem ela não haverá barra. Para economizar RAM, o serviço InventorySvc também é desativado e os serviços do svchost são unidos (totalmente após reiniciar); desinstalar o plugin os restaura. Se algo der errado: Ctrl+Alt+Del, Gerenciador de Tarefas, Executar nova tarefa, explorer.exe; depois desinstale o plugin.", "常规资源管理器将被停用：安装后，任务栏、桌面和文件夹窗口都由 Dock 和 Winder 提供。请先安装 Dock，没有它就没有任务栏。为了省内存，还会停用 InventorySvc 服务，并合并 svchost 服务（重启后完全生效）；卸载插件会把它们恢复。如果出了问题：按 Ctrl+Alt+Del，打开任务管理器，运行新任务，输入 explorer.exe；然后卸载这个插件。").get()),
        installed: rx_installed,
        install: rx_install,
        uninstall: rx_uninstall,
        settings: false,
        offered: true,
    },
    Plugin {
        name: "rust-settings",
        title: Text(|| t!("Параметры", "Settings", ar: "الإعدادات", ja: "設定", pt: "Configurações", zh: "设置", cs: "Nastavení", es: "Configuración", de: "Einstellungen", fr: "Réglages", tr: "Ayarlar", tw: "設定", ko: "설정", uk: "Налаштування", pl: "Ustawienia")),
        desc: Text(|| t!("Параметры в стиле Tahoe (Win+I). Там же «Вернуть обычный вид Windows».", "Settings in the Tahoe look (Win+I), with the button that brings the default Windows look back.", ar: "الإعدادات بمظهر Tahoe ‏(Win+I)، مع الزر الذي يعيد مظهر Windows الافتراضي.", ja: "Tahoe 風の設定 (Win+I)。Windows 標準の外観に戻すボタンもあります。", pt: "Configurações no visual Tahoe (Win+I), com o botão que traz de volta o visual padrão do Windows.", zh: "Tahoe 外观的设置（Win+I），内有恢复 Windows 默认外观的按钮。", cs: "Nastavení ve vzhledu Tahoe (Win+I) s tlačítkem pro návrat výchozího vzhledu Windows.", es: "Configuración con el aspecto Tahoe (Win+I), con el botón que devuelve el aspecto original de Windows.", de: "Einstellungen im Tahoe-Look (Win+I), mit dem Knopf, der das Windows-Standardaussehen zurückbringt.", fr: "Les réglages façon Tahoe (Win+I), avec le bouton qui restaure le thème Windows par défaut.", tr: "Tahoe görünümlü Ayarlar (Win+I); varsayılan Windows görünümünü geri getiren düğme de burada.", tw: "Tahoe 外觀的設定（Win+I），內有還原 Windows 預設外觀的按鈕。", ko: "Tahoe 모양의 설정(Win+I). Windows 기본 모양으로 되돌리는 버튼도 있습니다.", uk: "Налаштування в стилі Tahoe (Win+I) з кнопкою, що повертає звичайний вигляд Windows.", pl: "Ustawienia w stylu Tahoe (Win+I) z przyciskiem przywracającym domyślny wygląd Windows.")),
        warn: Text(|| Tr("Ничего системного не меняется: файл в Program Files и ярлык «WinTahoe Settings» в меню Пуск. Win+I начинает открывать их; удалите плагин, и всё вернётся.", "Nothing in the system is changed: a file in Program Files and a 'WinTahoe Settings' Start menu shortcut. Win+I starts opening this window; uninstall the plugin and it goes back.", "システムは何も変更されません: Program Files 内のファイルと、スタート メニューの「WinTahoe Settings」ショートカットのみです。Win+I でこのウィンドウが開くようになります。プラグインをアンインストールすると元に戻ります。", "Nada no sistema é alterado: um arquivo em Program Files e um atalho 'WinTahoe Settings' no menu Iniciar. O Win+I passa a abrir esta janela; desinstale o plugin e ele volta ao normal.", "不更改系统里的任何东西：只在 Program Files 里放一个文件，并建一个「WinTahoe Settings」开始菜单快捷方式。Win+I 会开始打开这个窗口；卸载插件后就会恢复原状。").get()),
        installed: || st_dir().join("rust-settings.exe").is_file(),
        install: st_install,
        uninstall: st_uninstall,
        settings: false,
        offered: true,
    },
    Plugin {
        name: "monitor",
        title: Text(|| t!("Монитор", "Monitor", ar: "المراقب", ja: "モニター", pt: "Monitor", zh: "监视器", cs: "Monitor", es: "Monitor", de: "Monitor", fr: "Moniteur", tr: "Monitör", tw: "監視器", ko: "모니터", uk: "Монітор", pl: "Monitor")),
        desc: Text(|| t!("Что делает компьютер: программы, автозагрузка, службы, температуры. Вместо Диспетчера задач (Ctrl+Shift+Esc).", "What the PC is doing: apps, startup, services, temperatures. Instead of Task Manager (Ctrl+Shift+Esc).", ar: "ما يفعله الكمبيوتر: التطبيقات وبدء التشغيل والخدمات ودرجات الحرارة. بدلًا من إدارة المهام (Ctrl+Shift+Esc).", ja: "PC の状態: アプリ、スタートアップ、サービス、温度。タスク マネージャーの代わりです (Ctrl+Shift+Esc)。", pt: "O que o PC está fazendo: aplicativos, inicialização, serviços, temperaturas. No lugar do Gerenciador de Tarefas (Ctrl+Shift+Esc).", zh: "电脑在做什么：应用、启动项、服务、温度。代替任务管理器 (Ctrl+Shift+Esc)。", cs: "Co počítač dělá: aplikace, spouštění, služby, teploty. Místo Správce úloh (Ctrl+Shift+Esc).", es: "Qué hace el PC: aplicaciones, inicio, servicios, temperaturas. En lugar del Administrador de tareas (Ctrl+Shift+Esc).", de: "Was der PC tut: Apps, Autostart, Dienste, Temperaturen. Statt des Task-Managers (Strg+Umschalt+Esc).", fr: "Ce que fait le PC : applications, démarrage, services, températures. À la place du Gestionnaire des tâches (Ctrl+Maj+Échap).", tr: "Bilgisayarın ne yaptığı: uygulamalar, başlangıç, hizmetler, sıcaklıklar. Görev Yöneticisi'nin yerine (Ctrl+Shift+Esc).", tw: "電腦在做什麼：應用程式、啟動項目、服務、溫度。取代工作管理員 (Ctrl+Shift+Esc)。", ko: "PC가 하는 일: 앱, 시작 프로그램, 서비스, 온도. 작업 관리자 대신 사용합니다 (Ctrl+Shift+Esc).", uk: "Що робить комп’ютер: програми, автозапуск, служби, температури. Замість Диспетчера завдань (Ctrl+Shift+Esc).", pl: "Co robi komputer: aplikacje, autostart, usługi, temperatury. Zamiast Menedżera zadań (Ctrl+Shift+Esc).")),
        warn: Text(|| t!("Вместо Диспетчера задач Windows откроется Монитор, сразу с правами администратора и без запроса. Удаление возвращает прежний.", "Monitor opens instead of the Windows Task Manager, with administrator rights and without a prompt. Uninstalling brings the previous one back.", ar: "سيفتح المراقب بدلًا من إدارة مهام Windows، بصلاحيات المسؤول ودون مطالبة. إلغاء التثبيت يعيد السابق.", ja: "Windows のタスク マネージャーの代わりにモニターが、確認なしで管理者権限で開きます。アンインストールすると元に戻ります。", pt: "O Monitor abre no lugar do Gerenciador de Tarefas do Windows, com direitos de administrador e sem perguntar. Desinstalar traz o anterior de volta.", zh: "将打开监视器代替 Windows 任务管理器，直接以管理员权限运行且不再询问。卸载后恢复原来的。", cs: "Místo Správce úloh Windows se otevře Monitor, s právy správce a bez dotazu. Odinstalace vrátí předchozí.", es: "Se abrirá Monitor en lugar del Administrador de tareas de Windows, con derechos de administrador y sin preguntar. Al desinstalar vuelve el anterior.", de: "Statt des Windows-Task-Managers öffnet sich Monitor, mit Administratorrechten und ohne Nachfrage. Die Deinstallation bringt den vorherigen zurück.", fr: "Moniteur s’ouvrira à la place du Gestionnaire des tâches de Windows, avec les droits administrateur et sans demander. Le désinstaller remet le précédent.", tr: "Windows Görev Yöneticisi yerine Monitör, yönetici haklarıyla ve sormadan açılır. Kaldırınca önceki geri gelir.", tw: "將開啟監視器取代 Windows 工作管理員，直接以系統管理員權限執行且不再詢問。解除安裝後恢復原本的。", ko: "Windows 작업 관리자 대신 모니터가 묻지 않고 관리자 권한으로 열립니다. 제거하면 이전 것이 돌아옵니다.", uk: "Замість Диспетчера завдань Windows відкриється Монітор, одразу з правами адміністратора й без запиту. Видалення повертає попередній.", pl: "Zamiast Menedżera zadań Windows otworzy się Monitor, z prawami administratora i bez pytania. Odinstalowanie przywraca poprzedni.")),
        installed: || mn_dir().join("monitor.exe").is_file() || mn_first_install(),
        install: mn_install,
        uninstall: mn_uninstall,
        settings: false,
        offered: true,
    },
    Plugin {
        name: "photoview",
        title: Text(|| t!("Фото", "Photos", ar: "الصور", ja: "写真", pt: "Fotos", zh: "照片", cs: "Fotky", es: "Fotos", de: "Fotos", fr: "Photos", tr: "Fotoğraflar", tw: "相片", ko: "사진", uk: "Фото", pl: "Zdjęcia")),
        desc: Text(|| Tr("Просмотр фото: открывается мгновенно, листает папку стрелками, учитывает поворот из EXIF. Появляется в «Открыть с помощью» (по умолчанию не назначается).", "Photo viewer: opens instantly, browses the folder with the arrow keys, honors EXIF rotation. Appears in 'Open with' (not set as the default).", "フォト ビューアー: 一瞬で開き、矢印キーでフォルダー内を移動し、EXIF の回転情報に対応します。「プログラムから開く」に表示されます (既定にはなりません)。", "Visualizador de fotos: abre na hora, percorre a pasta com as setas e respeita a rotação EXIF. Aparece em 'Abrir com' (não vira o padrão).", "图片查看器：瞬间打开，用方向键浏览整个文件夹，遵循 EXIF 旋转信息。会出现在「打开方式」里（不会设为默认程序）。").get()),
        warn: Text(|| Tr("Программа добавляется в «Открыть с помощью» для jpg, png, bmp, gif, tiff, webp, heic, avif. Приложением по умолчанию её делаете вы сами в Параметрах.", "The program is added to 'Open with' for jpg, png, bmp, gif, tiff, webp, heic, avif. You make it the default app yourself in Settings.", "jpg、png、bmp、gif、tiff、webp、heic、avif の「プログラムから開く」にプログラムが追加されます。既定のアプリにするのは設定で自分で行ってください。", "O programa é adicionado a 'Abrir com' para jpg, png, bmp, gif, tiff, webp, heic e avif. Você mesmo o define como app padrão nas Configurações.", "程序会被加入 jpg、png、bmp、gif、tiff、webp、heic、avif 的「打开方式」。要不要设为默认应用，由你在「设置」里决定。").get()),
        installed: || pv_dir().join("photoview.exe").is_file(),
        install: pv_install,
        uninstall: pv_uninstall,
        settings: false,
        offered: true,
    },
    Plugin {
        name: "wiztree",
        title: Text(|| t!("Диск", "Disk", ar: "القرص", ja: "ディスク", pt: "Disco", zh: "磁盘", cs: "Disk", es: "Disco", de: "Festplatte", fr: "Disque", tr: "Disk", tw: "磁碟", ko: "디스크", uk: "Диск", pl: "Dysk")),
        desc: Text(|| Tr("Анализ диска: карта занятого места (treemap) по MFT за секунды. Ярлык «WinTahoe Disk» в меню Пуск, запускается от администратора.", "Disk analysis: a treemap of used space from the MFT in seconds. A 'WinTahoe Disk' shortcut in the Start menu, runs as administrator.", "ディスク分析: MFT から使用領域のツリーマップを数秒で表示します。スタート メニューに「WinTahoe Disk」のショートカットが作られ、管理者として実行されます。", "Análise de disco: um treemap do espaço usado, a partir da MFT, em segundos. Um atalho 'WinTahoe Disk' no menu Iniciar, executado como administrador.", "磁盘分析：几秒内从 MFT 画出已用空间的矩形树图。开始菜单里有「WinTahoe Disk」快捷方式，以管理员身份运行。").get()),
        warn: Text(|| Tr("Ничего системного не меняется: файл в Program Files и ярлык в меню Пуск.", "Nothing in the system is changed: a file in Program Files and a Start menu shortcut.", "システムは何も変更されません: Program Files 内のファイルとスタート メニューのショートカットのみです。", "Nada no sistema é alterado: um arquivo em Program Files e um atalho no menu Iniciar.", "不更改系统里的任何东西：只在 Program Files 里放一个文件，并建一个开始菜单快捷方式。").get()),
        installed: || wz_dir().join("wiztree.exe").is_file() || wz_old_install(),
        install: wz_install,
        uninstall: wz_uninstall,
        settings: false,
        offered: true,
    },
    Plugin {
        name: "rust-shortcuts",
        title: Text(|| t!("Клавиши", "Shortcuts", ar: "الاختصارات", ja: "ショートカット", pt: "Atalhos", zh: "快捷键", cs: "Zkratky", es: "Atajos", de: "Kurzbefehle", fr: "Raccourcis", tr: "Kısayollar", tw: "快速鍵", ko: "단축키", uk: "Клавіші", pl: "Skróty")),
        desc: Text(|| Tr("Настройка горячих клавиш для всех установленных программ WinTahoe: глобальные и внутри окон, с проверкой конфликтов.", "Shortcut settings for every installed WinTahoe tool: global and in-window keys, with conflict checks.", "インストール済みのすべての WinTahoe ツールのショートカット設定: グローバルとウィンドウ内、競合チェック付き。", "Configuração de atalhos para todos os programas da WinTahoe instalados: globais e por janela, com detecção de conflitos.", "为所有已安装的 WinTahoe 工具调整快捷键：涵盖全局热键与窗口内快捷键，并支持冲突检测。").get()),
        warn: Text(|| Tr("Ничего системного не меняется: файл в Program Files и ярлык «WinTahoe Shortcuts» в меню Пуск.", "Nothing in the system is changed: a file in Program Files and a 'WinTahoe Shortcuts' Start menu shortcut.", "システムは何も変更されません: Program Files 内のファイルと、スタート メニューの「WinTahoe Shortcuts」ショートカットのみです。", "Nada no sistema é alterado: um arquivo em Program Files e um atalho 'WinTahoe Shortcuts' no menu Iniciar.", "不更改系统里的任何东西：只在 Program Files 里放一个文件，并建一个「WinTahoe Shortcuts」开始菜单快捷方式。").get()),
        installed: || ks_dir().join("rust-shortcuts.exe").is_file(),
        install: ks_install,
        uninstall: ks_uninstall,
        settings: false,
        offered: true,
    },
    Plugin {
        name: "wintools",
        title: Text(|| t!("Инструменты", "Tools", ar: "الأدوات", ja: "ツール", pt: "Ferramentas", zh: "工具", cs: "Nástroje", es: "Herramientas", de: "Werkzeuge", fr: "Outils", tr: "Araçlar", tw: "工具", ko: "도구", uk: "Інструменти", pl: "Narzędzia")),
        desc: Text(|| Tr("Свои Блокнот, Калькулятор, редактор реестра, Просмотр событий, Диспетчер устройств, Управление дисками, плеер и уведомления: ярлыки «WinTahoe …» в меню Пуск.", "Own Notepad, Calculator, Registry Editor, Event Viewer, Device Manager, Disk Management, media player and notifications: 'WinTahoe ...' Start menu shortcuts.", "独自のメモ帳、電卓、レジストリ エディター、イベント ビューアー、デバイス マネージャー、ディスクの管理、メディア プレーヤー、通知: スタート メニューの「WinTahoe …」ショートカットです。", "Bloco de Notas, Calculadora, Editor do Registro, Visualizador de Eventos, Gerenciador de Dispositivos, Gerenciamento de Disco, player e notificações próprios: atalhos 'WinTahoe ...' no menu Iniciar.", "自带的记事本、计算器、注册表编辑器、事件查看器、设备管理器、磁盘管理、媒体播放器和通知：开始菜单中的「WinTahoe …」快捷方式。").get()),
        warn: Text(|| Tr("Блокнот, Калькулятор, regedit, Просмотр событий, Диспетчер устройств, Управление дисками и Windows Media Player будут ЗАМЕНЕНЫ на программы WinTahoe (через реестр, системные файлы не меняются). Удаление WinTahoe Tools всё возвращает.", "Notepad, Calculator, regedit, Event Viewer, Device Manager, Disk Management and Windows Media Player will be REPLACED by the WinTahoe ones (through the registry, system files stay). Uninstalling WinTahoe Tools brings them back.", "メモ帳、電卓、regedit、イベント ビューアー、デバイス マネージャー、ディスクの管理、Windows Media Player は WinTahoe のものに置き換えられます (レジストリ経由、システム ファイルは変更しません)。WinTahoe Tools を削除すると元に戻ります。", "Bloco de Notas, Calculadora, regedit, Visualizador de Eventos, Gerenciador de Dispositivos, Gerenciamento de Disco e Windows Media Player serão SUBSTITUÍDOS pelos do WinTahoe (pelo registro, os arquivos do sistema não mudam). Desinstalar o WinTahoe Tools restaura tudo.", "记事本、计算器、regedit、事件查看器、设备管理器、磁盘管理和 Windows Media Player 将被 WinTahoe 版本替换（通过注册表，系统文件不变）。卸载 WinTahoe Tools 即可恢复。").get()),
        installed: || wt_dir().join("wintools.exe").is_file(),
        install: wt_install,
        uninstall: wt_uninstall,
        settings: false,
        offered: true,
    },
    // what WinRust had and WinTahoe leaves out
    legacy("rtaskmgr-win32", Text(|| Tr("Диспетчер задач", "Task Manager", "タスク マネージャー", "Gerenciador de Tarefas", "任务管理器").get()), tm_installed, tm_uninstall),
    legacy("rust-explorer-app", Text(|| Tr("Файловый менеджер", "File manager", "ファイル マネージャー", "Gerenciador de arquivos", "文件管理器").get()), || files_dir().join(FILES_EXE).is_file(), files_uninstall),
    legacy("debloat", Text(|| Tr("Отключить лишнее", "Turn off the junk", "不要な機能をオフ", "Desativar o lixo", "关闭多余功能").get()), || db_dir().join("debloat.exe").is_file(), db_uninstall),
    legacy("purge", Text(|| Tr("Удалить приложения", "Remove apps", "アプリを削除", "Remover apps", "移除应用").get()), || pu_dir().join("purge.exe").is_file(), pu_uninstall),
];

static BUSY: AtomicBool = AtomicBool::new(false);
static JOB: AtomicUsize = AtomicUsize::new(usize::MAX); // what BUSY is working on: plugin index, or PLUGINS.len() = rollback
static INSTALLED: [AtomicBool; PLUGINS.len()] = [const { AtomicBool::new(false) }; PLUGINS.len()];
/// Installed components whose files differ from the copies this installer carries: the Update page offers only these (#1411).
static STALE: [AtomicBool; PLUGINS.len()] = [const { AtomicBool::new(false) }; PLUGINS.len()];
fn refresh() {
    let mut check = update::StaleCheck::new();
    for ((p, f), stale) in PLUGINS.iter().zip(&INSTALLED).zip(&STALE) {
        let on = (p.installed)();
        f.store(on, Relaxed);
        stale.store(on && p.offered && check.is_stale(p.name), Relaxed);
    }
}
// Initialized when the window opens. Refreshing installed state preserves the user's checkbox choices.
static SELECTED: [AtomicBool; PLUGINS.len()] = [const { AtomicBool::new(false) }; PLUGINS.len()];
static MSG: Mutex<(String, bool)> = Mutex::new((String::new(), true));
thread_local! { static SETTINGS: Cell<Option<usize>> = const { Cell::new(None) }; } // plugin whose settings panel is open
thread_local! { static HOVER: Cell<Option<usize>> = const { Cell::new(None) }; }

fn main() {
    winrust_common::launch::trust_env();
    let args: Vec<String> = winrust_common::launch::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "--update") {
        return update_ui::run();
    }
    if !args.is_empty() {
        std::process::exit(cli(&args));
    }
    refresh();
    reset_selection();
    unsafe {
        let (mut token, mut input): (usize, GdiplusStartupInput) = (0, zeroed());
        input.GdiplusVersion = 1;
        GdiplusStartup(&mut token, &input, null_mut());
        let hi = GetModuleHandleW(null());
        let cls = wide("WinRust");
        let wc = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: hi, hCursor: LoadCursorW(null_mut(), IDC_ARROW), lpszClassName: cls.as_ptr(), ..zeroed() };
        RegisterClassW(&wc);
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        let [x, y, w, h] = ui::middle();
        PAGE.set(ui::HELLO);
        #[cfg(debug_assertions)]
        ui::preview();
        let title = wide(i18n::install::PRODUCT);
        let hwnd = CreateWindowExW(0, cls.as_ptr(), title.as_ptr(), style, x, y, w, h, null_mut(), null_mut(), hi, null());
        winrust_common::icons::apply(hwnd, 1);
        ui::dress(hwnd);
        ui::begin(hwnd);
        ShowWindow(hwnd, SW_SHOW);
        let mut m: MSG = zeroed();
        while winrust_common::msg::next(&mut m) {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
}
