//! Updates of WinTahoe (`common/src/online` says where from). `WinRust.exe --update` opens the window (`src/update_ui`); it
//! reads the signed `update.json` of the newest release (`release.rs`), downloads the one new installer, checks it and swaps it in
//! as WinRust.exe. That one then puts the programs it carries over the installed ones (`--apply-update`). Nothing is installed
//! without somebody pressing the button, and only programs that are already installed are replaced.
//!
//! A running exe cannot be overwritten but can be renamed: the old one becomes `<name>.exe.old` (deleted on the next run)
//! and the program is started again once everything is in place.
use crate::*;
mod engine;
mod locks;
mod release;
mod setup;
mod signed;
mod swap;
mod targets;

use engine::{apply_payload, apply_targets, needs_update, place_own};
use i18n::install::{ARP_KEY as ARP, PRODUCT_VERSION, home, self_exe};
use locks::UpdateLock;
use signed::sha256_hex;
use targets::{plugin_files, targets};

/// The owner's ed25519 public key (`winrust-sign keygen`). The private half never enters the repository.
const KEY: &str = include_str!("../../wintahoe-key.pub");

pub(crate) use release::{Phase, apply_carried, apply_release, look, outdated};
pub(crate) use setup::updater_sync;
pub(crate) use swap::target_files;
pub(crate) use targets::StaleCheck;

/// `%ProgramFiles%\WinRust\wintahoe.txt`: the version whose programs are all in place. Written last, so an update that was cut
/// short is offered again.
fn marker() -> PathBuf {
    home().join("wintahoe.txt")
}

fn in_place() -> Option<String> {
    fs::read_to_string(marker()).ok().map(|s| s.trim().to_string()).filter(|s| i18n::online::numbers(s).is_some())
}

/// A newer WinTahoe than this installer is there: a long-ago downloaded copy must not put its programs back.
fn installed_newer() -> bool {
    in_place().is_some_and(|v| i18n::online::is_newer(PRODUCT_VERSION, &v))
}
