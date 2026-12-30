//! The welcome page: the five choices that shape the dock most, a few things that are good to know, and the dock's
//! preview under them. The bar opens it once after a first install (`oxid-settings --welcome`); "Welcome page" in the
//! sidebar of the settings brings it back.
//!
//! Nothing is written until something is chosen: what the page shows first is what the dock already is, the defaults
//! of `st::GLASS_DEFAULT`.

use super::*;
use rust_glass::context::HostCommand;

/// The window the page opens in: room for every choice without scrolling.
pub(crate) const WINDOW: (f32, f32) = (880.0, 680.0);

/// The three sizes offered here, as places in `st::DOCK_HEIGHTS` and `st::DOCK_ICONS`: S, M and XL of the settings.
const SIZES: [usize; 3] = [1, 2, 4];

fn tips() -> [(Icon, Color, &'static str); 5] {
    [
        (Icon::Gear, Color::INDIGO, t!("Нажмите правой кнопкой по доку и выберите «Настройки Tahoe», чтобы вернуться к этим параметрам.", "Right-click the dock and choose Tahoe settings to come back to all of this.", ar: "انقر بزر الماوس الأيمن على شريط الإرساء واختر إعدادات Tahoe للعودة إلى كل هذا.", zh: "右击停靠栏，选择「Tahoe 设置」即可再次打开此页。", es: "Haga clic derecho en el dock y elija Configuración de Tahoe para volver a todo esto.", tw: "在 Dock 上按右鍵並選擇「Tahoe 設定」，即可隨時回到這些設定。", uk: "Натисніть правою кнопкою на док і виберіть «Налаштування Tahoe», щоб повернутися до цих параметрів.", de: "Klicken Sie mit der rechten Maustaste auf das Dock und wählen Sie „Tahoe-Einstellungen“, um zu diesen Optionen zurückzukehren.", pl: "Kliknij dok prawym przyciskiem i wybierz Ustawienia Tahoe, aby wrócić do tych opcji.", ja: "Dock を右クリックして「Tahoe の設定」を選ぶと、いつでもここに戻れます。", pt: "Clique com o botão direito no Dock e escolha as configurações do Tahoe para voltar a tudo isto.", cs: "Klikněte na Dock pravým tlačítkem a zvolte nastavení Tahoe, kdykoli se sem budete chtít vrátit.", fr: "Clic droit sur le Dock puis Réglages Tahoe pour retrouver tout cela.", tr: "Tüm bunlara dönmek için Dock'a sağ tıklayıp Tahoe ayarlarını seçin.", ko: "Dock을 마우스 오른쪽 단추로 클릭하고 Tahoe 설정을 선택하면 언제든 여기로 돌아올 수 있습니다.")),
        (Icon::Camera, Color::BLUE, t!("Print Screen позволяет выбрать область экрана. Нажмите на уведомление после снимка, чтобы сделать пометки.", "Print Screen lets you pick an area. Click the notice that follows to mark the picture up.", ar: "يتيح لك Print Screen اختيار منطقة. انقر على الإشعار الذي يليه للتعليق على الصورة.", zh: "按 Print Screen 选取截图区域，点击截图提示可继续标注。", es: "Impr Pant le deja elegir un área. Haga clic en el aviso que aparece para marcar la imagen.", tw: "按下 Print Screen 可選取擷取區域。通知出現後，按一下通知即可在圖片上加上標記。", uk: "Print Screen дає змогу вибрати область екрана. Натисніть сповіщення після знімка, щоб додати позначки.", de: "Mit der Druck-Taste lässt sich ein Bereich auswählen. Klicken Sie auf die anschließende Benachrichtigung, um Markierungen anzubringen.", pl: "Print Screen pozwala zaznaczyć obszar. Kliknij powiadomienie, które się pojawi, aby nanieść adnotacje na obraz.", ja: "Print Screen で範囲を選べます。続いて出る通知をクリックすると画像に書き込めます。", pt: "Print Screen permite escolher uma área. Clique no aviso que aparece para fazer anotações na imagem.", cs: "Klávesa Print Screen umožní vybrat oblast. Kliknutím na následné oznámení můžete do obrázku kreslit.", fr: "Impr. écran permet de choisir une zone. Cliquez sur la notification qui suit pour annoter l’image.", tr: "Print Screen ile bir alan seçebilirsiniz. Resmin üzerine çizmek için gelen bildirime tıklayın.", ko: "Print Screen을 누르면 영역을 고를 수 있습니다. 이어서 나오는 알림을 클릭하면 그림에 표시할 수 있습니다.")),
        (Icon::Layers, Color::PURPLE, t!("Наведите курсор на приложение на доке, чтобы увидеть его окна, и нажмите на нужное.", "Point at an app on the dock to see its windows, then click the one you want.", ar: "أشِر إلى تطبيق على شريط الإرساء لرؤية نوافذه، ثم انقر على النافذة التي تريدها.", zh: "将鼠标悬停在应用图标上，点击预览即可切换窗口。", es: "Apunte a una aplicación del dock para ver sus ventanas y luego haga clic en la que quiera.", tw: "將滑鼠游標移至 Dock 上的應用程式，即可檢視其視窗；再按一下要切換的視窗。", uk: "Наведіть курсор на програму на доці, щоб побачити її вікна, і натисніть потрібне.", de: "Zeigen Sie auf eine App im Dock, um ihre Fenster zu sehen, und klicken Sie auf das gewünschte.", pl: "Wskaż aplikację w doku, aby zobaczyć jej okna, a potem kliknij to, które chcesz.", ja: "Dock のアプリにポインターを合わせるとウィンドウが表示されるので、開きたいものをクリックします。", pt: "Aponte para um aplicativo no Dock para ver as janelas dele e clique na que quiser.", cs: "Ukažte na aplikaci v Docku, zobrazí se její okna, a klikněte na to, které chcete.", fr: "Pointez une application du Dock pour voir ses fenêtres, puis cliquez sur celle que vous voulez.", tr: "Pencerelerini görmek için Dock'taki bir uygulamanın üzerine gelin, sonra istediğinize tıklayın.", ko: "Dock의 앱을 가리키면 창이 보입니다. 원하는 창을 클릭하세요.")),
        (Icon::Window, Color::TEAL, t!("Нажмите в правый нижний угол экрана, чтобы показать рабочий стол.", "Click the bottom right corner of the screen to show the desktop.", ar: "انقر على الزاوية السفلية اليمنى من الشاشة لإظهار سطح المكتب.", zh: "点击屏幕右下角可显示桌面。", es: "Haga clic en la esquina inferior derecha de la pantalla para mostrar el escritorio.", tw: "按一下螢幕右下角即可顯示桌面。", uk: "Натисніть у правий нижній кут екрана, щоб показати робочий стіл.", de: "Klicken Sie auf die untere rechte Ecke des Bildschirms, um den Desktop anzuzeigen.", pl: "Kliknij prawy dolny róg ekranu, aby pokazać pulpit.", ja: "画面の右下隅をクリックするとデスクトップが表示されます。", pt: "Clique no canto inferior direito da tela para mostrar a área de trabalho.", cs: "Kliknutím do pravého dolního rohu obrazovky zobrazíte plochu.", fr: "Cliquez dans le coin en bas à droite de l’écran pour afficher le Bureau.", tr: "Masaüstünü göstermek için ekranın sağ alt köşesine tıklayın.", ko: "화면 오른쪽 아래 모서리를 클릭하면 바탕 화면이 표시됩니다.")),
        (Icon::Info, Color::ORANGE, t!("Не подошло? Переключите стиль через контекстное меню панели или удалите WinTahoe через WinRust.exe или Параметры Windows -> Установленные приложения.", "Not for you? Switch style from the bar's right-click menu, or uninstall via WinRust.exe or Windows Settings -> Installed apps.", ar: "لا يناسبك؟ بدّل النمط من قائمة النقر بزر الماوس الأيمن على الشريط، أو ألغِ التثبيت عبر WinRust.exe أو إعدادات Windows -> التطبيقات المثبّتة.", zh: "右击停靠栏可切换样式。如需卸载定制版，请使用随附的卸载脚本。", es: "¿No es para usted? Cambie de estilo desde el menú de clic derecho de la barra o desinstale con WinRust.exe o Configuración de Windows -> Aplicaciones instaladas.", tw: "不習慣嗎？可從工作列的右鍵功能表切換樣式，或透過 WinRust.exe 或「Windows 設定 → 已安裝的應用程式」解除安裝。", uk: "Не підійшло? Перемкніть стиль через контекстне меню панелі або видаліть WinTahoe через WinRust.exe чи Параметри Windows -> Інстальовані програми.", de: "Nichts für Sie? Wechseln Sie das Design über das Rechtsklick-Menü der Leiste oder deinstallieren Sie WinTahoe über WinRust.exe oder Windows-Einstellungen -> Installierte Apps.", pl: "Nie dla Ciebie? Zmień styl w menu pod prawym przyciskiem na pasku albo odinstaluj przez WinRust.exe lub Ustawienia Windows -> Zainstalowane aplikacje.", ja: "お好みでない場合は、バーの右クリック メニューでスタイルを切り替えるか、WinRust.exe または Windows の設定 -> インストールされているアプリからアンインストールできます。", pt: "Não gostou? Troque o estilo no menu do botão direito da barra ou desinstale pelo WinRust.exe ou em Configurações do Windows -> Aplicativos instalados.", cs: "Nevyhovuje vám? Změňte styl v místní nabídce panelu, nebo program odinstalujte přes WinRust.exe či Nastavení Windows -> Nainstalované aplikace.", fr: "Ça ne vous plaît pas ? Changez de style par un clic droit sur la barre, ou désinstallez avec WinRust.exe ou Paramètres Windows -> Applications installées.", tr: "Size göre değil mi? Çubuğun sağ tık menüsünden stili değiştirin veya WinRust.exe ya da Windows Ayarları -> Yüklü uygulamalar üzerinden kaldırın.", ko: "마음에 들지 않나요? 막대의 오른쪽 클릭 메뉴에서 스타일을 바꾸거나 WinRust.exe 또는 Windows 설정 -> 설치된 앱에서 제거하세요.")),
    ]
}

/// Which of the three sizes a dock `dock` logical px high is nearest to.
pub(crate) fn size_of(dock: u8) -> usize {
    st::nearest_size(&SIZES.map(|i| st::DOCK_HEIGHTS[i]), dock as f32)
}

/// What a maximized window does, in the user's words.
fn maximized(fill: usize, float: usize) -> &'static str {
    match (fill, float) {
        (0, _) => t!("Развёрнутые окна останавливаются над доком, поэтому он всегда на виду.", "Windows you maximize stop above the dock, so it is always in view.", ar: "النوافذ التي تكبّرها تتوقف فوق شريط الإرساء، فيبقى دائمًا في مرأى العين.", zh: "最大化窗口会停在停靠栏上方，停靠栏始终可见。", es: "Las ventanas que maximiza se detienen encima del dock, así que siempre está a la vista.", tw: "最大化視窗會停留在 Dock 上方，讓 Dock 始終保持可見。", uk: "Розгорнуті вікна зупиняються над доком, тому він завжди на видноті.", de: "Maximierte Fenster enden über dem Dock, sodass es immer zu sehen ist.", pl: "Zmaksymalizowane okna kończą się nad dokiem, więc zawsze go widać.", ja: "最大化したウィンドウは Dock の上で止まるため、Dock は常に見えます。", pt: "As janelas maximizadas param acima do Dock, então ele está sempre à vista.", cs: "Maximalizovaná okna končí nad Dockem, takže je stále vidět.", fr: "Les fenêtres agrandies s’arrêtent au-dessus du Dock : il reste toujours visible.", tr: "Ekranı kaplayan pencereler Dock'un üstünde durur, böylece Dock hep görünür.", ko: "최대화한 창은 Dock 위에서 멈추므로 Dock이 항상 보입니다."),
        (_, 0) => t!("Развёрнутые окна занимают весь экран. Док сворачивается в небольшой выступ у нижнего края: наведите на него, и док поднимется.", "Windows you maximize take the whole screen. The dock folds into a small notch on the bottom edge: point at it and the dock stands up.", ar: "النوافذ التي تكبّرها تشغل الشاشة كلها. وينطوي شريط الإرساء إلى نتوء صغير عند الحافة السفلية: أشِر إليه فيظهر شريط الإرساء.", zh: "最大化窗口会铺满屏幕。停靠栏收至屏幕底边，鼠标悬停时展开。", es: "Las ventanas que maximiza ocupan toda la pantalla. El dock se pliega en una pequeña muesca en el borde inferior: apúntela y el dock se levanta.", tw: "最大化視窗會佔滿整個螢幕。Dock 會收合為螢幕底部的精簡底座：將滑鼠游標移至 Dock 上即可展開。", uk: "Розгорнуті вікна займають увесь екран. Док згортається у невеликий виступ біля нижнього краю: наведіть на нього — і док підніметься.", de: "Maximierte Fenster nehmen den ganzen Bildschirm ein. Das Dock klappt zu einer kleinen Kerbe an der Unterkante: Zeigen Sie darauf, und das Dock klappt hoch.", pl: "Zmaksymalizowane okna zajmują cały ekran. Dok zwija się do małego wcięcia przy dolnej krawędzi: wskaż je, a dok się rozwinie.", ja: "最大化したウィンドウは画面全体を使います。Dock は下端の小さなノッチに折りたたまれ、ポインターを合わせると開きます。", pt: "As janelas maximizadas ocupam a tela inteira. O Dock se recolhe em um pequeno entalhe na borda inferior: aponte para ele e o Dock se levanta.", cs: "Maximalizovaná okna zaberou celou obrazovku. Dock se složí do malého výřezu na spodním okraji: ukažte na něj a zvedne se.", fr: "Les fenêtres agrandies prennent tout l’écran. Le Dock se replie en une petite encoche en bas : pointez-la et il se relève.", tr: "Ekranı kaplayan pencereler tüm ekranı alır. Dock alt kenarda küçük bir çentiğe katlanır: üzerine gelince açılır.", ko: "최대화한 창은 화면 전체를 씁니다. Dock은 아래쪽 가장자리의 작은 노치로 접히고, 가리키면 펼쳐집니다."),
        (_, 1) => t!("Развёрнутые окна занимают весь экран. Док скрывается, пока курсор не коснётся нижнего края экрана.", "Windows you maximize take the whole screen. The dock hides until the pointer reaches the bottom edge.", ar: "النوافذ التي تكبّرها تشغل الشاشة كلها. ويختفي شريط الإرساء حتى يصل المؤشر إلى الحافة السفلية.", zh: "最大化窗口会铺满屏幕。停靠栏自动隐藏，鼠标移至屏幕底边时显示。", es: "Las ventanas que maximiza ocupan toda la pantalla. El dock se oculta hasta que el puntero llega al borde inferior.", tw: "最大化視窗會佔滿整個螢幕。Dock 會完全隱藏，直到滑鼠游標移至螢幕底部邊緣才會顯示。", uk: "Розгорнуті вікна займають увесь екран. Док ховається, доки курсор не торкнеться нижнього краю екрана.", de: "Maximierte Fenster nehmen den ganzen Bildschirm ein. Das Dock ist ausgeblendet, bis der Zeiger die Unterkante erreicht.", pl: "Zmaksymalizowane okna zajmują cały ekran. Dok jest ukryty, dopóki wskaźnik nie dotknie dolnej krawędzi.", ja: "最大化したウィンドウは画面全体を使います。Dock はポインターが下端に触れるまで隠れます。", pt: "As janelas maximizadas ocupam a tela inteira. O Dock fica oculto até o ponteiro alcançar a borda inferior.", cs: "Maximalizovaná okna zaberou celou obrazovku. Dock se skryje, dokud ukazatel nedojede ke spodnímu okraji.", fr: "Les fenêtres agrandies prennent tout l’écran. Le Dock se cache jusqu’à ce que le pointeur atteigne le bas.", tr: "Ekranı kaplayan pencereler tüm ekranı alır. İşaretçi alt kenara ulaşana kadar Dock gizlenir.", ko: "최대화한 창은 화면 전체를 씁니다. 포인터가 아래쪽 가장자리에 닿을 때까지 Dock은 숨겨집니다."),
        _ => t!("Развёрнутые окна занимают весь экран, а док остаётся поверх них.", "Windows you maximize take the whole screen, and the dock stays on top of them.", ar: "النوافذ التي تكبّرها تشغل الشاشة كلها، ويبقى شريط الإرساء فوقها.", zh: "最大化窗口会铺满屏幕，停靠栏始终显示在窗口上方。", es: "Las ventanas que maximiza ocupan toda la pantalla y el dock permanece encima de ellas.", tw: "最大化視窗會佔滿整個螢幕，而 Dock 會持續顯示於上方。", uk: "Розгорнуті вікна займають увесь екран, а док залишається поверх них.", de: "Maximierte Fenster nehmen den ganzen Bildschirm ein, und das Dock bleibt über ihnen.", pl: "Zmaksymalizowane okna zajmują cały ekran, a dok pozostaje nad nimi.", ja: "最大化したウィンドウは画面全体を使い、Dock はその上に残ります。", pt: "As janelas maximizadas ocupam a tela inteira, e o Dock fica por cima delas.", cs: "Maximalizovaná okna zaberou celou obrazovku a Dock zůstane nad nimi.", fr: "Les fenêtres agrandies prennent tout l’écran, et le Dock reste par-dessus.", tr: "Ekranı kaplayan pencereler tüm ekranı alır, Dock da üstlerinde kalır.", ko: "최대화한 창은 화면 전체를 쓰고 Dock은 그 위에 남습니다."),
    }
}

