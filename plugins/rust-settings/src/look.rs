//! Personalization: the WinRust look (own colours, the bar) over the files in %ProgramData%\WinRust
//! that every WinRust program reads. The bar creates most of them elevated; it lets users write them (topbar/src/shared.rs),
//! an older bar does not, and then a change is refused with a note.
use super::*;
use winrust_common::style::{self as st, AUTOHIDES, CORNERS, ICON_SIZES, OPACITIES, SIDES};

pub(crate) mod colors;

pub(super) const SWATCHES: usize = 8;

fn write_denied_note() {
    note(t!("Этот параметр пока закрыт для записи: обновите и перезапустите панель задач WinTahoe.", "This setting cannot be written yet: update and restart the WinTahoe taskbar.", ar: "لا يمكن كتابة هذا الإعداد بعد: حدّث شريط مهام WinTahoe وأعد تشغيله.", ja: "この設定はまだ書き込めません。WinTahoe タスクバーを更新して再起動してください。", pt: "Ainda não é possível gravar: atualize e reinicie a barra WinTahoe.", zh: "暂时无法写入：请更新并重启 WinTahoe 任务栏。", es: "Aún no se puede guardar: actualiza y reinicia la barra de WinTahoe.", de: "Noch nicht speicherbar: WinTahoe-Taskleiste aktualisieren und neu starten.", fr: "Écriture impossible : mettez à jour et relancez la barre WinTahoe.", tr: "Henüz yazılamıyor: WinTahoe çubuğunu güncelleyip yeniden başlatın.", tw: "暫時無法寫入：請更新並重新啟動 WinTahoe 工作列。", ko: "아직 쓸 수 없습니다. WinTahoe 작업 표시줄을 업데이트하고 다시 시작하세요.", uk: "Цей параметр поки закритий для запису: оновіть і перезапустіть панель завдань WinTahoe.", pl: "Tego ustawienia nie można jeszcze zapisać: zaktualizuj i uruchom ponownie pasek zadań WinTahoe.", cs: "Toto nastavení zatím nelze zapsat: aktualizujte a restartujte hlavní panel WinTahoe.").to_string());
}

fn aurora_switch() -> Option<bool> {
    st::atmos::current().is_none().then(glass::aurora_enabled)
}

fn terminal_switch() -> Option<bool> {
    Some(winrust_common::terminal::enabled())
}

fn only_ours() -> Option<bool> {
    Some(winrust_common::apps::replaced::enabled())
}

fn app_icons() -> Option<bool> { Some(winrust_common::app_tile::shaped()) }

fn pointers() -> Option<bool> {
    Some(winrust_common::cursors::on())
}

fn dock_range(icons: bool) -> (f32, f32) {
    let (a, b) = if icons { st::DOCK_ICON_RANGE } else { st::DOCK_RANGE };
    (a.into(), b.into())
}

/// Where the dock's size, or that of its icons, stands in its range, 0 to 1.
pub(super) fn dock_level(icons: bool) -> f32 {
    let (c, (a, b)) = (st::shared_cfg(), dock_range(icons));
    let (icon, dock) = st::dock_sizes(c.icon, c.dock, st::old_dock_icon());
    ((if icons { icon } else { dock } - a) / (b - a)).clamp(0.0, 1.0)
}

/// The slider was moved to `v`: the dock takes the size at once.
pub(super) fn set_dock(icons: bool, v: f32) {
    let (was, (a, b)) = (st::shared_cfg(), dock_range(icons));
    let (mut c, px) = (was, (a + (b - a) * v).round() as u8);
    if icons { st::resize_dock_icons(&mut c, px, st::old_dock_icon()) } else { st::resize_dock(&mut c, px, st::old_dock_icon()) }
    if c == was { return; }
    if st::save_glass(&c).is_err() { write_denied_note() } else { topbar_opts::reload_topbar(0) }
}

