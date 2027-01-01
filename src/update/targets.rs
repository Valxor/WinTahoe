use super::*;

/// Where a released file lives once installed. Names are the ones in payload.txt.
/// Not view-bar-spotify.exe: it lives in the user's profile (`update_widget`).
pub(super) fn targets(name: &str) -> Vec<PathBuf> {
    match name {
        "WinRust.exe" => vec![self_exe()],
        "rs.exe" | "rs-launcher.exe" => vec![prog_dir().join(name)],
        "rs-du.exe" => vec![tm_dir().join(name)],
        "topbar.exe" | "reshell.exe" | "oxid-settings.exe" | "app-icons.pack" => vec![bar_dir().join(name)],
        "rust-explorer.exe" | "rs-shell.exe" => vec![rx_dir().join(name)],
        "rust-settings.exe" | "rs-wallpaper.exe" => vec![st_dir().join(name)],
        "monitor.exe" => vec![mn_dir().join(name)],
        "wintools.exe" => vec![wt_dir().join(name)],
        "wiztree.exe" => vec![wz_dir().join(name)], // never Program Files\wiztree: that path is also the real WizTree.exe (#410)
        "photoview.exe" => vec![pv_dir().join(name)],
        "rust-shortcuts.exe" => vec![ks_dir().join(name)],
        _ => vec![],
    }
}

/// The payload exes each component installs, with the paths they live at.
/// Used to tell whether an installed component differs from the copy this installer carries (the Update page).
pub(super) fn plugin_files(plugin: &str) -> Vec<(&'static str, PathBuf)> {
    match plugin {
        "rust-search" => vec![("rs.exe", prog_dir().join("rs.exe")), ("rs-launcher.exe", prog_dir().join("rs-launcher.exe"))],
        "topbar" => {
            let mut v = vec![("app-icons.pack", bar_dir().join("app-icons.pack")), ("topbar.exe", bar_dir().join("topbar.exe")), ("reshell.exe", bar_dir().join("reshell.exe")), ("oxid-settings.exe", bar_dir().join("oxid-settings.exe")), ("rs-du.exe", tm_dir().join("rs-du.exe"))];
            v.extend(crate::install::vbs_exe().map(|p| ("view-bar-spotify.exe", p)));
            v
        }
        "rust-explorer" => vec![("rust-explorer.exe", rx_dir().join("rust-explorer.exe")), ("rs-shell.exe", rx_dir().join("rs-shell.exe"))],
        "rust-settings" => vec![("rust-settings.exe", st_dir().join("rust-settings.exe")), ("rs-wallpaper.exe", st_dir().join("rs-wallpaper.exe"))],
        "monitor" => vec![("monitor.exe", mn_dir().join("monitor.exe"))],
        "wintools" => vec![("wintools.exe", wt_dir().join("wintools.exe"))],
        "wiztree" => vec![("wiztree.exe", wz_dir().join("wiztree.exe"))],
        "photoview" => vec![("photoview.exe", pv_dir().join("photoview.exe"))],
        "rust-shortcuts" => vec![("rust-shortcuts.exe", ks_dir().join("rust-shortcuts.exe"))],
        _ => vec![],
    }
}

pub(super) fn embedded_hashes() -> &'static std::collections::HashMap<&'static str, String> {
    static CACHE: std::sync::OnceLock<std::collections::HashMap<&'static str, String>> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| PAYLOAD.iter().map(|(n, bytes)| (*n, sha256_hex(bytes))).collect())
}

/// Per-refresh staleness checker: reads the marker and `disk_payload()` once, caches embedded payload digests
/// across the process, and caches on-disk file hashes within a single `refresh()` pass (e.g. shared `rs-du.exe`).
pub(crate) struct StaleCheck {
    outdated: bool,
    disk_dir: Option<PathBuf>,
    expected_cache: std::collections::HashMap<String, Option<String>>,
    installed_cache: std::collections::HashMap<PathBuf, Option<String>>,
}

impl StaleCheck {
    pub(crate) fn new() -> Self {
        let outdated = installed_newer();
        Self {
            outdated,
            disk_dir: disk_payload(),
            expected_cache: std::collections::HashMap::new(),
            installed_cache: std::collections::HashMap::new(),
        }
    }

    /// Whether a component's installed files are missing, unreadable, or differ from the copies this installer
    /// carries (#1411). A downloaded installer older than the installed release offers nothing (#836).
    pub(crate) fn is_stale(&mut self, plugin: &str) -> bool {
        if self.outdated {
            return false;
        }
        let disk_dir = &self.disk_dir;
        let expected_cache = &mut self.expected_cache;
        let installed_cache = &mut self.installed_cache;
        let mut expected = |name: &str| {
            expected_cache
                .entry(name.to_string())
                .or_insert_with(|| {
                    if let Some(bytes) = disk_dir.as_ref().and_then(|d| fs::read(d.join(name)).ok()) {
                        return Some(sha256_hex(&bytes));
                    }
                    embedded_hashes().get(name).cloned()
                })
                .clone()
        };
        let mut installed = |path: &Path| {
            installed_cache
                .entry(path.to_path_buf())
                .or_insert_with(|| fs::read(path).ok().map(|b| sha256_hex(&b)))
                .clone()
        };
        engine::plugin_stale(&plugin_files(plugin), &mut expected, &mut installed)
    }
}
