//! rtaskmgr-win32, the task manager of WinRust: WinTahoe only removes it. Also the disk cleaner (rs-du) in its folder, which the bar's menu uses.
use crate::*;

pub(crate) const TM_KEY: &str = r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\taskmgr.exe";

/// Another replacement's Debugger (Process Explorer's "Replace Task Manager" writes the same value), saved once, put back on uninstall.
pub(crate) const TM_STATE: &str = r"HKLM\SOFTWARE\plugin-launcher\rtaskmgr-win32";

/// Ours only: a Debugger set by another program is not this plugin.
pub(crate) fn tm_installed() -> bool {
    let ours = |d: String| d.to_lowercase().contains("rtaskmgr");
    reg_str(TM_KEY, "Debugger").is_some_and(ours) || mn_before().is_some_and(ours) // Monitor took its place and remembers it
}

pub(crate) fn tm_dir() -> PathBuf {
    program_files().join("rtaskmgr")
}

pub(crate) fn tm_uninstall() -> Result<(), String> {
    // first what the Speed page switched on (profile, shell blocks, debloat groups): it needs the exe and debloat.exe next to it.
    // On failure everything stays, so uninstalling again retries.
    let exe = tm_dir().join("rtaskmgr-win32.exe");
    if exe.is_file() {
        let _ = run("taskkill", &["/f", "/im", "rtaskmgr-win32.exe"]);
        out(&exe.display().to_string(), &["--undo-speed"])?;
    }
    // registry before removing files, shortcut, or task: if IFEO delete/restore is denied, rtaskmgr stays intact and retryable.
    // Only our value: the key may hold other IFEO settings (e.g. mitigation policies) that are not ours to remove. The replacement found at install comes back.
    match i18n::reg::get_text(TM_STATE, "Debugger") {
        old if mn_in_place() => if tm_installed() { mn_forget_before(old.as_deref())? },
        Some(old) => reg_add_str(TM_KEY, "Debugger", &old)?,
        None if tm_installed() => reg_del_val(TM_KEY, "Debugger")?,
        None => {}
    }
    let _ = reg_del_tree(TM_STATE);
    let _ = fs::remove_file(tm_dir().join("debloat.exe"));
    let _ = fs::remove_file(start_lnk("Task manager"));
    let _ = crate::task::delete("rtaskmgr");
    let _ = run("taskkill", &["/f", "/im", "rtaskmgr-win32.exe"]);
    let _ = fs::remove_file(tm_dir().join("rtaskmgr-win32.exe"));
    cleaner_release(bar_dir().join("topbar.exe").is_file());
    Ok(())
}

/// The drives with files in the disk cleaner's quarantine: it keeps a non-empty list for each drive next to its exe.
fn quarantined() -> Vec<char> {
    ('A'..='Z').filter(|d| fs::metadata(tm_dir().join(format!("quarantine-{d}.tsv"))).is_ok_and(|m| m.len() > 0)).collect()
}

/// The cleaner promises that quarantined files go after 30 days: looked at whenever something is installed, removed or updated,
/// besides when it is opened. Spawned detached so that a slow or busy drive holds nobody up.
pub(crate) fn purge_old_quarantine() {
    let exe = tm_dir().join("rs-du.exe");
    if quarantined().is_empty() || !exe.is_file() {
        return;
    }
    if let Err(e) = Command::new(&exe).arg("--purge-old").creation_flags(0x0800_0000).spawn() {
        log(&format!("quarantine purge spawn: {e}"));
    }
}

/// rs-du (disk cleaner) lives in the task manager folder and is shared by rtaskmgr-win32 and the topbar menu:
/// it goes away only when the other plugin is gone too, and stays while files are in its quarantine: nothing else can bring
/// them back or free their space.
pub(crate) fn cleaner_release(other_installed: bool) {
    let exe = tm_dir().join("rs-du.exe");
    let held = quarantined();
    if !other_installed && held.is_empty() {
        let _ = fs::remove_file(&exe);
    } else if !other_installed {
        let exe = exe.display();
        for d in held {
            WARN.lock().unwrap().push(tf!("в карантине чистильщика остались файлы: \"{exe}\" {d}: --restore вернёт их, --purge удалит", "files are left in the disk cleaner's quarantine: \"{exe}\" {d}: --restore brings them back, --purge deletes them", ar: "تُركت الملفات في حجر منظف القرص: \"{exe}\" {d}: يعيدها --restore، ويحذفها --purge", ja: "ディスク クリーナーの隔離にファイルが残っています: \"{exe}\" {d}: --restore で復元、--purge で削除", pt: "há arquivos na quarentena do limpador de disco: \"{exe}\" {d}: --restore os traz de volta, --purge os exclui", zh: "磁盘清理工具的隔离区中仍有文件：\"{exe}\" {d}: --restore 可恢复，--purge 可删除", es: "quedan archivos en la cuarentena del limpiador de disco: \"{exe}\" {d}: --restore los recupera, --purge los elimina", de: "in der Quarantäne der Datenträgerbereinigung liegen noch Dateien: \"{exe}\" {d}: --restore holt sie zurück, --purge löscht sie", fr: "des fichiers restent dans la quarantaine du nettoyeur de disque : \"{exe}\" {d}: --restore les récupère, --purge les supprime", tr: "disk temizleyicinin karantinasında dosyalar kaldı: \"{exe}\" {d}: --restore geri getirir, --purge siler", tw: "磁碟清理工具的隔離區中仍有檔案：\"{exe}\" {d}: --restore 可還原，--purge 可刪除", ko: "디스크 정리 도구의 격리 폴더에 파일이 남아 있습니다: \"{exe}\" {d}: --restore는 복원, --purge는 삭제", uk: "у карантині очищувача лишилися файли: \"{exe}\" {d}: --restore поверне їх, --purge видалить", pl: "pliki pozostały w kwarantannie oczyszczania dysku: \"{exe}\" {d}: --restore przywraca je, --purge usuwa", cs: "v karanténě čističe disku zůstaly soubory: \"{exe}\" {d}: --restore je vrátí, --purge je odstraní"));
        }
    }
    let _ = fs::remove_dir(tm_dir()); // only succeeds when empty
}