/// The Aurora backdrop toggle, icon variant, and corner rows on Personalization (`Op::Aurora`, `Op::Look(7, 8, 10)`).
pub(super) fn personal_rows() -> Vec<Row> {
    fn row(label: &str, value: fn() -> String, id: u8) -> Row {
        Row::Cycle(label.into(), value, Op::Look(id))
    }
    let mut rows = vec![
        Row::Hint(
            Box::new(Row::Switch(
                t!("Фон «Аврора»", "Aurora background", ja: "オーロラ背景", pt: "Fundo Aurora", zh: "极光背景", cs: "Pozadí Aurora", es: "Fondo Aurora", de: "Aurora-Hintergrund", fr: "Arrière-plan Aurora", tr: "Aurora arka planı", tw: "極光背景", ko: "오로라 배경", uk: "Тло «Аврора»", pl: "Tło „Zorza”", ar: "خلفية الشفق").into(),
                aurora_switch,
                Op::Aurora,
            )),
            t!("Отключите для сплошного цвета фона из «Своих цветов» или темы", "Turn off for a solid background from Your colors or the theme", ja: "オフにするとカスタム カラーまたはテーマの単色背景になります", pt: "Desative para usar a cor sólida de Suas cores ou do tema", zh: "关闭以使用“自定义颜色”或主题的纯色背景", cs: "Vypnutím použijete plnou barvu pozadí z Vašich barev nebo motivu", es: "Desactívalo para usar un color sólido de Tus colores o del tema", de: "Ausschalten für einen einfarbigen Hintergrund aus Eigene Farben oder dem Design", fr: "Désactivez pour un fond uni issu de Vos couleurs ou du thème", tr: "Renkleriniz veya temadan düz bir arka plan için kapatın", tw: "關閉以使用「自訂色彩」或佈景主題的純色背景", ko: "끄면 사용자 색상 또는 테마의 단색 배경을 사용합니다", uk: "Вимкніть для суцільного кольору тла з «Власних кольорів» або теми", pl: "Wyłącz, aby używać jednolitego tła z Twoich kolorów lub motywu", ar: "أوقفه لاستخدام خلفية ثابتة من ألوانك أو من السمة").into(),
        ),
        Row::Hint(
            Box::new(Row::Switch(
                t!("Терминал в стиле WinTahoe", "WinTahoe look in Terminal", ar: "مظهر WinTahoe في الطرفية", ja: "ターミナルを WinTahoe 風に", pt: "Visual WinTahoe no Terminal", zh: "终端使用 WinTahoe 外观", cs: "Vzhled WinTahoe v Terminálu", es: "Estilo WinTahoe en Terminal", de: "WinTahoe-Look im Terminal", fr: "Style WinTahoe dans le Terminal", tr: "Terminalde WinTahoe görünümü", tw: "終端機使用 WinTahoe 外觀", ko: "터미널에 WinTahoe 모양 적용", uk: "Термінал у стилі WinTahoe", pl: "Wygląd WinTahoe w Terminalu").into(),
                terminal_switch,
                Op::Terminal,
            )),
            t!("Windows Terminal: цвета темы для cmd и PowerShell, логотип при открытии cmd. Перезапустите Терминал", "Windows Terminal: theme colors for cmd and PowerShell, the logo when cmd opens. Restart Terminal", ar: "‏Windows Terminal: ألوان السمة لـ cmd وPowerShell، والشعار عند فتح cmd. أعد تشغيل الطرفية", ja: "Windows Terminal: cmd と PowerShell にテーマの色を適用し、cmd を開くとロゴを表示します。ターミナルを再起動してください", pt: "Windows Terminal: cores do tema no cmd e no PowerShell, o logotipo ao abrir o cmd. Reinicie o Terminal", zh: "Windows 终端：为 cmd 和 PowerShell 使用主题颜色，打开 cmd 时显示徽标。请重启终端", cs: "Windows Terminal: barvy motivu pro cmd a PowerShell, logo při otevření cmd. Restartujte Terminál", es: "Windows Terminal: colores del tema para cmd y PowerShell, el logotipo al abrir cmd. Reinicia Terminal", de: "Windows Terminal: Designfarben für cmd und PowerShell, das Logo beim Öffnen von cmd. Terminal neu starten", fr: "Windows Terminal : couleurs du thème pour cmd et PowerShell, le logo à l’ouverture de cmd. Redémarrez le Terminal", tr: "Windows Terminal: cmd ve PowerShell için tema renkleri, cmd açılınca logo. Terminali yeniden başlatın", tw: "Windows 終端機：為 cmd 和 PowerShell 套用佈景主題色彩，開啟 cmd 時顯示標誌。請重新啟動終端機", ko: "Windows 터미널: cmd와 PowerShell에 테마 색을 적용하고 cmd를 열면 로고를 표시합니다. 터미널을 다시 시작하세요", uk: "Windows Terminal: кольори теми для cmd і PowerShell, логотип під час відкриття cmd. Перезапустіть Термінал", pl: "Windows Terminal: kolory motywu dla cmd i PowerShell, logo przy otwieraniu cmd. Uruchom Terminal ponownie").into(),
        ),
        rows::hinted(row(t!("Значки программ", "App icons", ar: "أيقونات التطبيقات", ja: "アプリのアイコン", pt: "Ícones dos aplicativos", zh: "应用图标", es: "Iconos de las apps", de: "App-Symbole", fr: "Icônes des applications", tr: "Uygulama simgeleri", tw: "應用程式圖示", ko: "앱 아이콘", uk: "Значки програм", pl: "Ikony aplikacji", cs: "Ikony aplikací"), value::<7>, 7),
            t!("Стиль значков WinTahoe на панели задач и в окнах программ", "Icon style used across WinTahoe tools and the taskbar", ar: "نمط الأيقونات المستخدم في أدوات WinTahoe وشريط المهام", ja: "WinTahoe ツールとタスクバーで使用するアイコンのスタイル", pt: "Estilo dos ícones usados nas ferramentas WinTahoe e na barra de tarefas", zh: "WinTahoe 工具和任务栏使用的图标样式", es: "Estilo de iconos usado en las herramientas de WinTahoe y la barra de tareas", de: "Symbolstil für WinTahoe-Tools und die Taskleiste", fr: "Style d’icônes utilisé dans les outils WinTahoe et la barre des tâches", tr: "WinTahoe araçlarında ve görev çubuğunda kullanılan simge stili", tw: "WinTahoe 工具與工作列所使用的圖示樣式", ko: "WinTahoe 도구 및 작업 표시줄에 사용되는 아이콘 스타일", uk: "Стиль значків WinTahoe на панелі завдань і в інструментах", pl: "Styl ikon używany w narzędziach WinTahoe i na pasku zadań", cs: "Styl ikon v nástrojích WinTahoe a na hlavním panelu")),
        row(t!("Значок Winder", "Winder icon", ar: "أيقونة Winder", ja: "Winder のアイコン", pt: "Ícone do Winder", zh: "Winder 图标", es: "Icono de Winder", de: "Rust-Explorer-Symbol", fr: "Icône de Winder", tr: "Winder simgesi", tw: "Winder 圖示", ko: "Winder 아이콘", uk: "Значок Winder", pl: "Ikona Winder", cs: "Ikona Winderu"), value::<10>, 10),
        rows::hinted(row(t!("Углы", "Corners", ar: "الزوايا", ja: "角の形", pt: "Cantos", zh: "边角", es: "Esquinas", de: "Ecken", fr: "Coins", tr: "Köşeler", tw: "邊角", ko: "모서리", uk: "Кути", pl: "Narożniki", cs: "Rohy"), value::<8>, 8),
            t!("Скругление углов панели задач, меню и окон WinTahoe", "Corner rounding for the taskbar, popups, and WinTahoe windows", ar: "تدوير الزوايا لشريط المهام والقوائم المنبثقة ونوافذ WinTahoe", ja: "タスクバー、ポップアップ、WinTahoe ウィンドウの角の丸み", pt: "Arredondamento dos cantos da barra de tarefas, popups e janelas WinTahoe", zh: "任务栏、弹出菜单和 WinTahoe 窗口的边角圆度", es: "Redondeo de esquinas para la barra de tareas, menús y ventanas de WinTahoe", de: "Eckenrundung für Taskleiste, Popups und WinTahoe-Fenster", fr: "Arrondi des coins pour la barre des tâches, les menus et les fenêtres WinTahoe", tr: "Görev çubuğu, açılır menüler ve WinTahoe pencereleri için köşe yuvarlama", tw: "工作列、快顯功能表與 WinTahoe 視窗的邊角圓度", ko: "작업 표시줄, 팝업 및 WinTahoe 창의 모서리 둥글기", uk: "Заокруглення кутів панелі завдань, спливних меню та вікон WinTahoe", pl: "Zaokrąglenie narożników paska zadań, wyskakujących menu i okien WinTahoe", cs: "Zaoblení rohů hlavního panelu, vyskakovacích oken a oken WinTahoe")),
    ];
    if st::style() == st::Style::Mac {
        rows.insert(2, Row::Hint(
            Box::new(Row::Switch(t!("Значки приложений в форме macOS", "macOS-shaped app icons", ar: "أيقونات التطبيقات بشكل macOS", ja: "macOS の形のアプリアイコン", pt: "Ícones de apps no formato do macOS", zh: "macOS 形状的应用图标", cs: "Ikony aplikací ve tvaru macOS", es: "Iconos de apps con la forma de macOS", de: "App-Symbole in macOS-Form", fr: "Icônes d’apps à la forme macOS", tr: "macOS biçimli uygulama simgeleri", tw: "macOS 形狀的應用程式圖示", ko: "macOS 모양의 앱 아이콘", uk: "Значки програм у формі macOS", pl: "Ikony aplikacji w kształcie macOS").into(), app_icons, Op::AppIcons)),
            t!("Форма значков macOS, без подложки за логотипом. Выключите, чтобы видеть исходные значки", "The shape of macOS icons, with nothing behind the logo. Turn off to see the apps’ own icons", fr: "La forme des icônes de macOS, sans fond derrière le logo. Désactivez pour revoir les icônes d’origine", es: "La forma de los iconos de macOS, sin fondo tras el logotipo. Desactive para ver los iconos originales", de: "Die Form der macOS-Symbole, ohne Hintergrund hinter dem Logo. Ausschalten zeigt die eigenen Symbole", pt: "A forma dos ícones do macOS, sem fundo atrás do logotipo. Desative para ver os ícones originais", pl: "Kształt ikon macOS, bez tła za logo. Wyłącz, aby widzieć oryginalne ikony", cs: "Tvar ikon macOS bez podkladu za logem. Vypněte pro původní ikony", tr: "macOS simgelerinin biçimi, logonun arkasında zemin yok. Özgün simgeler için kapatın", uk: "Форма значків macOS, без тла за логотипом. Вимкніть, щоб бачити власні значки програм", ar: "شكل أيقونات macOS دون خلفية وراء الشعار. أوقف التشغيل لرؤية الأيقونات الأصلية", ja: "macOS のアイコンの形にし、ロゴの後ろに背景を付けません。オフにすると元のアイコンに戻ります", ko: "macOS 아이콘 모양이며 로고 뒤에 배경이 없습니다. 끄면 원래 아이콘이 표시됩니다", zh: "macOS 图标的形状，徽标后无底色。关闭后显示应用自带的图标", tw: "macOS 圖示的形狀，標誌後無底色。關閉後顯示應用程式原本的圖示").into(),
        ));
        rows.insert(2, Row::Hint(
            Box::new(Row::Switch(t!("Указатель мыши как в macOS", "macOS-style pointer", ar: "مؤشر بنمط macOS", ja: "macOS 風のポインター", pt: "Ponteiro no estilo macOS", zh: "macOS 风格的指针", es: "Puntero al estilo macOS", de: "Mauszeiger im macOS-Stil", fr: "Curseur façon macOS", tr: "macOS tarzı imleç", tw: "macOS 風格的指標", ko: "macOS 스타일 포인터", uk: "Вказівник миші як у macOS", pl: "Wskaźnik w stylu macOS", cs: "Ukazatel ve stylu macOS").into(), pointers, Op::Pointers)),
            t!("Выключите, чтобы вернуть прежние указатели Windows", "Turn off to get your Windows pointers back", ar: "أوقفه لاستعادة مؤشرات Windows السابقة", ja: "オフにすると以前の Windows のポインターに戻ります", pt: "Desative para voltar aos ponteiros do Windows", zh: "关闭后恢复原来的 Windows 指针", es: "Desactívelo para recuperar los punteros de Windows", de: "Ausschalten, um die bisherigen Windows-Zeiger zurückzubekommen", fr: "Désactivez pour retrouver vos curseurs Windows", tr: "Windows imleçlerine dönmek için kapatın", tw: "關閉後還原原本的 Windows 指標", ko: "끄면 이전 Windows 포인터로 돌아갑니다", uk: "Вимкніть, щоб повернути попередні вказівники Windows", pl: "Wyłącz, aby przywrócić wskaźniki systemu Windows", cs: "Vypnutím se vrátí původní ukazatele Windows").into(),
        ));
        rows.insert(2, Row::Hint(
            Box::new(Row::Switch(t!("Только приложения WinTahoe", "Only WinTahoe’s own apps", fr: "Uniquement les apps de WinTahoe", de: "Nur die eigenen Apps von WinTahoe", es: "Solo las apps de WinTahoe", pt: "Só os aplicativos da WinTahoe", ja: "WinTahoe のアプリのみ", zh: "仅使用 WinTahoe 自带的应用", cs: "Jen vlastní aplikace WinTahoe", tr: "Yalnızca WinTahoe'nun kendi uygulamaları", tw: "僅使用 WinTahoe 自己的應用程式", ko: "WinTahoe 앱만 사용", uk: "Лише власні програми WinTahoe", ar: "تطبيقات WinTahoe فقط", pl: "Tylko własne aplikacje WinTahoe").into(), only_ours, Op::OnlyOurs)),
            t!("Калькулятор, Фотографии, Блокнот и проигрыватель Windows не предлагаются, но остаются на компьютере", "Windows’ Calculator, Photos, Notepad and Media Player are not offered but stay on the PC", fr: "La Calculatrice, Photos, le Bloc-notes et le Lecteur multimédia de Windows ne sont plus proposés, mais restent sur le PC", de: "Rechner, Fotos, Editor und Medienwiedergabe von Windows werden nicht angeboten, bleiben aber auf dem PC", es: "La Calculadora, Fotos, el Bloc de notas y el Reproductor de Windows no se ofrecen, pero siguen en el PC", pt: "A Calculadora, o Fotos, o Bloco de Notas e o Reprodutor do Windows não são oferecidos, mas continuam no PC", ja: "Windows の電卓、フォト、メモ帳、メディア プレーヤーは候補に出なくなりますが、PC には残ります", zh: "Windows 的计算器、照片、记事本和媒体播放器不再提供，但仍保留在电脑上", cs: "Kalkulačka, Fotky, Poznámkový blok a Přehrávač médií z Windows se nenabízejí, ale v počítači zůstávají", tr: "Windows'un Hesap Makinesi, Fotoğraflar, Not Defteri ve Medya Oynatıcısı önerilmez ama bilgisayarda kalır", tw: "Windows 的小算盤、相片、記事本和媒體播放器不再提供，但仍保留在電腦上", ko: "Windows의 계산기, 사진, 메모장, 미디어 플레이어는 표시되지 않지만 PC에 그대로 남습니다", uk: "Калькулятор, Фотографії, Блокнот і Медіапрогравач Windows не пропонуються, але лишаються на ПК", ar: "لا تُعرض الآلة الحاسبة والصور والمفكرة ومشغل الوسائط من Windows، لكنها تبقى على الكمبيوتر", pl: "Kalkulator, Zdjęcia, Notatnik i Odtwarzacz multimedialny z Windows nie są proponowane, ale zostają na komputerze").into(),
        ));
    }
    rows
}

