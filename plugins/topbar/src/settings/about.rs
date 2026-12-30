//! Bar settings: what is installed, where the project lives and whether a newer release is out (#2484).

use super::*;
use winrust_common::{install, online};

pub(super) const SECTION: usize = 11;
/// Posted to the window when the check for a newer release is over.
pub(super) const CHECKED: u32 = WM_APP + 87;

#[derive(Clone, Debug, PartialEq)]
enum Check {
    No,
    Busy,
    Done(Option<String>), // the newer release
    Failed(String),
}

static CHECK: std::sync::Mutex<Check> = std::sync::Mutex::new(Check::No);

fn check() -> std::sync::MutexGuard<'static, Check> {
    CHECK.lock().unwrap_or_else(|e| e.into_inner())
}

/// What the check says, beside its row.
fn said(c: &Check) -> String {
    match c {
        Check::No => String::new(),
        Check::Busy => t!("Проверка обновлений…", "Checking for updates…", ar: "جارٍ التحقق من وجود تحديثات…", ja: "更新を確認中…", pt: "Verificando atualizações…", zh: "正在检查更新…", es: "Buscando actualizaciones…", de: "Es wird nach Updates gesucht…", fr: "Recherche de mises à jour…", tr: "Güncellemeler denetleniyor…", tw: "正在檢查更新…", ko: "업데이트 확인 중…", uk: "Перевірка оновлень…", pl: "Sprawdzanie aktualizacji…", cs: "Hledání aktualizací…").into(),
        Check::Done(None) => t!("Установлена последняя версия", "This is the latest version", ar: "هذا هو أحدث إصدار", ja: "最新バージョンです", pt: "Esta é a versão mais recente", zh: "已是最新版本", es: "Es la versión más reciente", de: "Dies ist die neueste Version", fr: "C’est la dernière version", tr: "Bu en son sürüm", tw: "已是最新版本", ko: "최신 버전입니다", uk: "Встановлено найновішу версію", pl: "To jest najnowsza wersja", cs: "Toto je nejnovější verze").into(),
        Check::Done(Some(v)) => tf!("Доступно обновление: {v}", "Update available: {v}", ar: "يتوفر تحديث: {v}", ja: "利用可能な更新: {v}", pt: "Atualização disponível: {v}", zh: "有可用更新：{v}", es: "Actualización disponible: {v}", de: "Update verfügbar: {v}", fr: "Mise à jour disponible : {v}", tr: "Güncelleme var: {v}", tw: "有可用更新：{v}", ko: "업데이트 있음: {v}", uk: "Доступне оновлення: {v}", pl: "Dostępna aktualizacja: {v}", cs: "K dispozici je aktualizace: {v}"),
        Check::Failed(e) => e.clone(),
    }
}

/// Asks on a worker: the answer takes as long as the connection does.
fn start() {
    if std::mem::replace(&mut *check(), Check::Busy) == Check::Busy {
        return;
    }
    let h = WIN.get() as usize; // HWND is not Send
    crate::shared::spawn(move || {
        let found = online::check(install::PRODUCT_VERSION).map(|f| f.map(|f| f.version));
        *check() = found.map_or_else(Check::Failed, Check::Done);
        unsafe { PostMessageW(h as HWND, CHECKED, 0, 0) };
    });
}

