//! Command line: list / install / update / uninstall / rollback (see README).
use crate::*;

mod list;
mod preview;

fn preview_usage() -> &'static str {
    t!("Usage: plugin-launcher install <plugin>...|all --dry-run --json", "Usage: plugin-launcher install <plugin>...|all --dry-run --json", fr: "Utilisation : plugin-launcher install <plugin>...|all --dry-run --json", tw: "用法：plugin-launcher install <外掛程式>...|all --dry-run --json", uk: "Використання: plugin-launcher install <plugin>...|all --dry-run --json", es: "Uso: plugin-launcher install <plugin>...|all --dry-run --json", de: "Verwendung: plugin-launcher install <plugin>...|all --dry-run --json", pl: "Użycie: plugin-launcher install <plugin>...|all --dry-run --json", ja: "使い方: plugin-launcher install <plugin>...|all --dry-run --json", pt: "Uso: plugin-launcher install <plugin>...|all --dry-run --json", zh: "用法：plugin-launcher install <plugin>...|all --dry-run --json", cs: "Použití: plugin-launcher install <plugin>...|all --dry-run --json", tr: "Kullanım: plugin-launcher install <plugin>...|all --dry-run --json", ko: "사용법: plugin-launcher install <plugin>...|all --dry-run --json", ar: "الاستخدام: plugin-launcher install <plugin>...|all --dry-run --json")
}

fn plugin_index(name: &str) -> Option<usize> {
    PLUGINS.iter().position(|p| p.name == name)
}

fn install_indices<'a>(names: &[&'a str]) -> Result<Vec<usize>, &'a str> {
    install_order(names, rows, |n| plugin_index(n).filter(|&i| PLUGINS[i].offered))
}

fn unknown_plugin(n: &str) -> String {
    tf!("неизвестный плагин: {n}", "unknown plugin: {n}", ar: "مكوّن إضافي غير معروف: {n}", ja: "不明なプラグイン: {n}", pt: "plugin desconhecido: {n}", zh: "未知插件：{n}", es: "plugin desconocido: {n}", de: "unbekanntes Plugin: {n}", fr: "composant inconnu : {n}", tr: "bilinmeyen plugin(sanırım): {n}", tw: "未知的外掛程式：{n}", uk: "невідомий плагін: {n}", pl: "nieznana wtyczka: {n}", cs: "neznámý plugin: {n}", ko: "알 수 없는 플러그인: {n}")
}

fn no_autoupdate() -> &'static str {
    t!("WinTahoe обновляется через своё окно: WinRust.exe --update", "WinTahoe is updated in its own window: WinRust.exe --update", ar: "يُحدَّث WinTahoe من نافذته الخاصة: WinRust.exe --update", ja: "WinTahoe は専用のウィンドウで更新します: WinRust.exe --update", pt: "A WinTahoe é atualizada na própria janela: WinRust.exe --update", zh: "WinTahoe 在自己的窗口中更新：WinRust.exe --update", es: "WinTahoe se actualiza en su propia ventana: WinRust.exe --update", de: "WinTahoe wird in seinem eigenen Fenster aktualisiert: WinRust.exe --update", fr: "WinTahoe se met à jour dans sa propre fenêtre : WinRust.exe --update", tr: "WinTahoe kendi penceresinden güncellenir: WinRust.exe --update", tw: "WinTahoe 在自己的視窗中更新：WinRust.exe --update", uk: "WinTahoe оновлюється у власному вікні: WinRust.exe --update", pl: "WinTahoe aktualizuje się we własnym oknie: WinRust.exe --update", cs: "WinTahoe se aktualizuje ve vlastním okně: WinRust.exe --update", ko: "WinTahoe는 자체 창에서 업데이트합니다: WinRust.exe --update")
}