impl Glass {
    pub(crate) fn welcome(&mut self, ctx: &mut Context) {
        let screen = ctx.screen;
        let preview_h = 112.0;
        let body = Rect { min: vec2(16.0, 16.0), max: vec2(screen.max.x - 16.0, screen.max.y - 16.0 - preview_h) };
        let split = (body.min.x + (body.width() - 16.0) * 0.62).round();
        let left = Rect { min: body.min, max: vec2(split, body.max.y) };
        let right = Rect { min: vec2(split + 16.0, body.min.y), max: body.max };

        let logo = self.logo_id;
        let (mut appearance, mut accent, mut search, mut fill) = (self.appearance, self.accent, self.search, self.fill);
        let float = self.float;
        let was = size_of(self.cfg.dock);
        let mut size = was;
        Panel::new("welcome", left).padding(18.0).show(ctx, |ui| {
            ScrollArea::new().show(ui, |ui| {
                ui.horizontal(|ui| {
                    if let Some(id) = logo {
                        ui.image(id, vec2(46.0, 46.0), 0.0);
                        ui.space(4.0);
                    }
                    let w = ui.available_width();
                    ui.vertical(w, |ui| {
                        ui.spacing = 2.0;
                        ui.heading(t!("Добро пожаловать в macOS Tahoe", "Welcome to macOS Tahoe", ar: "مرحبًا بك في macOS Tahoe", zh: "欢迎使用 macOS Tahoe", es: "Bienvenido a macOS Tahoe", tw: "歡迎使用 macOS Tahoe", uk: "Ласкаво просимо до macOS Tahoe", de: "Willkommen bei macOS Tahoe", pl: "Witamy w macOS Tahoe", ja: "macOS Tahoe へようこそ", pt: "Bem-vindo ao macOS Tahoe", cs: "Vítejte v macOS Tahoe", fr: "Bienvenue dans macOS Tahoe", tr: "macOS Tahoe'ya hoş geldiniz", ko: "macOS Tahoe에 오신 것을 환영합니다"));
                        ui.secondary(t!("Пять настроек задают вид дока. Изменения применяются сразу.", "Five choices set up your dock. It changes as you pick.", ar: "خمسة خيارات تُعدّ شريط الإرساء. ويتغيّر أثناء اختيارك.", zh: "调整下面五项设置，立即预览停靠栏效果。", es: "Cinco opciones configuran su dock. Cambia a medida que elige.", tw: "五個選項即可設定您的 Dock，變更會即時套用。", uk: "П'ять налаштувань визначають вигляд дока. Зміни застосовуються одразу.", de: "Fünf Einstellungen richten das Dock ein. Es ändert sich bei jeder Auswahl.", pl: "Pięć wyborów ustawi Twój dok. Zmienia się na bieżąco.", ja: "5 つ選ぶだけで Dock の設定が完了します。選ぶとすぐに反映されます。", pt: "Cinco escolhas configuram o seu Dock. Ele muda conforme você escolhe.", cs: "Dock nastavíte pěti volbami. Mění se hned při výběru.", fr: "Cinq choix règlent votre Dock. Il change au fur et à mesure.", tr: "Beş seçimle Dock'unuz hazır. Siz seçtikçe değişir.", ko: "다섯 가지만 고르면 Dock 설정이 끝납니다. 고르는 대로 바뀝니다."));
                    });
                });
                ui.space(4.0);
                section(ui, t!("Внешний вид", "Look", ar: "المظهر", zh: "外观", es: "Aspecto", tw: "外觀", uk: "Зовнішній вигляд", de: "Aussehen", pl: "Wygląd", ja: "外観", pt: "Aparência", cs: "Vzhled", fr: "Apparence", tr: "Görünüm", ko: "모양"), |ui| {
                    ui.spacing = 4.0;
                    SettingsRow::new(t!("Тема", "Appearance", ar: "المظهر", zh: "主题", es: "Apariencia", tw: "外觀", uk: "Вигляд", de: "Design", pl: "Motyw", ja: "外観", pt: "Aparência", cs: "Vzhled", fr: "Aspect", tr: "Görünüm", ko: "모양")).icon(Icon::Moon, Color::PURPLE).show(ui, |ui| {
                        ui.add(Segmented::new(&mut appearance, &[t!("Светлая", "Light", ar: "فاتح", zh: "浅色", es: "Claro", tw: "淺色", uk: "Світла", de: "Hell", pl: "Jasny", ja: "ライト", pt: "Claro", cs: "Světlý", fr: "Clair", tr: "Açık", ko: "라이트"), t!("Тёмная", "Dark", ar: "داكن", zh: "深色", es: "Oscuro", tw: "深色", uk: "Темна", de: "Dunkel", pl: "Ciemny", ja: "ダーク", pt: "Escuro", cs: "Tmavý", fr: "Sombre", tr: "Koyu", ko: "다크"), t!("Авто", "Auto", ar: "تلقائي", zh: "跟随系统", es: "Automático", tw: "自動", uk: "Авто", de: "Auto", pl: "Auto", ja: "自動", pt: "Auto", cs: "Automaticky", fr: "Auto", tr: "Otomatik", ko: "자동")]).width(280.0));
                    });
                    ui.caption(t!("Режим «Авто» следует светлой или тёмной теме Windows.", "Auto follows the light or dark mode of Windows.", ar: "يتبع الوضع التلقائي وضع Windows الفاتح أو الداكن.", zh: "选择「跟随系统」时，主题随 Windows 的深浅色模式切换。", es: "Automático sigue el modo claro u oscuro de Windows.", tw: "「自動」會跟隨 Windows 的淺色或深色模式。", uk: "Режим «Авто» дотримується світлої або темної теми Windows.", de: "„Auto“ folgt dem hellen oder dunklen Modus von Windows.", pl: "Auto dopasowuje się do jasnego lub ciemnego trybu Windows.", ja: "「自動」は Windows のライト/ダーク モードに従います。", pt: "Automático segue o modo claro ou escuro do Windows.", cs: "Automaticky se řídí světlým nebo tmavým režimem Windows.", fr: "Auto suit le mode clair ou sombre de Windows.", tr: "Otomatik, Windows'un açık veya koyu moduna uyar.", ko: "자동은 Windows의 밝은/어두운 모드를 따릅니다."));
                    ui.separator();
                    SettingsRow::new(t!("Акцент", "Accent", ar: "لون التمييز", zh: "强调色", es: "Énfasis", tw: "強調色", uk: "Акцент", de: "Akzent", pl: "Akcent", ja: "アクセント", pt: "Destaque", fr: "Accent", tr: "Vurgu", ko: "강조색", cs: "Barva zvýraznění")).icon(Icon::Palette, Color::PINK).show(ui, |ui| swatches(ui, &mut accent));
                });
                section(ui, t!("Док", "Dock", ar: "شريط الإرساء", zh: "停靠栏", es: "Dock", tw: "Dock", uk: "Док", de: "Dock", pl: "Dok", ja: "Dock", pt: "Dock", cs: "Dock", fr: "Dock", tr: "Dock", ko: "Dock"), |ui| {
                    ui.spacing = 4.0;
                    SettingsRow::new(t!("Размер", "Size", ar: "الحجم", zh: "大小", es: "Tamaño", tw: "大小", uk: "Розмір", de: "Größe", pl: "Rozmiar", ja: "サイズ", pt: "Tamanho", cs: "Velikost", fr: "Taille", tr: "Boyut", ko: "크기")).icon(Icon::Grid, Color::BLUE).show(ui, |ui| {
                        ui.add(Segmented::new(&mut size, &[t!("Маленький", "Small", ar: "صغير", zh: "小", es: "Pequeña", tw: "小", uk: "Малий", de: "Klein", pl: "Mały", ja: "小", cs: "Malá", tr: "Küçük", ko: "작게", pt: "Pequeno", fr: "Petit"), t!("Средний", "Medium", ar: "متوسط", zh: "中", es: "Media", tw: "中", uk: "Середній", de: "Mittel", pl: "Średni", ja: "中", pt: "Média", fr: "Moyenne", tr: "Orta", cs: "Střední", ko: "보통"), t!("Большой", "Large", ar: "كبير", zh: "大", es: "Grande", tw: "大", uk: "Великий", de: "Groß", pl: "Duży", ja: "大", pt: "Grande", cs: "Velká", tr: "Büyük", ko: "크게", fr: "Grand")]).width(280.0));
                    });
                    ui.separator();
                    SettingsRow::new(t!("Поиск", "Search", ar: "البحث", zh: "搜索", es: "Buscar", tw: "搜尋", uk: "Пошук", de: "Suchen", pl: "Szukaj", ja: "検索", pt: "Pesquisar", cs: "Hledat", fr: "Rechercher", tr: "Ara", ko: "검색")).icon(Icon::Search, Color::ORANGE).show(ui, |ui| {
                        ui.add(Segmented::new(&mut search, &[t!("Выкл", "Off", ar: "إيقاف", zh: "关闭", es: "Desactivado", tw: "關閉", uk: "Вимк", de: "Aus", pl: "Wył.", ja: "オフ", cs: "Vypnuto", fr: "Désactivé", tr: "Kapalı", pt: "Desativado", ko: "끔"), t!("Значок", "Icon", ar: "الأيقونة", zh: "图标", es: "Icono", tw: "圖示", uk: "Значок", de: "Symbol", pl: "Ikona", ja: "アイコン", pt: "Ícone", cs: "Ikona", fr: "Icône", tr: "Simge", ko: "아이콘"), t!("Поле", "Pill", ar: "كبسولة", zh: "搜索框", es: "Píldora", tw: "搜尋列", uk: "Поле", de: "Suchfeld", pl: "Pole", ja: "ピル", pt: "Pílula", fr: "Pastille", tr: "Hap", cs: "Pilulka", ko: "알약형")]).width(280.0));
                    });
                    ui.separator();
                    SettingsRow::new(t!("Развёрнутые окна", "Maximized windows", ar: "النوافذ المكبّرة", zh: "窗口最大化", es: "Ventanas maximizadas", tw: "最大化視窗", uk: "Розгорнуті вікна", de: "Maximierte Fenster", pl: "Zmaksymalizowane okna", ja: "最大化したウィンドウ", pt: "Janelas maximizadas", cs: "Maximalizovaná okna", fr: "Fenêtres agrandies", tr: "Ekranı kaplayan pencereler", ko: "최대화한 창")).icon(Icon::Window, Color::TEAL).show(ui, |ui| {
                        ui.add(Segmented::new(&mut fill, &[t!("Над доком", "Above the dock", ar: "فوق شريط الإرساء", zh: "保留停靠栏", es: "Encima del dock", tw: "停留在 Dock 上方", uk: "Над доком", de: "Über dem Dock", pl: "Nad dokiem", ja: "Dock の上まで", pt: "Acima do Dock", cs: "Nad Dockem", fr: "Au-dessus du Dock", tr: "Dock'un üstünde", ko: "Dock 위까지"), t!("Весь экран", "Whole screen", ar: "الشاشة كلها", zh: "铺满屏幕", es: "Toda la pantalla", tw: "全螢幕", uk: "Весь екран", de: "Ganzer Bildschirm", pl: "Cały ekran", ja: "画面全体", pt: "Tela inteira", cs: "Celá obrazovka", fr: "Tout l’écran", tr: "Tüm ekran", ko: "화면 전체")]).width(280.0));
                    });
                    ui.caption(maximized(fill, float));
                });
            });
        });

        let mut go = None; // Some(true): done, the window closes; Some(false): on to the settings
        Panel::new("welcome-tips", right).padding(18.0).show(ctx, |ui| {
            ui.subheading(t!("Полезно знать", "Good to know", ar: "من المفيد معرفته", zh: "使用技巧", es: "Conviene saber", tw: "實用小提示", uk: "Корисно знати", de: "Gut zu wissen", pl: "Warto wiedzieć", ja: "知っておくと便利", pt: "Bom saber", cs: "Dobré vědět", fr: "Bon à savoir", tr: "Bilmekte fayda var", ko: "알아 두면 좋은 것"));
            ui.space(6.0);
            let w = ui.available_width();
            for (icon, color, text) in tips() {
                ui.horizontal(|ui| {
                    let r = ui.allocate(vec2(28.0, 28.0));
                    {
                        let mut p = ui.painter();
                        p.gradient(r, 8.0, color.lerp(Color::WHITE, 0.14), color, vec2(0.0, 1.0));
                        p.icon(r.center(), 17.0, icon, Color::WHITE);
                    }
                    ui.space(4.0);
                    ui.vertical(w - 44.0, |ui| {
                        ui.label(text);
                    });
                });
                ui.space(8.0);
            }
            let row = Rect { min: vec2(right.min.x + 18.0, right.max.y - 18.0 - 34.0), max: vec2(right.max.x - 18.0, right.max.y - 18.0) };
            let half = ((row.width() - 8.0) / 2.0).floor();
            ui.row_in_rect("go", row, |ui| {
                if ui.add(Button::new(t!("Все настройки", "More settings", ar: "المزيد من الإعدادات", zh: "更多设置", es: "Más ajustes", tw: "更多設定", uk: "Усі параметри", de: "Weitere Einstellungen", pl: "Więcej ustawień", ja: "その他の設定", pt: "Mais configurações", cs: "Další nastavení", fr: "Plus de réglages", tr: "Diğer ayarlar", ko: "추가 설정")).width(half)).clicked() {
                    go = Some(false);
                }
                if ui.add(Button::new(t!("Готово", "Done", ar: "تم", zh: "完成", es: "Listo", tw: "完成", uk: "Готово", de: "Fertig", pl: "Gotowe", ja: "完了", pt: "Concluído", fr: "Terminé", tr: "Tamam", ko: "완료", cs: "Hotovo")).prominent().width(half)).clicked() {
                    go = Some(true);
                }
            });
        });

        (self.appearance, self.accent, self.search, self.fill) = (appearance, accent, search, fill);
        if size != was {
            self.icon = SIZES[size];
            self.cfg.dock = st::DOCK_HEIGHTS[SIZES[size]];
        }
        self.preview(ctx, Rect { min: vec2(screen.min.x, screen.max.y - preview_h), max: screen.max });

        match go {
            Some(true) => {
                self.flush_pending();
                ctx.host_commands.push(HostCommand::Close);
            }
            Some(false) => {
                self.welcome = false;
                ctx.request_relayout();
            }
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_three_sizes_are_sizes_the_settings_offer() {
        // each one a dock the settings also have, with an icon that fits it (7 px of the height stay free)
        for i in SIZES {
            let (icon, dock) = st::dock_sizes(st::DOCK_ICONS[i], st::DOCK_HEIGHTS[i], 0.0);
            assert_eq!((icon, dock), (st::DOCK_ICONS[i] as f32, st::DOCK_HEIGHTS[i] as f32));
        }
        // every size offered is found again
        assert_eq!(size_of(st::DOCK_HEIGHTS[4]), 2);
        assert_eq!(SIZES.map(|i| size_of(st::DOCK_HEIGHTS[i])), [0, 1, 2]);
        assert_eq!((size_of(st::DOCK_HEIGHTS[0]), size_of(st::DOCK_HEIGHTS[3])), (0, 1)); // XS and L of the settings: the nearest of the three
    }

    #[test]
    fn a_first_install_is_greeted_once() {
        assert!(st::welcome_due_of(false, false)); // nothing shown, nothing chosen
        assert!(!st::welcome_due_of(true, false)); // shown
        assert!(!st::welcome_due_of(false, true)); // settings from before the page existed: an update, not a first install
    }

    #[test]
    fn maximized_windows_are_said_as_they_behave() {
        assert!(maximized(0, 0).contains("над доком"));
        assert!(maximized(1, 0).contains("выступ") && maximized(1, 1).contains("скрывается") && maximized(1, 2).contains("поверх них"));
    }
}
