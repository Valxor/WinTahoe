//! The menus of the menu bar. Windows has no menu bar shared by all apps to read, so an app's menus here are the ones
//! every Mac app begins with, and each row presses the shortcut that Windows apps agree on.
use super::*;
use super::wnd::{Later, after_focus};

/// The titles after the app's name.
pub(super) fn titles() -> [&'static str; 5] {
    [
        t!("Файл", "File", fr: "Fichier", de: "Ablage", es: "Archivo", pt: "Arquivo", ja: "ファイル", zh: "文件", pl: "Plik", uk: "Файл", cs: "Soubor", tr: "Dosya", tw: "檔案", ko: "파일", ar: "ملف"),
        t!("Правка", "Edit", fr: "Édition", de: "Bearbeiten", es: "Edición", pt: "Editar", ja: "編集", zh: "编辑", pl: "Edycja", uk: "Правка", cs: "Úpravy", tr: "Düzen", tw: "編輯", ko: "편집", ar: "تحرير"),
        t!("Вид", "View", fr: "Présentation", de: "Darstellung", es: "Visualización", pt: "Visualizar", ja: "表示", zh: "显示", pl: "Widok", uk: "Перегляд", cs: "Zobrazení", tr: "Görünüm", tw: "檢視", ko: "보기", ar: "عرض"),
        t!("Окно", "Window", fr: "Fenêtre", de: "Fenster", es: "Ventana", pt: "Janela", ja: "ウインドウ", zh: "窗口", pl: "Okno", uk: "Вікно", tr: "Pencere", tw: "視窗", ar: "نافذة", cs: "Okno", ko: "창"),
        t!("Справка", "Help", fr: "Aide", de: "Hilfe", es: "Ayuda", pt: "Ajuda", ja: "ヘルプ", zh: "帮助", pl: "Pomoc", uk: "Довідка", cs: "Nápověda", tr: "Yardım", tw: "說明", ko: "도움말", ar: "مساعدة"),
    ]
}