pub(super) fn topbar_hwnd() -> HWND {
    unsafe { FindWindowW(wide("topbar").as_ptr(), wide("topbar").as_ptr()) }
}

/// Core taskbar rows: shared %ProgramData%\WinRust settings (`Op::Look(0..=6)`) and opaque-on-maximized (`Op::BarFlag(109)`).
pub(super) fn topbar_core_rows() -> Vec<Row> {
    fn row(label: &str, value: fn() -> String, id: u8) -> Row {
        Row::Cycle(label.into(), value, Op::Look(id))
    }
    let hinted = |r: Row, h: &str| Row::Hint(Box::new(r), h.into());
    let mac = st::style() == st::Style::Mac;
    let hide = if mac {
        hinted(row(t!("Автоматически скрывать Dock", "Automatically hide the Dock", fr: "Masquer automatiquement le Dock", de: "Dock automatisch ausblenden", es: "Ocultar el Dock automáticamente", pt: "Ocultar o Dock automaticamente", ja: "Dock を自動的に隠す", zh: "自动隐藏程序坞", cs: "Automaticky skrývat Dock", tr: "Dock'u otomatik gizle", tw: "自動隱藏 Dock", ko: "Dock 자동 숨기기", uk: "Автоматично ховати Dock", ar: "إخفاء Dock تلقائيًا", pl: "Automatycznie ukrywaj Dock"), value::<1>, 1),
            t!("Dock появляется, когда указатель касается нижнего края экрана", "It comes back when the pointer touches the bottom of the screen", fr: "Il revient quand la souris touche le bas de l’écran", de: "Es kommt zurück, wenn der Zeiger den unteren Rand berührt", es: "Vuelve cuando el puntero toca el borde inferior", pt: "Volta quando o ponteiro toca a borda inferior", ja: "ポインターが画面の下端に触れると戻ります", zh: "指针碰到屏幕底部时重新出现", cs: "Vrátí se, když se ukazatel dotkne spodního okraje obrazovky", tr: "İşaretçi ekranın alt kenarına değince geri gelir", tw: "指標碰到螢幕底部時重新出現", ko: "포인터가 화면 아래쪽에 닿으면 다시 나타납니다", uk: "Він повертається, коли вказівник торкається нижнього краю екрана", ar: "يعود عندما يلمس المؤشر أسفل الشاشة", pl: "Wraca, gdy wskaźnik dotknie dolnej krawędzi ekranu"))
    } else {
            hinted(row(t!("Прятать панель, пока она не нужна", "Hide the bar until needed", ar: "إخفاء الشريط حتى الحاجة إليه", ja: "必要なときだけバーを表示", pt: "Esconder a barra até ser necessária", zh: "不用时隐藏任务栏", es: "Ocultar la barra hasta que haga falta", de: "Leiste ausblenden, bis sie gebraucht wird", fr: "Masquer la barre jusqu’à ce qu’elle soit nécessaire", tr: "Gerekene kadar çubuğu gizle", tw: "不使用時自動隱藏工作列", ko: "필요할 때까지 작업 표시줄 숨기기", uk: "Ховати панель, доки вона не потрібна", pl: "Ukrywaj pasek, gdy nie jest potrzebny", cs: "Skrýt panel, dokud není potřeba"), value::<1>, 1),
                t!("«Под окном» скрывает панель, только когда окно её перекрывает", "Under windows hides the bar only when a window overlaps it", ar: "خيار «أسفل النوافذ» يخفي الشريط فقط عندما تتداخل معه نافذة", zh: "“被遮挡时”仅在窗口覆盖任务栏时隐藏", tw: "「被遮擋時」僅在視窗遮住工作列時隱藏", es: "Bajo ventanas oculta la barra solo cuando una ventana la cubre", ja: "「重なる時」はウィンドウが重なったときだけ隠します", pt: "Sob janelas oculta a barra só quando uma janela a cobre", uk: "«Під вікном» ховає панель, лише коли вікно її перекриває", fr: "« Sous les fenêtres » ne masque la barre que si une fenêtre la recouvre", de: "„Unter Fenstern“ blendet die Leiste nur aus, wenn ein Fenster sie überdeckt", tr: "\"Pencerelerin altında\" çubuğu yalnızca bir pencere üstüne gelince gizler", pl: "„Pod oknami” ukrywa pasek tylko wtedy, gdy zachodzi na niego okno", cs: "„Pod okny“ skryje panel, jen když ho překrývá okno", ko: "‘창 아래’는 창이 막대와 겹칠 때만 숨깁니다"))
    };
    let sizes = if mac {
        vec![
            hinted(Row::Slider(t!("Размер Dock", "Dock size", ar: "حجم Dock", ja: "Dock のサイズ", pt: "Tamanho do Dock", zh: "Dock 大小", es: "Tamaño del Dock", de: "Größe des Docks", fr: "Taille du Dock", tr: "Dock boyutu", tw: "Dock 大小", ko: "Dock 크기", uk: "Розмір Dock", pl: "Rozmiar Docka", cs: "Velikost Docku").into(), Dial::Dock, None),
                t!("Вместе со значками. Можно и потянуть за линию перед Корзиной в Dock", "Its icons with it. Or drag the line before the Trash in the Dock", ar: "مع أيقوناته. أو اسحب الخط الذي يسبق سلة المهملات في Dock", ja: "アイコンも一緒に変わります。Dock のゴミ箱の手前の線をドラッグしても変えられます", pt: "Com os ícones. Ou arraste a linha antes da Lixeira no Dock", zh: "图标随之变化。也可以拖动 Dock 中废纸篓前的分隔线", es: "Con sus iconos. O arrastre la línea antes de la Papelera en el Dock", de: "Mitsamt den Symbolen. Oder die Linie vor dem Papierkorb im Dock ziehen", fr: "Avec ses icônes. Ou faites glisser le trait avant la Corbeille dans le Dock", tr: "Simgeleriyle birlikte. Ya da Dock’ta Çöp Sepeti’nden önceki çizgiyi sürükleyin", tw: "圖示會一起變化。也可以拖曳 Dock 中垃圾桶前的分隔線", ko: "아이콘도 함께 바뀝니다. Dock에서 휴지통 앞의 선을 끌어도 됩니다", uk: "Разом зі значками. Або потягніть за лінію перед Кошиком у Dock", pl: "Razem z ikonami. Można też przeciągnąć linię przed Koszem w Docku", cs: "I s ikonami. Nebo přetáhněte čáru před Košem v Docku")),
            hinted(Row::Slider(t!("Размер значков в Dock", "Dock icon size", ar: "حجم أيقونات Dock", ja: "Dock のアイコンのサイズ", pt: "Tamanho dos ícones do Dock", zh: "Dock 图标大小", es: "Tamaño de los iconos del Dock", de: "Symbolgröße im Dock", fr: "Taille des icônes du Dock", tr: "Dock simge boyutu", tw: "Dock 圖示大小", ko: "Dock 아이콘 크기", uk: "Розмір значків у Dock", pl: "Rozmiar ikon w Docku", cs: "Velikost ikon v Docku").into(), Dial::DockIcons, None),
                t!("Для всех программ: закреплённых и просто запущенных", "For every app: pinned or just running", ar: "لكل التطبيقات: المثبتة وقيد التشغيل", ja: "すべてのアプリ: ピン留めしたものも実行中のものも", pt: "Para todos os apps: fixados ou só abertos", zh: "适用于所有应用：已固定的和仅运行中的", es: "Para todas las apps: ancladas o solo abiertas", de: "Für alle Apps: angeheftet oder nur geöffnet", fr: "Pour toutes les apps : épinglées ou simplement ouvertes", tr: "Tüm uygulamalar için: sabitlenmiş ya da yalnızca açık", tw: "適用於所有 App：已釘選的和僅執行中的", ko: "모든 앱에 적용: 고정된 앱과 실행 중인 앱", uk: "Для всіх програм: закріплених і просто запущених", pl: "Dla wszystkich aplikacji: przypiętych i tylko otwartych", cs: "Pro všechny aplikace: připnuté i jen spuštěné")),
        ]
    } else {
        vec![
            row(t!("Размер панели", "Bar size", ar: "حجم الشريط", ja: "バーのサイズ", pt: "Tamanho da barra", zh: "任务栏大小", es: "Tamaño de la barra", de: "Größe der Leiste", fr: "Taille de la barre", tr: "Çubuk boyutu", tw: "工作列大小", ko: "작업 표시줄 크기", uk: "Розмір панелі", pl: "Rozmiar paska", cs: "Velikost panelu"), value::<2>, 2),
            hinted(row(t!("Размер значков", "Icon size", ar: "حجم الأيقونة", ja: "アイコンのサイズ", pt: "Tamanho dos ícones", zh: "图标大小", es: "Tamaño de los iconos", de: "Symbolgröße", fr: "Taille des icônes", tr: "Simge boyutu", tw: "圖示大小", ko: "아이콘 크기", uk: "Розмір значків", pl: "Rozmiar ikon", cs: "Velikost ikon"), value::<3>, 3),
                t!("Масштабирует все значки панели в процентах", "Scales all bar icons as a percentage", ar: "يغيّر حجم جميع أيقونات الشريط بنسبة مئوية", zh: "按百分比缩放任务栏中的所有图标", tw: "依百分比縮放工作列中的所有圖示", es: "Escala todos los iconos de la barra en porcentaje", ja: "バー上のすべてのアイコンを倍率で調整します", pt: "Dimensiona todos os ícones da barra em porcentagem", uk: "Масштабує всі значки панелі у відсотках", fr: "Agrandit ou réduit toutes les icônes de la barre, en pourcentage", de: "Skaliert alle Symbole der Leiste in Prozent", tr: "Çubuktaki tüm simgeleri yüzde olarak ölçekler", pl: "Skaluje procentowo wszystkie ikony paska", cs: "Změní velikost všech ikon panelu v procentech", ko: "막대의 모든 아이콘 크기를 백분율로 조절합니다")),
        ]
    };
    let mut rows = vec![
        Row::Header(t!("Положение панели задач", "Taskbar position", ar: "موضع شريط المهام", ja: "タスクバーの位置", pt: "Posição da barra", zh: "任务栏位置", es: "Posición de la barra", tw: "工作列位置", uk: "Положення панелі завдань", fr: "Position de la barre des tâches", de: "Position der Taskleiste", tr: "Görev çubuğunun konumu", pl: "Położenie paska zadań", cs: "Umístění hlavního panelu", ko: "작업 표시줄 위치").into()),
        Row::BarPosition(0),
        Row::BarPosition(1),
        Row::Header(t!("Внешний вид и поведение", "Appearance & behavior", ar: "المظهر والسلوك", ja: "外観と動作", pt: "Aparência e comportamento", zh: "外观与行为", es: "Apariencia y comportamiento", tw: "外觀與行為", uk: "Вигляд і поведінка", fr: "Apparence et comportement", de: "Aussehen und Verhalten", tr: "Görünüm ve davranış", pl: "Wygląd i zachowanie", cs: "Vzhled a chování", ko: "모양 및 동작").into()),
        hide,
        row(t!("Непрозрачность панели", "Bar opacity", ar: "عتامة الشريط", ja: "バーの不透明度", pt: "Opacidade da barra", zh: "任务栏不透明度", es: "Opacidad de la barra", de: "Deckkraft der Leiste", fr: "Opacité de la barre", tr: "Çubuk opaklığı", tw: "工作列不透明度", ko: "작업 표시줄 불투명도", uk: "Непрозорість панелі", pl: "Krycie paska", cs: "Krytí panelu"), value::<4>, 4),
        hinted(Row::Switch(t!("Непрозрачная панель при развёрнутом окне", "Opaque when a window is maximized", ar: "معتمة عند تكبير نافذة", ja: "ウィンドウ最大化時は不透明にする", pt: "Opaca com janela maximizada", zh: "窗口最大化时不透明", cs: "Neprůhledná při maximalizovaném okně", es: "Opaca al maximizar una ventana", de: "Deckend bei maximiertem Fenster", fr: "Opaque lorsqu’une fenêtre est agrandie", tr: "Pencere ekranı kapladığında opak", tw: "視窗最大化時不透明", ko: "창이 최대화되면 불투명하게", uk: "Непрозора панель при розгорнутому вікні", pl: "Nieprzezroczysty przy zmaksymalizowanym oknie").into(), topbar_opts::flag_fn::<109>, Op::BarFlag(109)), t!("Панель становится полностью непрозрачной, пока на её мониторе развёрнуто окно", "Turns the bar fully opaque while a window is maximized on its monitor", ar: "يجعل الشريط معتمًا بالكامل عند تكبير نافذة على شاشته", ja: "そのモニターでウィンドウが最大化されている間、バーを完全に不透明にします", pt: "Torna a barra totalmente opaca enquanto uma janela estiver maximizada no monitor", zh: "当该显示器上有窗口最大化时，任务栏变为完全不透明", cs: "Při maximalizovaném okně na daném monitoru je panel zcela neprůhledný", es: "Hace la barra totalmente opaca mientras haya una ventana maximizada en ese monitor", de: "Macht die Leiste vollständig deckend, solange auf diesem Monitor ein Fenster maximiert ist", fr: "Rend la barre totalement opaque tant qu’une fenêtre est agrandie sur cet écran", tr: "Bu ekranda bir pencere ekranı kapladığında çubuğu tamamen opak yapar", tw: "當該顯示器上有視窗最大化時，工作列變為完全不透明", ko: "해당 모니터에서 창이 최대화되어 있는 동안 작업 표시줄을 완전히 불투명하게 표시합니다", uk: "Робить панель повністю непрозорою, доки на її моніторі розгорнуте вікно", pl: "Czyni pasek w pełni nieprzezroczystym, gdy na tym monitorze jest zmaksymalizowane okno")),
        hinted(Row::Switch(t!("Скрыть линию перед областью уведомлений", "Hide the line before the tray", ar: "إخفاء الخط قبل علبة النظام", ja: "トレイの前の線を隠す", pt: "Ocultar a linha antes da bandeja", zh: "隐藏托盘前的分隔线", cs: "Skrýt čáru před oznamovací oblastí", es: "Ocultar la línea antes de la bandeja", de: "Linie vor dem Infobereich ausblenden", fr: "Masquer le trait avant la zone de notification", tr: "Tepsiden önceki çizgiyi gizle", tw: "隱藏系統匣前的分隔線", ko: "트레이 앞의 선 숨기기", uk: "Приховати лінію перед областю сповіщень", pl: "Ukryj linię przed zasobnikiem").into(), topbar_opts::flag_fn::<110>, Op::BarFlag(110)), t!("Убирает тонкую линию между кнопками программ и значками в трее", "Removes the thin line between the app buttons and the tray icons", ar: "يزيل الخط الرفيع بين أزرار التطبيقات وأيقونات علبة النظام", ja: "アプリのボタンとトレイ アイコンの間の細い線を消します", pt: "Remove a linha fina entre os botões dos aplicativos e os ícones da bandeja", zh: "移除应用按钮与托盘图标之间的细线", cs: "Odstraní tenkou čáru mezi tlačítky aplikací a ikonami v oznamovací oblasti", es: "Quita la línea fina entre los botones de las apps y los iconos de la bandeja", de: "Entfernt die feine Linie zwischen den App-Schaltflächen und den Symbolen im Infobereich", fr: "Retire le trait fin entre les boutons des applications et les icônes de la zone de notification", tr: "Uygulama düğmeleri ile tepsi simgeleri arasındaki ince çizgiyi kaldırır", tw: "移除應用程式按鈕與系統匣圖示之間的細線", ko: "앱 버튼과 트레이 아이콘 사이의 가는 선을 없앱니다", uk: "Прибирає тонку лінію між кнопками програм і значками в треї", pl: "Usuwa cienką linię między przyciskami aplikacji a ikonami w zasobniku")),
        row(t!("Кнопки программ", "App buttons", ar: "أزرار التطبيقات", ja: "アプリのボタン", pt: "Botões dos aplicativos", zh: "应用按钮", es: "Botones de las apps", de: "App-Schaltflächen", fr: "Boutons des applications", tr: "Uygulama düğmeleri", tw: "應用程式按鈕", ko: "앱 버튼", uk: "Кнопки програм", pl: "Przyciski aplikacji", cs: "Tlačítka aplikací"), value::<5>, 5),
        row(t!("Кнопка Пуск", "Start button", ar: "زر ابدأ", ja: "スタート ボタン", pt: "Botão Iniciar", zh: "开始按钮", es: "Botón Inicio", de: "Start-Schaltfläche", fr: "Bouton Démarrer", tr: "Başlat düğmesi", tw: "「開始」按鈕", ko: "시작 버튼", uk: "Кнопка «Пуск»", pl: "Przycisk Start", cs: "Tlačítko Start"), value::<6>, 6),
    ];
    rows.splice(5..5, sizes);
    if mac {
        rows.insert(5, hinted(Row::Switch(t!("Автоматически скрывать строку меню", "Automatically hide the menu bar", fr: "Masquer automatiquement la barre des menus", de: "Menüleiste automatisch ausblenden", es: "Ocultar la barra de menús automáticamente", pt: "Ocultar a barra de menus automaticamente", ja: "メニュー バーを自動的に隠す", zh: "自动隐藏菜单栏", cs: "Automaticky skrývat řádek nabídek", tr: "Menü çubuğunu otomatik gizle", tw: "自動隱藏選單列", ko: "메뉴 막대 자동 숨기기", uk: "Автоматично ховати рядок меню", ar: "إخفاء شريط القوائم تلقائيًا", pl: "Automatycznie ukrywaj pasek menu").into(), topbar_opts::flag_fn::<112>, Op::BarFlag(112)),
            t!("Она выезжает, когда указатель касается верхнего края экрана", "It slides down when the pointer touches the top of the screen", fr: "Elle descend quand la souris touche le haut de l’écran", de: "Sie gleitet herunter, wenn der Zeiger den oberen Rand berührt", es: "Baja cuando el puntero toca el borde superior", pt: "Desce quando o ponteiro toca a borda superior", ja: "ポインターが画面の上端に触れると下りてきます", zh: "指针碰到屏幕顶部时滑下", cs: "Sjede dolů, když se ukazatel dotkne horního okraje obrazovky", tr: "İşaretçi ekranın üst kenarına değince aşağı kayar", tw: "指標碰到螢幕頂端時滑下", ko: "포인터가 화면 위쪽에 닿으면 내려옵니다", uk: "Він виїжджає, коли вказівник торкається верхнього краю екрана", ar: "ينزلق للأسفل عندما يلمس المؤشر أعلى الشاشة", pl: "Wysuwa się, gdy wskaźnik dotknie górnej krawędzi ekranu")));
    }
    rows
}

