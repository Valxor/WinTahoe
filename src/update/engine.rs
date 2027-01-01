//! Which installed programs differ from a release, and putting the new ones in. Pure of paths and of the network: tested in
//! `tests/update_engine.rs`.
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

use super::{signed, swap};
use signed::sha256_hex;
use swap::swap_all;

/// Whether an installed target should be replaced, or (for newly bundled companions) installed alongside its host plugin.
/// First renames an interrupted swap's backup into place, returning an error if recovery fails.
/// For paths in a user's profile, call inside `launch::as_user` because this can modify files.
/// Companion checks assume `resolve_targets` places each companion in the same directory as its host exe.
/// Non-NotFound read errors are surfaced so a locked file is retried rather than silently skipped.
pub(crate) fn needs_update(name: &str, t: &Path, sha: &str) -> Result<bool, String> {
    // Stage 2 can run without a sweep. A locked backup must keep the update pending:
    // treating its missing live exe as uninstalled would advance the version and skip the retry.
    swap::recover(t).map_err(|e| format!("{}: {e}", t.display()))?;
    match fs::read(t) {
        Ok(b) => Ok(sha256_hex(&b) != sha),
        // a companion that a newer release added to an installed plugin (lives in the same folder as its host exe)
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(match name {
            "oxid-settings.exe" | "rusty-lyrics.exe" | "app-icons.pack" => t.parent().is_some_and(|d| d.join("topbar.exe").is_file()),
            "rs-wallpaper.exe" => t.parent().is_some_and(|d| d.join("rust-settings.exe").is_file()),
            _ => false,
        }),
        Err(e) => Err(format!("{}: {e}", t.display())),
    }
}

/// Whether any file of an installed plugin is missing, unreadable, or differs from the copy this installer carries.
/// `expected` maps a payload name to its SHA-256 hex; names absent from the payload are ignored so they cannot loop.
pub(crate) fn plugin_stale(
    files: &[(&str, PathBuf)],
    expected: &mut impl FnMut(&str) -> Option<String>,
    installed_sha: &mut impl FnMut(&Path) -> Option<String>,
) -> bool {
    files.iter().any(|(name, path)| {
        expected(name).is_some_and(|sha| installed_sha(path).as_deref() != Some(sha.as_str()))
    })
}

/// Swaps existing targets atomically and copies any newly bundled companion target that is not yet on disk.
pub(crate) fn apply_targets(tmp: &Path, targets: &[PathBuf], place_missing: &impl Fn(&Path, &Path) -> Result<(), String>) -> Result<(), String> {
    let (existing, missing): (Vec<PathBuf>, Vec<PathBuf>) = targets.iter().cloned().partition(|t| t.exists());
    if !existing.is_empty() {
        swap_all(tmp, &existing)?;
    }
    for t in &missing {
        place_missing(tmp, t)?;
    }
    Ok(())
}

/// Puts this installer's exe at `dst`, the installed copy the update watcher may be running from. The same exe is left
/// alone: this runs after every plugin, and each swap of a running copy leaves an `.old` file.
pub(crate) fn place_own(me: &Path, dst: &Path, place_missing: &impl Fn(&Path, &Path) -> Result<(), String>) -> Result<(), String> {
    if fs::read(me).ok().zip(fs::read(dst).ok()).is_some_and(|(me, dst)| me == dst) {
        return Ok(());
    }
    apply_targets(me, &[dst.to_path_buf()], place_missing)
}

/// Puts the programs the installer carries over the installed ones that differ. `rest`: what lives in the user's profile.
/// `done` runs only when everything went through, so that a failure is tried again. Returns the names that changed.
pub(crate) fn apply_payload(
    work: &Path,
    payload: &[(&str, &[u8])],
    targets: impl Fn(&str) -> Vec<PathBuf>,
    place_missing: &impl Fn(&Path, &Path) -> Result<(), String>,
    rest: impl FnOnce() -> Result<Option<&'static str>, String>,
    done: impl FnOnce() -> Result<(), String>,
) -> Result<Vec<String>, String> {
    let (mut changed, mut errs) = (vec![], vec![]);
    for (name, bytes) in payload {
        let sha = sha256_hex(bytes);
        let mut stale = vec![];
        for t in targets(name) {
            match needs_update(name, &t, &sha) {
                Ok(true) => stale.push(t),
                Ok(false) => {}
                Err(e) => errs.push(e),
            }
        }
        if stale.is_empty() {
            continue;
        }
        let tmp = work.join(name);
        match fs::write(&tmp, bytes).map_err(|e| format!("{name}: {e}")).and_then(|()| apply_targets(&tmp, &stale, place_missing)) {
            Ok(()) => changed.push((*name).to_string()),
            Err(e) => errs.push(e),
        }
    }
    match rest() {
        Ok(name) => changed.extend(name.map(String::from)),
        Err(e) => errs.push(e),
    }
    if !errs.is_empty() {
        return Err(errs.join("; "));
    }
    done().map(|()| changed)
}