fn install_preview(args: Result<Vec<&str>, preview::Usage>) -> i32 {
    let Ok(names) = args else {
        eprintln!("{}", preview_usage());
        return 2;
    };
    let indices = match install_indices(&names) {
        Ok(indices) => indices,
        Err(name) => {
            eprintln!("{}", unknown_plugin(name));
            return 2;
        }
    };
    let warnings = indices.into_iter().map(|i| (PLUGINS[i].name, kept_text(PLUGINS[i].name).unwrap_or(PLUGINS[i].warn.get())));
    let document = preview::json(warnings);
    let mut stdout = std::io::stdout().lock();
    match writeln!(stdout, "{document}").and_then(|_| stdout.flush()) {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("{}", winrust_common::tf!("Could not write the install preview: {error}", "Could not write the install preview: {error}", fr: "Impossible d’écrire l’aperçu de l’installation : {error}", ar: "تعذر كتابة معاينة التثبيت: {error}", tw: "無法輸出安裝預覽：{error}", uk: "Не вдалося записати попередній перегляд установлення: {error}", es: "No se pudo escribir la vista previa de instalación: {error}", de: "Installationsvorschau konnte nicht geschrieben werden: {error}", pl: "Nie udało się zapisać podglądu instalacji: {error}", ja: "インストールのプレビューを書き込めませんでした: {error}", pt: "Não foi possível gravar a prévia da instalação: {error}", zh: "无法写入安装预览：{error}", cs: "Náhled instalace se nepodařilo zapsat: {error}", tr: "Yükleme önizlemesi yazılamadı: {error}", ko: "설치 미리 보기를 쓸 수 없습니다: {error}"));
            1
        }
    }
}

// ---------- command line ----------
//
//   plugin-launcher list
//   plugin-launcher install <plugin>... --yes   (several names, or `all` for the defaults; without --yes it only prints warnings)
//   ... --full | --minimal    (full: the apps of Windows that WinTahoe has one of its own for are no longer offered)
//   plugin-launcher uninstall <plugin>
//   plugin-launcher rollback --yes [--settings]   (--settings: the settings of the user go too)
//   plugin-launcher try [minutes]           (the bar for a while from a temporary folder, then everything as it was)
//   WinRust.exe --update                    the update window; --apply-update is what it runs afterwards (src/update)
// Exit code 0 = done, 1 = failed, 2 = bad arguments or --yes missing. Run it from an elevated terminal: the manifest
// demands admin, and from a normal one Windows opens a separate elevated console whose output is lost.

