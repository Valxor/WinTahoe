//! Updates of WinTahoe over the internet. A release on GitHub holds three files: `update.json` (see `feed.rs`), its signature
//! `update.json.sig` and the installer. Anyone may look (`check`); only the installer, which runs with administrator rights
//! and verifies the signature, puts something in (`src/update/`).
use crate::{install::friendly_update_error, t};
use std::{fs, os::windows::process::CommandExt, path::{Path, PathBuf}, process::Command, sync::atomic::{AtomicU32, Ordering::Relaxed}};

mod feed;
pub use feed::{Feed, File, MAX_BYTES, Release, changelog, is_newer, numbers, parse};

/// `owner/repository` on GitHub that holds the releases. Empty: nothing looks for updates.
pub const REPO: &str = "Valxor/WinTahoe_Update";

/// The repository of the sources, where problems are reported.
pub const SOURCES: &str = "Valxor/WinTahoe";

pub const FEED: &str = "update.json";
pub const SIGNATURE: &str = "update.json.sig";

/// Releases carry x64 programs only.
const FITS: bool = cfg!(target_arch = "x86_64");

/// Where the releases are. A debug build can be shown another place (`WINTAHOE_UPDATES=file:///C:/...`, a folder with the files).
fn source() -> Option<String> {
    #[cfg(debug_assertions)]
    if let Ok(s) = std::env::var("WINTAHOE_UPDATES") {
        return Some(s);
    }
    (!REPO.is_empty()).then(|| format!("https://github.com/{REPO}/releases"))
}

/// There is a place to look at.
pub fn available() -> bool {
    FITS && source().is_some()
}

/// The page of the releases, for people.
pub fn page() -> Option<String> {
    (!REPO.is_empty()).then(|| format!("https://github.com/{REPO}/releases/latest"))
}

/// The address of a file: of the newest release, or of one version.
pub fn address(version: Option<&str>, name: &str) -> String {
    let base = source().unwrap_or_default();
    if base.starts_with("file:") {
        return format!("{base}/{name}");
    }
    let name = name.replace(' ', "."); // GitHub turns the spaces of a file name into dots
    match version {
        Some(v) => format!("{base}/download/v{v}/{name}"),
        None => format!("{base}/latest/download/{name}"),
    }
}

/// Downloads `url` into `dst` with Windows' curl.exe. `most`: the size at which it gives up.
pub fn download(url: &str, dst: &Path, most: u64) -> Result<(), String> {
    let proto = if cfg!(debug_assertions) { "=https,file" } else { "=https" };
    let o = Command::new(crate::launch::system_program("curl.exe"))
        // -q first: the .curlrc of the user would be read with our rights, and it can name a file to write
        .args(["-q", "-fsSL", "--proto", proto, "--proto-redir", "=https", "--retry", "2", "--connect-timeout", "20", "--max-time", "1800"])
        .args(["--max-filesize", &most.to_string(), "-o"])
        .arg(dst)
        .arg(url)
        .args(crate::proxy::curl_args())
        .creation_flags(0x0800_0000)
        .output()
        .map_err(|e| friendly_update_error(&e.to_string()))?;
    if o.status.success() {
        return Ok(());
    }
    let _ = fs::remove_file(dst);
    let raw = String::from_utf8_lossy(&o.stderr).trim().to_string();
    Err(friendly_update_error(if raw.is_empty() { "curl" } else { &raw }))
}

/// The language code the texts of the changelog are wanted in.
pub fn lang_code() -> &'static str {
    crate::lang().code()
}

pub fn not_ours() -> String {
    t!("Сведения об обновлении повреждены. Повторите позже.", "The update information is damaged. Try again later.", ar: "معلومات التحديث تالفة. حاول لاحقًا.", ja: "更新情報が壊れています。後でもう一度お試しください。", pt: "As informações da atualização estão danificadas. Tente mais tarde.", zh: "更新信息已损坏，请稍后再试。", es: "La información de la actualización está dañada. Inténtelo más tarde.", de: "Die Update-Informationen sind beschädigt. Versuchen Sie es später erneut.", fr: "Les informations de mise à jour sont abîmées. Réessayez plus tard.", tr: "Güncelleme bilgileri bozuk. Daha sonra yeniden deneyin.", tw: "更新資訊已損毀，請稍後再試。", uk: "Відомості про оновлення пошкоджено. Спробуйте пізніше.", pl: "Informacje o aktualizacji są uszkodzone. Spróbuj później.", cs: "Informace o aktualizaci jsou poškozené. Zkuste to později.", ko: "업데이트 정보가 손상되었습니다. 나중에 다시 시도하세요.").into()
}

/// Looks for a release newer than `own`, with the rights of whoever asks. What it says is only shown: nothing is installed
/// from here. Blocks for as long as the answer takes.
pub fn check(own: &str) -> Result<Option<Feed>, String> {
    static NTH: AtomicU32 = AtomicU32::new(0);
    if !available() {
        return Ok(None);
    }
    let tmp = std::env::temp_dir().join(format!("wintahoe-update-{}-{}.json", std::process::id(), NTH.fetch_add(1, Relaxed)));
    let got = download(&address(None, FEED), &tmp, MAX_BYTES).and_then(|()| fs::read(&tmp).map_err(|e| e.to_string()));
    let _ = fs::remove_file(&tmp);
    let feed = parse(&got?, lang_code()).ok_or_else(not_ours)?;
    remember(&feed.version);
    Ok(Some(feed).filter(|f| is_newer(own, &f.version)))
}

fn prefs(name: &str) -> PathBuf {
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("WinRust").join(name)
}

/// The newest version seen, and when: the look of the file says how long ago.
fn remember(version: &str) {
    let p = prefs("update-seen.txt");
    let _ = p.parent().map(fs::create_dir_all);
    let _ = fs::write(p, version);
}

/// The newest version the last look found, if it is newer than `own`, and how long ago that was.
pub fn last_seen(own: &str) -> (Option<String>, Option<std::time::Duration>) {
    let p = prefs("update-seen.txt");
    let v = fs::read_to_string(&p).ok().map(|s| s.trim().to_string());
    let age = fs::metadata(&p).and_then(|m| m.modified()).ok().map(|t| t.elapsed().unwrap_or_default());
    (v.filter(|v| is_newer(own, v)), age)
}

/// Looking every few hours by itself (the file is called "daily" since 1.1) is on unless it was switched off.
pub fn daily() -> bool {
    fs::read_to_string(prefs("update-daily.txt")).map_or(true, |s| s.trim() != "0")
}

pub fn set_daily(on: bool) {
    let p = prefs("update-daily.txt");
    let _ = p.parent().map(fs::create_dir_all);
    let _ = fs::write(p, if on { "1" } else { "0" });
}

/// Opens the update window: the installed WinRust.exe, for which Windows asks as for any program with administrator rights.
pub fn open_window() -> bool {
    let exe = crate::install::self_exe();
    exe.is_file() && crate::launch::program_with(&exe.to_string_lossy(), "--update")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_asked_for_by_its_version() {
        if REPO.is_empty() {
            assert!(std::env::var_os("WINTAHOE_UPDATES").is_some() || !available());
        } else {
            assert_eq!(REPO.split('/').filter(|p| !p.is_empty()).count(), 2, "owner/repository");
            assert!(address(None, FEED).ends_with("/releases/latest/download/update.json"));
            assert!(address(Some("1.1"), "Win Tahoe.exe").ends_with("/releases/download/v1.1/Win.Tahoe.exe"));
        }
    }
}
