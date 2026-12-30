//! The picture around the changelog: the mark, what this PC gets, the footer with the button and the progress.
use super::*;

pub(super) const LATER: usize = 1;
pub(super) const GO: usize = 0;
const LEFT: f32 = 40.0;
const RIGHT: f32 = 360.0;
const BLUE: u32 = rgb(10, 132, 255);

/// The words of the main button; None: it is not there.
pub(super) fn main_button(s: &Step) -> Option<&'static str> {
    match s {
        Step::Found => Some(t!("Обновить", "Update", ar: "تحديث", ja: "更新", pt: "Atualizar", zh: "更新", es: "Actualizar", de: "Aktualisieren", fr: "Mettre à jour", tr: "Güncelle", tw: "更新", uk: "Оновити", pl: "Aktualizuj", cs: "Aktualizace", ko: "업데이트")),
        Step::Latest | Step::Done => Some(t!("Готово", "Done", ar: "تم", ja: "完了", pt: "Concluído", zh: "完成", es: "Listo", de: "Fertig", fr: "Terminé", tr: "Bitti", tw: "完成", uk: "Готово", pl: "Gotowe", ko: "완료", cs: "Hotovo")),
        Step::Failed(_) => Some(t!("Повторить", "Try Again", ar: "إعادة المحاولة", ja: "もう一度試す", pt: "Tentar de novo", zh: "重试", es: "Reintentar", de: "Erneut versuchen", fr: "Réessayer", tr: "Yeniden dene", tw: "重試", uk: "Повторити", pl: "Spróbuj ponownie", cs: "Zkusit znovu", ko: "다시 시도")),
        Step::Looking | Step::Working(_) => None,
    }
}

pub(super) fn later(s: &Step) -> bool {
    matches!(s, Step::Found | Step::Failed(_))
}

fn headline(s: &State) -> String {
    let v = s.feed.as_ref().map(|f| f.version.as_str()).unwrap_or_default();
    match &s.step {
        Step::Looking => t!("Поиск обновлений…", "Looking for an update…", ar: "جارٍ البحث عن تحديث…", ja: "更新を探しています…", pt: "Procurando atualização…", zh: "正在查找更新…", es: "Buscando una actualización…", de: "Suche nach einem Update …", fr: "Recherche d’une mise à jour…", tr: "Güncelleme aranıyor…", tw: "正在尋找更新…", uk: "Пошук оновлень…", pl: "Szukanie aktualizacji…", cs: "Hledání aktualizace…", ko: "업데이트 찾는 중…").into(),
        Step::Latest => t!("WinTahoe обновлён", "WinTahoe is up to date", ar: "WinTahoe محدّث", ja: "WinTahoe は最新です", pt: "A WinTahoe está atualizada", zh: "WinTahoe 已是最新", es: "WinTahoe está al día", de: "WinTahoe ist aktuell", fr: "WinTahoe est à jour", tr: "WinTahoe güncel", tw: "WinTahoe 已是最新", uk: "WinTahoe оновлено", pl: "WinTahoe jest aktualny", cs: "WinTahoe je aktuální", ko: "WinTahoe가 최신 상태입니다").into(),
        Step::Found => tf!("Доступна WinTahoe {v}", "WinTahoe {v} is here", ar: "WinTahoe {v} متوفر", ja: "WinTahoe {v} が利用できます", pt: "A WinTahoe {v} chegou", zh: "WinTahoe {v} 已发布", es: "WinTahoe {v} ya está aquí", de: "WinTahoe {v} ist da", fr: "WinTahoe {v} est disponible", tr: "WinTahoe {v} hazır", tw: "WinTahoe {v} 已推出", uk: "WinTahoe {v} вже тут", pl: "WinTahoe {v} jest dostępny", cs: "Je tu WinTahoe {v}", ko: "WinTahoe {v}이(가) 나왔습니다"),
        Step::Working(_) => tf!("Обновление до WinTahoe {v}", "Updating to WinTahoe {v}", ar: "جارٍ التحديث إلى WinTahoe {v}", ja: "WinTahoe {v} に更新中", pt: "Atualizando para a WinTahoe {v}", zh: "正在更新到 WinTahoe {v}", es: "Actualizando a WinTahoe {v}", de: "Update auf WinTahoe {v}", fr: "Passage à WinTahoe {v}", tr: "WinTahoe {v} sürümüne güncelleniyor", tw: "正在更新到 WinTahoe {v}", uk: "Оновлення до WinTahoe {v}", pl: "Aktualizacja do WinTahoe {v}", cs: "Aktualizace na WinTahoe {v}", ko: "WinTahoe {v}(으)로 업데이트 중"),
        Step::Done => tf!("WinTahoe {v} установлена", "WinTahoe {v} is installed", ar: "تم تثبيت WinTahoe {v}", ja: "WinTahoe {v} をインストールしました", pt: "A WinTahoe {v} está instalada", zh: "WinTahoe {v} 已安装", es: "WinTahoe {v} está instalado", de: "WinTahoe {v} ist installiert", fr: "WinTahoe {v} est installé", tr: "WinTahoe {v} yüklendi", tw: "WinTahoe {v} 已安裝", uk: "WinTahoe {v} встановлено", pl: "WinTahoe {v} jest zainstalowany", cs: "WinTahoe {v} je nainstalováno", ko: "WinTahoe {v}이(가) 설치되었습니다"),
        Step::Failed(_) => t!("Обновить не удалось", "The update did not work", ar: "لم ينجح التحديث", ja: "更新できませんでした", pt: "A atualização não funcionou", zh: "更新未成功", es: "La actualización no funcionó", de: "Das Update hat nicht geklappt", fr: "La mise à jour n’a pas marché", tr: "Güncelleme başarısız oldu", tw: "更新未成功", uk: "Оновити не вдалося", pl: "Aktualizacja się nie udała", cs: "Aktualizace se nezdařila", ko: "업데이트하지 못했습니다").into(),
    }
}

