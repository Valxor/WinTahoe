//! The installed copy of the installer (`%ProgramFiles%\WinRust\WinRust.exe`) and its entry in "Installed apps": there exactly
//! while something of WinTahoe is.
use super::*;

/// After install / uninstall. An antivirus can take the search's exe; its uninstall still needs the journal in home() to give
/// Windows Search back.
pub(crate) fn updater_sync() {
    retire_upstream();
    purge_old_quarantine();
    if PLUGINS.iter().any(|p| (p.installed)()) || leftovers("rust-search") {
        soft("WinRust.exe", enable());
        return;
    }
    let _ = run("reg", &["delete", ARP, "/f"]);
    // on its own: the folder stays when this copy runs from there, and an older installer would take what is left for a newer WinTahoe
    let _ = fs::remove_file(marker());
    // removed from "Installed apps" this very copy runs from there: its own exe has to stay
    let own = env::current_exe().and_then(|p| p.canonicalize()).ok().zip(home().canonicalize().ok()).is_some_and(|(me, h)| me.starts_with(h));
    let r = swap::remove_dir(&home(), if own { 1 } else { 50 });
    if !own {
        soft("WinRust", r);
    }
}

fn enable() -> Result<(), String> {
    let me = env::current_exe().map_err(|e| e.to_string())?;
    fs::create_dir_all(home()).map_err(|e| e.to_string())?;
    let same = me.canonicalize().ok().zip(self_exe().canonicalize().ok()).is_some_and(|(a, b)| a == b);
    let newer = self_exe().is_file() && installed_newer();
    if !same && !newer {
        place_own(&me, &self_exe(), &put)?;
    }
    let mut check = StaleCheck::new();
    if !newer && !PLUGINS.iter().any(|p| p.offered && (p.installed)() && check.is_stale(p.name)) {
        soft("wintahoe.txt", fs::write(marker(), PRODUCT_VERSION).map_err(|e| e.to_string()));
    }
    let version = in_place().filter(|_| newer).unwrap_or_else(|| PRODUCT_VERSION.into());
    let exe = self_exe().display().to_string();
    let uninstall = format!("\"{exe}\" rollback --yes --ask");
    let vals = [("DisplayName", "REG_SZ", i18n::install::PRODUCT), ("DisplayVersion", "REG_SZ", version.as_str()), ("Publisher", "REG_SZ", "WinTahoe (WinRust fork)"), ("DisplayIcon", "REG_SZ", &exe), ("UninstallString", "REG_SZ", &uninstall), ("NoModify", "REG_DWORD", "1"), ("NoRepair", "REG_DWORD", "1")];
    for (name, kind, data) in vals {
        soft(t!("нет записи в «Установленных приложениях»", "no entry in Installed apps", ar: "لا يوجد إدخال في التطبيقات المثبّتة", ja: "インストール済みアプリに登録されませんでした", pt: "sem entrada em Aplicativos instalados", zh: "未添加到“已安装的应用”", es: "no hay entrada en Aplicaciones instaladas", de: "kein Eintrag unter „Installierte Apps“", fr: "aucune entrée dans les applications installées", tr: "Yüklü uygulamalar listesinde kayıt yok", tw: "「已安裝的應用程式」中沒有項目", uk: "немає запису в «Установлених програмах»", pl: "brak wpisu w Zainstalowanych aplikacjach", cs: "v Nainstalovaných aplikacích chybí záznam", ko: "설치된 앱에 항목이 없습니다"), run("reg", &["add", ARP, "/v", name, "/t", kind, "/d", data, "/f"]));
    }
    Ok(())
}

/// WinRust, which WinTahoe is made from, updates itself from its own releases: its hourly task, its updater program and the
/// links of its notices would put its programs back over these.
fn retire_upstream() {
    const TASK: &str = "WinRust-update";
    let _ = crate::task::stop(TASK); // fails when it is not running
    let _ = crate::task::delete(TASK);
    let _ = fs::remove_file(start_lnk("WinRust Updater"));
    for f in ["WinRust Updater.exe", "WinRust Updater.exe.old", "winrust-dev-dl.exe"] {
        let _ = fs::remove_file(home().join(f));
    }
    for v in ["AutoUpdate", "AutoUpdateNotifyOnly", "UpdateChannel", "DevWaitBaseline", "DevAutoUpdate", "DevAutoUpdateNotifyOnly"] {
        let _ = i18n::reg::delete_value(ARP, v);
    }
    for key in [r"HKCU\Software\Classes\AppUserModelId\WinRust.Updater", r"HKCU\Software\Classes\winrust-update"] {
        let _ = i18n::reg::delete_tree(key);
        if let Ok(session) = init() {
            let _ = i18n::reg::delete_tree(&i18n::reg::for_user(key, &session.sid));
        }
    }
}
