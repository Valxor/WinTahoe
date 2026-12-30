//! The apps pinned to the bar (the Dock in WinTahoe), from another program: the bar is asked and pins itself, it alone knows its
//! order, its icons and what Windows' own list says.
use std::ptr::null;
use windows_sys::Win32::{Foundation::LPARAM, UI::WindowsAndMessaging::{FindWindowW, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_COPYDATA}};

/// `dwData` of the WM_COPYDATA: "WRDK".
pub const REQUEST: usize = 0x5752_444B;
const MOST: usize = 32_768;

/// COPYDATASTRUCT.
#[repr(C)]
struct Data {
    kind: usize,
    bytes: u32,
    at: *const u16,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ask {
    State,
    Pin,
    Unpin,
}

fn send(ask: Ask, path: &str) -> Option<bool> {
    let class: Vec<u16> = "topbar\0".encode_utf16().collect();
    let bar = unsafe { FindWindowW(class.as_ptr(), null()) };
    if bar.is_null() {
        return None;
    }
    let mark = match ask { Ask::State => '?', Ask::Pin => '+', Ask::Unpin => '-' };
    let text: Vec<u16> = format!("{mark}{path}").encode_utf16().collect();
    let d = Data { kind: REQUEST, bytes: (text.len() * 2) as u32, at: text.as_ptr() };
    let mut answer = 0usize;
    let ok = unsafe { SendMessageTimeoutW(bar, WM_COPYDATA, 0, &d as *const Data as LPARAM, SMTO_ABORTIFHUNG, if ask == Ask::State { 300 } else { 3000 }, &mut answer) };
    match (ok, answer) {
        (0, _) | (_, 0) => None, // no answer, or a bar that does not know the question
        (_, a) => Some(a == 1),
    }
}

/// Whether `path` (a program, a shortcut or a folder) is on the bar; None without a bar to ask.
pub fn pinned(path: &str) -> Option<bool> {
    send(Ask::State, path)
}

pub fn set(path: &str, pin: bool) -> bool {
    send(if pin { Ask::Pin } else { Ask::Unpin }, path) == Some(pin)
}

/// The question in a WM_COPYDATA the bar got; None: the message is something else.
///
/// # Safety
/// `lp` must be the LPARAM of a WM_COPYDATA being handled.
pub unsafe fn question(lp: LPARAM) -> Option<(Ask, String)> {
    let d = unsafe { (lp as *const Data).as_ref() }?;
    let n = d.bytes as usize / 2;
    if d.kind != REQUEST || d.at.is_null() || !(2..=MOST).contains(&n) {
        return None;
    }
    let text = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(d.at, n) });
    let ask = match text.chars().next()? { '?' => Ask::State, '+' => Ask::Pin, '-' => Ask::Unpin, _ => return None };
    Some((ask, text[1..].to_string()))
}

/// What the menus say: to add, or to take off what is there.
pub fn label(pinned: bool) -> &'static str {
    let dock = crate::style::bar_style() == crate::style::Style::Mac;
    match (dock, pinned) {
        (true, false) => crate::t!("Добавить в Dock", "Add to the Dock", ar: "إضافة إلى Dock", ja: "Dockに追加", pt: "Adicionar ao Dock", zh: "添加到程序坞", es: "Añadir al Dock", de: "Zum Dock hinzufügen", fr: "Ajouter au Dock", tr: "Dock'a ekle", tw: "加入 Dock", uk: "Додати в Dock", pl: "Dodaj do Docka", cs: "Přidat do Docku", ko: "Dock에 추가"),
        (true, true) => crate::t!("Убрать из Dock", "Remove from the Dock", ar: "إزالة من Dock", ja: "Dockから削除", pt: "Remover do Dock", zh: "从程序坞移除", es: "Quitar del Dock", de: "Aus dem Dock entfernen", fr: "Retirer du Dock", tr: "Dock'tan kaldır", tw: "從 Dock 移除", uk: "Прибрати з Dock", pl: "Usuń z Docka", cs: "Odebrat z Docku", ko: "Dock에서 제거"),
        (false, false) => crate::t!("Закрепить на панели", "Pin to the bar", ar: "تثبيت على الشريط", ja: "バーに固定する", pt: "Fixar na barra", zh: "固定到任务栏", es: "Anclar a la barra", de: "An Leiste anheften", fr: "Épingler à la barre", tr: "Çubuğa sabitle", tw: "釘選到工作列", uk: "Закріпити на панелі", pl: "Przypnij do paska", cs: "Připnout na panel", ko: "막대에 고정"),
        (false, true) => crate::t!("Открепить от панели", "Unpin from the bar", ar: "إلغاء التثبيت من الشريط", ja: "バーから固定を外す", pt: "Desafixar da barra", zh: "从任务栏取消固定", es: "Desanclar de la barra", de: "Von Leiste lösen", fr: "Désépingler de la barre", tr: "Çubuktan kaldır", tw: "從工作列取消釘選", uk: "Відкріпити від панелі", pl: "Odepnij od paska", cs: "Odepnout z panelu", ko: "막대에서 제거"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_is_read_back_and_others_are_left_alone() {
        let text: Vec<u16> = r"+C:\Été\app.lnk".encode_utf16().collect();
        let mut d = Data { kind: REQUEST, bytes: (text.len() * 2) as u32, at: text.as_ptr() };
        assert_eq!(unsafe { question(&d as *const Data as LPARAM) }, Some((Ask::Pin, r"C:\Été\app.lnk".into())));
        d.kind = 1;
        assert_eq!(unsafe { question(&d as *const Data as LPARAM) }, None);
        assert_eq!(unsafe { question(0) }, None);
    }
}