fn below(s: &State) -> String {
    let mine = own();
    match &s.step {
        Step::Failed(e) => e.clone(),
        Step::Looking => String::new(),
        Step::Latest => tf!("Версия {mine}", "Version {mine}", ar: "الإصدار {mine}", ja: "バージョン {mine}", pt: "Versão {mine}", zh: "版本 {mine}", es: "Versión {mine}", fr: "Version {mine}", tr: "Sürüm {mine}", tw: "版本 {mine}", uk: "Версія {mine}", pl: "Wersja {mine}", cs: "Verze {mine}", de: "Version {mine}", ko: "버전 {mine}"),
        Step::Done => t!("Компоненты уже запущены заново. Настройки сохранены.", "The apps have been started again. Your settings are kept.", ar: "أُعيد تشغيل التطبيقات. إعداداتك محفوظة.", ja: "アプリは再起動済みです。設定はそのままです。", pt: "Os apps já foram reiniciados. Suas configurações foram mantidas.", zh: "应用已重新启动，设置已保留。", es: "Las apps ya se han reiniciado. Se conservan los ajustes.", de: "Die Apps wurden neu gestartet. Ihre Einstellungen bleiben.", fr: "Les apps ont redémarré. Les réglages sont conservés.", tr: "Uygulamalar yeniden başlatıldı. Ayarlarınız korundu.", tw: "應用程式已重新啟動，設定已保留。", uk: "Програми запущено знову. Налаштування збережено.", pl: "Aplikacje uruchomiono ponownie. Ustawienia zachowano.", cs: "Aplikace byly znovu spuštěny. Vaše nastavení zůstala.", ko: "앱을 다시 시작했습니다. 설정은 그대로입니다.").into(),
        Step::Found | Step::Working(_) => {
            let mb = s.feed.as_ref().map_or(0, |f| f.installer.size.div_ceil(1 << 20));
            tf!("Установлена версия {mine}  ·  {mb} МБ", "Version {mine} is installed  ·  {mb} MB", ar: "الإصدار المثبّت {mine}  ·  {mb} م.ب", ja: "現在のバージョン {mine}  ·  {mb} MB", pt: "Versão instalada: {mine}  ·  {mb} MB", zh: "已安装版本 {mine}  ·  {mb} MB", es: "Versión instalada: {mine}  ·  {mb} MB", de: "Installiert ist Version {mine}  ·  {mb} MB", fr: "Version installée : {mine}  ·  {mb} Mo", tr: "Yüklü sürüm {mine}  ·  {mb} MB", tw: "已安裝版本 {mine}  ·  {mb} MB", uk: "Встановлено версію {mine}  ·  {mb} МБ", pl: "Zainstalowana wersja {mine}  ·  {mb} MB", cs: "Nainstalovaná verze: {mine}  ·  {mb} MB", ko: "설치된 버전 {mine}  ·  {mb}MB")
        }
    }
}

