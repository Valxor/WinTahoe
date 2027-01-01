//! Shut down at a chosen time, restart every so many hours: the panel that sets it (`winrust_common::panels::plan`), the file
//! `%APPDATA%\topbar-power.txt` that keeps it, and the alert that counts the last minute down. The bar does it, so somebody
//! must be signed in; a time that passed while the PC was off or asleep is let go, never made up for.
use super::*;
use i18n::{alert::{self, Alert, Button}, panels::plan::{self as panel, Answer}, power::{Action, plan::{self, Due, NOTICE, Plan, Secs}}};
use std::{sync::{LazyLock, Mutex}, time::{Duration, Instant}};

const GO: i32 = 101;

static PLANS: LazyLock<Mutex<Vec<Plan>>> = LazyLock::new(|| Mutex::new(read(&std::fs::read_to_string(file()).unwrap_or_default())));
static BUSY: AtomicBool = AtomicBool::new(false); // one is being announced

fn file() -> PathBuf { appdata_file("topbar-power.txt") }

/// The plans of a file, at most one of each kind.
fn read(text: &str) -> Vec<Plan> {
    let mut v: Vec<Plan> = Vec::new();
    for p in text.trim_start_matches('\u{feff}').lines().filter_map(Plan::read) {
        if v.iter().all(|q| q.action != p.action) { v.push(p); }
    }
    v
}

pub(crate) fn get(action: Action) -> Option<Plan> { PLANS.lock().unwrap().iter().find(|p| p.action == action).copied() }

fn put(action: Action, plan: Option<Plan>) {
    let mut v = PLANS.lock().unwrap();
    v.retain(|p| p.action != action);
    v.extend(plan);
    let text: String = v.iter().map(Plan::line).collect();
    let _ = if text.is_empty() { i18n::user_fs::remove_file(file()) } else { i18n::user_fs::write_atomic(file(), text) };
}

/// The words that lead to the panel, in the question before the action.
pub(super) fn more(action: Action) -> &'static str {
    if action == Action::Restart {
        t!("Автоматическая перезагрузка…", "Automatic Restart…", ar: "إعادة التشغيل التلقائية…", ja: "自動再起動…", pt: "Reinício automático…", zh: "自动重启…", es: "Reinicio automático…", de: "Automatischer Neustart …", fr: "Redémarrage automatique…", tr: "Otomatik Yeniden Başlatma…", tw: "自動重新啟動…", ko: "자동 다시 시작…", uk: "Автоматичне перезавантаження…", pl: "Automatyczne uruchamianie…", cs: "Automatický restart…")
    } else {
        t!("Выключить по расписанию…", "Schedule Shut Down…", ar: "جدولة إيقاف التشغيل…", ja: "シャットダウンを予約…", pt: "Programar desligamento…", zh: "定时关机…", es: "Programar el apagado…", de: "Ausschalten planen …", fr: "Programmer l’arrêt…", tr: "Kapatmayı Zamanla…", tw: "排程關機…", ko: "종료 예약…", uk: "Запланувати вимкнення…", pl: "Zaplanuj wyłączenie…", cs: "Naplánovat vypnutí…")
    }
}

/// The row of the menu: when it is, or how to plan one where no question comes that offers it. None: the question is enough.
pub(crate) fn row(action: Action) -> Option<String> {
    let Some(p) = get(action) else { return (!power_confirm()).then(|| more(action).into()) };
    let when = plan::short(p.at);
    Some(if action == Action::Restart {
        tf!("Следующая перезагрузка: {when}…", "Next Restart: {when}…", ar: "إعادة التشغيل التالية: {when}…", ja: "次回の再起動: {when}…", pt: "Próximo reinício: {when}…", zh: "下次重启：{when}…", es: "Próximo reinicio: {when}…", de: "Nächster Neustart: {when} …", fr: "Prochain redémarrage : {when}…", tr: "Sonraki Yeniden Başlatma: {when}…", tw: "下次重新啟動：{when}…", ko: "다음 다시 시작: {when}…", uk: "Наступне перезавантаження: {when}…", pl: "Następne uruchomienie: {when}…", cs: "Další restart: {when}…")
    } else {
        tf!("Выключение: {when}…", "Shuts Down: {when}…", ar: "إيقاف التشغيل: {when}…", ja: "シャットダウン予定: {when}…", pt: "Desligamento: {when}…", zh: "关机时间：{when}…", es: "Apagado: {when}…", de: "Ausschalten: {when} …", fr: "Arrêt prévu : {when}…", tr: "Kapanış: {when}…", tw: "關機時間：{when}…", ko: "종료 예정: {when}…", uk: "Вимкнення: {when}…", pl: "Wyłączenie: {when}…", cs: "Vypnutí: {when}…")
    })
}

