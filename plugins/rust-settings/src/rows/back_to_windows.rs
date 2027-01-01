//! "Restore the default Windows theme": takes the whole look away and gives Windows its own taskbar, Explorer and search back.
//! The work is the installer's (`rollback`), the same as "Remove" in its window; this program is removed with the rest.
use super::*;
use super::elevated::{ElevatedErr, run_elevated_hidden};
use winrust_common::install::{PRODUCT, installed_components, self_exe};

/// The settings of the user stay: the next install looks as this one did.
const ARGS: &str = "rollback --yes";

fn title() -> &'static str {
    t!("Вернуть стандартную тему Windows", "Restore the default Windows theme", fr: "Restaurer le thème Windows par défaut", de: "Standarddesign von Windows wiederherstellen", es: "Restaurar el tema predeterminado de Windows", pt: "Restaurar o tema padrão do Windows", ja: "Windows の既定のテーマに戻す", zh: "恢复 Windows 默认主题", tw: "還原 Windows 預設佈景主題", ko: "Windows 기본 테마로 되돌리기", tr: "Varsayılan Windows temasını geri yükle", uk: "Повернути стандартну тему Windows", pl: "Przywróć domyślny motyw Windows", ar: "استعادة سمة Windows الافتراضية", cs: "Obnovit výchozí motiv Windows")
}

pub(crate) fn row() -> Row {
    hinted(
        Row::Item(format!("{}…", title()), String::new(), Cmd::BackToWindows),
        t!("Панель задач, Проводник и поиск снова станут от Windows", "Windows' own taskbar, Explorer and search come back", fr: "Remet la barre des tâches, l’Explorateur et la recherche de Windows", de: "Taskleiste, Explorer und Suche von Windows kommen zurück", es: "Vuelven la barra de tareas, el Explorador y la búsqueda de Windows", pt: "A barra de tarefas, o Explorador e a pesquisa do Windows voltam", ja: "Windows のタスクバー、エクスプローラー、検索に戻します", zh: "恢复 Windows 自带的任务栏、资源管理器和搜索", tw: "還原 Windows 內建的工作列、檔案總管和搜尋", ko: "Windows의 작업 표시줄, 탐색기, 검색으로 돌아갑니다", tr: "Windows görev çubuğu, Gezgin ve arama geri gelir", uk: "Повернуться панель завдань, Провідник і пошук Windows", pl: "Wracają pasek zadań, Eksplorator i wyszukiwanie Windows", ar: "يعود شريط المهام والمستكشف والبحث الخاصة بـ Windows", cs: "Vrátí se původní hlavní panel, Průzkumník a hledání Windows"),
    )
}