fn icon(name: &str) -> (&'static str, u32) {
    match name {
        "rust-search" => ("\u{E721}", rgb(110, 114, 124)),
        "topbar" => ("\u{E80A}", rgb(52, 120, 246)),
        "rust-explorer" => ("\u{E8B7}", rgb(50, 173, 230)),
        "rust-settings" => ("\u{E713}", rgb(100, 104, 114)),
        "monitor" => ("\u{E9D9}", rgb(48, 176, 120)),
        "wintools" => ("\u{E70F}", rgb(255, 149, 0)),
        "photoview" => ("\u{E91B}", rgb(255, 55, 95)),
        "wiztree" => ("\u{EDA2}", rgb(175, 82, 222)),
        _ => ("\u{E765}", rgb(52, 199, 89)),
    }
}

/// The app's own tile: the four squares on blue.
unsafe fn mark(ui: &Ui, x: f32, y: f32, d: f32) {
    ui.shape([x, y + 5.0, x + d, y + d + 5.0], d * 0.23, argb(0, 40));
    ui.shape([x, y, x + d, y + d], d * 0.23, argb(rgb(130, 200, 255), 255));
    ui.shape([x, y + 1.5, x + d, y + d], d * 0.23, argb(BLUE, 255));
    let (a, gap) = (d * 0.24, d * 0.045);
    for (i, j) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        let (l, t) = (x + d / 2.0 - a - gap / 2.0 + i * (a + gap), y + d / 2.0 - a - gap / 2.0 + j * (a + gap));
        ui.shape([l, t, l + a, t + a], 2.5, argb(ON_ACCENT, 255));
    }
}