fn value<const N: u8>() -> String {
    let (mut list, cur) = choices(N);
    cur.filter(|&i| i < list.len()).map(|i| list.swap_remove(i)).unwrap_or_default()
}

/// The values of bar setting `id` and the current one.
pub(super) fn choices(id: u8) -> (Vec<String>, Option<usize>) {
    let off = || t!("Нет", "Off", ar: "إيقاف", ja: "オフ", pt: "Não", zh: "关闭", es: "No", de: "Aus", fr: "Non", tr: "Kapalı", tw: "關閉", ko: "끔", uk: "Вимк.", pl: "Wył.", cs: "Vypnuto").to_string();
    let always = || t!("Всегда", "Always", ar: "دائمًا", ja: "常に", pt: "Sempre", zh: "始终", es: "Siempre", de: "Immer", fr: "Toujours", tr: "Her zaman", tw: "一律", ko: "항상", uk: "Завжди", pl: "Zawsze", cs: "Vždy").to_string();
    let pct = |v: &[u8]| v.iter().map(|v| format!("{v} %")).collect::<Vec<_>>();
    match id {
        0 => (vec![
            t!("Снизу", "Bottom", ar: "الأسفل", ja: "下", pt: "Embaixo", zh: "底部", es: "Abajo", de: "Unten", fr: "Bas", tr: "Alt", tw: "底部", ko: "아래", uk: "Знизу", pl: "Dół", cs: "Dole").into(),
            t!("Сверху", "Top", ar: "الأعلى", ja: "上", pt: "Em cima", zh: "顶部", es: "Arriba", de: "Oben", fr: "Haut", tr: "Üst", tw: "頂端", ko: "위", uk: "Зверху", pl: "Góra", cs: "Nahoře").into(),
            t!("Слева", "Left", ar: "اليسار", ja: "左", pt: "Esquerda", zh: "左侧", es: "Izquierda", de: "Links", fr: "Gauche", tr: "Sol", tw: "左側", ko: "왼쪽", uk: "Ліворуч", pl: "Lewo", cs: "Vlevo").into(),
            t!("Справа", "Right", ar: "اليمين", ja: "右", pt: "Direita", zh: "右侧", es: "Derecha", de: "Rechts", fr: "Droite", tr: "Sağ", tw: "右側", ko: "오른쪽", uk: "Праворуч", pl: "Prawo", cs: "Vpravo").into(),
        ], SIDES.iter().position(|&s| s == if st::tiling_top() { st::Side::Top } else { st::side() })),
        1 => (vec![off(), t!("Под окном", "Under windows", ar: "أسفل النوافذ", ja: "重なる時", pt: "Sob janelas", zh: "被遮挡时", es: "Bajo ventanas", de: "Unter Fenstern", fr: "Sous fenêtre", tr: "Pencerede", tw: "被遮擋時", ko: "창에 가릴 때", uk: "Під вікном", pl: "Pod oknami", cs: "Pod oknem").into(), always()], AUTOHIDES.iter().position(|&h| h == st::autohide_mode())),
        2 => (vec![
            t!("Очень маленькая", "Very small", ar: "صغير جدًا", ja: "極小", pt: "Muito pequena", zh: "极小", es: "Muy pequeña", de: "Sehr klein", fr: "Très petit", tr: "Çok küçük", tw: "極小", ko: "아주 작게", uk: "Дуже мала", pl: "Bardzo mały", cs: "Velmi malá").into(),
            t!("Маленькая", "Small", ar: "صغير", ja: "小", pt: "Pequena", zh: "小", es: "Pequeña", de: "Klein", fr: "Petit", tr: "Küçük", tw: "小", ko: "작게", uk: "Мала", pl: "Mały", cs: "Malá").into(),
            t!("Обычная", "Normal", ar: "عادي", ja: "通常", pt: "Normal", zh: "正常", es: "Normal", tw: "標準", ko: "보통", uk: "Звичайна", fr: "Normal", de: "Normal", tr: "Normal", pl: "Normalny", cs: "Normální").into(),
            t!("Большая", "Large", ar: "كبير", ja: "大", pt: "Grande", zh: "大", es: "Grande", de: "Groß", fr: "Grand", tr: "Büyük", tw: "大", ko: "크게", uk: "Велика", pl: "Duży", cs: "Velká").into(),
        ], st::BAR_SIZES.iter().position(|&v| v == st::bar_size())),
        3 => (pct(&ICON_SIZES), ICON_SIZES.iter().position(|&v| v == st::icon_size())),
        4 => (pct(&OPACITIES), OPACITIES.iter().position(|&v| v == st::bar_opacity())),
        5 => (vec![t!("По центру", "Centered", ar: "في الوسط", ja: "中央", pt: "No centro", zh: "居中", es: "Al centro", de: "Zentriert", fr: "Au centre", tr: "Ortada", tw: "置中", ko: "가운데", uk: "По центру", pl: "Wyśrodkowane", cs: "Na střed").into(), t!("Слева", "Left", ar: "اليسار", ja: "左", pt: "Esquerda", zh: "左侧", es: "Izquierda", de: "Links", fr: "Gauche", tr: "Sol", tw: "左側", ko: "왼쪽", uk: "Ліворуч", pl: "Lewo", cs: "Vlevo").into()], Some(st::align_left() as usize)),
        7 => (vec![
            t!("A: стекло", "A: glass", ar: "A: زجاجي", ja: "A: ガラス", pt: "A: vidro", zh: "A：玻璃", es: "A: cristal", de: "A: Glas", fr: "A : verre", tr: "A: cam", tw: "A：玻璃", ko: "A: 유리", uk: "A: скло", pl: "A: szkło", cs: "A: sklo").into(),
            t!("B: плитки", "B: tiles", ar: "B: مربعات", ja: "B: タイル", pt: "B: blocos", zh: "B：磁贴", es: "B: mosaicos", de: "B: Kacheln", fr: "B : tuiles", tr: "B: karolar", tw: "B：磚", ko: "B: 타일", uk: "B: плитки", pl: "B: kafelki", cs: "B: dlaždice").into(),
            t!("C: грани", "C: bevel", ar: "C: مشطوف", ja: "C: 面取り", pt: "C: chanfro", zh: "C：斜角", es: "C: bisel", de: "C: Fase", fr: "C : biseau", tr: "C: pah", tw: "C：斜角", ko: "C: 베벨", uk: "C: грані", pl: "C: fazowanie", cs: "C: zkosení").into(),
        ], Some(winrust_common::icons::variant() as usize)),
        10 => (vec![
            t!("WinTahoe", "WinTahoe", ar: "WinTahoe", ja: "WinTahoe", pt: "WinTahoe", zh: "WinTahoe", es: "WinTahoe", de: "WinTahoe", fr: "WinTahoe", tr: "WinTahoe", tw: "WinTahoe", ko: "WinTahoe", uk: "WinTahoe", pl: "WinTahoe", cs: "WinTahoe").into(),
            t!("Синяя папка", "Blue folder", ar: "مجلد أزرق", ja: "青いフォルダー", pt: "Pasta azul", zh: "蓝色文件夹", es: "Carpeta azul", de: "Blauer Ordner", fr: "Dossier bleu", tr: "Mavi klasör", tw: "藍色資料夾", ko: "파란 폴더", uk: "Синя тека", pl: "Niebieski folder", cs: "Modrá složka").into(),
            t!("Как в Windows", "Like Windows", ar: "مثل Windows", ja: "Windows と同じ", pt: "Como no Windows", zh: "与 Windows 相同", es: "Como en Windows", de: "Wie Windows", fr: "Comme Windows", tr: "Windows gibi", tw: "與 Windows 相同", ko: "Windows처럼", uk: "Як у Windows", pl: "Jak w Windows", cs: "Jako Windows").into(),
        ], Some(winrust_common::icons::explorer_look() as usize)),
        8 => (vec![
            t!("Как в стиле", "As in the style", ar: "كما في النمط", ja: "スタイルに合わせる", pt: "Conforme o estilo", zh: "跟随风格", es: "Según el estilo", de: "Wie im Stil", fr: "Selon le style", tr: "Stile göre", tw: "依風格", ko: "스타일에 따름", uk: "Як у стилі", pl: "Jak w stylu", cs: "Podle stylu").into(),
            t!("Скруглённые", "Rounded", ar: "مستديرة", ja: "丸い", pt: "Arredondados", zh: "圆角", es: "Redondeadas", de: "Abgerundet", fr: "Arrondis", tr: "Yuvarlak", tw: "圓角", ko: "둥글게", uk: "Заокруглені", pl: "Zaokrąglone", cs: "Zaoblené").into(),
            t!("Прямые", "Square", ar: "مربعة", ja: "四角い", pt: "Retos", zh: "直角", es: "Rectas", de: "Eckig", fr: "Droits", tr: "Köşeli", tw: "直角", ko: "각지게", uk: "Прямі", pl: "Proste", cs: "Hranaté").into(),
        ], CORNERS.iter().position(|&c| c == st::corners())),
        _ => (vec![t!("Вместе с программами", "With the apps", ar: "مع التطبيقات", ja: "アプリと一緒", pt: "Com os aplicativos", zh: "与应用在一起", es: "Con las apps", de: "Bei den Apps", fr: "Avec les applications", tr: "Uygulamalarla", tw: "與應用程式一起", ko: "앱과 함께", uk: "Разом із програмами", pl: "Razem z aplikacjami", cs: "U aplikací").into(), t!("В самом углу", "In the corner", ar: "في الزاوية", ja: "隅に配置", pt: "No canto", zh: "放在角落", es: "En la esquina", de: "In der Ecke", fr: "Dans le coin", tr: "Köşede", tw: "放在角落", ko: "모서리", uk: "У самому кутку", pl: "W narożniku", cs: "V rohu").into()], Some(st::start_left() as usize)),
    }
}

