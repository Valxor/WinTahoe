//! Bar settings: colours and files and look import/export.

use super::*;

/// One colour of the look, from the colour panel.
pub(super) unsafe fn pick_color(i: usize, now: u32) {
    if let Some(c) = ask_color(WIN.get(), now) {
        i18n::style::set_custom_color(i, Some(c));
        relook(false);
    }
}

/// Asks for a colour, starting at `now`; None when cancelled.
pub(crate) fn ask_color(owner: HWND, now: u32) -> Option<u32> { i18n::panels::color::ask(owner, now) }

/// A file to save the looks to (`save`) or to read them from, None when cancelled.
unsafe fn ask_look_file(save: bool) -> Option<String> {
    pick_file(WIN.get(), save, "Text (*.txt)\0*.txt\0All files (*.*)\0*.*\0", "WinTahoe looks.txt")
}

/// Asks for a file: to write `default` to with `save`, else one that is there.
pub(crate) fn pick_file(owner: HWND, save: bool, filter: &str, default: &str) -> Option<String> {
    use i18n::panels::files::{self, Ask, Mode};
    let mode = if save { Mode::Save } else { Mode::Open };
    files::pick(owner, &Ask { mode, filter, name: if save { default } else { "" }, ..Ask::default() }).map(|p| p.to_string_lossy().into_owned())
}

/// A small message under the saved looks' own name (what the import and the export tell the user).
unsafe fn look_msg(text: &str, flags: u32) {
    winrust_common::alert::message_box(WIN.get(), wide(text).as_ptr(), wide(t!("Сохранённые виды", "Saved looks", ar: "المظاهر المحفوظة", ja: "保存した外観", pt: "Aparências salvas", zh: "已保存的外观", es: "Aspectos guardados", de: "Gespeicherte Designs", fr: "Apparences enregistrées", tr: "Kayıtlı görünümler", tw: "已儲存的外觀", ko: "저장된 모양", uk: "Збережені вигляди", pl: "Zapisane wyglądy", cs: "Uložené vzhledy")).as_ptr(), flags);
}

/// Writes every saved look to one text file (the same lines `themes.txt` carries), so the set travels between
/// machines and stays readable in an editor.
pub(super) unsafe fn export_looks() {
    let list = i18n::style::themes();
    if list.is_empty() {
        look_msg(t!("Пока нечего экспортировать — сохраните вид", "Nothing to export yet — save a look first", ar: "لا شيء لتصديره بعد — احفظ مظهرًا أولًا", ja: "まだ書き出すものがありません — 外観を保存してください", pt: "Nada para exportar ainda — salve uma aparência primeiro", zh: "暂无可导出的内容——请先保存外观", es: "Nada que exportar todavía — guarda un aspecto primero", de: "Noch nichts zu exportieren — speichern Sie zuerst ein Design", fr: "Rien à exporter pour l'instant — enregistrez d'abord une apparence", tr: "Henüz aktarılacak bir şey yok — önce bir görünüm kaydet", tw: "尚無可匯出的內容——請先儲存外觀", ko: "아직 내보낼 것이 없습니다 — 먼저 모양을 저장하세요", uk: "Поки що нічого експортувати — спершу збережіть вигляд", pl: "Nie ma jeszcze czego eksportować — najpierw zapisz wygląd", cs: "Zatím není co exportovat — nejprve uložte vzhled"), windows_sys::Win32::UI::WindowsAndMessaging::MB_ICONINFORMATION);
        return;
    }
    let Some(path) = ask_look_file(true) else { return };
    if winrust_common::user_fs::write(&path, i18n::style::themes_text(&list)).is_err() {
        look_msg(t!("Не удалось записать файл", "Could not write the file", ar: "تعذّرت كتابة الملف", ja: "ファイルを書き込めませんでした", pt: "Não foi possível gravar o arquivo", zh: "无法写入文件", es: "No se pudo escribir el archivo", de: "Die Datei konnte nicht geschrieben werden", fr: "Impossible d'écrire le fichier", tr: "Dosya yazılamadı", tw: "無法寫入檔案", ko: "파일을 쓸 수 없습니다", uk: "Не вдалося записати файл", pl: "Nie udało się zapisać pliku", cs: "Soubor nelze zapsat"), windows_sys::Win32::UI::WindowsAndMessaging::MB_ICONWARNING);
    }
}

/// Adds the looks a text file carries to the saved set: every look that parses, in order, under its own name —
/// a name the set already holds comes in as "Name 2", and a look the set has word for word stays out.
pub(super) unsafe fn import_looks() {
    let Some(path) = ask_look_file(false) else { return };
    let Ok(bytes) = std::fs::read(&path) else {
        look_msg(t!("Не удалось прочитать файл", "Could not read the file", ar: "تعذّرت قراءة الملف", ja: "ファイルを読み込めませんでした", pt: "Não foi possível ler o arquivo", zh: "无法读取文件", es: "No se pudo leer el archivo", de: "Die Datei konnte nicht gelesen werden", fr: "Impossible de lire le fichier", tr: "Dosya okunamadı", tw: "無法讀取檔案", ko: "파일을 읽을 수 없습니다", uk: "Не вдалося прочитати файл", pl: "Nie udało się odczytać pliku", cs: "Soubor nelze přečíst"), windows_sys::Win32::UI::WindowsAndMessaging::MB_ICONWARNING);
        return;
    };
    // UTF-8, or the UTF-16 a Notepad "Unicode" save leaves (a byte order mark says which)
    let text = if bytes.starts_with(&[0xFF, 0xFE]) {
        String::from_utf16_lossy(&bytes[2..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<u16>>())
    } else {
        String::from_utf8_lossy(&bytes).into_owned()
    };
    let mut list = i18n::style::themes();
    let mut added = 0usize;
    for t in i18n::style::themes_from_text(&text) {
        let mut name = t.name.clone();
        let mut k = 2;
        loop {
            match list.iter().find(|x| x.name == name) {
                None => break,
                Some(x) if x.style == t.style && x.colors == t.colors && x.opacity == t.opacity => { name.clear(); break; } // the set has this look already
                Some(_) => { name = format!("{} {}", t.name, k); k += 1; }
            }
        }
        if !name.is_empty() {
            list.push(i18n::style::Theme { name, ..t });
            added += 1;
        }
    }
    if added == 0 {
        look_msg(t!("В файле нет новых видов", "No new looks in the file", ar: "لا توجد مظاهر جديدة في الملف", ja: "ファイルに新しい外観はありません", pt: "Nenhuma aparência nova no arquivo", zh: "文件中没有新外观", es: "No hay aspectos nuevos en el archivo", de: "Keine neuen Designs in der Datei", fr: "Aucune nouvelle apparence dans le fichier", tr: "Dosyada yeni görünüm yok", tw: "檔案中沒有新外觀", ko: "파일에 새로운 모양이 없습니다", uk: "У файлі немає нових оформлень", pl: "W pliku nie ma nowych wyglądów", cs: "V souboru nejsou žádné nové vzhledy"), windows_sys::Win32::UI::WindowsAndMessaging::MB_ICONINFORMATION);
    } else {
        i18n::style::save_themes(&list);
        relook(false);
    }
}