pub(super) unsafe fn picture(ui: &Ui, s: &State, hover: Option<usize>) {
    mark(ui, LEFT, 78.0, 84.0);
    ui.text(&headline(s), [LEFT, 182.0, RIGHT, 250.0], 25.0, 700, ON_ACCENT, DT_LEFT | DT_WORDBREAK | DT_END_ELLIPSIS);
    let red = matches!(s.step, Step::Failed(_));
    ui.text(&below(s), [LEFT, 254.0, RIGHT, if red { 420.0 } else { 296.0 }], 13.5, 400, if red { rgb(255, 214, 208) } else { SOFT }, DT_LEFT | DT_WORDBREAK | DT_END_ELLIPSIS);
    if !s.apps.is_empty() && !red {
        let title = t!("Что обновляется", "What gets updated", ar: "ما سيُحدَّث", ja: "更新されるもの", pt: "O que será atualizado", zh: "将更新的内容", es: "Qué se actualiza", de: "Was aktualisiert wird", fr: "Ce qui est mis à jour", tr: "Güncellenecekler", tw: "將更新的項目", uk: "Що оновлюється", pl: "Co zostanie zaktualizowane", cs: "Co se aktualizuje", ko: "업데이트할 항목");
        ui.text(title, [LEFT, 304.0, RIGHT, 326.0], 12.5, 700, ON_ACCENT, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        for (k, &i) in s.apps.iter().take(9).enumerate() {
            let (sign, colour) = icon(PLUGINS[i].name);
            let y = 332.0 + k as f32 * 31.0;
            ui.shape([LEFT, y, LEFT + 25.0, y + 25.0], 6.5, argb(colour, 255));
            ui.text_in(sign, [LEFT, y, LEFT + 25.0, y + 25.0], 13.0, 400, ON_ACCENT, DT_CENTER | DT_VCENTER | DT_SINGLELINE, winrust_common::style::icon_face());
            ui.text(PLUGINS[i].title.get(), [LEFT + 36.0, y, RIGHT, y + 25.0], 13.5, 600, ON_ACCENT, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        }
    }
    news::paint(ui, s);
    footer(ui, s, hover);
}

unsafe fn footer(ui: &Ui, s: &State, hover: Option<usize>) {
    ui.shape([0.0, DESK_H, WIN_W, WIN_H + 1.0], 0.0, argb(HEAD, 255));
    if let Step::Working(p) = s.step {
        let said = match p {
            Phase::Download(d) => {
                let pct = (d * 100.0) as u32;
                tf!("Загрузка… {pct} %", "Downloading… {pct}%", ar: "جارٍ التنزيل… {pct}%", ja: "ダウンロード中… {pct}%", pt: "Baixando… {pct}%", zh: "正在下载… {pct}%", es: "Descargando… {pct} %", de: "Wird geladen … {pct} %", fr: "Téléchargement… {pct} %", tr: "İndiriliyor… %{pct}", tw: "正在下載… {pct}%", uk: "Завантаження… {pct} %", pl: "Pobieranie… {pct}%", cs: "Stahování… {pct} %", ko: "다운로드 중… {pct}%")
            }
            Phase::Install => t!("Установка…", "Installing…", ar: "جارٍ التثبيت…", ja: "インストール中…", pt: "Instalando…", zh: "正在安装…", es: "Instalando…", de: "Wird installiert …", fr: "Installation…", tr: "Yükleniyor…", tw: "正在安裝…", uk: "Встановлення…", pl: "Instalowanie…", cs: "Instaluji…", ko: "설치 중…").into(),
            Phase::Restart => t!("Перезапуск приложений…", "Starting the apps again…", ar: "جارٍ إعادة تشغيل التطبيقات…", ja: "アプリを再起動中…", pt: "Reiniciando os apps…", zh: "正在重新启动应用…", es: "Reiniciando las apps…", de: "Apps werden neu gestartet …", fr: "Redémarrage des apps…", tr: "Uygulamalar yeniden başlatılıyor…", tw: "正在重新啟動應用程式…", uk: "Перезапуск програм…", pl: "Ponowne uruchamianie aplikacji…", cs: "Opětovné spouštění aplikací…", ko: "앱을 다시 시작하는 중…").into(),
        };
        let t = DESK_H + 41.0;
        ui.text(&said, [LEFT, DESK_H + 14.0, WIN_W - LEFT, DESK_H + 36.0], 13.0, 600, TEXT, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        ui.shape([LEFT, t, WIN_W - LEFT, t + 7.0], 3.5, argb(rgb(72, 72, 76), 255));
        ui.shape([LEFT, t, LEFT + (WIN_W - 2.0 * LEFT) * part(p).max(0.01), t + 7.0], 3.5, argb(BLUE, 255));
        return;
    }
    if s.step == Step::Found {
        ui.text(t!("Настройки сохраняются. Экран может мигнуть.", "Your settings are kept. The screen may flicker.", ar: "تُحفظ إعداداتك. قد تومض الشاشة.", ja: "設定はそのまま残ります。画面が点滅することがあります。", pt: "Suas configurações são mantidas. A tela pode piscar.", zh: "设置会保留。屏幕可能会闪烁。", es: "Se conservan los ajustes. La pantalla puede parpadear.", de: "Ihre Einstellungen bleiben. Der Bildschirm kann flackern.", fr: "Les réglages sont conservés. L’écran peut clignoter.", tr: "Ayarlarınız korunur. Ekran titreyebilir.", tw: "設定會保留。螢幕可能會閃爍。", uk: "Налаштування зберігаються. Екран може блимнути.", pl: "Ustawienia zostaną zachowane. Ekran może mignąć.", cs: "Vaše nastavení zůstanou. Obrazovka může blikat.", ko: "설정은 유지됩니다. 화면이 깜박일 수 있습니다."), [LEFT, DESK_H + 16.0, 560.0, DESK_H + 54.0], 12.5, 400, DIM, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }
    if later(&s.step) {
        button(ui, back_box(), t!("Позже", "Later", ar: "لاحقًا", ja: "後で", pt: "Mais tarde", zh: "稍后", es: "Más tarde", de: "Später", fr: "Plus tard", tr: "Daha sonra", tw: "稍後", uk: "Пізніше", pl: "Później", cs: "Později", ko: "나중에"), 1, hover == Some(LATER));
    }
    if let Some(label) = main_button(&s.step) {
        button(ui, primary_box(), label, 0, hover == Some(GO));
    }
}