pub(super) fn choose(id: u8, i: usize) {
    let res = match id {
        0 => SIDES.get(i).copied().map_or(Ok(()), st::try_set_side),
        1 => AUTOHIDES.get(i).copied().map_or(Ok(()), st::try_set_autohide_mode),
        2 => st::BAR_SIZES.get(i).copied().map_or(Ok(()), st::try_set_bar_size),
        3 => ICON_SIZES.get(i).copied().map_or(Ok(()), st::try_set_icon_size),
        4 => OPACITIES.get(i).copied().map_or(Ok(()), st::try_set_bar_opacity),
        5 => st::try_set_align_left(i == 1),
        6 => st::try_set_start_left(i == 1),
        7 => winrust_common::icons::try_set_variant(i as u8),
        10 => winrust_common::icons::try_set_explorer_look(i as u8),
        8 => CORNERS.get(i).copied().map_or(Ok(()), st::try_set_corners),
        _ => return,
    };
    if res.is_err() {
        write_denied_note();
    } else {
        st::broadcast();
    }
}

/// The column of `n` under `x` in a band from `left` to `right`.
pub(super) fn column(x: i32, left: i32, right: i32, n: usize) -> Option<usize> {
    (x >= left && x < right).then(|| ((x - left) as i64 * n as i64 / (right - left) as i64) as usize)
}

