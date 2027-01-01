//! A newer WinTahoe: the bar, which always runs, looks every four hours (unless Settings says no) and shows one notice for each new
//! version. The notice and the row in the menu open the update window; nothing is downloaded or installed from here.
use super::*;
use i18n::{install::PRODUCT_VERSION, online};
use std::{sync::atomic::AtomicU64, time::Duration};

const EVERY: Duration = Duration::from_secs(4 * 3600);
const AFTER_START_MS: u64 = 120_000; // signing in is busy enough
const RETRY_MS: u64 = 900_000; // is it time again; also after no connection, or a notice that may not show now

static BUSY: AtomicBool = AtomicBool::new(false);
static NEXT: AtomicU64 = AtomicU64::new(0); // when to think about it again, `now_ms`

fn told() -> PathBuf {
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join(r"WinRust\update-told.txt")
}

/// Whether to ask the internet: the last answer is four hours old, or there is none.
fn stale(age: Option<Duration>) -> bool {
    age.is_none_or(|a| a >= EVERY)
}

/// A version is told about once.
fn news<'a>(newer: Option<&'a str>, told: Option<&str>) -> Option<&'a str> {
    newer.filter(|v| told.map(str::trim) != Some(*v))
}

/// The newer version the last look found.
pub(crate) fn newer() -> Option<String> {
    online::available().then(|| online::last_seen(PRODUCT_VERSION).0).flatten()
}

/// Once a second or so; nearly always there is nothing to do.
pub(crate) fn tick() {
    let now = unsafe { now_ms() };
    let next = NEXT.load(Relaxed);
    if next == 0 {
        NEXT.store(now + AFTER_START_MS, Relaxed);
    }
    if next == 0 || now < next || !online::available() {
        return;
    }
    NEXT.store(now + RETRY_MS, Relaxed);
    shared::spawn_one(&BUSY, || {
        if !online::daily() {
            return;
        }
        let (mut found, age) = online::last_seen(PRODUCT_VERSION);
        if stale(age) {
            match online::check(PRODUCT_VERSION) {
                Ok(f) => found = f.map(|f| f.version),
                Err(_) => return, // again in a quarter of an hour
            }
        }
        let before = std::fs::read_to_string(told()).ok();
        let Some(v) = news(found.as_deref(), before.as_deref()) else { return };
        if FULLSCREEN.load(Relaxed) || !crate::toast_enabled(opt(Opt::NoToasts)) || !notif::welcome() {
            return;
        }
        let title = tf!("Доступна WinTahoe {v}", "WinTahoe {v} is here", ar: "WinTahoe {v} متوفر", ja: "WinTahoe {v} が利用できます", pt: "A WinTahoe {v} chegou", zh: "WinTahoe {v} 已发布", es: "WinTahoe {v} ya está aquí", de: "WinTahoe {v} ist da", fr: "WinTahoe {v} est disponible", tr: "WinTahoe {v} hazır", tw: "WinTahoe {v} 已推出", uk: "WinTahoe {v} вже тут", pl: "WinTahoe {v} jest dostępny", cs: "Je tu WinTahoe {v}", ko: "WinTahoe {v}이(가) 나왔습니다");
        let body = t!("Нажмите, чтобы увидеть, что нового, и обновить.", "Click to see what's new and update.", ar: "انقر لرؤية الجديد والتحديث.", ja: "クリックすると新機能を確認して更新できます。", pt: "Clique para ver as novidades e atualizar.", zh: "点击查看新变化并更新。", es: "Haga clic para ver las novedades y actualizar.", de: "Klicken Sie, um Neues zu sehen und zu aktualisieren.", fr: "Cliquez pour voir les nouveautés et mettre à jour.", tr: "Yenilikleri görmek ve güncellemek için tıklayın.", tw: "點一下即可查看新變更並更新。", uk: "Натисніть, щоб побачити нове й оновити.", pl: "Kliknij, aby zobaczyć nowości i zaktualizować.", cs: "Kliknutím zobrazíte novinky a aktualizujete.", ko: "클릭하면 새로운 기능을 보고 업데이트할 수 있습니다.").to_string();
        let card = notify_ui::ToastCard::new(notify_ui::ToastSource::Update, i18n::install::PRODUCT.into(), title, body, clock::short_time_now(), 12_000);
        notify_ui::enqueue(card);
        let _ = i18n::user_fs::write_atomic(told(), v);
        unsafe { PostMessageW(BAR.load(Relaxed) as HWND, TOAST, 0, 0) };
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_looks_every_four_hours_and_tells_once_a_version() {
        assert!(stale(None) && stale(Some(EVERY)) && !stale(Some(EVERY / 2)));
        assert_eq!(news(Some("1.1"), None), Some("1.1"));
        assert_eq!(news(Some("1.1"), Some("1.1\n")), None);
        assert_eq!(news(Some("1.2"), Some("1.1")), Some("1.2"));
        assert_eq!(news(None, Some("1.1")), None);
    }
}
