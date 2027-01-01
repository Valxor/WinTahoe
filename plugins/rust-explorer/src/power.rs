//! The shut-down box behind Alt+F4 on the desktop (#189). Explorer shows one there, so our desktop shows its own:
//! an alert (`winrust_common::alert`) with one button per action.
#![allow(unsafe_op_in_unsafe_fn)]
use crate::w;
use std::{ptr, sync::atomic::{AtomicBool, AtomicIsize, Ordering::SeqCst}};
use winrust_common::{alert::{self, Alert, Button, Sign}, power::Action, t};
use windows_sys::Win32::{
    Foundation::HWND,
    UI::WindowsAndMessaging::{IDCANCEL, MB_ICONWARNING, SetForegroundWindow},
};

static OPEN: AtomicBool = AtomicBool::new(false); // one box at a time
static BOX: AtomicIsize = AtomicIsize::new(0); // its window while it is on screen

const FIRST_ID: i32 = 101; // clear of IDCANCEL

/// Top to bottom. The first one has the focus, like in Explorer's box: Alt+F4, Enter shuts down.
const ACTIONS: [Action; 4] = [Action::ShutDown, Action::Restart, Action::Sleep, Action::SignOut];

fn action_of(id: i32) -> Option<Action> {
    usize::try_from(id - FIRST_ID).ok().and_then(|i| ACTIONS.get(i)).copied()
}

/// `&` marks the key that picks the line.
fn label(a: Action) -> &'static str {
    match a {
        Action::ShutDown => t!("&Завершение работы", "&Shut down", ar: "&إيقاف التشغيل", ja: "シャットダウン(&U)", pt: "&Desligar", zh: "关机(&U)", es: "&Apagar", de: "&Herunterfahren", fr: "&Arrêter", tr: "&Bilgisayarı kapat", tw: "關機(&U)", uk: "&Завершення роботи", pl: "&Zamknij system", cs: "&Vypnout", ko: "종료(&S)"),
        Action::Restart => t!("&Перезагрузка", "&Restart", ar: "&إعادة التشغيل", ja: "再起動(&R)", pt: "&Reiniciar", zh: "重启(&R)", es: "&Reiniciar", de: "&Neu starten", fr: "&Redémarrer", tr: "&Yeniden başlat", tw: "重新啟動(&R)", uk: "&Перезавантаження", pl: "&Uruchom ponownie", cs: "&Restartovat", ko: "다시 시작(&R)"),
        Action::Sleep => t!("&Сон", "S&leep", ar: "&السكون", ja: "スリープ(&S)", pt: "&Suspender", zh: "睡眠(&S)", es: "&Suspender", de: "&Energie sparen", fr: "Mi&se en veille", tr: "&Uyku", tw: "睡眠(&S)", uk: "&Сон", pl: "U&śpij", cs: "&Uspat", ko: "절전(&L)"),
        Action::SignOut => t!("&Выйти из системы", "Sign &out", ar: "تسجيل &الخروج", ja: "サインアウト(&O)", pt: "S&air", zh: "注销(&O)", es: "Cerrar s&esión", de: "&Abmelden", fr: "Se dé&connecter", tr: "&Oturumu kapat", tw: "登出(&O)", uk: "&Вийти із системи", pl: "&Wyloguj się", cs: "&Odhlásit", ko: "로그아웃(&O)"),
    }
}

/// Shows the box and waits. Ok(None): cancelled.
fn show() -> Result<Option<Action>, String> {
    let heading = t!("Что должен сделать компьютер?", "What do you want the computer to do?", ar: "ماذا تريد أن يفعل الكمبيوتر؟", ja: "コンピューターの操作を選んでください", pt: "O que você deseja que o computador faça?", zh: "希望计算机做什么？", es: "¿Qué quieres que haga el equipo?", de: "Was soll der Computer tun?", fr: "Que voulez-vous faire avec l’ordinateur ?", tr: "Bilgisayar ne yapsın?", tw: "您要電腦執行什麼動作？", uk: "Що має зробити комп'ютер?", pl: "Co komputer ma zrobić?", cs: "Co má počítač udělat?", ko: "컴퓨터로 무엇을 할까요?");
    let mut buttons: Vec<Button> = ACTIONS.into_iter().zip(FIRST_ID..).map(|(a, id)| Button::keyed(id, label(a))).collect();
    buttons.push(Button::new(IDCANCEL, alert::cancel()));
    let ask = Alert { cancel: Some(IDCANCEL), sign: Sign::POWER, ..Alert::new(heading, "", buttons) };
    // no owner: the desktop must stay at the bottom
    let picked = alert::show_live(ptr::null_mut(), &ask, &mut |h| { BOX.store(h as isize, SeqCst); None });
    BOX.store(0, SeqCst);
    Ok(action_of(picked.ok_or("CreateWindow")?.0))
}

/// Opens the box, or brings the open one to the front. Returns at once: the box has its own thread, so the desktop keeps
/// working and Sleep (which returns only after wake-up) blocks nothing.
pub fn ask() {
    if OPEN.swap(true, SeqCst) {
        let h = BOX.load(SeqCst) as HWND;
        if !h.is_null() {
            unsafe { SetForegroundWindow(h) };
        }
        return;
    }
    std::thread::spawn(|| {
        let picked = show();
        OPEN.store(false, SeqCst); // before the action: after a sleep the box must open again at once
        let done = picked.and_then(|a| a.map_or(Ok(()), |a| a.run().map_err(|e| e.to_string())));
        if let Err(e) = done {
            let text = w(&format!("{}\n{e}", t!("Не получилось.", "That did not work.", ar: "لم ينجح ذلك.", ja: "操作できませんでした。", pt: "Não foi possível concluir.", zh: "操作失败。", es: "No funcionó.", de: "Das hat nicht funktioniert.", fr: "Cette opération a échoué.", tr: "İşe yaramadı.", tw: "操作失敗。", uk: "Не вдалося.", pl: "Nie udało się.", cs: "To se nepovedlo.", ko: "작동하지 않았습니다.")));
            unsafe { winrust_common::alert::message_box(ptr::null_mut(), text.as_ptr(), w(winrust_common::names::FILES).as_ptr(), MB_ICONWARNING) };
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_ids_map_back_to_actions() {
        for (a, id) in ACTIONS.into_iter().zip(FIRST_ID..) {
            assert_eq!(action_of(id), Some(a));
        }
        assert_eq!(action_of(2), None); // IDCANCEL: Esc, Alt+F4, Cancel
        assert_eq!(action_of(0), None);
        assert_eq!(action_of(FIRST_ID + ACTIONS.len() as i32), None);
    }

    #[test]
    fn every_line_has_its_own_key() {
        let keys: std::collections::HashSet<_> = ACTIONS.into_iter().filter_map(|a| label(a).split_once('&')?.1.chars().next()).flat_map(char::to_lowercase).collect();
        assert_eq!(keys.len(), ACTIONS.len());
    }
}
