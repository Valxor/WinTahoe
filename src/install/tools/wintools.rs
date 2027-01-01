use super::*;
use super::super::wintools_links::{self, WT_LINKS};
use winrust_common::assoc::{WT_REPLACES, WT_TYPES};
use winrust_common::wintools::{SELECTION_FILE, WtSelection};

pub(crate) fn wt_dir() -> PathBuf {
    program_files().join("wintools")
}

pub(crate) fn wt_selection_file() -> PathBuf {
    wt_dir().join(SELECTION_FILE)
}

fn ifeo(exe: &str) -> String {
    format!(r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\{exe}")
}

fn wt_redirected(key: &str) -> bool {
    i18n::reg::get_text(key, "Debugger").is_some_and(|d| {
        d.trim_matches('"').eq_ignore_ascii_case(&wt_dir().join("wintools.exe").to_string_lossy())
    })
}

fn restore_one_ifeo(name: &str) -> Result<(), String> {
    let key = ifeo(name);
    if wt_redirected(&key) {
        reg_del_val(&key, "Debugger")?;
    }
    if reg_dword(&key, "WinRustUseFilter") == Some(1) {
        reg_add_dword(&key, "UseFilter", 1)?;
        reg_del_val(&key, "WinRustUseFilter")?;
    }
    Ok(())
}

pub(crate) fn wt_leftovers() -> bool {
    // Older installs have no selection file. Restore redirects even when the exe was removed.
    WT_REPLACES.iter().any(|name| {
        let key = ifeo(name);
        wt_redirected(&key) || i18n::reg::get_dword(&key, "WinRustUseFilter") == Some(1)
    })
}

fn wt_restore() -> Result<(), String> {
    for name in WT_REPLACES {
        restore_one_ifeo(name)?;
    }
    Ok(())
}

/// IFEO Debugger for selected tools; restores any previously redirected tool that is no longer selected.
/// Another program's Debugger is always left alone.
fn wt_sync_redirect(selected: WtSelection) -> Result<(), String> {
    let exe = format!("\"{}\"", wt_dir().join("wintools.exe").display());
    let targets = selected.ifeo_targets();
    for name in WT_REPLACES {
        if !targets.contains(&name) {
            restore_one_ifeo(name)?;
            continue;
        }
        let key = ifeo(name);
        if reg_str(&key, "Debugger").is_some() && !wt_redirected(&key) {
            soft(name, Err(tf!("уже заменён другой программой, не трогаю", "already replaced by another program, left alone", ar: "استُبدل بالفعل ببرنامج آخر، فتُرك كما هو", es: "ya reemplazado por otro programa, se deja como está", tw: "已由其他程式取代，保持不變", uk: "уже замінено іншою програмою, не чіпаю", de: "bereits durch ein anderes Programm ersetzt, bleibt unverändert", pl: "już zastąpione przez inny program, pozostawiono bez zmian", ja: "既に別のプログラムに置き換えられているため、そのままにしました", pt: "já substituído por outro programa, deixado como está", zh: "已被其他程序替换，保持不变", cs: "už nahrazeno jiným programem, ponecháno beze změny", fr: "déjà remplacé par un autre programme, laissé tel quel", tr: "başka bir programla zaten değiştirilmiş, olduğu gibi bırakıldı", ko: "이미 다른 프로그램으로 대체되어 그대로 두었습니다")));
            continue;
        }
        // Windows 11 filters notepad.exe to its Store app, which skips the Debugger above
        if reg_dword(&key, "UseFilter") == Some(1) {
            reg_add_dword(&key, "WinRustUseFilter", 1)?;
            reg_add_dword(&key, "UseFilter", 0)?;
        }
        reg_add_str(&key, "Debugger", &exe)?;
    }
    Ok(())
}

/// The Start Menu shortcuts of `selected`; those of the others go, in whichever language they were made.
fn wt_sync_links(selected: WtSelection) {
    let exe = wt_dir().join("wintools.exe");
    let quote = |p: &Path| format!("'{}'", p.display().to_string().replace('\'', "''"));
    for (i, (ru, en, tool)) in WT_LINKS.into_iter().enumerate() {
        let remove = !selected.has_id(tool);
        let candidates: Vec<PathBuf> = wintools_links::names(ru, en).into_iter().map(start_lnk).collect();
        if remove && !candidates.iter().any(|p| p.exists()) {
            continue;
        }
        let preferred = start_lnk(i18n::tables::extra(en, t!(ru, en)));
        let names = candidates.iter().map(|p| quote(p)).collect::<Vec<_>>().join(",");
        let script = format!("& {{\n{}\n}} {} '{tool}' {i} {} @({names}) ${remove}",
            include_str!("../wintools-link.ps1"), quote(&exe), quote(&preferred));
        soft(en, run("powershell", &["-NoProfile", "-NonInteractive", "-Command", &script]));
    }
}

fn remove_open_with_entry(prog: &str, app: &str, tool: &str, exts: &[&str]) {
    for e in exts {
        let _ = reg_del_val(&format!(r"HKLM\SOFTWARE\Classes\.{e}\OpenWithProgids"), prog);
    }
    let _ = reg_del_val(r"HKLM\SOFTWARE\RegisteredApplications", app);
    let _ = reg_del_tree(&format!(r"HKLM\SOFTWARE\Classes\{prog}"));
    let _ = reg_del_tree(&format!(r"HKLM\SOFTWARE\WinRust\wintools\{tool}"));
}

fn wt_open_without() {
    for (prog, app, tool, _, exts) in WT_TYPES {
        remove_open_with_entry(prog, app, tool, exts);
    }
    let _ = reg_del_tree(r"HKLM\SOFTWARE\WinRust\wintools");
    super::assoc::notify_assoc_changed();
}

/// All of them on a new install; an update keeps what WinRust's own installer was told to leave out.
pub(crate) fn wt_install() -> Result<(), String> {
    let selected = if wt_dir().join("wintools.exe").is_file() { winrust_common::wintools::load_from(&wt_selection_file()) } else { WtSelection::ALL };
    tool_install("wintools.exe", &wt_dir(), None)?;
    winrust_common::wintools::save_to(&wt_selection_file(), selected)?;
    wt_sync_links(selected);
    soft("Open with", wt_sync_open_with(selected));
    wt_sync_redirect(selected)
}

/// "Open with" and Default apps entries for selected tools; removes entries for deselected tools.
fn wt_sync_open_with(selected: WtSelection) -> Result<(), String> {
    let exe = wt_dir().join("wintools.exe").display().to_string();
    let add = |key: &str, name: Option<&str>, data: &str| reg_add_str(key, name.unwrap_or(""), data);
    for (prog, app, tool, what, exts) in WT_TYPES {
        if !selected.has_id(tool) {
            remove_open_with_entry(prog, app, tool, exts);
            continue;
        }
        let what = i18n::tables::extra(what, what);
        let shown = i18n::names::tool(tool).unwrap_or_default();
        let app_display = shown.as_str();
        let icon = super::assoc::icon_ref(&exe, super::assoc::wt_icon_id(tool));
        let prog_key = format!(r"HKLM\SOFTWARE\Classes\{prog}");
        add(&prog_key, None, what)?;
        add(&prog_key, Some("FriendlyTypeName"), what)?;
        add(&format!(r"{prog_key}\DefaultIcon"), None, &icon)?;
        add(&format!(r"{prog_key}\Application"), Some("ApplicationName"), app_display)?;
        add(&format!(r"{prog_key}\Application"), Some("ApplicationDescription"), what)?;
        add(&format!(r"{prog_key}\Application"), Some("ApplicationIcon"), &icon)?;
        add(&format!(r"{prog_key}\shell\open\command"), None, &format!("\"{exe}\" {tool} \"%1\""))?;
        let caps = format!(r"SOFTWARE\WinRust\wintools\{tool}\Capabilities");
        add(&format!(r"HKLM\{caps}"), Some("ApplicationName"), app_display)?;
        add(&format!(r"HKLM\{caps}"), Some("ApplicationDescription"), what)?;
        add(&format!(r"HKLM\{caps}"), Some("ApplicationIcon"), &icon)?;
        for e in exts {
            add(&format!(r"HKLM\{caps}\FileAssociations"), Some(&format!(".{e}")), prog)?;
            reg_add_none(&format!(r"HKLM\SOFTWARE\Classes\.{e}\OpenWithProgids"), prog)?;
        }
        add(r"HKLM\SOFTWARE\RegisteredApplications", Some(app), &caps)?;
    }
    super::assoc::notify_assoc_changed();
    Ok(())
}

pub(crate) fn wt_uninstall() -> Result<(), String> {
    wt_restore()?; // first: with the exe gone, Notepad and the rest would not start at all
    wt_sync_links(WtSelection::EMPTY);
    wt_open_without();
    tool_remove("wintools")
}