/// A click on a colour circle: Windows' colour dialog, starting at the colour shown.
pub(super) unsafe fn pick_color(hwnd: HWND, x: i32, left: i32, right: i32) {
    let Some(i) = column(x, left, right, SWATCHES) else { return };
    if !st::is_writable("colors.txt") {
        write_denied_note();
        return;
    }
    if sys::pick_color(hwnd, shown()[i]).is_some_and(|c| st::try_set_custom_color(i, Some(c)).is_err()) {
        write_denied_note();
    }
}

pub(super) fn reset_colors() {
    if st::try_reset_custom().is_err() {
        write_denied_note();
    }
}

fn shown() -> [u32; SWATCHES] {
    let p = st::pal();
    [p.bg, p.line, p.hover, p.active, p.accent, p.text, p.dim, st::icon_ink()]
}

fn color_name(i: usize) -> &'static str {
    match i {
        0 => t!("Фон", "Background", ar: "الخلفية", ja: "背景", pt: "Fundo", zh: "背景", es: "Fondo", de: "Hintergrund", fr: "Arrière-plan", tr: "Arka plan", tw: "背景", ko: "배경", uk: "Тло", pl: "Tło", cs: "Pozadí"),
        1 => t!("Линии", "Lines", ar: "خطوط", ja: "線", pt: "Linhas", zh: "线条", es: "Líneas", de: "Linien", fr: "Lignes", tr: "Çizgiler", tw: "線條", ko: "선", uk: "Лінії", pl: "Linie", cs: "Řádky"),
        2 => t!("Наведение", "Hover", ar: "عند التمرير", ja: "ホバー", pt: "Passar o mouse", zh: "悬停", es: "Al pasar", fr: "Survol", tr: "Üzerinde", tw: "滑鼠停留時", ko: "마우스 오버", uk: "Наведення", de: "Darüberfahren", pl: "Najechanie", cs: "Při najetí"),
        3 => t!("Нажатие", "Pressed", ar: "مضغوط", ja: "押下", pt: "Pressionado", zh: "按下", es: "Presionado", de: "Gedrückt", fr: "Enfoncé", tr: "Basılı", tw: "按下", ko: "눌림", uk: "Натискання", pl: "Naciśnięcie", cs: "Stisknuté"),
        4 => t!("Акцент", "Accent", ar: "لون التمييز", ja: "アクセント", pt: "Destaque", zh: "强调色", es: "Énfasis", de: "Akzent", fr: "Accent", tr: "Vurgu", tw: "強調色", ko: "강조색", uk: "Акцент", pl: "Akcent", cs: "Barva zvýraznění"),
        5 => t!("Текст", "Text", ar: "النص", ja: "テキスト", pt: "Texto", zh: "文本", es: "Texto", fr: "Texte", tr: "Metin", tw: "文字", ko: "텍스트", uk: "Текст", de: "Text", pl: "Tekst", cs: "Text"),
        6 => t!("Подписи", "Captions", ar: "التسميات", ja: "補助テキスト", pt: "Legendas", zh: "次要文本", es: "Secundario", de: "Nebentext", fr: "Secondaire", tr: "İkincil", tw: "次要文字", ko: "보조 텍스트", uk: "Підписи", pl: "Podpisy", cs: "Popisky"),
        _ => t!("Значки", "Icons", ar: "الأيقونات", ja: "アイコン", pt: "Ícones", zh: "图标", cs: "Ikony", es: "Iconos", de: "Symbole", fr: "Icônes", tr: "Simgeler", tw: "圖示", ko: "아이콘", uk: "Значки", pl: "Ikony"),
    }
}