/// Shows the panel and keeps what it says. One at a time: the bar goes on working behind it.
pub(crate) fn open(action: Action) {
    thread_local! { static UP: Cell<bool> = const { Cell::new(false) }; }
    if UP.replace(true) { return; }
    match panel::ask(null_mut(), action, get(action)) {
        Some(Answer::Set(p)) => put(action, Some(p)),
        Some(Answer::Off) => put(action, None),
        None => {}
    }
    UP.set(false);
}

/// Called every second.
pub(crate) fn tick() {
    if BUSY.load(Relaxed) { return; }
    let (now, plans) = (plan::now(), PLANS.lock().unwrap().clone());
    for p in plans {
        match p.due(now) {
            Due::Wait => {}
            Due::Missed => put(p.action, p.after(now)),
            Due::Soon(end) => {
                shared::spawn_one(&BUSY, move || if announce(p, end) { let _ = p.action.run(); });
                return;
            }
        }
    }
}

fn page(p: Plan, left: Secs) -> Alert {
    let restart = p.action == Action::Restart;
    let heading = if restart {
        tf!("Компьютер перезагрузится через {left} с", "The computer will restart in {left} s", ar: "سيُعاد تشغيل الكمبيوتر خلال {left} ث", ja: "{left}秒後にコンピューターを再起動します", pt: "O computador será reiniciado em {left} s", zh: "计算机将在 {left} 秒后重启", es: "El equipo se reiniciará en {left} s", de: "Der Computer wird in {left} s neu gestartet", fr: "L’ordinateur va redémarrer dans {left} s", tr: "Bilgisayar {left} sn sonra yeniden başlatılacak", tw: "電腦將在 {left} 秒後重新啟動", ko: "{left}초 후에 컴퓨터가 다시 시작됩니다", uk: "Комп’ютер перезавантажиться через {left} с", pl: "Komputer uruchomi się ponownie za {left} s", cs: "Počítač se restartuje za {left} s")
    } else {
        tf!("Компьютер выключится через {left} с", "The computer will shut down in {left} s", ar: "سيتوقف تشغيل الكمبيوتر خلال {left} ث", ja: "{left}秒後にコンピューターをシャットダウンします", pt: "O computador será desligado em {left} s", zh: "计算机将在 {left} 秒后关机", es: "El equipo se apagará en {left} s", de: "Der Computer wird in {left} s ausgeschaltet", fr: "L’ordinateur va s’éteindre dans {left} s", tr: "Bilgisayar {left} sn sonra kapanacak", tw: "電腦將在 {left} 秒後關機", ko: "{left}초 후에 컴퓨터가 종료됩니다", uk: "Комп’ютер вимкнеться через {left} с", pl: "Komputer wyłączy się za {left} s", cs: "Počítač se vypne za {left} s")
    };
    let body = t!("Сохраните свою работу: открытые программы будут закрыты.", "Save your work: open programs will be closed.", ar: "احفظ عملك: ستُغلق البرامج المفتوحة.", ja: "作業を保存してください。開いているプログラムは閉じられます。", pt: "Salve seu trabalho: os programas abertos serão fechados.", zh: "请保存您的工作：打开的程序将被关闭。", es: "Guarda tu trabajo: los programas abiertos se cerrarán.", de: "Sichern Sie Ihre Arbeit: Offene Programme werden geschlossen.", fr: "Enregistrez votre travail : les programmes ouverts seront fermés.", tr: "Çalışmanızı kaydedin: açık programlar kapatılacak.", tw: "請儲存您的工作：開啟的程式將會關閉。", ko: "작업을 저장하세요. 열려 있는 프로그램이 닫힙니다.", uk: "Збережіть свою роботу: відкриті програми буде закрито.", pl: "Zapisz swoją pracę: otwarte programy zostaną zamknięte.", cs: "Uložte si práci: otevřené programy se zavřou.");
    let no = if p.every == 0 { power_cancel() } else { t!("Пропустить в этот раз", "Skip This Time", ar: "تخطٍ هذه المرة", ja: "今回はスキップ", pt: "Pular desta vez", zh: "跳过这次", es: "Omitir esta vez", de: "Diesmal überspringen", fr: "Ignorer cette fois", tr: "Bu Sefer Atla", tw: "略過這次", ko: "이번만 건너뛰기", uk: "Пропустити цього разу", pl: "Pomiń tym razem", cs: "Tentokrát přeskočit") };
    let index = if restart { 2 } else { 3 };
    let buttons = vec![Button { danger: true, ..Button::new(GO, power_verb(index)) }, Button::new(IDCANCEL, no)];
    // Enter and Escape call it off: somebody may be typing when it comes up
    Alert { default: IDCANCEL, cancel: Some(IDCANCEL), sign: actions::power_sign(index), progress: Some(left as f32 / NOTICE as f32), ..Alert::new(heading, body, buttons) }
}