fn question() -> String {
    tf!("{0} будет удалён: меню сверху, док, файловый менеджер, поиск и эти параметры. Вернутся панель задач, Проводник и поиск Windows. Экран может мигнуть.\n\nВаши настройки сохранятся. Чтобы вернуть {0}, запустите его установщик ещё раз.\n\nПродолжить?",
        "{0} will be removed: the menu bar, the dock, the file manager, the search and this settings app. Windows' own taskbar, Explorer and search come back. The screen may flicker.\n\nYour settings are kept. To get {0} back, run its installer again.\n\nContinue?",
        fr: "{0} va être retiré : la barre de menus, le dock, le gestionnaire de fichiers, la recherche et ces paramètres. La barre des tâches, l’Explorateur et la recherche de Windows reviennent. L’écran peut clignoter.\n\nVos réglages sont conservés. Pour remettre {0}, relancez son installeur.\n\nContinuer ?",
        de: "{0} wird entfernt: Menüleiste, Dock, Dateimanager, Suche und diese Einstellungen. Taskleiste, Explorer und Suche von Windows kommen zurück. Der Bildschirm kann flackern.\n\nIhre Einstellungen bleiben erhalten. Um {0} zurückzuholen, starten Sie das Installationsprogramm erneut.\n\nFortfahren?",
        es: "Se quitará {0}: la barra de menús, el dock, el gestor de archivos, la búsqueda y esta configuración. Vuelven la barra de tareas, el Explorador y la búsqueda de Windows. La pantalla puede parpadear.\n\nSus ajustes se conservan. Para recuperar {0}, ejecute de nuevo su instalador.\n\n¿Continuar?", ja: "{0} を削除します: メニュー バー、Dock、ファイル マネージャー、検索、この設定アプリです。Windows 標準のタスク バー、エクスプローラー、検索が戻ります。画面がちらつくことがあります。\n\n設定は残ります。{0} に戻すには、インストーラーをもう一度起動してください。\n\n続行しますか?", pt: "{0} será removido: a barra de menus, o Dock, o gerenciador de arquivos, a pesquisa e este aplicativo de configurações. A barra de tarefas, o Explorador e a pesquisa do Windows voltam. A tela pode piscar.\n\nSuas configurações são mantidas. Para ter o {0} de volta, execute o instalador novamente.\n\nContinuar?", zh: "将移除 {0}：菜单栏、程序坞、文件管理器、搜索和此设置应用。Windows 自带的任务栏、资源管理器和搜索将恢复。屏幕可能会闪烁。\n\n您的设置会保留。若要恢复 {0}，请重新运行安装程序。\n\n是否继续？", cs: "{0} bude odebrán: řádek nabídek, Dock, správce souborů, vyhledávání i toto nastavení. Vrátí se hlavní panel, Průzkumník a vyhledávání Windows. Obrazovka může bliknout.\n\nVaše nastavení zůstane zachováno. Chcete-li {0} zpět, spusťte znovu instalátor.\n\nPokračovat?", tr: "{0} kaldırılacak: menü çubuğu, Dock, dosya yöneticisi, arama ve bu ayarlar uygulaması. Windows'un kendi görev çubuğu, Gezgini ve araması geri gelir. Ekran titreyebilir.\n\nAyarlarınız korunur. {0} uygulamasını geri almak için yükleyiciyi yeniden çalıştırın.\n\nDevam edilsin mi?", tw: "將移除 {0}：選單列、Dock、檔案管理員、搜尋和此設定程式。Windows 自己的工作列、檔案總管和搜尋會恢復。畫面可能會閃爍。\n\n您的設定會保留。若要恢復 {0}，請再次執行安裝程式。\n\n要繼續嗎？", ko: "{0}이(가) 제거됩니다: 메뉴 막대, Dock, 파일 관리자, 검색, 이 설정 앱입니다. Windows의 작업 표시줄, 탐색기, 검색이 돌아옵니다. 화면이 깜박일 수 있습니다.\n\n설정은 유지됩니다. {0}을(를) 다시 쓰려면 설치 프로그램을 다시 실행하세요.\n\n계속할까요?", uk: "{0} буде вилучено: рядок меню, Dock, файловий менеджер, пошук і ці параметри. Повернуться панель завдань, Провідник і пошук Windows. Екран може блимнути.\n\nВаші налаштування збережуться. Щоб повернути {0}, знову запустіть інсталятор.\n\nПродовжити?", ar: "ستتم إزالة {0}: شريط القوائم وDock ومدير الملفات والبحث وتطبيق الإعدادات هذا. ويعود شريط مهام Windows والمستكشف والبحث. قد تومض الشاشة.\n\nتبقى إعداداتك محفوظة. لاستعادة {0}، شغّل المثبّت مرة أخرى.\n\nهل تريد المتابعة؟", pl: "{0} zostanie usunięty: pasek menu, Dock, menedżer plików, wyszukiwanie i ta aplikacja ustawień. Wrócą pasek zadań, Eksplorator i wyszukiwanie Windows. Ekran może migotać.\n\nTwoje ustawienia zostaną zachowane. Aby przywrócić {0}, uruchom ponownie instalator.\n\nKontynuować?",
        PRODUCT)
}

