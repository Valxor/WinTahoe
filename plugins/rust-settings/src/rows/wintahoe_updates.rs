//! The page "WinTahoe updates": which version this is, whether a newer one is out, and the button that opens the update
//! window (`WinRust.exe --update`), where the changelog is and where it is installed.
use super::*;
use winrust_common::{install::{PRODUCT, PRODUCT_VERSION}, online};

#[derive(Clone, Default, PartialEq)]
enum Check {
    #[default]
    No, // not in this window: what the last look found is shown
    Busy,
    Done(Option<String>), // the newer version
    Failed(String),
}

static CHECK: std::sync::Mutex<Check> = std::sync::Mutex::new(Check::No);

fn state() -> std::sync::MutexGuard<'static, Check> {
    CHECK.lock().unwrap_or_else(|e| e.into_inner())
}

/// Looks on a worker: the answer takes as long as the connection does.
pub(crate) fn check_updates() {
    if std::mem::replace(&mut *state(), Check::Busy) == Check::Busy {
        return;
    }
    ping();
    std::thread::spawn(|| {
        let r = online::check(PRODUCT_VERSION).map(|f| f.map(|f| f.version));
        *state() = r.map_or_else(Check::Failed, Check::Done);
        ping();
    });
}

/// Opening the page looks once.
pub(crate) fn check_updates_once() {
    if *state() == Check::No {
        check_updates();
    }
}

pub(crate) fn update_daily() -> Option<bool> {
    Some(online::daily())
}

fn up_to_date() -> String {
    t!("Установлена последняя версия", "Up to date", ar: "محدّث", ja: "最新です", pt: "Atualizado", zh: "已是最新", es: "Al día", de: "Aktuell", fr: "À jour", tr: "Güncel", tw: "已是最新版本", ko: "최신 상태", uk: "Встановлено останню версію", pl: "Aktualne", cs: "Aktuální").into()
}

fn said(c: &Check, seen: Option<String>) -> String {
    let newer = |v: &str| tf!("Доступна версия {v}", "Version {v} is available", ar: "الإصدار {v} متوفر", ja: "バージョン {v} が利用できます", pt: "A versão {v} está disponível", zh: "版本 {v} 可用", es: "La versión {v} está disponible", de: "Version {v} ist verfügbar", fr: "La version {v} est disponible", tr: "{v} sürümü hazır", tw: "版本 {v} 可用", uk: "Доступна версія {v}", pl: "Dostępna jest wersja {v}", cs: "K dispozici je verze {v}", ko: "버전 {v} 사용 가능");
    match (c, seen.as_ref()) {
        (Check::Busy, _) => t!("Проверка обновлений…", "Checking for updates…", ar: "جارٍ التحقق من وجود تحديثات…", ja: "更新を確認中…", pt: "Verificando atualizações…", zh: "正在检查更新…", es: "Buscando actualizaciones…", de: "Es wird nach Updates gesucht…", fr: "Recherche de mises à jour…", tr: "Güncellemeler denetleniyor…", tw: "正在檢查更新…", ko: "업데이트 확인 중…", uk: "Перевірка оновлень…", pl: "Sprawdzanie aktualizacji…", cs: "Hledání aktualizací…").into(),
        (Check::Failed(e), _) => e.clone(),
        (Check::Done(Some(v)), _) | (Check::No, Some(v)) => newer(v),
        (Check::Done(None) | Check::No, _) => up_to_date(),
    }
}

pub(crate) fn update_rows() -> Vec<Row> {
    let (now, seen) = (state().clone(), online::last_seen(PRODUCT_VERSION).0);
    let newer = match &now {
        Check::Done(v) => v.clone(),
        _ => seen.clone(),
    };
    let mut rows = vec![
        Row::Header(PRODUCT.into()),
        Row::Info(t!("Установленная версия", "Installed version", ar: "الإصدار المثبّت", ja: "インストール済みバージョン", pt: "Versão instalada", zh: "已安装版本", es: "Versión instalada", de: "Installierte Version", fr: "Version installée", tr: "Kurulu sürüm", tw: "已安裝版本", ko: "설치된 버전", uk: "Встановлена версія", pl: "Zainstalowana wersja", cs: "Nainstalovaná verze").into(), PRODUCT_VERSION.into()),
        Row::Info(t!("Состояние", "Status", ar: "الحالة", ja: "状態", pt: "Status", zh: "状态", es: "Estado", de: "Status", fr: "État", tr: "Durum", tw: "狀態", ko: "상태", uk: "Стан", pl: "Stan", cs: "Stav").into(), said(&now, seen)),
    ];
    if let Some(v) = newer {
        rows.push(Row::Item(tf!("Что нового в {v} и установка…", "See what's new in {v} and install…", ar: "الجديد في {v} والتثبيت…", ja: "{v} の新機能を見てインストール…", pt: "Ver as novidades da {v} e instalar…", zh: "查看 {v} 的新变化并安装…", es: "Ver las novedades de {v} e instalar…", de: "Neues in {v} ansehen und installieren …", fr: "Voir les nouveautés de {v} et installer…", tr: "{v} yeniliklerini gör ve yükle…", tw: "查看 {v} 的新變更並安裝…", uk: "Що нового в {v} і встановлення…", pl: "Zobacz nowości w {v} i zainstaluj…", cs: "Zobrazit novinky ve verzi {v} a nainstalovat…", ko: "{v}의 새로운 기능 보기 및 설치…"), String::new(), Cmd::OpenUpdate));
    }
    if now != Check::Busy {
        rows.push(Row::Item(t!("Проверить обновления", "Check for updates", ar: "التحقق من وجود تحديثات", ja: "更新プログラムのチェック", pt: "Verificar atualizações", zh: "检查更新", es: "Buscar actualizaciones", de: "Nach Updates suchen", fr: "Rechercher des mises à jour", tr: "Güncellemeleri denetle", tw: "檢查更新", ko: "업데이트 확인", uk: "Перевірити оновлення", pl: "Sprawdź aktualizacje", cs: "Vyhledat aktualizace").into(), String::new(), Cmd::CheckUpdate));
    }
    rows.push(Row::Switch(t!("Проверять каждые 4 часа и сообщать", "Check every 4 hours and tell me", ar: "التحقق كل 4 ساعات وإعلامي", ja: "4 時間ごとに確認して知らせる", pt: "Verificar a cada 4 horas e avisar", zh: "每 4 小时检查并通知我", es: "Comprobar cada 4 horas y avisarme", de: "Alle 4 Stunden prüfen und Bescheid geben", fr: "Vérifier toutes les 4 heures et me prévenir", tr: "4 saatte bir denetle ve haber ver", tw: "每 4 小時檢查並通知我", uk: "Перевіряти кожні 4 години й повідомляти", pl: "Sprawdzaj co 4 godziny i powiadamiaj", cs: "Kontrolovat každé 4 hodiny a upozornit mě", ko: "4시간마다 확인하고 알려 주기").into(), update_daily, Op::UpdateDaily));
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_says_what_the_look_found() {
        assert!(said(&Check::Done(Some("9.9".into())), None).contains("9.9"));
        assert!(said(&Check::No, Some("9.8".into())).contains("9.8"), "an earlier look found it");
        assert_eq!(said(&Check::Done(None), Some("9.8".into())), up_to_date());
        assert_eq!(said(&Check::Failed("offline".into()), None), "offline");
    }
}
