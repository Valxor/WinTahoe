//! What an update does to the files on the disk (`src/update/engine.rs`, `swap.rs`).
#[allow(dead_code)]
#[path = "../src/update/signed.rs"]
mod signed;
#[path = "../src/install/staging.rs"]
mod staging;
#[allow(dead_code)]
#[path = "../src/update/swap.rs"]
mod swap;
#[allow(dead_code)]
#[path = "../src/update/engine.rs"]
mod engine;

use engine::{apply_payload, needs_update, place_own};
use signed::sha256_hex;
use std::{cell::Cell, fs, path::{Path, PathBuf}};

fn temp_root(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("winrust-engine-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn copy_place(src: &Path, dst: &Path) -> Result<(), String> {
    fs::copy(src, dst).map(|_| ()).map_err(|e| e.to_string())
}

#[test]
fn the_installed_copy_is_replaced_while_it_runs() {
    let root = temp_root("running");
    let (new, dst) = (root.join("new.exe"), root.join("WinRust.exe"));
    let old_bytes = fs::read(r"C:\Windows\System32\ping.exe").unwrap();
    let new_bytes = [&old_bytes[..], b"new"].concat();
    fs::write(&dst, &old_bytes).unwrap();
    fs::write(&new, &new_bytes).unwrap();
    let null = std::process::Stdio::null;
    let mut watcher = std::process::Command::new(&dst).args(["-n", "60", "127.0.0.1"]).stdin(null()).stdout(null()).stderr(null()).spawn().unwrap();
    let copied = copy_place(&new, &dst);
    let placed = place_own(&new, &dst, &copy_place);
    let again = place_own(&new, &dst, &copy_place); // the next plugin of the same run
    let runs = watcher.try_wait().unwrap().is_none();
    watcher.kill().unwrap();
    watcher.wait().unwrap();
    assert!(runs, "the program still ran while its exe was replaced");
    assert!(copied.is_err(), "Windows does not let a plain copy overwrite a running exe");
    assert_eq!((placed, again), (Ok(()), Ok(())));
    assert!(fs::read(&dst).unwrap() == new_bytes);
    assert!(fs::read(root.join("WinRust.exe.old")).unwrap() == old_bytes);
    assert_eq!(fs::read_dir(&root).unwrap().count(), 3, "the second call leaves no further copy behind");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_missing_installed_copy_is_put_in_place() {
    let root = temp_root("first");
    let (new, dst) = (root.join("new.exe"), root.join("WinRust.exe"));
    fs::write(&new, b"new").unwrap();
    place_own(&new, &dst, &copy_place).unwrap();
    assert_eq!(fs::read(&dst).unwrap(), b"new");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn an_update_brings_the_icons_to_an_installed_bar_only() {
    let root = temp_root("icons");
    let (work, pack) = (root.join("work"), root.join("app-icons.pack"));
    fs::create_dir_all(&work).unwrap();
    let apply = || apply_payload(&work, &[("app-icons.pack", b"icons")], |name| vec![root.join(name)], &copy_place, || Ok(None), || Ok(())).unwrap();
    assert!(apply().is_empty() && !pack.exists(), "no bar, no icons");
    fs::write(root.join("topbar.exe"), b"bar").unwrap();
    assert_eq!(apply(), ["app-icons.pack"]);
    assert_eq!(fs::read(&pack).unwrap(), b"icons");
    assert!(apply().is_empty());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn stage_two_checks_the_restored_exe_even_without_a_sweep() {
    use std::os::windows::fs::OpenOptionsExt;
    let root = temp_root("direct-recovery");
    let target = root.join("rs-shell.exe");
    let sha = sha256_hex(b"new");
    assert!(!needs_update("rs-shell.exe", &target, &sha).unwrap());
    let backup = root.join("rs-shell.exe.old");
    fs::write(&backup, b"old").unwrap();
    let busy = fs::OpenOptions::new().read(true).share_mode(1).open(&backup).unwrap();
    assert!(needs_update("rs-shell.exe", &target, &sha).is_err());
    drop(busy);
    assert!(needs_update("rs-shell.exe", &target, &sha).unwrap());
    assert_eq!(fs::read(&target).unwrap(), b"old");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn plugin_staleness_compares_installed_files_with_the_installer_payload() {
    let root = temp_root("plugin-stale");
    let (installed, gone) = (root.join("topbar.exe"), root.join("oxid-settings.exe"));
    let mut expected = |n: &str| match n {
        "topbar.exe" | "oxid-settings.exe" => Some(sha256_hex(b"new")),
        _ => None,
    };
    let mut on_disk = |p: &Path| fs::read(p).ok().map(|b| sha256_hex(&b));
    // same bytes as the payload: nothing to update, so a finished update is not offered again (#1411)
    fs::write(&installed, b"new").unwrap();
    assert!(!engine::plugin_stale(&[("topbar.exe", installed.clone())], &mut expected, &mut on_disk));
    // a missing companion next to its host is stale
    assert!(engine::plugin_stale(&[("topbar.exe", installed.clone()), ("oxid-settings.exe", gone.clone())], &mut expected, &mut on_disk));
    // an older installed copy is stale
    fs::write(&installed, b"old").unwrap();
    assert!(engine::plugin_stale(&[("topbar.exe", installed.clone())], &mut expected, &mut on_disk));
    // missing primary binary for an installed plugin (e.g. legacy wiztree or IFEO-only rtaskmgr) is stale so Update repairs/migrates it
    let other = root.join("elsewhere");
    fs::create_dir_all(&other).unwrap();
    assert!(engine::plugin_stale(&[("topbar.exe", other.join("topbar.exe"))], &mut expected, &mut on_disk));
    // a file absent from the installer payload is ignored so it cannot loop forever
    assert!(!engine::plugin_stale(&[("absent.exe", other.join("absent.exe"))], &mut expected, &mut on_disk));
    // a file that cannot be read is offered for repair
    fs::create_dir_all(root.join("locked.exe")).unwrap();
    assert!(engine::plugin_stale(&[("topbar.exe", root.join("locked.exe"))], &mut expected, &mut on_disk));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn an_update_that_could_not_finish_is_not_marked_as_done() {
    use std::os::windows::fs::OpenOptionsExt;
    let root = temp_root("payload");
    let work = root.join("work");
    fs::create_dir(&work).unwrap();
    let done = Cell::new(0);
    let (shell, bar) = (root.join("rs-shell.exe"), root.join("topbar.exe"));
    fs::write(&bar, b"old bar").unwrap();
    let backup = root.join("rs-shell.exe.old");
    fs::write(&backup, b"old").unwrap();
    let payload: [(&str, &[u8]); 3] = [("rs-shell.exe", b"new"), ("topbar.exe", b"new bar"), ("wintools.exe", b"not installed")];
    let apply = |rest: Result<Option<&'static str>, String>| {
        apply_payload(&work, &payload, |name| vec![root.join(name)], &copy_place, || rest, || { done.set(done.get() + 1); Ok(()) })
    };
    // an antivirus still holds the copy an earlier, cut short update had moved aside
    let busy = fs::OpenOptions::new().read(true).share_mode(1).open(&backup).unwrap();
    assert!(apply(Ok(None)).unwrap_err().contains("rs-shell.exe"));
    assert_eq!((done.get(), fs::read(&bar).unwrap()), (0, b"new bar".to_vec()), "the others are in place, but it is not over");
    drop(busy);
    assert!(apply(Err("widget".into())).is_err());
    assert_eq!(done.get(), 0);
    assert_eq!(apply(Ok(Some("view-bar-spotify.exe"))).unwrap(), ["view-bar-spotify.exe"]);
    assert_eq!((done.get(), fs::read(&shell).unwrap()), (1, b"new".to_vec()));
    assert!(!root.join("wintools.exe").exists(), "what is not installed stays out");
    let _ = fs::remove_dir_all(&root);
}