/// Programs of WinRust that WinTahoe does not ship: they are removed with it, so the question says so.
fn others_note(ids: impl IntoIterator<Item = &'static str>) -> &'static str {
    if ids.into_iter().all(|id| matches!(id, "rust-search" | "topbar" | "rust-explorer" | "rust-settings" | "monitor")) {
        return "";
    }
    t!("\n\nДругие программы WinRust (диспетчер задач, Блокнот…) тоже будут удалены, а отключённые ими службы Windows включатся снова.",
        "\n\nThe other WinRust programs still here (task manager, Notepad…) go too, and the Windows services they had turned off come back on.",
        fr: "\n\nLes autres programmes WinRust encore installés (Gestionnaire des tâches, Bloc-notes…) partent aussi, et les services Windows qu’ils avaient coupés sont réactivés.",
        de: "\n\nAuch die übrigen WinRust-Programme (Task-Manager, Notepad…) werden entfernt, und die von ihnen abgeschalteten Windows-Dienste laufen wieder.",
        es: "\n\nTambién se quitan los demás programas de WinRust (Administrador de tareas, Bloc de notas…) y vuelven los servicios de Windows que habían desactivado.",
        tw: "\n\n其他仍安裝的 WinRust 程式（工作管理員、記事本…）也會一併移除，它們停用的 Windows 服務會重新啟用。", ja: "\n\n残っているほかの WinRust プログラム (タスク マネージャー、メモ帳など) も削除され、それらが止めていた Windows サービスは元に戻ります。", pt: "\n\nOs outros programas da WinRust ainda instalados (gerenciador de tarefas, Bloco de Notas…) também saem, e os serviços do Windows que eles desativaram voltam.", zh: "\n\n仍在此处的其他 WinRust 程序（任务管理器、记事本等）也会移除，它们关闭的 Windows 服务将重新开启。", cs: "\n\nOdeberou se i ostatní programy WinRust, které tu zůstaly (správce úloh, Poznámkový blok…), a služby Windows, které vypnuly, se znovu zapnou.", tr: "\n\nHâlâ yüklü olan diğer WinRust programları da (görev yöneticisi, Not Defteri…) kaldırılır ve kapattıkları Windows hizmetleri yeniden açılır.", ko: "\n\n남아 있는 다른 WinRust 프로그램(작업 관리자, 메모장 등)도 제거되고, 그 프로그램들이 끈 Windows 서비스가 다시 켜집니다.", uk: "\n\nІнші програми WinRust, що лишилися (диспетчер завдань, Блокнот…), теж буде вилучено, а вимкнені ними служби Windows знову запрацюють.", ar: "\n\nستُزال أيضًا برامج WinRust الأخرى الباقية (إدارة المهام، المفكرة…)، وتعود خدمات Windows التي أوقفتها.", pl: "\n\nPozostałe programy WinRust (menedżer zadań, Notatnik…) też zostaną usunięte, a wyłączone przez nie usługi Windows znów zaczną działać.")
}

fn ask(hwnd: HWND, text: &str, buttons: u32) -> i32 {
    unsafe { winrust_common::alert::message_box(hwnd, wide(text).as_ptr(), wide(title()).as_ptr(), buttons | MB_SETFOREGROUND) }
}

pub(crate) fn run(hwnd: HWND) {
    let text = question() + others_note(installed_components().into_iter().map(|(id, _)| id));
    if ask(hwnd, &text, MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2) != IDYES {
        return;
    }
    std::thread::spawn(|| {
        // while it succeeds this program is closed on the way: only a failure gets here
        let text = match run_elevated_hidden(&self_exe(), ARGS) {
            Ok(0) | Err(ElevatedErr::Canceled) => return,
            Err(ElevatedErr::Missing) => tf!("Не найден {}: запустите установщик и нажмите «Удалить».", "{} was not found: run the installer and press \"Remove\" there.", fr: "{} est introuvable : lancez l’installeur, puis cliquez sur « Désinstaller ».", de: "{} wurde nicht gefunden: Starten Sie das Installationsprogramm und klicken Sie dort auf „Entfernen“.", es: "No se encontró {}: ejecute el instalador y pulse «Quitar».", ja: "{} が見つかりません。インストーラーを起動して「アンインストール」を押してください。", pt: "{} não foi encontrado: abra o instalador e pressione \"Desinstalar\".", zh: "未找到 {}：请运行安装程序，然后点击“卸载”。", cs: "{} nebyl nalezen: spusťte instalátor a stiskněte „Odinstalovat“.", tr: "{} bulunamadı: yükleyiciyi çalıştırıp \"Kaldır\"a basın.", tw: "找不到 {}：請執行安裝程式，然後按「解除安裝」。", ko: "{}을(를) 찾을 수 없습니다. 설치 프로그램을 실행하고 ‘제거’를 누르세요.", uk: "{} не знайдено: запустіть інсталятор і натисніть «Видалити».", ar: "لم يُعثر على {}: شغّل المثبّت واضغط «إزالة».", pl: "Nie znaleziono {}: uruchom instalator i naciśnij „Odinstaluj”.", self_exe().display()),
            Ok(_) | Err(_) => t!("Удалено не всё. Подробности: %ProgramData%\\plugin-launcher\\install.log", "Not everything could be removed. Details: %ProgramData%\\plugin-launcher\\install.log", fr: "Tout n’a pas pu être retiré. Détails : %ProgramData%\\plugin-launcher\\install.log", de: "Nicht alles konnte entfernt werden. Details: %ProgramData%\\plugin-launcher\\install.log", es: "No se pudo quitar todo. Detalles: %ProgramData%\\plugin-launcher\\install.log", ja: "一部を削除できませんでした。詳細: %ProgramData%\\plugin-launcher\\install.log", pt: "Nem tudo pôde ser removido. Detalhes: %ProgramData%\\plugin-launcher\\install.log", zh: "部分内容未能移除。详情：%ProgramData%\\plugin-launcher\\install.log", cs: "Nepodařilo se odebrat vše. Podrobnosti: %ProgramData%\\plugin-launcher\\install.log", tr: "Her şey kaldırılamadı. Ayrıntılar: %ProgramData%\\plugin-launcher\\install.log", tw: "部分內容無法移除。詳細資料：%ProgramData%\\plugin-launcher\\install.log", ko: "일부 항목을 제거하지 못했습니다. 자세한 내용: %ProgramData%\\plugin-launcher\\install.log", uk: "Не все вдалося вилучити. Докладно: %ProgramData%\\plugin-launcher\\install.log", ar: "تعذرت إزالة كل شيء. التفاصيل: %ProgramData%\\plugin-launcher\\install.log", pl: "Nie wszystko udało się usunąć. Szczegóły: %ProgramData%\\plugin-launcher\\install.log").to_string(),
        };
        ask(std::ptr::null_mut(), &text, MB_OK | MB_ICONWARNING);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_row_asks_first_and_keeps_the_settings() {
        assert!(matches!(row(), Row::Hint(inner, _) if matches!(inner.as_ref(), Row::Item(_, _, Cmd::BackToWindows))));
        assert!(question().contains(PRODUCT));
        assert!(!ARGS.contains("--settings"));
    }

    #[test]
    fn programs_of_winrust_that_go_too_are_mentioned() {
        assert_eq!(others_note(["topbar", "rust-settings", "monitor"]), "");
        assert!(others_note(["topbar", "wintools"]).contains("WinRust"));
    }
}