#[derive(Clone, Copy)]
enum Do {
    Keys(&'static [u16]),
    Arrow(u16),
    Open(&'static str),
    Settings,
    Winder, // its page in the settings program
    About,
    Update,
    Power(u8),
    Plan(winrust_common::power::Action), // the panel for a planned shut down or restart
    Hide,
    HideOthers,
    Zoom,
    Quit,
    Tile,
    Raise(isize),
    Spotlight,
    HideBar,
    HideDock,
    BarSettings,
}

const CTRL: u16 = VK_CONTROL;

fn row(label: &str, keys: &'static str, what: Do) -> (fly::MItem, Do) {
    (fly::MItem::new(label).hint(keys), what)
}

fn sep((it, what): (fly::MItem, Do)) -> (fly::MItem, Do) {
    (it.sep(), what)
}

fn logo() -> Vec<(fly::MItem, Do)> {
    let mut v = vec![
        row(t!("Об этом ПК", "About This PC", fr: "À propos de ce PC", de: "Über diesen PC", es: "Acerca de este PC", ja: "この PC について", pt: "Sobre este PC", zh: "关于本机", cs: "O tomto počítači", tr: "Bu Bilgisayar Hakkında", tw: "關於此電腦", ko: "이 PC 정보", uk: "Про цей ПК", ar: "حول هذا الكمبيوتر", pl: "Ten komputer – informacje"), "", Do::Open("ms-settings:about")),
        row(about::title(), "", Do::About),
        sep(row(t!("Системные настройки…", "System Settings…", fr: "Réglages Système…", de: "Systemeinstellungen …", es: "Ajustes del Sistema…", ja: "システム設定…", pt: "Ajustes do Sistema…", zh: "系统设置…", cs: "Nastavení systému…", tr: "Sistem Ayarları…", tw: "系統設定…", ko: "시스템 설정…", uk: "Системні параметри…", ar: "إعدادات النظام…", pl: "Ustawienia systemowe…"), "", Do::Settings)),
        row("Microsoft Store…", "", Do::Open("ms-windows-store:")),
        sep(row(t!("Завершить принудительно…", "Force Quit…", fr: "Forcer à quitter…", de: "Sofort beenden …", es: "Forzar salida…", ja: "強制終了…", pt: "Forçar encerramento…", zh: "强制退出…", cs: "Vynutit ukončení…", tr: "Çıkmaya Zorla…", tw: "強制結束…", ko: "강제 종료…", uk: "Завершити примусово…", ar: "فرض الإنهاء…", pl: "Wymuś zakończenie…"), "Ctrl+Shift+Esc", Do::Open("taskmgr.exe"))),
        sep(row(t!("Сон", "Sleep", fr: "Suspendre l’activité", de: "Ruhezustand", es: "Reposo", ja: "スリープ", pt: "Suspender", zh: "睡眠", cs: "Uspat", tr: "Uyku", tw: "睡眠", ko: "절전", uk: "Сон", ar: "السكون", pl: "Uśpij"), "", Do::Power(1))),
        row(t!("Перезагрузить…", "Restart…", fr: "Redémarrer…", de: "Neustart …", es: "Reiniciar…", ja: "再起動…", pt: "Reiniciar…", zh: "重新启动…", cs: "Restartovat…", tr: "Yeniden Başlat…", tw: "重新啟動…", ko: "다시 시작…", uk: "Перезапустити…", ar: "إعادة التشغيل…", pl: "Uruchom ponownie…"), "", Do::Power(2)),
        row(t!("Выключить…", "Shut Down…", fr: "Éteindre…", de: "Ausschalten …", es: "Apagar equipo…", ja: "システム終了…", pt: "Desligar…", zh: "关机…", cs: "Vypnout…", tr: "Kapat…", tw: "關機…", ko: "종료…", uk: "Вимкнути…", ar: "إيقاف التشغيل…", pl: "Wyłącz…"), "", Do::Power(3)),
        sep(row(t!("Заблокировать экран", "Lock Screen", fr: "Verrouiller l’écran", de: "Bildschirm sperren", es: "Bloquear pantalla", ja: "画面をロック", pt: "Bloquear tela", zh: "锁定屏幕", cs: "Zamknout obrazovku", tr: "Ekranı Kilitle", tw: "鎖定螢幕", ko: "화면 잠금", uk: "Заблокувати екран", ar: "قفل الشاشة", pl: "Zablokuj ekran"), "Win+L", Do::Power(0))),
        row(&tf!("Выйти: {}…", "Log Out {}…", fr: "Fermer la session de {}…", de: "{} abmelden …", es: "Cerrar sesión de {}…", ja: "{} をログアウト…", pt: "Encerrar a sessão de {}…", zh: "注销 {}…", cs: "Odhlásit {}…", tr: "{} Oturumunu Kapat…", tw: "登出 {}…", ko: "{} 로그아웃…", uk: "Вийти з {}…", ar: "تسجيل خروج {}…", pl: "Wyloguj {}…", mac::user_name()), "", Do::Power(5)),
    ];
    let last = v.iter().position(|r| matches!(r.1, Do::Power(3))).map_or(v.len(), |i| i + 1);
    use winrust_common::power::Action;
    for action in [Action::Restart, Action::ShutDown] {
        if let Some(label) = planned::row(action) { v.insert(last, row(&label, "", Do::Plan(action))); }
    }
    if i18n::online::available() {
        let label = match own_update::newer() {
            Some(new) => tf!("Обновить до WinTahoe {new}…", "Update to WinTahoe {new}…", fr: "Passer à WinTahoe {new}…", de: "Auf WinTahoe {new} aktualisieren …", es: "Actualizar a WinTahoe {new}…", ja: "WinTahoe {new} にアップデート…", pt: "Atualizar para o WinTahoe {new}…", zh: "更新到 WinTahoe {new}…", cs: "Aktualizovat na WinTahoe {new}…", tr: "WinTahoe {new} Sürümüne Güncelle…", tw: "更新至 WinTahoe {new}…", ko: "WinTahoe {new}(으)로 업데이트…", uk: "Оновити до WinTahoe {new}…", ar: "التحديث إلى WinTahoe {new}…", pl: "Uaktualnij do WinTahoe {new}…"),
            None => t!("Обновление WinTahoe…", "WinTahoe Update…", fr: "Mise à jour de WinTahoe…", de: "WinTahoe-Update …", es: "Actualización de WinTahoe…", ja: "WinTahoe のアップデート…", pt: "Atualização do WinTahoe…", zh: "WinTahoe 更新…", cs: "Aktualizace WinTahoe…", tr: "WinTahoe Güncellemesi…", tw: "WinTahoe 更新…", ko: "WinTahoe 업데이트…", uk: "Оновлення WinTahoe…", ar: "تحديث WinTahoe…", pl: "Aktualizacja WinTahoe…").into(),
        };
        v.insert(2, row(&label, "", Do::Update));
    }
    v
}

fn app(name: &str) -> Vec<(fly::MItem, Do)> {
    let (keys, settings) = if name == mac::FINDER { ("", Do::Winder) } else { ("Ctrl+,", Do::Keys(&[CTRL, VK_OEM_COMMA])) };
    vec![
        row(t!("Настройки…", "Settings…", fr: "Réglages…", de: "Einstellungen …", es: "Ajustes…", ja: "設定…", pt: "Ajustes…", zh: "设置…", cs: "Nastavení…", tr: "Ayarlar…", tw: "設定…", ko: "설정…", uk: "Параметри…", ar: "الإعدادات…", pl: "Ustawienia…"), keys, settings),
        sep(row(&tf!("Скрыть {}", "Hide {}", fr: "Masquer {}", de: "{} ausblenden", es: "Ocultar {}", ja: "{} を隠す", pt: "Ocultar {}", zh: "隐藏 {}", cs: "Skrýt {}", tr: "{} Uygulamasını Gizle", tw: "隱藏 {}", ko: "{} 숨기기", uk: "Сховати {}", ar: "إخفاء {}", pl: "Ukryj {}", name), "", Do::Hide)),
        row(t!("Скрыть остальные", "Hide Others", fr: "Masquer les autres", de: "Andere ausblenden", es: "Ocultar otros", ja: "ほかを隠す", pt: "Ocultar outros", zh: "隐藏其他", cs: "Skrýt ostatní", tr: "Diğerlerini Gizle", tw: "隱藏其他", ko: "기타 숨기기", uk: "Сховати інші", ar: "إخفاء الأخرى", pl: "Ukryj inne"), "Win+Home", Do::HideOthers),
        sep((fly::MItem::new(tf!("Завершить {}", "Quit {}", fr: "Quitter {}", de: "{} beenden", es: "Salir de {}", ja: "{} を終了", pt: "Encerrar {}", zh: "退出 {}", cs: "Ukončit {}", tr: "{} Uygulamasından Çık", tw: "結束 {}", ko: "{} 종료", uk: "Завершити {}", ar: "إنهاء {}", pl: "Zakończ {}", name)), Do::Quit)),
    ]
}

fn menu(i: usize) -> Vec<(fly::MItem, Do)> {
    match i {
        0 => vec![
            row(t!("Новое окно", "New Window", fr: "Nouvelle fenêtre", de: "Neues Fenster", es: "Nueva ventana", ja: "新規ウィンドウ", pt: "Nova janela", zh: "新建窗口", cs: "Nové okno", tr: "Yeni Pencere", tw: "新增視窗", ko: "새 창", uk: "Нове вікно", ar: "نافذة جديدة", pl: "Nowe okno"), "Ctrl+N", Do::Keys(&[CTRL, b'N' as u16])),
            row(t!("Новая вкладка", "New Tab", fr: "Nouvel onglet", de: "Neuer Tab", es: "Nueva pestaña", ja: "新規タブ", pt: "Nova aba", zh: "新建标签页", cs: "Nový panel", tr: "Yeni Sekme", tw: "新增分頁", ko: "새 탭", uk: "Нова вкладка", ar: "علامة تبويب جديدة", pl: "Nowa karta"), "Ctrl+T", Do::Keys(&[CTRL, b'T' as u16])),
            row(t!("Открыть…", "Open…", fr: "Ouvrir…", de: "Öffnen …", es: "Abrir…", ja: "開く…", pt: "Abrir…", zh: "打开…", tr: "Aç…", tw: "開啟…", uk: "Відкрити…", ar: "فتح…", pl: "Otwórz…", cs: "Otevřít…", ko: "열기…"), "Ctrl+O", Do::Keys(&[CTRL, b'O' as u16])),
            sep(row(t!("Закрыть окно", "Close Window", fr: "Fermer la fenêtre", de: "Fenster schließen", es: "Cerrar ventana", ja: "ウィンドウを閉じる", pt: "Fechar janela", zh: "关闭窗口", cs: "Zavřít okno", tr: "Pencereyi Kapat", tw: "關閉視窗", ko: "창 닫기", uk: "Закрити вікно", ar: "إغلاق النافذة", pl: "Zamknij okno"), "Alt+F4", Do::Keys(&[VK_MENU, VK_F4]))),
            row(t!("Сохранить", "Save", fr: "Enregistrer", de: "Sichern", es: "Guardar", zh: "保存", tr: "Kaydet", tw: "儲存", uk: "Збер.", ar: "حفظ", pl: "Zapisz", ja: "保存", pt: "Salvar", cs: "Uložit", ko: "저장"), "Ctrl+S", Do::Keys(&[CTRL, b'S' as u16])),
            sep(row(t!("Напечатать…", "Print…", fr: "Imprimer…", de: "Drucken …", es: "Imprimir…", ja: "印刷…", pt: "Imprimir…", zh: "打印…", cs: "Tisk…", tr: "Yazdır…", tw: "列印…", ko: "인쇄…", uk: "Друк…", ar: "طباعة…", pl: "Drukuj…"), "Ctrl+P", Do::Keys(&[CTRL, b'P' as u16]))),
        ],
        1 => vec![
            row(t!("Отменить", "Undo", fr: "Annuler", de: "Widerrufen", es: "Deshacer", ja: "元に戻す", pt: "Desfazer", zh: "撤销", cs: "Zpět", tr: "Geri al", tw: "復原", ko: "실행 취소", uk: "Скасувати", ar: "تراجع", pl: "Cofnij"), "Ctrl+Z", Do::Keys(&[CTRL, b'Z' as u16])),
            row(t!("Повторить", "Redo", fr: "Rétablir", de: "Wiederholen", es: "Rehacer", ja: "やり直す", pt: "Refazer", zh: "重做", cs: "Znovu", tr: "Yinele", tw: "重做", ko: "다시 실행", uk: "Повторити", ar: "إعادة", pl: "Ponów"), "Ctrl+Y", Do::Keys(&[CTRL, b'Y' as u16])),
            sep(row(t!("Вырезать", "Cut", fr: "Couper", de: "Ausschneiden", es: "Cortar", ja: "切り取り", pt: "Recortar", zh: "剪切", cs: "Vyjmout", tr: "Kes", tw: "剪下", ko: "잘라내기", uk: "Вирізати", ar: "قص", pl: "Wytnij"), "Ctrl+X", Do::Keys(&[CTRL, b'X' as u16]))),
            row(t!("Скопировать", "Copy", fr: "Copier", de: "Kopieren", es: "Copiar", ja: "コピー", pt: "Copiar", zh: "复制", cs: "Kopírovat", tr: "Kopyala", tw: "複製", ko: "복사", ar: "نسخ", pl: "Kopiuj", uk: "Копіювати"), "Ctrl+C", Do::Keys(&[CTRL, b'C' as u16])),
            row(t!("Вставить", "Paste", fr: "Coller", de: "Einsetzen", es: "Pegar", ja: "貼り付け", pt: "Colar", zh: "粘贴", cs: "Vložit", tr: "Yapıştır", tw: "貼上", ko: "붙여넣기", uk: "Вставити", ar: "لصق", pl: "Wklej"), "Ctrl+V", Do::Keys(&[CTRL, b'V' as u16])),
            row(t!("Выбрать все", "Select All", fr: "Tout sélectionner", de: "Alles auswählen", es: "Seleccionar todo", ja: "すべて選択", pt: "Selecionar tudo", zh: "全选", cs: "Vybrat vše", tr: "Tümünü Seç", tw: "全選", ko: "모두 선택", uk: "Вибрати все", ar: "تحديد الكل", pl: "Zaznacz wszystko"), "Ctrl+A", Do::Keys(&[CTRL, b'A' as u16])),
            sep(row(t!("Найти…", "Find…", fr: "Rechercher…", de: "Suchen …", es: "Buscar…", ja: "検索…", pt: "Localizar…", zh: "查找…", cs: "Najít…", tr: "Bul…", tw: "尋找…", ko: "찾기…", uk: "Знайти…", ar: "بحث…", pl: "Znajdź…"), "Ctrl+F", Do::Keys(&[CTRL, b'F' as u16]))),
        ],
        2 => vec![
            row(t!("Увеличить", "Zoom In", fr: "Agrandir", de: "Vergrößern", es: "Ampliar", ja: "拡大", pt: "Ampliar", zh: "放大", cs: "Zvětšit", tr: "Yakınlaştır", tw: "放大", ko: "확대", uk: "Збільшити", ar: "تكبير", pl: "Powiększ"), "Ctrl++", Do::Keys(&[CTRL, VK_ADD])),
            row(t!("Уменьшить", "Zoom Out", fr: "Réduire", de: "Verkleinern", es: "Reducir", ja: "縮小", pt: "Reduzir", zh: "缩小", cs: "Zmenšit", tr: "Uzaklaştır", tw: "縮小", ko: "축소", uk: "Зменшити", ar: "تصغير", pl: "Pomniejsz"), "Ctrl+-", Do::Keys(&[CTRL, VK_SUBTRACT])),
            row(t!("Фактический размер", "Actual Size", fr: "Taille réelle", de: "Originalgröße", es: "Tamaño real", ja: "実際のサイズ", pt: "Tamanho real", zh: "实际大小", cs: "Skutečná velikost", tr: "Gerçek Boyut", tw: "實際大小", ko: "실제 크기", uk: "Фактичний розмір", ar: "الحجم الفعلي", pl: "Rzeczywisty rozmiar"), "Ctrl+0", Do::Keys(&[CTRL, b'0' as u16])),
            sep(row(t!("Обновить", "Reload", fr: "Actualiser", de: "Neu laden", es: "Recargar", ja: "再読み込み", pt: "Recarregar", zh: "重新载入", cs: "Znovu načíst", tr: "Yeniden Yükle", tw: "重新載入", ko: "새로 고침", uk: "Перезавантажити", ar: "إعادة التحميل", pl: "Odśwież"), "F5", Do::Keys(&[VK_F5]))),
            sep(row(t!("Во весь экран", "Enter Full Screen", fr: "Activer le mode plein écran", de: "Vollbildmodus", es: "Usar pantalla completa", ja: "フルスクリーンにする", pt: "Entrar em tela cheia", zh: "进入全屏", cs: "Zobrazit na celou obrazovku", tr: "Tam Ekrana Geç", tw: "進入全螢幕", ko: "전체 화면 시작", uk: "На весь екран", ar: "الدخول إلى ملء الشاشة", pl: "Pełny ekran"), "F11", Do::Keys(&[VK_F11]))),
        ],
        3 => windows(),
        _ => vec![
            row(t!("Поиск", "Search", fr: "Rechercher", de: "Suchen", es: "Buscar", ja: "検索", pt: "Pesquisar", zh: "搜索", cs: "Hledat", tr: "Ara", tw: "搜尋", ko: "검색", uk: "Пошук", ar: "البحث", pl: "Szukaj"), "Alt+Space", Do::Spotlight),
            sep(row(t!("Справка приложения", "App Help", fr: "Aide de l’app", de: "App-Hilfe", es: "Ayuda de la app", ja: "アプリのヘルプ", pt: "Ajuda do aplicativo", zh: "应用帮助", cs: "Nápověda aplikace", tr: "Uygulama Yardımı", tw: "應用程式說明", ko: "앱 도움말", uk: "Довідка програми", ar: "مساعدة التطبيق", pl: "Pomoc aplikacji"), "F1", Do::Keys(&[VK_F1]))),
        ],
    }
}

/// Window: what can be done with the one in front, then the app's windows.
fn windows() -> Vec<(fly::MItem, Do)> {
    let front = FRONT.with_borrow(|f| f.window);
    let mut v = vec![
        row(t!("Убрать в Dock", "Minimize", fr: "Placer dans le Dock", de: "Im Dock ablegen", es: "Minimizar", ja: "最小化", pt: "Minimizar", zh: "最小化", tr: "Küçült", tw: "最小化", ko: "최소화", uk: "Згорнути", ar: "تصغير", pl: "Minimalizuj", cs: "Minimalizovat"), "", Do::Hide),
        row(t!("Изменить масштаб", "Zoom", fr: "Réduire/agrandir", de: "Zoomen", es: "Zoom", ja: "拡大/縮小", pt: "Zoom", zh: "缩放", cs: "Zvětšit/zmenšit okno", tr: "Yakınlaştır", tw: "縮放", ko: "확대/축소", uk: "Масштабувати", ar: "تكبير/تصغير", pl: "Powiększ/zmniejsz okno"), "", Do::Zoom),
        sep(row(t!("Слева", "Tile Left", fr: "Moitié gauche", de: "Linke Hälfte", es: "Mitad izquierda", ja: "左側にタイル表示", pt: "Metade esquerda", zh: "平铺到左侧", cs: "Levá polovina", tr: "Sola Döşe", tw: "並排至左側", ko: "왼쪽에 배치", uk: "Ліва половина", ar: "النصف الأيسر", pl: "Lewa połowa"), "Win+←", Do::Arrow(VK_LEFT))),
        row(t!("Справа", "Tile Right", fr: "Moitié droite", de: "Rechte Hälfte", es: "Mitad derecha", ja: "右側にタイル表示", pt: "Metade direita", zh: "平铺到右侧", cs: "Pravá polovina", tr: "Sağa Döşe", tw: "並排至右側", ko: "오른쪽에 배치", uk: "Права половина", ar: "النصف الأيمن", pl: "Prawa połowa"), "Win+→", Do::Arrow(VK_RIGHT)),
        row(t!("Разложить окна", "Arrange All", fr: "Disposer toutes les fenêtres", de: "Alle anordnen", es: "Organizar todas", ja: "すべてを整列", pt: "Organizar tudo", zh: "排列所有窗口", cs: "Uspořádat vše", tr: "Tümünü Düzenle", tw: "排列所有視窗", ko: "모두 정렬", uk: "Упорядкувати всі", ar: "ترتيب الكل", pl: "Rozmieść wszystkie"), "Win+Alt+T", Do::Tile),
    ];
    let own: Vec<HWND> = BTNS.with_borrow(|b| b.iter().find(|b| b.wins.iter().any(|&w| w as isize == front)).map(|b| b.wins.clone()).unwrap_or_default());
    for (i, w) in own.into_iter().take(12).enumerate() {
        let it = fly::MItem::new(unsafe { win_title(w) }).on(w as isize == front);
        v.push((if i == 0 { it.sep() } else { it }, Do::Raise(w as isize)));
    }
    v
}

/// The bar's own menu, on its clear stretch: whether it and the dock stay on the screen.
pub(super) unsafe fn open_bar(x: i32) {
    use i18n::style::{AutoHide, autohide_mode};
    let (bar, bar_does) = row(t!("Автоматически скрывать строку меню", "Automatically Hide the Menu Bar", fr: "Masquer automatiquement la barre des menus", de: "Menüleiste automatisch ausblenden", es: "Ocultar la barra de menús automáticamente", ja: "メニュー バーを自動的に隠す", pt: "Ocultar a barra de menus automaticamente", zh: "自动隐藏菜单栏", cs: "Automaticky skrývat řádek nabídek", tr: "Menü Çubuğunu Otomatik Gizle", tw: "自動隱藏選單列", ko: "메뉴 막대 자동 숨기기", uk: "Автоматично ховати рядок меню", ar: "إخفاء شريط القوائم تلقائيًا", pl: "Automatycznie ukrywaj pasek menu"), "", Do::HideBar);
    let (dock, dock_does) = row(t!("Автоматически скрывать Dock", "Automatically Hide the Dock", fr: "Masquer automatiquement le Dock", de: "Dock automatisch ausblenden", es: "Ocultar el Dock automáticamente", ja: "Dock を自動的に隠す", pt: "Ocultar o Dock automaticamente", zh: "自动隐藏程序坞", cs: "Automaticky skrývat Dock", tr: "Dock'u Otomatik Gizle", tw: "自動隱藏 Dock", ko: "Dock 자동 숨기기", uk: "Автоматично ховати Dock", ar: "إخفاء Dock تلقائيًا", pl: "Automatycznie ukrywaj Dock"), "", Do::HideDock);
    show(x, vec![
        (bar.on(hide::enabled()), bar_does),
        (dock.on(autohide_mode() == AutoHide::Always), dock_does),
        sep(row(t!("Настройки Dock и строки меню…", "Dock & Menu Bar Settings…", fr: "Réglages Dock et barre des menus…", de: "Einstellungen für Dock & Menüleiste …", es: "Ajustes del Dock y la barra de menús…", ja: "Dock とメニュー バーの設定…", pt: "Ajustes do Dock e da Barra de Menus…", zh: "程序坞与菜单栏设置…", cs: "Nastavení Docku a řádku nabídek…", tr: "Dock ve Menü Çubuğu Ayarları…", tw: "Dock 與選單列設定…", ko: "Dock 및 메뉴 막대 설정…", uk: "Параметри Dock і рядка меню…", ar: "إعدادات Dock وشريط القوائم…", pl: "Ustawienia Docka i paska menu…"), "", Do::BarSettings)),
    ]);
}

/// Opens the menu of `item`, its left edge at screen `x`.
pub(super) unsafe fn open(item: Item, x: i32) {
    let rows = match item {
        Item::Logo => logo(),
        Item::App => app(&FRONT.with_borrow(|f| f.name.clone())),
        Item::Menu(i) => menu(i),
        _ => return,
    };
    show(x, rows);
}

unsafe fn show(x: i32, rows: Vec<(fly::MItem, Do)>) {
    let (items, acts): (Vec<fly::MItem>, Vec<Do>) = rows.into_iter().unzip();
    fly::widen_next_menu(24);
    fly::menu(x, None, items, move |i| {
        if let Some(&what) = acts.get(i) {
            run(what);
        }
    });
}

/// Every window of the app in front.
fn app_windows() -> Vec<HWND> {
    let front = FRONT.with_borrow(|f| f.window);
    if front == 0 {
        return Vec::new();
    }
    let all = BTNS.with_borrow(|b| b.iter().find(|b| b.wins.iter().any(|&w| w as isize == front)).map(|b| b.wins.clone()));
    all.unwrap_or_else(|| vec![front as HWND])
}

unsafe fn run(what: Do) {
    let front = FRONT.with_borrow(|f| f.window) as HWND;
    match what {
        Do::Keys(k) => after_focus(Later::Keys(k)),
        Do::Arrow(k) => after_focus(Later::Arrow(k)),
        Do::Open(to) => { open_path(to); }
        Do::Settings => match winrust_settings() {
            Some(exe) if i18n::launch::program(&exe.to_string_lossy()) => {}
            _ => { open_path("ms-settings:"); }
        },
        Do::Winder => i18n::settings::open("ms-settings:winder"),
        Do::About => about::show(),
        Do::Update => { i18n::online::open_window(); }
        Do::Power(p) => power(p),
        Do::Plan(action) => planned::open(action),
        Do::Hide => app_front_only(front, |w| minimize(w)),
        Do::HideOthers => {
            let mine = app_windows();
            let others: Vec<HWND> = BTNS.with_borrow(|b| b.iter().flat_map(|b| b.wins.iter().copied()).filter(|w| !mine.contains(w)).collect());
            others.into_iter().filter(|&w| IsIconic(w) == 0).for_each(|w| { ShowWindowAsync(w, SW_SHOWMINNOACTIVE); });
        }
        Do::Zoom => app_front_only(front, |w| { ShowWindowAsync(w, if IsZoomed(w) != 0 { SW_RESTORE } else { SW_MAXIMIZE }); }),
        Do::Quit => app_windows().into_iter().for_each(|w| close_window(w)),
        Do::Tile => tile_windows(),
        Do::Raise(w) => {
            bring(w as HWND);
            SetForegroundWindow(w as HWND);
        }
        Do::Spotlight => click(SEARCH, true, false),
        Do::HideBar => {
            set_opt(Opt::MenuBarHide, u32::from(!hide::enabled()));
            settings::relook(true); // windows get the strip, or give it back
        }
        Do::HideDock => {
            use i18n::style::{AutoHide, autohide_mode, set_autohide_mode};
            set_autohide_mode(if autohide_mode() == AutoHide::Always { AutoHide::Off } else { AutoHide::Always });
            settings::relook(true);
        }
        Do::BarSettings => open_bar_settings(),
    }
}

unsafe fn app_front_only(w: HWND, f: impl FnOnce(HWND)) {
    if !w.is_null() && IsWindow(w) != 0 {
        f(w);
    }
}

unsafe fn open_path(to: &str) {
    crate::open(&wide(to));
}

/// The same questions and actions as the Win+X menu's.
unsafe fn power(p: u8) {
    if !ask_power(p) {
        return;
    }
    use winrust_common::power::Action;
    match p {
        0 => { let _ = Command::new("rundll32.exe").args(["user32.dll,LockWorkStation"]).creation_flags(NO_WINDOW).spawn(); }
        1 => fly::sleep_now(),
        2 => { let _ = Action::Restart.run(); }
        3 => { let _ = Action::ShutDown.run(); }
        _ => { let _ = winrust_common::power::shutdown_exe(&["/l"]); }
    }
}