pub(crate) fn cli(args: &[String]) -> i32 {
    // A windows-subsystem exe has no console of its own: use stdout if the caller redirected it (pipe, file),
    // else attach to the parent's console and write to it directly.
    let stdout_available = || {
        let output = unsafe { GetStdHandle(STD_OUTPUT_HANDLE) };
        !output.is_null() && output != INVALID_HANDLE_VALUE
    };
    let redirected = stdout_available();
    if let Some(args) = preview::install_args(args) {
        if !redirected {
            unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
            if !stdout_available() {
                return 1;
            }
        }
        return install_preview(args);
    }
    let mut out: Box<dyn Write> = if redirected {
        Box::new(std::io::stdout())
    } else {
        unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
        winrust_common::utf8_console();
        fs::OpenOptions::new().write(true).open("CONOUT$").map_or_else(|_| Box::new(std::io::sink()) as Box<dyn Write>, |f| Box::new(f))
    };
    let mut say = |s: &str| {
        let _ = writeln!(out, "{s}");
    };
    let yes = args.iter().any(|a| a == "--yes");
    // `--lang zh` (or `--lang=zh`) also switches the interface language, so one elevated command installs and enables
    // it: the components restarted below read lang.txt and start in it.
    let lang_arg = args.iter().enumerate().find_map(|(i, a)| match a.strip_prefix("--lang=") {
        Some(v) => Some(v.to_string()),
        None if a == "--lang" => args.get(i + 1).cloned(),
        None => None,
    });
    let mut words: Vec<&str> = Vec::new();
    let mut skip = false;
    for a in args.iter().map(String::as_str) {
        if skip {
            skip = false;
        } else if matches!(a, "--yes" | "--full" | "--minimal") || a.starts_with("--lang=") {
            continue;
        } else if a == "--lang" {
            skip = true;
        } else {
            words.push(a);
        }
    }
    if let Some(code) = &lang_arg {
        let l = i18n::Lang::parse(code);
        i18n::set_lang(l);
        say(&tf!("Язык: {}", "Language: {}", ar: "اللغة: {}", ja: "言語: {}", pt: "Idioma: {}", zh: "语言：{}", es: "Idioma: {}", de: "Sprache: {}", fr: "Langue\u{00a0}: {}", tr: "Dil: {}", tw: "語言：{}", ko: "언어: {}", uk: "Мова: {}", pl: "Język: {}", cs: "Jazyk: {}", l.name()));
    }
    let usage = t!("использование: plugin-launcher list | install <плагин>...|all --yes | update <плагин>|all | uninstall <плагин> | rollback --yes [--settings] | try [минут] [--lang en|ru|ja|pt|zh|cs|es|de|fr|tr|zh-TW|ko|uk|ar|pl]", "usage: plugin-launcher list | install <plugin>...|all --yes | update <plugin>|all | uninstall <plugin> | rollback --yes [--settings] | try [minutes] [--lang en|ru|ja|pt|zh|cs|es|de|fr|tr|zh-TW|ko|uk|ar|pl]", ar: "الاستخدام: plugin-launcher list | install <plugin>...|all --yes | update <plugin>|all | uninstall <plugin> | rollback --yes [--settings] | try [minutes] [--lang en|ru|ja|pt|zh|cs|es|de|fr|tr|zh-TW|ko|uk|ar|pl]", ja: "使い方: plugin-launcher list | install <プラグイン>...|all --yes | update <プラグイン>|all | uninstall <プラグイン> | rollback --yes [--settings] [--lang en|ru|ja|pt|zh|cs|es|de|fr|tr|zh-TW|ko|uk|ar|pl]", pt: "uso: plugin-launcher list | install <plugin>...|all --yes | update <plugin>|all | uninstall <plugin> | rollback --yes [--settings] [--lang en|ru|ja|pt|zh|cs|es|de|fr|tr|zh-TW|ko|uk|ar|pl]", zh: "用法：plugin-launcher list | install <插件>...|all --yes | update <插件>|all | uninstall <插件> | rollback --yes [--settings] [--lang en|ru|ja|pt|zh|cs|es|de|fr|tr|zh-TW|ko|uk|ar|pl]", es: "uso: plugin-launcher list | install <plugin>...|all --yes | update <plugin>|all | uninstall <plugin> | rollback --yes [--settings] | try [minutos] [--lang en|ru|ja|pt|zh|cs|es|uk|ar|pl]", de: "Verwendung: plugin-launcher list | install <Plugin>...|all --yes | update <Plugin>|all | uninstall <Plugin> | rollback --yes [--settings] | try [Minuten] [--lang en|ru|ja|pt|zh|cs|es|de|fr|tr|zh-TW|ko|uk|ar|pl]", tw: "用法：plugin-launcher list | install <外掛程式>...|all --yes | update <外掛程式>|all | uninstall <外掛程式> | rollback --yes [--settings] | try [分鐘] [--lang en|ru|ja|pt|zh|cs|es|de|fr|tr|zh-TW|ko|uk|ar|pl]", uk: "використання: plugin-launcher list | install <плагін>...|all --yes | update <плагін>|all | uninstall <плагін> | rollback --yes [--settings] | try [хвилин] [--lang en|ru|ja|pt|zh|cs|es|de|fr|tr|zh-TW|ko|uk|ar|pl]", pl: "użycie: plugin-launcher list | install <plugin>...|all --yes | update <plugin>|all | uninstall <plugin> | rollback --yes [--settings] | try [minuty] [--lang en|ru|ja|pt|zh|cs|es|de|fr|tr|zh-TW|ko|uk|ar|pl]");
    let result = match words.as_slice() {
        ["list"] => {
            let rows: Vec<(&str, &str)> = PLUGINS.iter().filter(|p| p.offered || (p.installed)()).map(|p| {
                let status = if (p.installed)() {
                    t!("установлен", "installed", ar: "مثبّت", ja: "インストール済み", pt: "instalado", zh: "已安装", es: "instalado", de: "installiert", fr: "installé", tr: "yüklendi", tw: "已安裝", uk: "установлено", pl: "zainstalowano", cs: "nainstalováno", ko: "설치됨")
                } else {
                    t!("не установлен", "not installed", ar: "غير مثبّت", ja: "未インストール", pt: "não instalado", zh: "未安装", es: "no instalado", de: "nicht installiert", fr: "non installé", tr: "yüklenmedi", tw: "未安裝", uk: "не встановлено", pl: "nie zainstalowano", cs: "nenainstalováno", ko: "설치되지 않음")
                };
                (p.name, status)
            }).collect();
            for line in list::format_rows(&rows) {
                say(&line);
            }
            return 0;
        }
        ["install", names @ ..] if !names.is_empty() => {
            let idx = match install_indices(names) {
                Ok(indices) => indices,
                Err(name) => return { say(&unknown_plugin(name)); 2 },
            };
            if !yes {
                for &i in &idx {
                    let warn = kept_text(PLUGINS[i].name).unwrap_or(PLUGINS[i].warn.get());
                    say(&format!("{}: {}", PLUGINS[i].name, warn));
                    if let Some(note) = (PLUGINS[i].name == RUST_EXPLORER).then(rx_guests_note).flatten() {
                        say(&note);
                    }
                }
                return { say(t!("Ничего не изменено. Повторите с --yes, чтобы установить.", "Nothing changed. Repeat with --yes to install.", ar: "لم يتغير شيء. كرر الأمر مع --yes للتثبيت.", ja: "何も変更していません。--yes を付けてやり直してください。", pt: "Nada foi alterado. Repita com --yes para instalar.", zh: "没有任何更改。请加上 --yes 重新执行以安装。", es: "No se cambió nada. Repite con --yes para instalar.", de: "Nichts geändert. Zum Installieren mit --yes wiederholen.", fr: "Aucune modification. Relancez avec --yes pour installer.", tr: "Hiçbirşey değişikliğe uğramadı Lütfen indirmeyi --yes yazarak tekrar deneyin.", tw: "沒有任何變更。請加上 --yes 重新執行以安裝。", uk: "Нічого не змінено. Повторіть із --yes, щоб встановити.", pl: "Nic nie zmieniono. Powtórz z --yes, aby zainstalować.", cs: "Nic se nezměnilo. Pro instalaci zopakujte s --yes.", ko: "바뀐 것이 없습니다. 설치하려면 --yes를 붙여 다시 실행하세요.")); 2 };
            }
            // one that fails or is already there does not stop the rest
            let mut failed = false;
            if let Some(full) = args.iter().rev().find_map(|a| match a.as_str() { "--full" => Some(true), "--minimal" => Some(false), _ => None }) {
                if let Err(e) = i18n::apps::replaced::set_enabled(full) {
                    failed = true;
                    say(&format!("--full: {e}"));
                }
            }
            for i in idx {
                if (PLUGINS[i].installed)() {
                    say(&tf!("{} уже установлен", "{} is already installed", ar: "{} مثبّت بالفعل", ja: "{} はインストール済みです", pt: "{} já está instalado", zh: "{} 已经安装", es: "{} ya está instalado", de: "{} ist bereits installiert", fr: "{} est déjà installé", tr: "{} zaten inik aslanım", tw: "{} 已經安裝", uk: "{} уже встановлено", pl: "{} jest już zainstalowany", cs: "{} už je nainstalován", ko: "{}은(는) 이미 설치되어 있습니다", PLUGINS[i].name));
                    continue;
                }
                match install_plugin(i) {
                    Ok(m) => say(&m),
                    Err(e) => {
                        failed = true;
                        say(&tf!("ошибка: {0}: {1}", "error: {0}: {1}", ar: "خطأ: {0}: {1}", ja: "エラー: {0}: {1}", pt: "erro: {0}: {1}", zh: "错误：{0}：{1}", es: "error: {0}: {1}", de: "Fehler: {0}: {1}", fr: "erreur : {0} : {1}", tr: "hata: {0}: {1}", tw: "錯誤：{0}：{1}", uk: "помилка: {0}: {1}", pl: "błąd: {0}: {1}", cs: "chyba: {0}: {1}", ko: "오류: {0}: {1}", PLUGINS[i].name, e));
                    }
                }
            }
            return if failed { 1 } else { 0 };
        }
        // every installed component of WinTahoe in table order (one UAC prompt for all)
        ["update", "all"] => {
            let mut failed = false;
            for i in rows().filter(|&i| (PLUGINS[i].installed)()) {
                match install_plugin(i) {
                    Ok(m) => say(&m),
                    Err(e) => {
                        failed = true;
                        say(&tf!("ошибка: {0}: {1}", "error: {0}: {1}", ar: "خطأ: {0}: {1}", ja: "エラー: {0}: {1}", pt: "erro: {0}: {1}", zh: "错误：{0}：{1}", es: "error: {0}: {1}", de: "Fehler: {0}: {1}", fr: "erreur : {0} : {1}", tr: "hata: {0}: {1}", tw: "錯誤：{0}：{1}", uk: "помилка: {0}: {1}", pl: "błąd: {0}: {1}", cs: "chyba: {0}: {1}", ko: "오류: {0}: {1}", PLUGINS[i].name, e));
                    }
                }
            }
            return if failed { 1 } else { 0 };
        }
        ["update", n] => match plugin_index(n) {
            None => return { say(&tf!("неизвестный плагин: {n}", "unknown plugin: {n}", ar: "مكوّن إضافي غير معروف: {n}", ja: "不明なプラグイン: {n}", pt: "plugin desconhecido: {n}", zh: "未知插件：{n}", es: "plugin desconocido: {n}", de: "unbekanntes Plugin: {n}", fr: "composant inconnu : {n}", tr: "bilinmeyen plugin(sanırım): {n}", tw: "未知的外掛程式：{n}", uk: "невідомий плагін: {n}", pl: "nieznana wtyczka: {n}", cs: "neznámý plugin: {n}", ko: "알 수 없는 플러그인: {n}")); 2 },
            Some(i) if !(PLUGINS[i].installed)() => return { say(&tf!("{n} не установлен (используйте install)", "{n} is not installed (use install)", ar: "{n} غير مثبّت (استخدم install)", ja: "{n} はインストールされていません (install を使用してください)", pt: "{n} não está instalado (use install)", zh: "{n} 未安装（请使用 install）", es: "{n} no está instalado (usa install)", de: "{n} ist nicht installiert (install verwenden)", fr: "{n} n’est pas installé (utilisez install)", tr: "{n} inik değil (indirmeyi kullansana :( )", tw: "{n} 尚未安裝（請使用 install）", uk: "{n} не встановлено (використовуйте install)", pl: "{n} nie jest zainstalowany (użyj install)", cs: "{n} není nainstalován (použijte install)", ko: "{n}이(가) 설치되어 있지 않습니다(install 사용)")); 2 },
            Some(i) => install_plugin(i),
        },
        ["uninstall", n] => match plugin_index(n) {
            None => return { say(&tf!("неизвестный плагин: {n}", "unknown plugin: {n}", ar: "مكوّن إضافي غير معروف: {n}", ja: "不明なプラグイン: {n}", pt: "plugin desconhecido: {n}", zh: "未知插件：{n}", es: "plugin desconocido: {n}", de: "unbekanntes Plugin: {n}", fr: "composant inconnu : {n}", tr: "bilinmeyen plugin(sanırım): {n}", tw: "未知的外掛程式：{n}", uk: "невідомий плагін: {n}", pl: "nieznana wtyczka: {n}", cs: "neznámý plugin: {n}", ko: "알 수 없는 플러그인: {n}")); 2 },
            Some(i) if !(PLUGINS[i].installed)() && !leftovers(n) => return { say(&tf!("{n} не установлен", "{n} is not installed", ar: "{n} غير مثبّت", ja: "{n} はインストールされていません", pt: "{n} não está instalado", zh: "{n} 未安装", es: "{n} no está instalado", de: "{n} ist nicht installiert", fr: "{n} n’est pas installé", tr: "{n} inik değil", tw: "{n} 尚未安裝", uk: "{n} не встановлено", pl: "{n} nie jest zainstalowany", cs: "{n} není nainstalován", ko: "{n}이(가) 설치되어 있지 않습니다")); 0 },
            Some(i) => match linked(PLUGINS[i].name, false).and_then(|(dep, _)| plugin_index(dep)).filter(|&d| (PLUGINS[d].installed)()) {
                // the window switches the dependent off first; without its bar the replaced Explorer has no taskbar
                Some(d) => return { say(&tf!("сначала удалите {}: он не работает без {n}", "uninstall {} first: it needs {n}", fr: "désinstallez d’abord {} : il a besoin de {n}", ar: "ألغِ تثبيت {} أولًا: فهو يحتاج إلى {n}", tw: "請先解除安裝 {}：它需要 {n}", uk: "спочатку видаліть {}: він не працює без {n}", es: "desinstale {} primero: necesita {n}", de: "Zuerst {} deinstallieren: es benötigt {n}", pl: "najpierw odinstaluj {}: wymaga {n}", ja: "先に {} をアンインストールしてください: {n} が必要としています", pt: "desinstale {} primeiro: ele precisa de {n}", zh: "请先卸载 {}：它需要 {n}", cs: "nejprve odinstalujte {}: potřebuje {n}", tr: "önce {} uygulamasını kaldırın: {n} gerektiriyor", ko: "먼저 {}을(를) 제거하세요. {n}이(가) 필요합니다", PLUGINS[d].name)); 2 },
                None => uninstall_plugin(i),
            },
        },
        ["--apply-update"] => apply_carried(),
        // what the hourly task of an earlier WinRust asks for: it is gone after the next install
        ["autoupdate", ..] => Err(no_autoupdate().into()),
        ["try", rest @ ..] if rest.len() <= 1 => match minutes(rest.first().copied()) {
            Some(m) => trial(m),
            None => return { say(usage); 2 },
        },
        ["rollback"] if yes => rollback(Settings::Keep),
        ["rollback", "--settings"] if yes => rollback(Settings::Delete),
        ["rollback", "--ask"] if yes => rollback(Settings::Ask), // "Installed apps" of Windows
        ["rollback"] => return { say(t!("Удаляет все установленные плагины. Повторите с --yes.", "Removes every installed plugin. Repeat with --yes.", ja: "インストール済みのプラグインをすべて削除します。--yes を付けてやり直してください。", pt: "Remove todos os plugins instalados. Repita com --yes.", zh: "会移除所有已安装的插件。请加上 --yes 重新执行。", es: "Quita todos los plugins instalados. Repite con --yes para instalar.", de: "Entfernt jedes installierte Plugin. Mit --yes wiederholen.", fr: "Supprime tous les composants installés. Relancez avec --yes.", tr: "Bütün pluginler yok olacak, emin misiniz? Eminseniz --yes yazın", tw: "將移除所有已安裝的外掛程式。請加上 --yes 重新執行。", uk: "Видаляє всі встановлені плагіни. Повторіть із --yes.", ar: "يزيل كل المكونات الإضافية المثبّتة. كرر الأمر مع --yes.", pl: "Usuwa wszystkie zainstalowane wtyczki. Powtórz z --yes.", cs: "Odebere všechny nainstalované pluginy. Zopakujte s --yes.", ko: "설치된 모든 플러그인을 제거합니다. --yes를 붙여 다시 실행하세요.")); 2 },
        _ => return { say(usage); say(preview_usage()); 2 },
    };
    match result {
        Ok(m) => { say(&m); 0 }
        Err(e) => { say(&tf!("ошибка: {e}", "error: {e}", ar: "خطأ: {e}", ja: "エラー: {e}", pt: "erro: {e}", zh: "错误：{e}", es: "error: {e}", de: "Fehler: {e}", fr: "erreur : {e}", tr: "hata: {e}", tw: "錯誤：{e}", uk: "помилка: {e}", pl: "błąd: {e}", cs: "chyba: {e}", ko: "오류: {e}")); 1 }
    }
}
