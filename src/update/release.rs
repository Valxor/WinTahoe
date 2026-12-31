//! One update: read and verify what the newest release says, download its installer, swap it in, let it put its programs in
//! place and start them again.
use super::*;
use i18n::online::{self, Feed};
use std::{sync::atomic::AtomicBool, time::Duration};

/// How far an update is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Phase {
    Download(f32), // 0..1
    Install,
    Restart,
}

/// A folder of ours to work in. Under Program Files: no program of the user can swap a file between the check and the copy.
struct Work(PathBuf);

impl Work {
    fn new() -> Result<Self, String> {
        // only a debug build that was started without administrator rights, to look at the window, works elsewhere
        let base = if cfg!(debug_assertions) && !i18n::proc::elevated() { env::temp_dir() } else { home() };
        let dir = base.join(format!("update-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        Ok(Self(dir))
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The newest release, its signature checked, and whether it (or the rest of one that was cut short) is to be put in.
pub(crate) fn look() -> Result<(Feed, bool), String> {
    let work = Work::new()?;
    let get = |name: &str| {
        let to = work.0.join(name);
        online::download(&online::address(None, name), &to, online::MAX_BYTES).and_then(|()| fs::read(&to).map_err(|e| e.to_string()))
    };
    let (text, sig) = (get(online::FEED)?, get(online::SIGNATURE)?);
    signed::verify(&text, &String::from_utf8_lossy(&sig), KEY).map_err(|e| {
        log(&format!("update: {}: {e}", online::FEED));
        online::not_ours()
    })?;
    let feed = online::parse(&text, online::lang_code()).ok_or_else(online::not_ours)?;
    let unfinished = in_place().is_some_and(|v| online::is_newer(&v, PRODUCT_VERSION)) || put_back();
    let news = online::is_newer(PRODUCT_VERSION, &feed.version) || (unfinished && !online::is_newer(&feed.version, PRODUCT_VERSION));
    Ok((feed, news))
}

/// Other programs are installed than the ones this copy carries: an older installer has put its own back beside it.
fn put_back() -> bool {
    let mut check = super::StaleCheck::new();
    PLUGINS.iter().any(|p| p.offered && (p.installed)() && check.is_stale(p.name))
}

/// The installed components (their place in `PLUGINS`) with a program that is another one in `feed`.
pub(crate) fn outdated(feed: &Feed) -> Vec<usize> {
    let mut expected = |name: &str| feed.apps.iter().find(|f| f.name == name).map(|f| f.sha256.clone());
    let mut installed = |p: &Path| fs::read(p).ok().map(|b| sha256_hex(&b));
    let stale = |p: &Plugin| p.offered && (p.installed)() && engine::plugin_stale(&plugin_files(p.name), &mut expected, &mut installed);
    let mut stale = stale;
    (0..PLUGINS.len()).filter(|&i| stale(&PLUGINS[i])).collect()
}

/// Leftovers of earlier swaps whose program has exited since, and folders of updates that were cut short.
fn sweep() {
    for t in PAYLOAD.iter().map(|(n, _)| *n).chain(["WinRust.exe"]).flat_map(targets) {
        swap::sweep_target(&t, true);
    }
    for e in fs::read_dir(home()).into_iter().flatten().flatten() {
        if swap::is_staging_dir(&e.file_name().to_string_lossy()) {
            let _ = fs::remove_dir_all(e.path());
        }
    }
}

/// Puts the release in. Blocks; `say` hears how far it is. The programs that ran are started again, this window aside.
pub(crate) fn apply_release(feed: &Feed, say: &(dyn Fn(Phase) + Sync)) -> Result<(), String> {
    let r = put_in(feed, say);
    log(&match &r {
        Ok(()) => format!("update: {} is in place", feed.version),
        Err(e) => format!("update: {}: ERROR {e}", feed.version),
    });
    r
}

fn put_in(feed: &Feed, say: &(dyn Fn(Phase) + Sync)) -> Result<(), String> {
    let lock = UpdateLock::acquire().ok_or_else(busy)?;
    sweep();
    let have = fs::read(self_exe()).ok().map(|b| sha256_hex(&b));
    if have.as_deref() != Some(feed.installer.sha256.as_str()) {
        let work = Work::new()?;
        let new = work.0.join("WinRust.exe");
        fetch(feed, &new, say)?;
        apply_targets(&new, &[self_exe()], &put)?;
    }
    drop(lock); // the new WinRust.exe takes it itself
    say(Phase::Install);
    let o = Command::new(self_exe()).arg("--apply-update").creation_flags(0x0800_0000).output().map_err(|e| e.to_string())?;
    if !o.status.success() {
        let text = [&o.stdout, &o.stderr].map(|b| String::from_utf8_lossy(b).trim().to_string()).into_iter().find(|s| !s.is_empty());
        return Err(text.unwrap_or_else(|| o.status.to_string()));
    }
    say(Phase::Restart);
    // the files are in place: a program that would not stop runs its old copy until it is started again
    if let Err(e) = i18n::install::restart_all_stale_components(|t| crate::task::run(t).is_ok(), crate::task::run_prefix) {
        log(&format!("update: {e}"));
    }
    Ok(())
}

fn busy() -> String {
    t!("Обновление уже выполняется", "An update is already running", ar: "يوجد تحديث قيد التشغيل بالفعل", ja: "更新は既に実行中です", pt: "Uma atualização já está em andamento", zh: "更新正在进行中", es: "Ya hay una actualización en curso", de: "Ein Update läuft bereits", fr: "Une mise à jour est déjà en cours", tr: "Bir güncelleme zaten çalışıyor", tw: "更新正在進行中", uk: "Оновлення вже виконується", pl: "Aktualizacja już trwa", cs: "Aktualizace už probíhá", ko: "업데이트가 이미 진행 중입니다").into()
}

fn fetch(feed: &Feed, to: &Path, say: &(dyn Fn(Phase) + Sync)) -> Result<(), String> {
    let (file, over) = (&feed.installer, AtomicBool::new(false));
    say(Phase::Download(0.0));
    thread::scope(|s| {
        s.spawn(|| {
            while !over.load(Relaxed) {
                thread::sleep(Duration::from_millis(120));
                if let Ok(m) = fs::metadata(to) {
                    say(Phase::Download((m.len() as f32 / file.size.max(1) as f32).min(1.0)));
                }
            }
        });
        let r = online::download(&online::address(Some(&feed.version), &file.name), to, file.size.saturating_add(1024));
        over.store(true, Relaxed);
        r
    })?;
    let got = fs::read(to).map_err(|e| e.to_string())?;
    if sha256_hex(&got) != file.sha256 {
        return Err(tf!("{}: файл повреждён при загрузке. Повторите попытку.", "{}: the download is damaged. Try again.", ar: "{}: التنزيل تالف. أعد المحاولة.", ja: "{}: ダウンロードが壊れています。もう一度お試しください。", pt: "{}: o download está danificado. Tente de novo.", zh: "{}：下载已损坏，请重试。", es: "{}: la descarga está dañada. Inténtelo de nuevo.", de: "{}: Der Download ist beschädigt. Versuchen Sie es erneut.", fr: "{} : le téléchargement est abîmé. Réessayez.", tr: "{}: indirme bozuk. Yeniden deneyin.", tw: "{}：下載已損毀，請重試。", uk: "{}: завантаження пошкоджено. Спробуйте ще раз.", pl: "{}: pobrany plik jest uszkodzony. Spróbuj ponownie.", cs: "{}: stažený soubor je poškozený. Zkuste to znovu.", ko: "{}: 다운로드한 파일이 손상되었습니다. 다시 시도하세요.", file.name));
    }
    Ok(())
}

/// `WinRust.exe --apply-update`, run by the update as soon as this installer has been swapped in: the programs it carries go
/// over the installed ones.
pub(crate) fn apply_carried() -> Result<String, String> {
    if env::current_exe().and_then(|p| p.canonicalize()).ok() != self_exe().canonicalize().ok() {
        return Err("--apply-update: only the installed copy does this".into());
    }
    let _lock = UpdateLock::acquire().ok_or_else(busy)?;
    let work = Work::new()?;
    if crate::install::mn_first_install() {
        crate::install::mn_install()?; // under its name of today; asked for by an update, so nothing is newly installed
    }
    let changed = apply_payload(&work.0, &PAYLOAD, targets, &put, || widget(&work.0), || fs::write(marker(), PRODUCT_VERSION).map_err(|e| format!("wintahoe.txt: {e}")))?;
    crate::install::rename_links();
    updater_sync();
    Ok(format!("update: {PRODUCT_VERSION}: {}", changed.join(", ")))
}

/// The now-playing widget lives in the user's own folder: looked at and replaced with the user's rights, never with ours.
fn widget(work: &Path) -> Result<Option<&'static str>, String> {
    const NAME: &str = "view-bar-spotify.exe";
    let Some((_, bytes)) = PAYLOAD.iter().find(|(n, _)| *n == NAME).filter(|_| bar_dir().join("topbar.exe").is_file()) else { return Ok(None) };
    let Some(exe) = crate::install::vbs_exe() else { return Ok(None) }; // nobody is signed in
    let tmp = work.join(NAME);
    fs::write(&tmp, bytes).map_err(|e| format!("{NAME}: {e}"))?;
    i18n::launch::as_user(|| {
        let stale = needs_update(NAME, &exe, &sha256_hex(bytes))?;
        if stale {
            apply_targets(&tmp, std::slice::from_ref(&exe), &put)?;
        }
        Ok(stale.then_some(NAME))
    })
    .unwrap_or(Ok(None)) // nobody is signed in
}
