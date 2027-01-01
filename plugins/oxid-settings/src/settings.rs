use crate::accent::swatches;
use crate::{Glass, screens};
use rust_glass::prelude::*;
use winrust_common::style as st;

impl Glass {
    /// The settings: a sidebar, the page it picks and the dock's preview under it.
    pub(crate) fn settings(&mut self, ctx: &mut Context) {
        let screen = ctx.screen;
        // the sidebar
        let side = rect(16.0, 16.0, 200.0, screen.height() - 32.0);
        Panel::new("side", side).padding(14.0).show(ctx, |ui| {
            ui.space(6.0);
            if let Some(id) = self.logo_id {
                ui.image(id, vec2(54.0, 54.0), 0.0);
                ui.space(8.0);
            }
            ui.heading("macOS Tahoe");
            ui.secondary(t!("Liquid Glass для WinTahoe", "Liquid Glass for WinTahoe", ar: "Liquid Glass لـ WinTahoe", zh: "WinTahoe 液态玻璃停靠栏", es: "Vidrio líquido para WinTahoe", tw: "適用於 WinTahoe 的液態玻璃", uk: "Liquid Glass для WinTahoe", de: "Liquid Glass für WinTahoe", pl: "Liquid Glass dla WinTahoe", ja: "WinTahoe の Liquid Glass", pt: "Liquid Glass para a WinTahoe", cs: "Liquid Glass pro WinTahoe", fr: "Liquid Glass pour WinTahoe", tr: "WinTahoe için Liquid Glass", ko: "WinTahoe용 Liquid Glass"));
            ui.space(14.0);
            nav_list(ui, &mut self.page, &[(Icon::Drop, t!("Оформление", "Appearance", ar: "المظهر", zh: "主题", es: "Apariencia", tw: "外觀", uk: "Оформлення", de: "Aussehen", pl: "Wygląd", ja: "外観", pt: "Aparência", cs: "Vzhled", fr: "Aspect", tr: "Görünüm", ko: "모양")), (Icon::Grid, t!("Док", "Dock", ar: "شريط الإرساء", zh: "停靠栏", es: "Dock", tw: "Dock", uk: "Док", de: "Dock", pl: "Dok", ja: "Dock", pt: "Dock", cs: "Dock", fr: "Dock", tr: "Dock", ko: "Dock")), (Icon::Home, t!("Пуск и часы", "Start & Clock", ar: "ابدأ والساعة", zh: "开始菜单与时钟", es: "Inicio y reloj", tw: "開始與時鐘", uk: "Пуск і годинник", de: "Start und Uhr", pl: "Start i zegar", ja: "スタートと時計", pt: "Iniciar e relógio", cs: "Start a hodiny", fr: "Démarrer et horloge", tr: "Başlat ve saat", ko: "시작 및 시계"))]);
            ui.space(10.0);
            if ui.link(t!("Приветствие", "Welcome page", ar: "صفحة الترحيب", zh: "返回欢迎页", es: "Página de bienvenida", tw: "歡迎頁面", uk: "Привітання", de: "Willkommensseite", pl: "Ekran powitalny", ja: "ようこそページ", pt: "Página de boas-vindas", cs: "Uvítací stránka", fr: "Page d’accueil", tr: "Karşılama sayfası", ko: "시작 페이지")).clicked() {
                self.welcome = true;
            }
        });

        let main = Rect { min: vec2(side.max.x + 16.0, 16.0), max: vec2(screen.max.x - 16.0, screen.max.y - 16.0) };
        let preview_h = 150.0;
        let content = Rect { min: main.min, max: vec2(main.max.x, main.max.y - preview_h) };
        let mut cfg = self.cfg;
        if self.font != 3 && st::custom_ui_font().is_some() {
            self.font = 3;
        }
        let (mut tint, mut clarity, mut appearance, mut round, mut font, mut icon, mut accent) = (self.tint, self.clarity, self.appearance, self.round, self.font, self.icon, self.accent);
        let (mut search, mut fill, mut float, mut kbd) = (self.search, self.fill, self.float, self.kbd);
        // the apps to offer: the ones on the dock now, and the ones already chosen
        if let Some(seen) = self.bg.poll_seen() {
            self.seen = seen;
        }
        if !self.shot {
            self.bg.maybe_refresh_seen(std::time::Instant::now(), &self.seen, ctx.waker());
        }
        let mut offer = self.seen.clone();
        for a in &self.apps {
            if !offer.iter().any(|x| &x.0 == a) {
                offer.push((a.clone(), a.trim_end_matches(".exe").to_string()));
            }
        }
        let mut apps = self.apps.clone();
        let page = self.page;
        if page == 2 && self.screens.picked != 0 {
            self.flush_pending();
            self.pick_screen(0); // Start and the clock are one for all bars
            cfg = self.cfg;
            (tint, clarity, appearance, round, icon) = (self.tint, self.clarity, self.appearance, self.round, self.icon);
            (search, fill, float, kbd) = (self.search, self.fill, self.float, self.kbd);
        }
        let (mut picked, mut own, mut parts) = (self.screens.picked, self.screens.own, self.screens.parts);
        let bars = &self.screens.bars;
        let main_bar = picked == 0;
        Panel::new("main", content).padding(18.0).show(ctx, |ui| {
            ScrollArea::new().show(ui, |ui| match page {
                0 | 1 if !main_bar && !own => screens::picker(ui, bars, &mut picked, &mut own),
                0 => {
                    screens::picker(ui, bars, &mut picked, &mut own);
                    section(ui, t!("Материал", "Material", ar: "الخامة", zh: "材质", es: "Material", tw: "材質", uk: "Матеріал", de: "Material", pl: "Materiał", ja: "素材", pt: "Material", cs: "Materiál", fr: "Matière", tr: "Malzeme", ko: "재질"), |ui| {
                        ui.spacing = 4.0;
                        SettingsRow::new(t!("Жидкое стекло", "Liquid Glass", zh: "液态玻璃", es: "Vidrio líquido", tw: "液態玻璃", uk: "Рідке скло", ar: "زجاج سائل", de: "Liquid Glass", pl: "Płynne szkło", ja: "Liquid Glass", pt: "Liquid Glass", cs: "Liquid Glass", fr: "Liquid Glass", tr: "Liquid Glass", ko: "Liquid Glass")).icon(Icon::Drop, Color::TEAL).show(ui, |ui| {
                            ui.add(Toggle::new(&mut cfg.liquid));
                        });
                        ui.separator();
                        SettingsRow::new(t!("Тема", "Appearance", zh: "外观", es: "Apariencia", tw: "外觀", uk: "Вигляд", ar: "المظهر", de: "Design", pl: "Motyw", ja: "外観", pt: "Aparência", cs: "Vzhled", fr: "Aspect", tr: "Görünüm", ko: "모양")).icon(Icon::Moon, Color::PURPLE).show(ui, |ui| {
                            ui.add(Segmented::new(&mut appearance, &[t!("Светлая", "Light", zh: "浅色", es: "Claro", tw: "淺色", uk: "Світла", ar: "فاتح", de: "Hell", pl: "Jasny", ja: "ライト", pt: "Claro", cs: "Světlý", fr: "Clair", tr: "Açık", ko: "라이트"), t!("Тёмная", "Dark", zh: "深色", es: "Oscuro", tw: "深色", uk: "Темна", ar: "داكن", de: "Dunkel", pl: "Ciemny", ja: "ダーク", pt: "Escuro", cs: "Tmavý", fr: "Sombre", tr: "Koyu", ko: "다크"), t!("Авто", "Auto", zh: "自动", es: "Automático", tw: "自動", uk: "Авто", ar: "تلقائي", de: "Auto", pl: "Auto", ja: "自動", pt: "Auto", cs: "Automaticky", fr: "Auto", tr: "Otomatik", ko: "자동")]).width(250.0));
                        });
                        ui.separator();
                        SettingsRow::new(t!("Оттенок", "Tint", zh: "着色", es: "Tinte", tw: "色調", uk: "Відтінок", ar: "الصبغة", de: "Färbung", pl: "Odcień", ja: "色合い", pt: "Tonalidade", cs: "Odstín", fr: "Teinte", tr: "Ton", ko: "색조")).icon(Icon::Layers, Color::INDIGO).show(ui, |ui| {
                            ui.add(Slider::new(&mut tint, 0.0..=1.0).width(200.0));
                        });
                        ui.separator();
                        SettingsRow::new(t!("Прозрачность", "Clarity", ar: "الوضوح", zh: "清晰度", es: "Claridad", tw: "清晰度", uk: "Прозорість", de: "Klarheit", pl: "Przejrzystość", ja: "透明度", pt: "Clareza", cs: "Čirost", fr: "Clarté", tr: "Netlik", ko: "투명도")).icon(Icon::Eye, Color::BLUE).show(ui, |ui| {
                            ui.add(Slider::new(&mut clarity, 0.0..=1.0).width(200.0));
                        });
                        if cfg.liquid {
                            ui.separator();
                            SettingsRow::new(t!("Обновление", "Refresh", zh: "刷新频率", es: "Actualizar", tw: "更新頻率", uk: "Оновлення", ar: "التحديث", de: "Aktualisierung", pl: "Odświeżanie", ja: "最新の情報に更新", pt: "Atualizar", cs: "Aktualizovat", fr: "Actualiser", tr: "Yenile", ko: "새로 고침")).icon(Icon::Layers, Color::GREEN).show(ui, |ui| {
                                const EVERY: [u8; 5] = [0, 1, 2, 5, 10];
                                let was = EVERY.iter().rposition(|&s| s <= cfg.look).unwrap_or(0);
                                let mut pick = was;
                                ui.add(Segmented::new(&mut pick, &[t!("Выкл", "Off", ar: "إيقاف", zh: "关闭", es: "Desactivado", tw: "關閉", uk: "Вимк", de: "Aus", pl: "Wył.", ja: "オフ", cs: "Vypnuto", fr: "Désactivé", tr: "Kapalı", pt: "Desativado", ko: "끔"), t!("1 с", "1 s", ar: "1 ث", zh: "1 秒", es: "1 s", tw: "1 秒", uk: "1 с", de: "1 s", pl: "1 s", ja: "1 秒", pt: "1 s", cs: "1 s", fr: "1 s", tr: "1 sn", ko: "1초"), t!("2 с", "2 s", ar: "2 ث", zh: "2 秒", es: "2 s", tw: "2 秒", uk: "2 с", de: "2 s", pl: "2 s", ja: "2 秒", pt: "2 s", cs: "2 s", fr: "2 s", tr: "2 sn", ko: "2초"), t!("5 с", "5 s", ar: "5 ث", zh: "5 秒", es: "5 s", tw: "5 秒", uk: "5 с", de: "5 s", pl: "5 s", ja: "5 秒", pt: "5 s", cs: "5 s", fr: "5 s", tr: "5 sn", ko: "5초"), t!("10 с", "10 s", ar: "10 ث", zh: "10 秒", es: "10 s", tw: "10 秒", uk: "10 с", de: "10 s", pl: "10 s", ja: "10 秒", pt: "10 s", cs: "10 s", fr: "10 s", tr: "10 sn", ko: "10초")]).width(280.0));
                                if pick != was {
                                    cfg.look = EVERY[pick];
                                }
                            });
                            ui.caption(match cfg.look {
                                0 => t!("Стекло обновляет фон только когда окно появляется, исчезает или двигается под доком.", "The glass looks at what is behind it only when a window comes, goes or moves under the dock.", zh: "仅当停靠栏后方有窗口出现、关闭或移动时，才更新玻璃背景。", es: "El vidrio mira lo que hay detrás solo cuando una ventana aparece, desaparece o se mueve bajo el dock.", tw: "僅在視窗於 Dock 下方開啟、關閉或移動時，液態玻璃才會更新背景。", uk: "Скло оновлює тло лише тоді, коли вікно з'являється, зникає або рухається під доком.", ar: "ينظر الزجاج إلى ما خلفه فقط عندما تأتي نافذة أو تذهب أو تتحرك أسفل شريط الإرساء.", de: "Das Glas aktualisiert den Hintergrund nur, wenn ein Fenster unter dem Dock erscheint, verschwindet oder sich dort bewegt.", pl: "Szkło sprawdza, co jest za nim, tylko gdy okno pojawia się, znika lub przesuwa pod dokiem.", ja: "ウィンドウが Dock の下に来たとき、離れたとき、動いたときだけ、ガラスは背後を見ます。", pt: "O vidro só olha o que está atrás dele quando uma janela chega, sai ou se move sob o Dock.", cs: "Sklo se podívá, co je za ním, jen když se okno pod Dockem objeví, zmizí nebo pohne.", fr: "Le verre ne regarde ce qu’il y a derrière lui que lorsqu’une fenêtre arrive, part ou bouge sous le Dock.", tr: "Cam arkasına yalnızca Dock'un altına bir pencere geldiğinde, gittiğinde veya hareket ettiğinde bakar.", ko: "창이 Dock 아래로 들어오거나 나가거나 움직일 때만 유리가 뒤를 살핍니다."),
                                1 => t!("Стекло обновляет фон каждую секунду, пока под доком есть окно, плавно переходя к новому кадру. Больше всего нагружает процессор.", "The glass looks at what is behind it every second while a window lies under the dock, and blends each look into the next: it never stands still. Uses the most processor time.", zh: "停靠栏后方有窗口时，每秒刷新背景并平滑过渡。此模式占用的处理器资源最多。", es: "El vidrio mira lo que hay detrás cada segundo mientras una ventana está bajo el dock y funde cada mirada con la siguiente: nunca se queda quieto. Es lo que más tiempo de procesador usa.", tw: "當 Dock 下方有視窗時，液態玻璃每秒都會更新背景並平滑過渡至下一個畫面，始終保持動態。此模式耗用最多處理器資源。", uk: "Скло оновлює тло щосекунди, поки під доком є вікно, плавно переходячи до нового кадру. Найбільше навантажує процесор.", ar: "ينظر الزجاج إلى ما خلفه كل ثانية أثناء وجود نافذة أسفل شريط الإرساء، ويمزج كل نظرة في التالية: فلا يثبت أبدًا. ويستهلك أكبر قدر من وقت المعالج.", de: "Das Glas aktualisiert den Hintergrund jede Sekunde, solange ein Fenster unter dem Dock liegt, und blendet fließend zum nächsten Bild über: Es steht nie still. Verbraucht am meisten Prozessorzeit.", pl: "Szkło co sekundę sprawdza, co jest za nim, gdy pod dokiem leży okno, i płynnie przechodzi do nowego obrazu: nigdy nie stoi w miejscu. Zużywa najwięcej czasu procesora.", ja: "ウィンドウが Dock の下にある間、ガラスは毎秒背後を見て連続的になじませます。プロセッサの使用時間が最も多くなります。", pt: "O vidro olha o que está atrás dele a cada segundo enquanto há uma janela sob o Dock e mescla as imagens sem parar. É o que mais usa o processador.", cs: "Sklo se dívá, co je za ním, každou sekundu, když je pod Dockem okno, a plynule obrazy prolíná. Nejvíce zatěžuje procesor.", fr: "Le verre regarde ce qu’il y a derrière lui chaque seconde quand une fenêtre est sous le Dock, et fond chaque image dans la suivante. C’est ce qui utilise le plus le processeur.", tr: "Dock'un altında pencere varken cam her saniye arkasına bakar ve görünümleri durmadan birbirine karıştırır. İşlemciyi en çok bu kullanır.", ko: "Dock 아래에 창이 있으면 유리가 매초 뒤를 살피고 모습을 계속 섞습니다. 프로세서를 가장 많이 씁니다."),
                                _ => t!("Как часто стекло обновляет фон, пока под доком есть окно. Каждый новый кадр плавно проявляется за секунду.", "How often the glass looks at what is behind it while a window lies under the dock. Each new look is blended in over a second.", zh: "停靠栏后方有窗口时，按选定间隔刷新背景。每次刷新会在一秒内平滑过渡。", es: "Cada cuánto mira el vidrio lo que hay detrás mientras una ventana está bajo el dock. Cada nueva mirada se funde durante un segundo.", tw: "當 Dock 下方有視窗時，液態玻璃更新背景的頻率。每次新畫面都會在 1 秒內平滑過渡。", uk: "Як часто скло оновлює фон, доки під доком є вікно. Кожен новий кадр плавно проявляється за секунду.", ar: "كم مرة ينظر الزجاج إلى ما خلفه أثناء وجود نافذة أسفل شريط الإرساء. وتُمزج كل نظرة جديدة تدريجيًا خلال ثانية.", de: "Wie oft das Glas den Hintergrund aktualisiert, während ein Fenster unter dem Dock liegt. Jedes neue Bild wird innerhalb einer Sekunde weich eingeblendet.", pl: "Jak często szkło sprawdza, co jest za nim, gdy pod dokiem leży okno. Każdy nowy obraz pojawia się płynnie w ciągu sekundy.", ja: "ウィンドウが Dock の下にある間、ガラスが背後を見直す間隔です。変化は 1 秒かけてなじませます。", pt: "Com que frequência o vidro olha o que está atrás dele enquanto há uma janela sob o Dock. Cada atualização é mesclada em um segundo.", cs: "Jak často se sklo dívá, co je za ním, když je pod Dockem okno. Každá změna se prolne během sekundy.", fr: "À quelle fréquence le verre regarde ce qu’il y a derrière lui quand une fenêtre est sous le Dock. Chaque changement se fond en une seconde.", tr: "Dock'un altında pencere varken camın arkasına ne sıklıkla baktığı. Her yeni görünüm bir saniyede karışır.", ko: "Dock 아래에 창이 있을 때 유리가 뒤를 다시 살피는 간격입니다. 바뀐 모습은 1초에 걸쳐 섞입니다."),
                            });
                        }
                    });
                    if !main_bar {
                        return; // the accent and the font are one for all bars
                    }
                    section(ui, t!("Акцент", "Accent", ar: "لون التمييز", zh: "强调色", es: "Énfasis", tw: "強調色", uk: "Акцент", de: "Akzent", pl: "Akcent", ja: "アクセント", pt: "Destaque", fr: "Accent", tr: "Vurgu", ko: "강조색", cs: "Barva zvýraznění"), |ui| {
                        ui.horizontal(|ui| swatches(ui, &mut accent));
                    });
                    section(ui, t!("Шрифт", "Font", ar: "الخط", zh: "字体", es: "Fuente", tw: "字型", uk: "Шрифт", de: "Schriftart", pl: "Czcionka", ja: "フォント", pt: "Fonte", cs: "Písmo", fr: "Police", tr: "Yazı tipi", ko: "글꼴"), |ui| {
                        ui.add(Segmented::new(&mut font, &["Inter", "Segoe UI Variable", "Segoe UI", t!("Другой", "Other", ar: "أخرى", zh: "其他", es: "Otros", tw: "其他", uk: "Інший", de: "Sonstige", pl: "Inne", ja: "その他", pt: "Outros", cs: "Ostatní", fr: "Autres", tr: "Diğer", ko: "기타")]).fit());
                        if font == 3 {
                            let name = st::custom_ui_font().unwrap_or_default();
                            if name.is_empty() {
                                ui.caption(t!("Выберите шрифт в настройках WinTahoe (Персонализация → Оформление).", "Choose a custom font in WinTahoe Settings (Personalization → Appearance).", zh: "请在 WinTahoe 设置的“个性化 → 外观”中选择自定义字体。", es: "Elija una fuente personalizada en Configuración de WinTahoe (Personalización → Apariencia).", tw: "請在 WinTahoe 設定（個人化 → 外觀）中選擇自訂字型。", uk: "Виберіть шрифт у налаштуваннях WinTahoe (Персоналізація → Оформлення).", ar: "اختر خطًا مخصصًا في إعدادات WinTahoe (التخصيص → المظهر).", de: "Eigene Schriftart in den WinTahoe-Einstellungen wählen (Personalisierung → Aussehen).", pl: "Wybierz własną czcionkę w Ustawieniach WinTahoe (Personalizacja → Wygląd).", ja: "カスタム フォントは WinTahoe 設定 (個人用設定 → 外観) で選べます。", pt: "Escolha uma fonte personalizada nas Configurações da WinTahoe (Personalização → Aparência).", cs: "Vlastní písmo vyberte v Nastavení WinTahoe (Přizpůsobení → Vzhled).", fr: "Choisissez une autre police dans les Réglages WinTahoe (Personnalisation → Apparence).", tr: "WinTahoe Ayarları'ndan özel bir yazı tipi seçin (Kişiselleştirme → Görünüm).", ko: "WinTahoe 설정(개인 설정 → 모양)에서 사용자 지정 글꼴을 선택하세요."));
                            } else {
                                let note = format!("{}: {name}", t!("Выбрано в настройках WinTahoe", "Selected in WinTahoe Settings", ar: "محدّد في إعدادات WinTahoe", zh: "已在 WinTahoe 设置中选择", es: "Seleccionada en Configuración de WinTahoe", tw: "已於 WinTahoe 設定中選取", uk: "Вибрано в налаштуваннях WinTahoe", de: "In den WinTahoe-Einstellungen gewählt", pl: "Wybrana w Ustawieniach WinTahoe", ja: "WinTahoe 設定で選択済み", pt: "Selecionada nas Configurações da WinTahoe", cs: "Vybráno v Nastavení WinTahoe", fr: "Choisie dans les Réglages WinTahoe", tr: "WinTahoe Ayarları'nda seçili", ko: "WinTahoe 설정에서 선택됨"));
                                ui.caption(&note);
                            }
                        } else {
                            ui.caption(t!("Inter: открытый шрифт, наиболее близкий к шрифту macOS.", "Inter is the open font closest to the Mac's own.", ar: "خط Inter هو الخط المفتوح الأقرب إلى خط Mac نفسه.", zh: "Inter 是一款接近 macOS 系统字体的开源字体。", es: "Inter es la fuente abierta más parecida a la del Mac.", tw: "Inter 是最接近 macOS 內建字型的開放字型。", uk: "Inter: відкритий шрифт, найближчий до шрифту macOS.", de: "Inter ist die quelloffene Schrift, die der Schrift von macOS am nächsten kommt.", pl: "Inter to otwarta czcionka najbardziej zbliżona do tej z Maca.", ja: "Inter は Mac の書体に最も近いオープン フォントです。", pt: "Inter é a fonte aberta mais próxima da do Mac.", cs: "Inter je otevřené písmo nejbližší tomu z Macu.", fr: "Inter est la police libre la plus proche de celle du Mac.", tr: "Inter, Mac'in kendi yazı tipine en yakın açık yazı tipidir.", ko: "Inter는 Mac 글꼴에 가장 가까운 공개 글꼴입니다."));
                        }
                    });
                }
                1 => {
                    screens::picker(ui, bars, &mut picked, &mut own);
                    if !main_bar {
                        screens::parts(ui, &mut parts);
                    }
                    section(ui, t!("Док", "Dock", ar: "شريط الإرساء", zh: "停靠栏", es: "Dock", tw: "Dock", uk: "Док", de: "Dock", pl: "Dok", ja: "Dock", pt: "Dock", cs: "Dock", fr: "Dock", tr: "Dock", ko: "Dock"), |ui| {
                        ui.spacing = 4.0;
                        let mut height = st::nearest_size(&st::DOCK_HEIGHTS, cfg.dock as f32);
                        SettingsRow::new(t!("Размер дока", "Dock size", ar: "حجم شريط الإرساء", zh: "停靠栏大小", es: "Tamaño del dock", tw: "Dock 大小", uk: "Розмір дока", de: "Dockgröße", pl: "Rozmiar doku", ja: "Dock のサイズ", pt: "Tamanho do Dock", cs: "Velikost Docku", fr: "Taille du Dock", tr: "Dock boyutu", ko: "Dock 크기")).icon(Icon::Window, Color::TEAL).show(ui, |ui| {
                            ui.add(Segmented::new(&mut height, &["XS", "S", "M", "L", "XL"]).width(230.0));
                        });
                        cfg.dock = st::DOCK_HEIGHTS[height.min(4)];
                        ui.separator();
                        SettingsRow::new(t!("Размер значков", "Icon size", ar: "حجم الأيقونة", zh: "图标大小", es: "Tamaño de los iconos", tw: "圖示大小", uk: "Розмір значків", de: "Symbolgröße", pl: "Rozmiar ikon", ja: "アイコンのサイズ", pt: "Tamanho dos ícones", fr: "Taille des icônes", tr: "Simge boyutu", ko: "아이콘 크기", cs: "Velikost ikon")).icon(Icon::Grid, Color::BLUE).show(ui, |ui| {
                            ui.add(Segmented::new(&mut icon, &["XS", "S", "M", "L", "XL"]).width(230.0));
                        });
                        ui.caption(t!("Часы и значки состояния подстраиваются под высоту дока. У значков остаётся отступ сверху и снизу, поэтому на небольшом доке они меньше.", "The clock and the status symbols follow the dock size. An icon keeps a little air above and below, so a small dock holds a smaller icon.", ar: "تتبع الساعة ورموز الحالة حجم شريط الإرساء. وتحتفظ الأيقونة بقليل من الفراغ فوقها وأسفلها، لذا يحمل شريط الإرساء الصغير أيقونة أصغر.", zh: "时钟和状态图标会随停靠栏高度调整。图标上下会留出空隙，停靠栏较小时图标也会相应缩小。", es: "El reloj y los símbolos de estado siguen el tamaño del dock. Un icono deja un poco de aire arriba y abajo, así que un dock pequeño lleva un icono más pequeño.", tw: "時鐘與狀態符號會隨 Dock 大小調整。圖示上下會保留間距，因此較小的 Dock 會顯示較小的圖示。", uk: "Годинник і значки стану підлаштовуються під висоту дока. У значків залишається відступ зверху й знизу, тому на невеликому доці вони менші.", de: "Uhr und Statussymbole richten sich nach der Dockgröße. Ein Symbol braucht etwas Luft oben und unten, daher hat ein kleines Dock ein kleineres Symbol.", pl: "Zegar i symbole stanu dopasowują się do rozmiaru doku. Ikona zachowuje trochę miejsca u góry i u dołu, więc mały dok mieści mniejszą ikonę.", ja: "時計と状態アイコンは Dock のサイズに合わせます。アイコンの上下には少し余白があるため、小さい Dock ではアイコンも小さくなります。", pt: "O relógio e os símbolos de status acompanham o tamanho do Dock. O ícone mantém um pequeno espaço acima e abaixo, então um Dock pequeno tem ícones menores.", cs: "Hodiny a stavové symboly se řídí velikostí Docku. Nad ikonou i pod ní zůstává trochu místa, takže malý Dock má menší ikony.", fr: "L’horloge et les symboles d’état suivent la taille du Dock. Une icône garde un peu d’espace en haut et en bas : un petit Dock a donc de plus petites icônes.", tr: "Saat ve durum simgeleri Dock boyutuna uyar. Simgenin üstünde ve altında biraz boşluk kalır, bu yüzden küçük Dock'ta simge de küçük olur.", ko: "시계와 상태 기호는 Dock 크기를 따릅니다. 아이콘 위아래에 약간의 여백이 있어 Dock이 작으면 아이콘도 작아집니다."));
                        ui.separator();
                        SettingsRow::new(t!("Скругление", "Roundness", ar: "الاستدارة", zh: "圆角大小", es: "Redondeo", tw: "圓角", uk: "Заокруглення", de: "Rundung", pl: "Zaokrąglenie", ja: "角の丸み", pt: "Arredondamento", cs: "Zaoblení", fr: "Arrondi", tr: "Yuvarlaklık", ko: "둥글기")).icon(Icon::Window, Color::PURPLE).show(ui, |ui| {
                            ui.add(Slider::new(&mut round, 0.0..=1.0).width(200.0));
                        });
                    });
                    section(ui, t!("Развёрнутые окна", "Maximized apps", zh: "最大化窗口", es: "Aplicaciones maximizadas", tw: "最大化視窗", uk: "Розгорнуті вікна", ar: "التطبيقات المكبّرة", de: "Maximierte Apps", pl: "Zmaksymalizowane okna", ja: "最大化したアプリ", pt: "Aplicativos maximizados", cs: "Maximalizované aplikace", fr: "Applications agrandies", tr: "Ekranı kaplayan uygulamalar", ko: "최대화한 앱"), |ui| {
                        ui.spacing = 4.0;
                        ui.add(Segmented::new(&mut fill, &[t!("Над доком", "With the dock below", zh: "停靠栏下方显示", es: "Con el dock debajo", tw: "停留在 Dock 上方", uk: "Над доком", ar: "مع شريط الإرساء أسفله", de: "Mit Dock darunter", pl: "Z dokiem poniżej", ja: "下に Dock を残す", pt: "Com o Dock embaixo", cs: "S Dockem dole", fr: "Avec le Dock en dessous", tr: "Dock altta", ko: "아래에 Dock 유지"), t!("Во весь экран", "Full screen", zh: "全屏显示", es: "Pantalla completa", tw: "全螢幕", uk: "На весь екран", ar: "ملء الشاشة", de: "Vollbild", pl: "Pełny ekran", ja: "全画面", pt: "Tela cheia", cs: "Celá obrazovka", fr: "Plein écran", tr: "Tam ekran", ko: "전체 화면")]).fit());
                        if !main_bar {
                            return; // the apps and the notch are one for all bars
                        }
                        ui.caption(if fill == 1 { t!("Развёрнутые окна занимают весь экран. Выбранные ниже приложения останавливаются над доком.", "Maximized apps take the whole screen. The apps switched on below keep the dock under them instead.", zh: "最大化窗口默认铺满屏幕。下方单独开启的应用会为停靠栏留出空间。", es: "Las aplicaciones maximizadas ocupan toda la pantalla. Las aplicaciones activadas abajo dejan el dock debajo de ellas.", tw: "最大化視窗會佔滿整個螢幕。下方開啟的應用程式則會改為停留在 Dock 上方。", uk: "Розгорнуті вікна займають увесь екран. Вибрані нижче програми зупиняються над доком.", ar: "تشغل التطبيقات المكبّرة الشاشة كلها. أما التطبيقات المفعّلة أدناه فتُبقي شريط الإرساء أسفلها بدلًا من ذلك.", de: "Maximierte Apps nehmen den ganzen Bildschirm ein. Bei den unten aktivierten Apps bleibt das Dock darunter.", pl: "Zmaksymalizowane aplikacje zajmują cały ekran. Aplikacje włączone poniżej zostawiają pod sobą dok.", ja: "最大化したアプリは画面全体を使います。下でオンにしたアプリは Dock を下に残します。", pt: "Os aplicativos maximizados ocupam a tela inteira. Os ativados abaixo mantêm o Dock embaixo deles.", cs: "Maximalizované aplikace zaberou celou obrazovku. Aplikace zapnuté níže nechají Dock pod sebou.", fr: "Les applications agrandies prennent tout l’écran. Celles activées ci-dessous gardent le Dock en dessous.", tr: "Ekranı kaplayan uygulamalar tüm ekranı kullanır. Aşağıda açılan uygulamalar ise Dock'u altlarında tutar.", ko: "최대화한 앱은 화면 전체를 씁니다. 아래에서 켠 앱은 Dock을 아래에 남겨 둡니다.") } else { t!("Развёрнутые окна останавливаются над доком. Выбранные ниже приложения занимают весь экран.", "Maximized apps stop above the dock. The apps switched on below take the whole screen instead.", zh: "最大化窗口默认停在停靠栏上方。下方单独开启的应用会铺满屏幕。", es: "Las aplicaciones maximizadas se detienen encima del dock. Las aplicaciones activadas abajo ocupan toda la pantalla.", tw: "最大化視窗會停留在 Dock 上方。下方開啟的應用程式則會改為佔滿整個螢幕。", uk: "Розгорнуті вікна зупиняються над доком. Вибрані нижче програми займають увесь екран.", ar: "تتوقف التطبيقات المكبّرة فوق شريط الإرساء. أما التطبيقات المفعّلة أدناه فتشغل الشاشة كلها بدلًا من ذلك.", de: "Maximierte Apps enden über dem Dock. Bei den unten aktivierten Apps nehmen sie stattdessen den ganzen Bildschirm ein.", pl: "Zmaksymalizowane aplikacje kończą się nad dokiem. Aplikacje włączone poniżej zajmują cały ekran.", ja: "最大化したアプリは Dock の上で止まります。下でオンにしたアプリは画面全体を使います。", pt: "Os aplicativos maximizados param acima do Dock. Os ativados abaixo ocupam a tela inteira.", cs: "Maximalizované aplikace končí nad Dockem. Aplikace zapnuté níže zaberou celou obrazovku.", fr: "Les applications agrandies s’arrêtent au-dessus du Dock. Celles activées ci-dessous prennent tout l’écran.", tr: "Ekranı kaplayan uygulamalar Dock'un üstünde durur. Aşağıda açılan uygulamalar ise tüm ekranı kaplar.", ko: "최대화한 앱은 Dock 위에서 멈춥니다. 아래에서 켠 앱은 화면 전체를 씁니다.") });
                        ui.separator();
                        SettingsRow::new(t!("Док поверх полноэкранного окна", "Dock over a full-screen app", zh: "全屏应用上的停靠栏", es: "Dock sobre una aplicación en pantalla completa", tw: "全螢幕視窗上的 Dock", uk: "Док поверх повноекранного вікна", ar: "شريط الإرساء فوق تطبيق بملء الشاشة", de: "Dock über einer Vollbild-App", pl: "Dok nad aplikacją pełnoekranową", ja: "全画面アプリ上の Dock", pt: "Dock sobre um aplicativo em tela cheia", cs: "Dock přes aplikaci na celé obrazovce", fr: "Dock par-dessus une application en plein écran", tr: "Tam ekran uygulama üzerinde Dock", ko: "전체 화면 앱 위의 Dock")).icon(Icon::Eye, Color::TEAL).show(ui, |ui| {
                            ui.add(Segmented::new(&mut float, &[t!("Выступ", "Notch", zh: "底部收起", es: "Muesca", tw: "底座", uk: "Виступ", ar: "النتوء", de: "Notch", pl: "Wcięcie", ja: "ノッチ", pt: "Entalhe", fr: "Encoche", tr: "Çentik", cs: "Výřez", ko: "노치"), t!("Скрыт", "Hides", zh: "自动隐藏", es: "Se oculta", tw: "隱藏", uk: "Приховано", ar: "يختفي", de: "Ausblenden", pl: "Ukryty", ja: "隠れる", pt: "Oculta-se", cs: "Skryje se", fr: "Se cache", tr: "Gizlenir", ko: "숨김"), t!("Поверх", "Stays", zh: "始终显示", es: "Se queda", tw: "保持顯示", uk: "Поверх", ar: "يبقى", de: "Bleibt", pl: "Na wierzchu", ja: "表示したまま", pt: "Permanece", cs: "Zůstává", fr: "Reste", tr: "Kalır", ko: "유지")]).width(280.0));
                        });
                        ui.caption(match float {
                            0 => t!("Док сворачивается в компактный выступ у нижнего края с запущенными приложениями и часами. Наведите на него, чтобы поднять док.", "The dock folds into a small notch on the bottom edge with the running apps and the clock. It stands up when you point at it.", ar: "ينطوي شريط الإرساء إلى نتوء صغير عند الحافة السفلية يضم التطبيقات قيد التشغيل والساعة. ويظهر عند الإشارة إليه.", zh: "停靠栏收至屏幕底边，保留正在运行的应用和时钟。将鼠标移到上面即可展开。", es: "El dock se pliega en una pequeña muesca en el borde inferior con las aplicaciones abiertas y el reloj. Se levanta al apuntarlo.", tw: "Dock 會收合為螢幕底部的精簡底座，顯示執行中的應用程式與時鐘。將滑鼠游標移至 Dock 上即可展開。", uk: "Док згортається в компактний виступ біля нижнього краю із запущеними програмами та годинником. Наведіть на нього, щоб підняти док.", de: "Das Dock zieht sich am unteren Rand zu einer kleinen Notch mit den laufenden Apps und der Uhr zusammen. Es klappt hoch, wenn Sie darauf zeigen.", pl: "Dok zwija się do małego wcięcia przy dolnej krawędzi z uruchomionymi aplikacjami i zegarem. Rozwija się po wskazaniu go myszą.", ja: "Dock は下端の小さなノッチに折りたたまれ、実行中のアプリと時計を表示します。ポインターを合わせると元に戻ります。", pt: "O Dock se recolhe em um pequeno entalhe na borda inferior, com os aplicativos em execução e o relógio. Ele se levanta quando você aponta para ele.", cs: "Dock se složí do malého výřezu na spodním okraji se spuštěnými aplikacemi a hodinami. Když na něj ukážete, zvedne se.", fr: "Le Dock se replie en une petite encoche au bas de l’écran, avec les applications ouvertes et l’horloge. Il se relève quand vous le pointez.", tr: "Dock alt kenarda, çalışan uygulamaları ve saati gösteren küçük bir çentiğe katlanır. Üzerine gelince açılır.", ko: "Dock이 아래쪽 가장자리의 작은 노치로 접히며 실행 중인 앱과 시계를 표시합니다. 가리키면 다시 펼쳐집니다."),
                            1 => t!("Док полностью скрывается, пока курсор не коснётся нижнего края экрана.", "The dock hides completely until the pointer reaches the bottom edge of the screen.", ar: "يختفي شريط الإرساء تمامًا حتى يصل المؤشر إلى الحافة السفلية للشاشة.", zh: "停靠栏完全隐藏，将鼠标移至屏幕底边时显示。", es: "El dock se oculta por completo hasta que el puntero llega al borde inferior de la pantalla.", tw: "Dock 會完全隱藏，直到滑鼠游標移至螢幕底部邊緣才會顯示。", uk: "Док повністю ховається, доки курсор не торкнеться нижнього краю екрана.", de: "Das Dock ist vollständig ausgeblendet, bis der Zeiger die Unterkante des Bildschirms erreicht.", pl: "Dok ukrywa się całkowicie, dopóki wskaźnik nie dotknie dolnej krawędzi ekranu.", ja: "ポインターが画面の下端に触れるまで、Dock は完全に隠れます。", pt: "O Dock fica totalmente oculto até o ponteiro alcançar a borda inferior da tela.", cs: "Dock se úplně skryje, dokud ukazatel nedojede ke spodnímu okraji obrazovky.", fr: "Le Dock se cache entièrement jusqu’à ce que le pointeur atteigne le bas de l’écran.", tr: "İşaretçi ekranın alt kenarına ulaşana kadar Dock tamamen gizlenir.", ko: "포인터가 화면 아래쪽 가장자리에 닿을 때까지 Dock이 완전히 숨겨집니다."),
                            _ => t!("Док остаётся видимым поверх полноэкранных приложений.", "The dock stays visible over full-screen apps.", ar: "يبقى شريط الإرساء ظاهرًا فوق التطبيقات بملء الشاشة.", zh: "停靠栏始终显示在全屏应用上方。", es: "El dock permanece visible sobre las aplicaciones en pantalla completa.", tw: "Dock 會持續顯示於全螢幕應用程式上方。", uk: "Док залишається видимим поверх повноекранних програм.", de: "Das Dock bleibt über Vollbild-Apps sichtbar.", pl: "Dok pozostaje widoczny nad aplikacjami pełnoekranowymi.", ja: "全画面アプリの上でも Dock を表示したままにします。", pt: "O Dock continua visível sobre aplicativos em tela cheia.", cs: "Dock zůstává viditelný i přes aplikace na celé obrazovce.", fr: "Le Dock reste visible par-dessus les applications en plein écran.", tr: "Dock tam ekran uygulamaların üzerinde görünür kalır.", ko: "전체 화면 앱 위에도 Dock이 계속 표시됩니다."),
                        });
                        for (exe, name) in &offer {
                            ui.separator();
                            let mut on = apps.contains(exe);
                            let display_name = match exe.as_str() {
                                "explorer.exe" => t!("Проводник", "File Explorer", zh: "文件资源管理器", es: "Explorador de archivos", tw: "檔案總管", uk: "Провідник", ar: "مستكشف الملفات", de: "Datei-Explorer", pl: "Eksplorator plików", ja: "エクスプローラー", pt: "Explorador de Arquivos", fr: "Explorateur de fichiers", tr: "Dosya Gezgini", cs: "Průzkumník souborů", ko: "파일 탐색기"),
                                "chrome.exe" => t!("Google Chrome", "Google Chrome", zh: "Google Chrome", es: "Google Chrome", tw: "Google Chrome", uk: "Google Chrome", ar: "Google Chrome", de: "Google Chrome", pl: "Google Chrome", ja: "Google Chrome", pt: "Google Chrome", cs: "Google Chrome", fr: "Google Chrome", tr: "Google Chrome", ko: "Google Chrome"),
                                "msedge.exe" => t!("Microsoft Edge", "Microsoft Edge", zh: "Microsoft Edge", es: "Microsoft Edge", tw: "Microsoft Edge", uk: "Microsoft Edge", ar: "Microsoft Edge", de: "Microsoft Edge", pl: "Microsoft Edge", ja: "Microsoft Edge", pt: "Microsoft Edge", cs: "Microsoft Edge", fr: "Microsoft Edge", tr: "Microsoft Edge", ko: "Microsoft Edge"),
                                "notepad.exe" => t!("Блокнот", "Notepad", zh: "记事本", es: "Bloc de notas", tw: "記事本", uk: "Блокнот", ar: "المفكرة", de: "Editor", pl: "Notatnik", ja: "メモ帳", pt: "Bloco de Notas", cs: "Poznámkový blok", fr: "Bloc-notes", tr: "Not Defteri", ko: "메모장"),
                                _ => name.as_str(),
                            };
                            SettingsRow::new(display_name).icon(Icon::Window, if on { Color::BLUE } else { Color::gray(0.45) }).show(ui, |ui| {
                                ui.add(Toggle::new(&mut on));
                            });
                            if on != apps.contains(exe) {
                                if on { apps.push(exe.clone()) } else { apps.retain(|a| a != exe) }
                            }
                        }
                    });
                    section(ui, t!("На доке", "On the dock", ar: "على شريط الإرساء", zh: "停靠栏内容", es: "En el dock", tw: "Dock 項目", uk: "На доці", de: "Auf dem Dock", pl: "W doku", ja: "Dock 上", pt: "No Dock", cs: "Na Docku", fr: "Sur le Dock", tr: "Dock'ta", ko: "Dock에 표시"), |ui| {
                        ui.spacing = 4.0;
                        SettingsRow::new(t!("Поиск", "Search", ar: "البحث", zh: "搜索", es: "Buscar", tw: "搜尋", uk: "Пошук", de: "Suchen", pl: "Szukaj", ja: "検索", pt: "Pesquisar", cs: "Hledat", fr: "Rechercher", tr: "Ara", ko: "검색")).icon(Icon::Search, Color::ORANGE).show(ui, |ui| {
                            ui.add(Segmented::new(&mut search, &[t!("Выкл", "Off", ar: "إيقاف", zh: "关闭", es: "Desactivado", tw: "關閉", uk: "Вимк", de: "Aus", pl: "Wył.", ja: "オフ", cs: "Vypnuto", fr: "Désactivé", tr: "Kapalı", pt: "Desativado", ko: "끔"), t!("Значок", "Icon", ar: "الأيقونة", zh: "图标", es: "Icono", tw: "圖示", uk: "Значок", de: "Symbol", pl: "Ikona", ja: "アイコン", pt: "Ícone", cs: "Ikona", fr: "Icône", tr: "Simge", ko: "아이콘"), t!("Поле", "Pill", ar: "كبسولة", zh: "搜索框", es: "Píldora", tw: "搜尋列", uk: "Поле", de: "Suchfeld", pl: "Pole", ja: "ピル", pt: "Pílula", fr: "Pastille", tr: "Hap", cs: "Pilulka", ko: "알약형")]).width(240.0));
                        });
                        ui.separator();
                        SettingsRow::new(t!("Представление задач и рабочие столы", "Task View and desktops", zh: "任务视图与虚拟桌面", es: "Vista de tareas y escritorios", tw: "工作檢視與虛擬桌面", uk: "Подання завдань і робочі столи", ar: "عرض المهام وأسطح المكتب", de: "Aufgabenansicht und Desktops", pl: "Widok zadań i pulpity", ja: "タスク ビューとデスクトップ", pt: "Visão de Tarefas e áreas de trabalho", cs: "Zobrazení úloh a plochy", fr: "Vue des tâches et bureaux", tr: "Görev Görünümü ve masaüstleri", ko: "작업 보기 및 데스크톱")).icon(Icon::Layers, Color::INDIGO).show(ui, |ui| {
                            ui.add(Toggle::new(&mut cfg.taskview));
                        });
                        ui.separator();
                        SettingsRow::new(t!("Уведомления", "Notifications", ar: "الإشعارات", zh: "通知", es: "Notificaciones", tw: "通知", uk: "Сповіщення", de: "Benachrichtigungen", pl: "Powiadomienia", ja: "通知", pt: "Notificações", fr: "Notifications", tr: "Bildirimler", ko: "알림", cs: "Oznámení")).icon(Icon::Bell, Color::RED).show(ui, |ui| {
                            ui.add(Toggle::new(&mut cfg.bell));
                        });
                        ui.separator();
                        SettingsRow::new(t!("Индикаторы запущенных приложений", "Show running apps", zh: "显示运行中的应用指示点", es: "Mostrar aplicaciones abiertas", tw: "顯示執行中的應用程式指示點", uk: "Індикатори запущених програм", ar: "إظهار التطبيقات قيد التشغيل", de: "Laufende Apps anzeigen", pl: "Wskaźniki uruchomionych aplikacji", ja: "実行中のアプリを表示", pt: "Mostrar aplicativos em execução", cs: "Zobrazit spuštěné aplikace", fr: "Afficher les applications ouvertes", tr: "Çalışan uygulamaları göster", ko: "실행 중인 앱 표시")).icon(Icon::Flash, Color::GREEN).show(ui, |ui| {
                            ui.add(Toggle::new(&mut cfg.dots));
                        });
                    });
                }
                _ => {
                    section(ui, t!("Пуск", "Start", ar: "ابدأ", zh: "开始菜单", es: "Iniciar", tw: "開始", uk: "Пуск", de: "Start", pl: "Start", ja: "スタート", pt: "Iniciar", fr: "Démarrer", tr: "Başlat", ko: "시작", cs: "Start"), |ui| {
                        ui.spacing = 4.0;
                        SettingsRow::new(t!("Быстрый доступ", "Quick access", ar: "الوصول السريع", zh: "快速访问", es: "Acceso rápido", tw: "快速存取", uk: "Швидкий доступ", de: "Schnellzugriff", pl: "Szybki dostęp", ja: "クイック アクセス", pt: "Acesso rápido", cs: "Rychlý přístup", fr: "Accès rapide", tr: "Hızlı erişim", ko: "빠른 액세스")).icon(Icon::Star, Color::YELLOW).show(ui, |ui| {
                            ui.add(Toggle::new(&mut cfg.favorites));
                        });
                        if cfg.favorites {
                            SettingsRow::new(t!("Строки", "Rows", ar: "الصفوف", zh: "显示行数", es: "Filas", tw: "列數", uk: "Рядки", de: "Zeilen", pl: "Wiersze", ja: "行", pt: "Linhas", cs: "Řádky", fr: "Lignes", tr: "Satırlar", ko: "줄")).show(ui, |ui| {
                                let mut rows = (cfg.rows as usize).clamp(1, 4) - 1;
                                ui.add(Segmented::new(&mut rows, &["1", "2", "3", "4"]).width(200.0));
                                cfg.rows = rows as u8 + 1;
                            });
                            SettingsRow::new(t!("Заполнять часто открываемыми приложениями", "Fill up with the apps you open most", ar: "املأه بالتطبيقات التي تفتحها أكثر", zh: "用常用应用补满空位", es: "Rellenar con las aplicaciones que más abre", tw: "以最常使用的應用程式填滿", uk: "Заповнювати часто відкриваними програмами", de: "Mit den am häufigsten geöffneten Apps auffüllen", pl: "Uzupełniaj najczęściej otwieranymi aplikacjami", ja: "よく使うアプリで埋める", pt: "Completar com os aplicativos que você mais abre", cs: "Doplnit nejčastěji otevíranými aplikacemi", fr: "Compléter avec les applications les plus ouvertes", tr: "En çok açtığınız uygulamalarla doldur", ko: "가장 자주 여는 앱으로 채우기")).show(ui, |ui| {
                                ui.add(Toggle::new(&mut cfg.mostused));
                            });
                        }
                        ui.caption(if cfg.mostused {
                            t!("По шесть приложений в строке: закреплённые в Пуске, затем часто открываемые. Если закреплено больше, добавляется строка. Правый клик по плитке закрепляет или открепляет её.", "Six apps a row: the ones pinned to Start, then the ones you open most. More pins than the rows hold add a row. Right-click a tile to pin it or take it off.", zh: "每行显示六个应用，先显示固定到开始菜单的应用，再显示常用应用。固定项超出时会自动增加行数。右击图标即可固定或取消固定。", es: "Seis aplicaciones por fila: las ancladas a Inicio y luego las que más abre. Más ancladas de las que caben en las filas añaden una fila. Haga clic derecho en un mosaico para anclarlo o quitarlo.", tw: "每列顯示六個應用程式：先顯示釘選至「開始」的項目，再顯示最常使用的項目。若釘選數量超過列數上限會自動增加一列。在磚塊上按右鍵可釘選或取消釘選。", uk: "По шість програм у рядку: закріплені в Пуску, а потім ті, що відкриваються найчастіше. Якщо закріплено більше, додається рядок. Правий клік по плитці закріплює або відкріплює її.", ar: "ستة تطبيقات في الصف: المثبّتة في قائمة ابدأ، ثم التي تفتحها أكثر. وإذا زادت المثبّتات عما تتسع له الصفوف أُضيف صف. انقر بزر الماوس الأيمن على مربع لتثبيته أو إزالته.", de: "Sechs Apps pro Zeile: die an Start angehefteten, dann die am häufigsten geöffneten. Sind mehr Apps angeheftet, als in die Zeilen passen, wird eine Zeile hinzugefügt. Rechtsklick auf eine Kachel heftet sie an oder löst sie.", pl: "Sześć aplikacji w wierszu: najpierw przypięte do menu Start, potem najczęściej otwierane. Gdy przypiętych jest więcej, niż mieszczą wiersze, dochodzi kolejny wiersz. Kliknij kafelek prawym przyciskiem, aby go przypiąć lub usunąć.", ja: "1 行に 6 個、ピン留めしたアプリの次によく使うアプリを表示します。行に収まらないピンは行が追加されます。タイルを右クリックするとピン留めや解除ができます。", pt: "Seis aplicativos por linha: os fixados no Iniciar e depois os que você mais abre. Se houver mais fixados do que cabe, uma linha é adicionada. Clique com o botão direito em um bloco para fixá-lo ou removê-lo.", cs: "Šest aplikací v řádku: připnuté k nabídce Start, pak ty, které otevíráte nejčastěji. Pokud se připnuté nevejdou, přibude řádek. Dlaždici připnete nebo odepnete pravým tlačítkem.", fr: "Six applications par ligne : celles épinglées à Démarrer, puis les plus ouvertes. S’il y a plus d’épingles que de place, une ligne s’ajoute. Clic droit sur une vignette pour l’épingler ou la retirer.", tr: "Satır başına altı uygulama: önce Başlat'a sabitlenenler, sonra en çok açtıklarınız. Satırlara sığmayan sabitlemeler yeni satır ekler. Sabitlemek veya kaldırmak için kutucuğa sağ tıklayın.", ko: "한 줄에 앱 6개: 시작에 고정한 앱 다음에 가장 자주 여는 앱이 옵니다. 고정한 앱이 많으면 줄이 추가됩니다. 타일을 마우스 오른쪽 단추로 클릭하면 고정하거나 뺄 수 있습니다.")
                        } else {
                            t!("По шесть приложений в строке: только закреплённые в Пуске. Если закреплено больше, добавляется строка. Правый клик по приложению в списке закрепляет его.", "Six apps a row: only the ones pinned to Start. More pins than the rows hold add a row. Right-click an app in the list to pin it.", zh: "每行显示六个应用，仅显示固定到开始菜单的应用。固定项超出时会自动增加行数。右击列表中的应用即可固定。", es: "Seis aplicaciones por fila: solo las ancladas a Inicio. Más ancladas de las que caben en las filas añaden una fila. Haga clic derecho en una aplicación de la lista para anclarla.", tw: "每列顯示六個應用程式：僅顯示釘選至「開始」的項目。若釘選數量超過列數上限會自動增加一列。在清單中的應用程式按右鍵即可釘選。", uk: "По шість програм у рядку: лише закріплені в Пуску. Якщо закріплено більше, додається рядок. Правий клік по програмі у списку закріплює її.", ar: "ستة تطبيقات في الصف: المثبّتة في قائمة ابدأ فقط. وإذا زادت المثبّتات عما تتسع له الصفوف أُضيف صف. انقر بزر الماوس الأيمن على تطبيق في القائمة لتثبيته.", de: "Sechs Apps pro Zeile: nur die an Start angehefteten. Sind mehr Apps angeheftet, als in die Zeilen passen, wird eine Zeile hinzugefügt. Rechtsklick auf eine App in der Liste heftet sie an.", pl: "Sześć aplikacji w wierszu: tylko przypięte do menu Start. Gdy przypiętych jest więcej, niż mieszczą wiersze, dochodzi kolejny wiersz. Kliknij aplikację na liście prawym przyciskiem, aby ją przypiąć.", ja: "1 行に 6 個、スタートにピン留めしたアプリだけを表示します。行に収まらない分は行が追加されます。一覧のアプリを右クリックするとピン留めできます。", pt: "Seis aplicativos por linha: só os fixados no Iniciar. Se houver mais do que cabe, uma linha é adicionada. Clique com o botão direito em um aplicativo da lista para fixá-lo.", cs: "Šest aplikací v řádku: jen ty připnuté k nabídce Start. Pokud se nevejdou, přibude řádek. Aplikaci připnete pravým tlačítkem v seznamu.", fr: "Six applications par ligne : seulement celles épinglées à Démarrer. S’il y en a plus, une ligne s’ajoute. Clic droit sur une application de la liste pour l’épingler.", tr: "Satır başına altı uygulama: yalnızca Başlat'a sabitlenenler. Satırlara sığmayan sabitlemeler yeni satır ekler. Sabitlemek için listedeki uygulamaya sağ tıklayın.", ko: "한 줄에 앱 6개: 시작에 고정한 앱만 표시합니다. 줄에 다 들어가지 않으면 줄이 추가됩니다. 고정하려면 목록에서 앱을 마우스 오른쪽 단추로 클릭하세요.")
                        });
                        ui.separator();
                        SettingsRow::new(t!("Кнопка экранной клавиатуры", "On-screen keyboard button", ja: "スクリーンキーボードボタン", pt: "Botão de teclado virtual", zh: "屏幕键盘按钮", cs: "Tlačítko klávesnice na obrazovce", es: "Botón de teclado en pantalla", de: "Bildschirmtastatur-Taste", fr: "Bouton du clavier visuel", tr: "Ekran klavyesi düğmesi", tw: "螢幕小鍵盤按鈕", ko: "화상 키보드 버튼", uk: "Кнопка екранної клавіатури", ar: "زر لوحة المفاتيح على الشاشة", pl: "Przycisk klawiatury ekranowej")).icon(Icon::Search, Color::TEAL).show(ui, |ui| {
                            ui.add(Segmented::new(&mut kbd, &[t!("Авто", "Auto", ja: "自動", pt: "Automático", zh: "自动", cs: "Automaticky", es: "Automático", de: "Auto", fr: "Auto", tr: "Otomatik", tw: "自動", ko: "자동", uk: "Авто", ar: "تلقائي", pl: "Auto"), t!("Всегда", "Always", ja: "常に表示", pt: "Sempre", zh: "始终显示", cs: "Vždy", es: "Siempre", de: "Immer", fr: "Toujours", tr: "Her zaman", tw: "一律顯示", ko: "항상", uk: "Завжди", ar: "دائمًا", pl: "Zawsze"), t!("Никогда", "Never", ja: "表示しない", pt: "Nunca", zh: "从不显示", cs: "Nikdy", es: "Nunca", de: "Nie", fr: "Jamais", tr: "Asla", tw: "永不顯示", ko: "안 함", uk: "Ніколи", ar: "أبدًا", pl: "Nigdy")]).width(240.0));
                        });
                    });
                    section(ui, t!("Список приложений", "App list", ar: "قائمة التطبيقات", zh: "应用列表", es: "Lista de aplicaciones", tw: "應用程式清單", uk: "Список програм", de: "App-Liste", pl: "Lista aplikacji", ja: "アプリ一覧", pt: "Lista de aplicativos", cs: "Seznam aplikací", fr: "Liste des applications", tr: "Uygulama listesi", ko: "앱 목록"), |ui| {
                        ui.spacing = 4.0;
                        SettingsRow::new(t!("Недавние приложения сверху", "Recent apps first", zh: "最近使用的应用优先", es: "Aplicaciones recientes primero", tw: "優先顯示最近使用的應用程式", uk: "Нещодавні програми згори", ar: "التطبيقات الحديثة أولًا", de: "Zuletzt genutzte Apps zuerst", pl: "Najpierw ostatnie aplikacje", ja: "最近のアプリを先に", pt: "Aplicativos recentes primeiro", cs: "Nejprve poslední aplikace", fr: "Applications récentes en premier", tr: "Önce son uygulamalar", ko: "최근 앱 먼저")).icon(Icon::Layers, Color::BLUE).show(ui, |ui| {
                            let mut pick = match cfg.recent { 0 => 0, 1..=4 => 1, 5..=6 => 2, _ => 3 };
                            ui.add(Segmented::new(&mut pick, &[t!("Выкл", "Off", ar: "إيقاف", zh: "关闭", es: "Desactivado", tw: "關閉", uk: "Вимк", de: "Aus", pl: "Wył.", ja: "オフ", cs: "Vypnuto", fr: "Désactivé", tr: "Kapalı", pt: "Desativado", ko: "끔"), "4", "6", "8"]).width(200.0));
                            cfg.recent = [0, 4, 6, 8][pick];
                        });
                        ui.caption(if cfg.recent == 0 { t!("Список идёт по алфавиту.", "The list runs from A to Z.", zh: "应用列表按字母顺序排列。", es: "La lista va de la A a la Z.", tw: "清單會依字母順序排列。", uk: "Список іде за абеткою.", ar: "تمتد القائمة من A إلى Z.", de: "Die Liste läuft von A bis Z.", pl: "Lista jest ułożona od A do Z.", ja: "一覧は A から Z の順です。", pt: "A lista vai de A a Z.", cs: "Seznam je od A do Z.", fr: "La liste va de A à Z.", tr: "Liste A'dan Z'ye sıralanır.", ko: "목록은 A부터 Z 순서입니다.") } else { t!("Сначала идут недавно установленные приложения (пока вы их не откроете), затем последние открытые. Остальные по алфавиту.", "Apps you just installed lead the list until you open them, then the ones you used last. The rest follows from A to Z.", zh: "尚未打开过的新安装应用排在最前，其次是最近使用的应用，其余应用按字母顺序排列。", es: "Las aplicaciones recién instaladas encabezan la lista hasta que las abre; luego, las usadas por última vez. El resto sigue de la A a la Z.", tw: "剛安裝的應用程式會排在最前面（直到開啟為止），其次是最近使用的項目，其餘則依字母順序排列。", uk: "Спочатку йдуть нещодавно встановлені програми (поки ви їх не відкриєте), далі — останні відкриті. Решта — за абеткою.", ar: "التطبيقات التي ثبّتّها للتو تتصدّر القائمة حتى تفتحها، ثم التي استخدمتها أخيرًا. ويلي الباقي من A إلى Z.", de: "Kürzlich installierte Apps stehen oben in der Liste, bis Sie sie öffnen, danach die zuletzt genutzten. Der Rest folgt von A bis Z.", pl: "Świeżo zainstalowane aplikacje są na początku listy, dopóki ich nie otworzysz, potem ostatnio używane. Reszta jest ułożona od A do Z.", ja: "インストールしたばかりのアプリは開くまで先頭に表示され、その次に最近使ったアプリが並びます。残りは A から Z の順です。", pt: "Os aplicativos recém-instalados ficam no topo até você abri-los, depois vêm os usados por último. O resto segue de A a Z.", cs: "Nově nainstalované aplikace jsou první, dokud je neotevřete, pak následují naposledy použité. Zbytek je od A do Z.", fr: "Les applications que vous venez d’installer sont en tête jusqu’à leur ouverture, puis viennent les dernières utilisées. Le reste suit de A à Z.", tr: "Yeni yüklediğiniz uygulamalar siz açana kadar listenin başında durur, ardından son kullandıklarınız gelir. Gerisi A'dan Z'ye sıralanır.", ko: "방금 설치한 앱은 열 때까지 맨 앞에 오고, 그다음은 최근에 사용한 앱입니다. 나머지는 A부터 Z 순서입니다.") });
                        ui.separator();
                        SettingsRow::new(t!("Магазин модов", "Mod store", ar: "متجر الإضافات", zh: "模组商店", es: "Tienda de mods", tw: "模組商店", uk: "Магазин модів", de: "Mod-Store", pl: "Sklep z modami", ja: "MOD ストア", pt: "Loja de mods", fr: "Boutique de mods", tr: "Mod mağazası", cs: "Obchod s mody", ko: "모드 스토어")).icon(Icon::Download, Color::PURPLE).show(ui, |ui| {
                            ui.add(Toggle::new(&mut cfg.store));
                        });
                        ui.caption(t!("Строка магазина модов WinTahoe вверху меню Пуск. Требует поиск WinTahoe.", "A row for WinTahoe's mod store at the top of Start. It needs WinTahoe's search.", ar: "صف لمتجر إضافات WinTahoe أعلى ابدأ. يحتاج إلى بحث WinTahoe.", zh: "在开始菜单顶部显示一行 WinTahoe 模组商店入口。需要安装 WinTahoe 搜索。", es: "Una fila para la tienda de mods de WinTahoe en la parte superior de Inicio. Necesita la búsqueda de WinTahoe.", tw: "在「開始」頂端顯示 WinTahoe 模組商店列。需搭配 WinTahoe 搜尋使用。", uk: "Рядок крамниці модів WinTahoe угорі меню «Пуск». Потребує пошуку WinTahoe.", de: "Eine Zeile für den Mod-Store von WinTahoe oben in Start. Er benötigt die WinTahoe-Suche.", pl: "Wiersz sklepu z modami WinTahoe na górze menu Start. Wymaga wyszukiwarki WinTahoe.", ja: "スタートの一番上に WinTahoe の MOD ストアの行を表示します。WinTahoe の検索が必要です。", pt: "Uma linha para a loja de mods da WinTahoe no topo do Iniciar. Requer a pesquisa da WinTahoe.", cs: "Řádek obchodu s mody WinTahoe v horní části nabídky Start. Vyžaduje vyhledávání WinTahoe.", fr: "Une ligne pour la boutique de mods de WinTahoe en haut de Démarrer. Elle nécessite la recherche de WinTahoe.", tr: "Başlat'ın üstünde WinTahoe mod mağazası için bir satır. WinTahoe araması gerekir.", ko: "시작 맨 위에 WinTahoe 모드 스토어 줄을 표시합니다. WinTahoe 검색이 필요합니다."));
                    });
                    section(ui, t!("Боковой список", "Side list", ar: "القائمة الجانبية", zh: "侧边栏", es: "Lista lateral", tw: "側邊清單", uk: "Бічний список", de: "Seitenliste", pl: "Lista boczna", ja: "サイド リスト", pt: "Lista lateral", cs: "Boční seznam", fr: "Liste latérale", tr: "Yan liste", ko: "옆 목록"), |ui| {
                        ui.spacing = 4.0;
                        SettingsRow::new(t!("Папки и инструменты рядом со списком", "Places and tools beside the list", zh: "在列表旁显示常用位置和工具", es: "Lugares y herramientas junto a la lista", tw: "清單旁的資料夾與工具", uk: "Теки й інструменти поруч зі списком", ar: "الأماكن والأدوات بجانب القائمة", de: "Orte und Werkzeuge neben der Liste", pl: "Miejsca i narzędzia obok listy", ja: "一覧の横に置く場所とツール", pt: "Locais e ferramentas ao lado da lista", cs: "Místa a nástroje vedle seznamu", fr: "Emplacements et outils à côté de la liste", tr: "Listenin yanındaki yerler ve araçlar", ko: "목록 옆의 위치 및 도구")).icon(Icon::Folder, Color::TEAL).show(ui, |ui| {
                            let mut on = cfg.links != 0;
                            ui.add(Toggle::new(&mut on));
                            if on != (cfg.links != 0) {
                                cfg.links = if on { st::START_LINKS_DEFAULT } else { 0 };
                            }
                        });
                        if cfg.links != 0 {
                            let half = st::START_LINKS.len().div_ceil(2);
                            let mut links = cfg.links;
                            ui.grid(2, 16.0, |ui, col| {
                                for (i, link) in st::START_LINKS.iter().enumerate().filter(|(i, _)| (*i >= half) == (col == 1)) {
                                    let mut on = links & (1 << i) != 0;
                                    ui.checkbox(&mut on, winrust_common::tables::extra(link.2, t!(link.1, link.2, ja: link.3, pt: link.4, zh: link.5)));
                                    links = links & !(1 << i) | (on as u32) << i;
                                }
                            });
                            cfg.links = links;
                            ui.caption(t!("Показываются в этом порядке. В Пуске помещается десять пунктов. Во время ввода их заменяют результаты поиска.", "Shown in this order. Start has room for ten. Search results take their place while you type.", zh: "按此顺序显示。开始菜单最多容纳十项。输入时，这些项目会被搜索结果替代。", es: "Se muestran en este orden. Inicio tiene sitio para diez. Los resultados de búsqueda ocupan su lugar mientras escribe.", tw: "依此順序顯示。「開始」最多可容納十個項目，輸入時會由搜尋結果取代。", uk: "Показуються в цьому порядку. У Пуску вміщується десять пунктів. Під час введення їх замінюють результати пошуку.", ar: "تُعرض بهذا الترتيب. تتسع قائمة ابدأ لعشرة. وتحل نتائج البحث محلها أثناء الكتابة.", de: "In dieser Reihenfolge angezeigt. In Start ist Platz für zehn. Bei der Eingabe nehmen Suchergebnisse ihren Platz ein.", pl: "Wyświetlane w tej kolejności. W menu Start mieści się dziesięć. Podczas pisania zastępują je wyniki wyszukiwania.", ja: "この順に表示されます。スタートには 10 個まで置けます。入力中は検索結果が代わりに表示されます。", pt: "Mostrados nesta ordem. O Iniciar tem espaço para dez. Os resultados da pesquisa ocupam o lugar deles enquanto você digita.", cs: "Zobrazují se v tomto pořadí. Do nabídky Start se jich vejde deset. Při psaní je nahradí výsledky hledání.", fr: "Affichés dans cet ordre. Démarrer peut en contenir dix. Les résultats de recherche les remplacent pendant la saisie.", tr: "Bu sırayla gösterilir. Başlat'ta on tanesine yer var. Siz yazarken yerlerini arama sonuçları alır.", ko: "이 순서대로 표시됩니다. 시작에는 10개까지 들어갑니다. 입력하는 동안에는 검색 결과가 대신 표시됩니다."));
                        }
                    });
                    section(ui, t!("Часы", "Clock", ar: "الساعة", zh: "时钟", es: "Reloj", tw: "時鐘", uk: "Годинник", de: "Uhr", pl: "Zegar", ja: "時計", pt: "Relógio", cs: "Hodiny", fr: "Horloge", tr: "Saat", ko: "시계"), |ui| {
                        ui.spacing = 4.0;
                        SettingsRow::new(t!("Показывать секунды", "Show seconds", ar: "إظهار الثواني", zh: "显示秒数", es: "Mostrar segundos", tw: "顯示秒數", uk: "Показувати секунди", de: "Sekunden anzeigen", pl: "Pokaż sekundy", ja: "秒を表示", pt: "Mostrar segundos", fr: "Afficher les secondes", tr: "Saniyeleri göster", ko: "초 표시", cs: "Zobrazovat sekundy")).icon(Icon::Calendar, Color::RED).show(ui, |ui| {
                            ui.add(Toggle::new(&mut cfg.seconds));
                        });
                    });
                }
            });
        });
        (self.screens.picked, self.screens.own, self.screens.parts) = (picked, own, parts);
        self.cfg = cfg;
        (self.tint, self.clarity, self.appearance, self.round, self.font, self.icon, self.accent) = (tint, clarity, appearance, round, font, icon, accent);
        (self.search, self.fill, self.float, self.kbd) = (search, fill, float, kbd);
        if apps != self.apps {
            st::set_dock_apps(&apps);
            self.apps = apps;
        }

        let area = Rect { min: vec2(main.min.x, main.max.y - preview_h), max: main.max };
        self.preview(ctx, area);
    }
}
