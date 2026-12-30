//! Trial: the bar runs for a while from a temporary folder and is then closed and the taskbar put back. Nothing is
//! installed: no tasks, no Run keys, no services, no files left in Program Files.
use std::{sync::{Arc, atomic::{AtomicBool, Ordering::Relaxed}}, time::{Duration, Instant}};
use crate::*;


fn title() -> &'static str {
    t!("WinTahoe: пробный режим", "WinTahoe trial", ar: "تجربة WinTahoe", ja: "WinTahoe: 試用", pt: "WinTahoe: teste", zh: "WinTahoe 试用", es: "Prueba de WinTahoe", de: "WinTahoe-Test", fr: "Essai WinTahoe", tr: "WinTahoe deneme sürümü", tw: "WinTahoe 試用", uk: "WinTahoe: пробний режим", pl: "Wersja próbna WinTahoe", cs: "Vyzkoušení WinTahoe", ko: "WinTahoe 체험")
}

pub(crate) fn trial(minutes: u64) -> Result<String, String> {
    if bar_dir().join("topbar.exe").is_file() || !winrust_common::proc::pids("topbar.exe").is_empty() {
        return Err(t!("topbar уже установлен: пробный режим не нужен", "topbar is already installed: no trial needed", ar: "topbar مثبّت بالفعل: لا حاجة إلى التجربة", ja: "topbar は既にインストール済みです: 試用は不要です", pt: "o topbar já está instalado: não precisa de teste", zh: "topbar 已安装：无需试用", es: "topbar ya está instalado: no hace falta la prueba", de: "topbar ist bereits installiert: Kein Test nötig", fr: "topbar est déjà installé : aucun essai n’est nécessaire", tr: "topbar zaten yüklü: denemeye gerek yok", tw: "topbar 已安裝：無須試用", uk: "topbar уже встановлено: пробний режим не потрібен", pl: "topbar jest już zainstalowany: wersja próbna nie jest potrzebna", cs: "topbar už je nainstalován: vyzkoušení není potřeba", ko: "topbar가 이미 설치되어 있어 체험이 필요 없습니다").into());
    }
    // the folder of with_payload: under Program Files, so a user process cannot swap the exe while it runs
    with_payload(&["topbar.exe"], |d| {
        let bar = d.join("topbar.exe");
        if !winrust_common::launch::program(&bar.to_string_lossy()) {
            return Err(t!("не удалось запустить topbar", "could not start topbar", ar: "تعذر بدء topbar", ja: "topbar を起動できませんでした", pt: "não foi possível iniciar o topbar", zh: "无法启动 topbar", es: "no se pudo iniciar topbar", de: "topbar konnte nicht gestartet werden", fr: "impossible de démarrer topbar", tr: "topbar başlatılamadı", tw: "無法啟動 topbar", uk: "не вдалося запустити topbar", pl: "nie udało się uruchomić topbar", cs: "topbar nelze spustit", ko: "topbar를 시작할 수 없습니다").into());
        }
        log(&format!("trial: {minutes} min"));
        let text = tf!(
            "WinTahoe запущен на пробу на {minutes} мин: панель, «Пуск», быстрые настройки.\n\nНажмите ОК, чтобы закончить раньше. Потом панель закроется, а панель задач Windows вернётся.",
            "WinTahoe is running as a trial for {minutes} min: the bar, Start, quick settings.\n\nPress OK to end it sooner. Then the bar closes and the Windows taskbar comes back.", ar: "يعمل WinTahoe تجريبيًا لمدة {minutes} دقيقة: الشريط، وابدأ، والإعدادات السريعة.\n\nاضغط موافق لإنهائه مبكرًا. عندها يُغلق الشريط ويعود شريط مهام Windows.",
            ja: "WinTahoe を {minutes} 分間試用中です: バー、スタート、クイック設定。\n\n早く終えるには OK を押してください。その後バーが閉じ、Windows のタスクバーが戻ります。",
            pt: "A WinTahoe está em teste por {minutes} min: a barra, o Iniciar, as configurações rápidas.\n\nPressione OK para terminar antes. Depois a barra fecha e a barra de tarefas do Windows volta.",
            zh: "WinTahoe 正在试用 {minutes} 分钟：任务栏、开始菜单、快速设置。\n\n按“确定”可提前结束。之后 WinTahoe 任务栏会关闭，Windows 任务栏会恢复。", es: "WinTahoe se está ejecutando como prueba durante {minutes} min: la barra, Inicio y la configuración rápida.\n\nPulsa Aceptar para terminarla antes. Entonces la barra se cierra y vuelve la barra de tareas de Windows.", de: "WinTahoe läuft {minutes} Min. im Testmodus: Leiste, Start, Schnelleinstellungen.\n\nKlicken Sie auf OK, um früher zu beenden. Danach schließt sich die Leiste, und die Windows-Taskleiste kehrt zurück.", fr: "WinTahoe fonctionne en mode d’essai pendant {minutes} min : barre, menu Démarrer et paramètres rapides.\n\nAppuyez sur OK pour mettre fin à l’essai plus tôt. La barre se fermera et la barre des tâches Windows réapparaîtra.", tr: "WinTahoe {minutes} dakika deneme modunda çalışıyor: çubuk, Başlat ve hızlı ayarlar.\n\nDaha erken bitirmek için Tamam'a basın. Çubuk kapanınca Windows görev çubuğu geri gelecek.", tw: "WinTahoe 正在試用 {minutes} 分鐘：工作列、「開始」功能表與快速設定。\n\n按「確定」可提前結束。結束後 WinTahoe 工作列將會關閉，並還原原本的 Windows 工作列。", uk: "WinTahoe запущено у пробному режимі на {minutes} хв: панель, «Пуск», швидкі налаштування.\n\nНатисніть ОК, щоб завершити раніше. Потім панель закриється, а панель завдань Windows повернеться.", pl: "WinTahoe działa próbnie przez {minutes} min: pasek, Start, szybkie ustawienia.\n\nNaciśnij OK, aby zakończyć wcześniej. Pasek się wtedy zamknie i wróci pasek zadań Windows.", cs: "WinTahoe běží na zkoušku {minutes} min: panel, Start, rychlé nastavení.\n\nChcete-li skončit dříve, stiskněte OK. Panel se zavře a vrátí se hlavní panel Windows.", ko: "WinTahoe를 {minutes}분 동안 체험합니다: 막대, 시작, 빠른 설정.\n\n일찍 끝내려면 확인을 누르세요. 막대가 닫히고 Windows 작업 표시줄이 돌아옵니다."
        );
        wait_for_end(&text, minutes);
        // installed while the trial ran: that bar is the user's now, leave it and the taskbar alone
        if bar_dir().join("topbar.exe").is_file() {
            log("trial: ended, topbar was installed meanwhile");
            return Ok(String::new());
        }
        let _ = run("taskkill", &["/f", "/im", "topbar.exe"]);
        run(&bar.to_string_lossy(), &["--restore"])?; // the killed bar cannot put the taskbar back itself
        log("trial: ended");
        Ok(t!("Пробный режим закончен, всё как было", "Trial ended, everything is as it was", ar: "انتهت التجربة، وعاد كل شيء كما كان", ja: "試用を終了しました。すべて元どおりです", pt: "Teste encerrado, tudo está como antes", zh: "试用已结束，一切恢复原样", es: "Prueba terminada, todo está como antes", de: "Testmodus beendet, alles ist wieder wie vorher", fr: "L’essai est terminé, tout est revenu à l’état initial", tr: "Deneme bitti; her şey eski hâlinde", tw: "試用已結束，一切已還原", uk: "Пробний режим завершено, усе як було", pl: "Próba zakończona, wszystko jest jak wcześniej", cs: "Vyzkoušení skončilo, vše je jako předtím", ko: "체험이 끝났습니다. 모두 이전 상태로 돌아왔습니다").into())
    })
}