/// The colour circles, a ring around the user's own ones.
pub(super) unsafe fn swatches(dc: HDC, ink: &mut Ink, r: RECT, t: &Theme, dpi: i32) {
    let p = |v: i32| (v as f64 * (dpi as f64 / 96.0)) as i32;
    let mine = st::custom_colors().filter(|_| st::atmos::current().is_none()).unwrap_or([u32::MAX; SWATCHES]);
    let step = (r.right - r.left) / SWATCHES as i32;
    for (i, c) in shown().into_iter().enumerate() {
        let cx = r.left + step * i as i32 + step / 2;
        let dot = |d: i32| RECT { left: cx - p(d), top: r.top + p(36 - d), right: cx + p(d), bottom: r.top + p(36 + d) };
        unsafe {
            draw::shape(dc, dot(21), if mine[i] != u32::MAX { t.accent } else { t.sep }, p(42));
            draw::shape(dc, dot(19), t.card, p(38));
            draw::shape(dc, dot(16), c, p(32));
            ink.body(12.0, color_name(i), RECT { left: cx - step / 2, top: r.top + p(64), right: cx + step / 2, bottom: r.top + p(90) }, t.dim, DT_CENTER);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_are_equal_parts() {
        assert_eq!(column(0, 0, 400, 4), Some(0));
        assert_eq!(column(399, 0, 400, 4), Some(3));
        assert_eq!(column(400, 0, 400, 4), None);
    }

    #[test]
    fn personal_rows_includes_aurora_switch() {
        let rows = personal_rows();
        assert!(rows.iter().any(|r| matches!(r, Row::Hint(inner, _) if matches!(inner.as_ref(), Row::Switch(_, _, Op::Aurora)))));
        assert!(rows.iter().any(|r| find::label(r) == Some("Фон «Аврора»")));
    }
}
