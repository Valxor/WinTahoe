//! rust-explorer: the options changed on the Winder page of the settings program (`plugins/rust-settings/src/winder.rs`).
//! It writes the marker files the folder menu writes; an open window reads them again here.
use crate::*;
use std::sync::OnceLock;
use windows_sys::Win32::UI::WindowsAndMessaging::RegisterWindowMessageW;

pub(crate) fn msg() -> u32 {
    static MSG: OnceLock<u32> = OnceLock::new();
    *MSG.get_or_init(|| unsafe { RegisterWindowMessageW(w("WinRustWinderOptionsChanged").as_ptr()) })
}

/// Lets the message through to a window that runs as administrator.
pub(crate) fn allow(h: HWND) {
    if msg() != 0 { unsafe { ChangeWindowMessageFilterEx(h, msg(), MSGFLT_ALLOW, ptr::null_mut()); } }
}

/// Takes the options as they are on disk now and lists the folder again.
pub(crate) fn follow(h: HWND) {
    load_show_hidden();
    if compact_marker().exists() != compact::on() { toggle_compact(); } // it leaves the marker as it is
    ui::checks::follow();
    preview::reset_off_cache();
    ui::nav_refresh(); // OneDrive in the pane
    if !auto_sizes_marker().exists() { cancel_dir_sizes(); }
    if !ui::searching() { reload_kept(h); } // a reload would close the search
}

pub(crate) fn label() -> &'static str {
    t!("Настройки Winder…", "Winder settings…", fr: "Réglages de Winder…", de: "Winder-Einstellungen …", es: "Ajustes de Winder…", pt: "Configurações do Winder…", ja: "Winder の設定…", zh: "Winder 设置…", tw: "Winder 設定…", ko: "Winder 설정…", tr: "Winder ayarları…", uk: "Налаштування Winder…", pl: "Ustawienia Windera…", ar: "إعدادات Winder…", cs: "Nastavení Winderu…")
}