/// Returns when the person ends the trial or the time is up. A stray Enter, Esc or WM_CLOSE must not end it (#943):
/// OK only asks "end now?", whose default is No and which has no way to be closed.
fn wait_for_end(text: &str, minutes: u64) {
    let question = t!("Закончить пробный режим сейчас?", "End the trial now?", ar: "هل تريد إنهاء التجربة الآن؟", ja: "今すぐ試用を終了しますか?", pt: "Encerrar o teste agora?", zh: "现在结束试用吗？", es: "¿Terminar la prueba ahora?", de: "Testmodus jetzt beenden?", fr: "Mettre fin à l’essai maintenant ?", tr: "Deneme şimdi bitirilsin mi?", tw: "要現在結束試用嗎？", ko: "지금 체험을 종료할까요?", uk: "Завершити пробний режим зараз?", pl: "Zakończyć próbę teraz?", cs: "Ukončit vyzkoušení hned?");
    let until = Instant::now() + Duration::from_secs(minutes * 60);
    let done = Arc::new(AtomicBool::new(false));
    let over = done.clone();
    // when the time is up, whichever box is open is answered for the user
    std::thread::spawn(move || {
        while !over.load(Relaxed) {
            if Instant::now() >= until {
                unsafe {
                    let h = FindWindowW(null(), wide(title()).as_ptr());
                    if !h.is_null() {
                        PostMessageW(h, WM_CLOSE, 0, 0); // the OK box
                        PostMessageW(h, WM_COMMAND, IDYES as usize, 0); // the question
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    });
    let ask = |body: &str, buttons| {
        let shown = Instant::now();
        let answer = unsafe { MessageBoxW(null_mut(), wide(body).as_ptr(), wide(title()).as_ptr(), buttons | MB_TOPMOST | MB_SETFOREGROUND) };
        // for #943: what closed the box, and was the bar still there
        log(&format!("trial: box closed after {} s, answer {answer}, topbar running: {}", shown.elapsed().as_secs(), !winrust_common::proc::pids("topbar.exe").is_empty()));
        answer
    };
    while Instant::now() < until {
        if ask(text, MB_OK | MB_ICONINFORMATION) == 0 {
            std::thread::sleep(until.saturating_duration_since(Instant::now())); // no box at all: the time still counts
        } else if Instant::now() < until && ask(question, MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2) == IDYES {
            break;
        }
    }
    done.store(true, Relaxed);
}

/// "15" from `try 15`: 1..=120 minutes, 15 by default.
pub(crate) fn minutes(arg: Option<&str>) -> Option<u64> {
    match arg {
        None => Some(15),
        Some(a) => a.parse().ok().filter(|m| (1..=120).contains(m)),
    }
}