pub(super) fn rows() -> Vec<Row> {
    const PROJECT: &str = "https://github.com/HuhDept/WinRust"; // what WinTahoe is made from
    let state = check().clone();
    let version = install::PRODUCT_VERSION;
    let copied = t!("Скопировано", "Copied", ar: "نُسخ", ja: "コピーしました", pt: "Copiado", zh: "已复制", es: "Copiado", de: "Kopiert", fr: "Copié", tr: "Kopyalandı", tw: "已複製", ko: "복사됨", uk: "Скопійовано", pl: "Skopiowano", cs: "Zkopírováno");
    let mut v = vec![
        head(install::PRODUCT),
        Row::new(t!("Установленная версия", "Installed version", ar: "الإصدار المثبّت", ja: "インストール済みバージョン", pt: "Versão instalada", zh: "已安装版本", es: "Versión instalada", de: "Installierte Version", fr: "Version installée", tr: "Kurulu sürüm", tw: "已安裝版本", ko: "설치된 버전", uk: "Встановлена версія", pl: "Zainstalowana wersja", cs: "Nainstalovaná verze"), Kind::Action, move |_| {
            if unsafe { super::hist::set_text(WIN.get(), version) } { COPIED.set(Some(0)) }
        }).hint(if COPIED.get() == Some(0) { copied } else { version }),
        Row::new(t!("Скопировать лицензии значков", "Copy icon licenses", ar: "نسخ تراخيص الأيقونات", ja: "アイコンのライセンスをコピー", pt: "Copiar licenças dos ícones", zh: "复制图标许可证", es: "Copiar licencias de iconos", de: "Symbollizenzen kopieren", fr: "Copier les licences des icônes", tr: "Simge lisanslarını kopyala", tw: "複製圖示授權", ko: "아이콘 라이선스 복사", uk: "Скопіювати ліцензії значків", pl: "Kopiuj licencje ikon", cs: "Kopírovat licence ikon"), Kind::Action, |_| {
            if unsafe { super::hist::set_text(WIN.get(), include_str!("../status/system-icons-NOTICES.txt")) } { COPIED.set(Some(1)) }
        }).hint(if COPIED.get() == Some(1) { copied } else { "" }),
        Row::new(t!("Проект на GitHub", "The project on GitHub", ar: "المشروع على GitHub", ja: "GitHub のプロジェクト", pt: "O projeto no GitHub", zh: "GitHub 上的项目", es: "El proyecto en GitHub", de: "Das Projekt auf GitHub", fr: "Le projet sur GitHub", tr: "GitHub'daki proje", tw: "GitHub 上的專案", ko: "GitHub 프로젝트", uk: "Проєкт на GitHub", pl: "Projekt na GitHubie", cs: "Projekt na GitHubu"), Kind::Action, |_| unsafe { crate::open(&wide(PROJECT)) }).hint(PROJECT.trim_start_matches("https://")),
    ];
    if online::available() {
        v.push(Row::new(t!("Проверить наличие обновлений", "Check for updates", ar: "التحقق من وجود تحديثات", ja: "更新プログラムのチェック", pt: "Verificar atualizações", zh: "检查更新", es: "Buscar actualizaciones", de: "Nach Updates suchen", fr: "Rechercher des mises à jour", tr: "Güncellemeleri denetle", tw: "檢查更新", uk: "Перевірити наявність оновлень", pl: "Sprawdź aktualizacje", ko: "업데이트 확인", cs: "Vyhledat aktualizace"), Kind::Action, |_| start()).hint(said(&state)));
    }
    if let Check::Done(Some(new)) = state {
        v.push(Row::new(tf!("Обновить до {new}…", "Update to {new}…", ar: "التحديث إلى {new}…", ja: "{new} に更新…", pt: "Atualizar para {new}…", zh: "更新到 {new}…", es: "Actualizar a {new}…", de: "Auf {new} aktualisieren…", fr: "Mettre à jour vers {new}…", tr: "{new} sürümüne güncelle…", tw: "更新至 {new}…", ko: "{new}(으)로 업데이트…", uk: "Оновити до {new}…", pl: "Zaktualizuj do {new}…", cs: "Aktualizovat na {new}…"), Kind::Action, |_| {
            online::open_window();
        }));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_check_says_what_it_found() {
        assert!(said(&Check::No).is_empty());
        assert!(said(&Check::Done(Some("v9.9.9".into()))).contains("v9.9.9"));
        assert_eq!(said(&Check::Failed("offline".into())), "offline");
        assert_ne!(said(&Check::Busy), said(&Check::Done(None)));
    }

    #[test]
    fn the_section_is_the_last_one() {
        assert_eq!(sections().len(), SECTION + 1);
        let look = usize::from(online::available());
        assert_eq!(rows().iter().filter(|r| r.live()).count(), 3 + look); // nothing was checked: no update to offer
    }
}