/// Counts down. True: do it; false when somebody said no or changed the plan meanwhile.
fn announce(p: Plan, end: Secs) -> bool {
    let until = |end: Secs| Instant::now() + Duration::from_secs((end - plan::now()).clamp(1, NOTICE) as u64);
    let (mut end, mut seen, mut shown, mut over) = (until(end), Instant::now(), 0, false);
    let left = |end: Instant| end.saturating_duration_since(Instant::now()).as_secs_f32().ceil() as Secs;
    let first = page(p, left(end));
    let answer = alert::show_live(null_mut(), &first, &mut |h| {
        let close = || { unsafe { PostMessageW(h, WM_CLOSE, 0, 0) }; None };
        if over || get(p.action) != Some(p) { return close(); }
        // the PC slept meanwhile: a whole minute again, or nothing at all when the time is long gone
        let now = Instant::now();
        if now - std::mem::replace(&mut seen, now) > Duration::from_secs(10) {
            let Due::Soon(again) = p.due(plan::now()) else { return close() };
            end = until(again);
        }
        let n = left(end);
        if n <= 0 { over = true; return close(); }
        (std::mem::replace(&mut shown, n) != n).then(|| page(p, n))
    });
    if answer.is_none() { thread::sleep(end.saturating_duration_since(Instant::now())); } // no alert could be shown: still on time
    if get(p.action) != Some(p) { return false; }
    put(p.action, p.after(plan::now().max(p.at))); // first, so that it is not done twice
    over || answer.is_none_or(|a| a.0 == GO)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_gives_one_plan_of_each_kind() {
        let v = read("\u{feff}restart 2027-01-02 02:00 24\njunk\nshutdown 2027-01-03 23:30 0\r\nrestart 2027-01-05 05:00 6\n");
        assert_eq!(v.iter().map(|p| (p.action, p.every)).collect::<Vec<_>>(), [(Action::Restart, 24), (Action::ShutDown, 0)]);
        assert!(read("").is_empty());
    }

    #[test]
    fn enter_and_escape_call_it_off() {
        for (action, every) in [(Action::ShutDown, 0), (Action::Restart, 24)] {
            let a = page(Plan { action, at: 0, every }, 42);
            assert_eq!((a.default, a.cancel, a.progress), (IDCANCEL, Some(IDCANCEL), Some(0.7)));
            assert!(a.heading.contains("42") && a.buttons.iter().any(|b| b.id == GO && b.danger));
        }
    }

    /// Shows two alerts for some seconds; nothing is shut down. `cargo test -p topbar counts_down -- --ignored`
    #[test]
    #[ignore = "shows windows"]
    fn it_counts_down_and_keeps_the_next_time_only() {
        const CHILD: &str = "WINRUST_PLAN_TEST_CHILD";
        if std::env::var_os(CHILD).is_none() {
            let dir = std::env::temp_dir().join(format!("winrust-plan-test-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            let out = Command::new(std::env::current_exe().unwrap()).args(["--exact", "power::planned::tests::it_counts_down_and_keeps_the_next_time_only", "--ignored", "--nocapture"]).env(CHILD, "1").env("APPDATA", &dir).output().unwrap();
            let _ = std::fs::remove_dir_all(&dir);
            assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
            return;
        }
        let now = plan::now();
        for (action, every) in [(Action::ShutDown, 0), (Action::Restart, 24)] {
            let p = Plan { action, at: now / 60 * 60, every };
            put(action, Some(p));
            assert!(announce(p, plan::now() + 4));
            assert_eq!(get(action), p.after(now));
        }
        assert_eq!(read(&std::fs::read_to_string(file()).unwrap()), [Plan { action: Action::Restart, at: now / 60 * 60 + 24 * 3600, every: 24 }]);
        let p = Plan { action: Action::ShutDown, at: now / 60 * 60, every: 0 };
        put(p.action, Some(p));
        shared::spawn(move || { thread::sleep(Duration::from_secs(2)); put(p.action, None); });
        assert!(!announce(p, plan::now() + 30)); // called off in the panel: the alert goes too
    }
}
