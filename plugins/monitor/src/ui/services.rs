//! Windows' services: which run, and what the picked one is for.
use super::*;
use crate::{admin::Change, data::services::{Service, Start, State, Todo, vital}};

const ROW: f32 = 34.0;
const TOP: f32 = HEAD + 46.0;
const PANEL: f32 = 142.0;

fn state(s: State) -> &'static str {
    match s {
        State::On => t!("Работает", "Running", fr: "En marche", ja: "実行中", pt: "Em execução", zh: "正在运行", es: "En ejecución", de: "Wird ausgeführt", tr: "Çalışıyor", tw: "執行中", uk: "Виконується", ar: "قيد التشغيل", pl: "Uruchomione", cs: "Spuštěno", ko: "실행 중"),
        State::Off => t!("Остановлена", "Stopped", fr: "Arrêté", ja: "停止", pt: "Parado", zh: "已停止", cs: "Zastaveno", es: "Detenido", de: "Beendet", tr: "Durmuş", tw: "已停止", ko: "중지됨", uk: "Зупинено", ar: "متوقف", pl: "Zatrzymane"),
        State::Busy => t!("Переключается…", "Changing…", fr: "En cours…", ja: "変更中…", pt: "Alterando…", zh: "正在更改…", cs: "Probíhá změna…", es: "Cambiando…", de: "Wird geändert…", tr: "Değiştiriliyor…", tw: "正在變更…", ko: "변경하는 중…", uk: "Змінюється…", ar: "جارٍ التغيير…", pl: "Zmienianie…"),
        State::Paused => t!("Приостановлена", "Paused", fr: "En pause", pt: "Pausado", zh: "已暂停", es: "En pausa", de: "Angehalten", tr: "Duraklatıldı", tw: "已暫停", ar: "متوقف مؤقتًا", pl: "Wstrzymane", ja: "一時停止", cs: "Pozastaveno", ko: "일시 중지됨", uk: "Призупинено"),
    }
}

fn start(s: Start) -> &'static str {
    match s {
        Start::Auto => t!("С Windows", "With Windows", fr: "Avec Windows", ja: "Windows と同時", pt: "Com o Windows", zh: "随 Windows 启动", cs: "Se systémem Windows", es: "Con Windows", de: "Mit Windows", tr: "Windows ile", tw: "隨 Windows 啟動", ko: "Windows와 함께", uk: "Разом із Windows", ar: "مع Windows", pl: "Razem z Windows"),
        Start::Later => t!("Чуть позже", "A little later", fr: "Un peu après", ja: "少し後で", pt: "Um pouco depois", zh: "稍后", cs: "O něco později", es: "Un poco después", de: "Etwas später", tr: "Biraz sonra", tw: "稍後", ko: "조금 나중에", uk: "Трохи згодом", ar: "بعد قليل", pl: "Trochę później"),
        Start::Demand => t!("По требованию", "On demand", fr: "À la demande", ja: "必要なとき", pt: "Sob demanda", zh: "按需", cs: "Na vyžádání", es: "A petición", de: "Bei Bedarf", tr: "İstendiğinde", tw: "視需要", ko: "필요할 때", uk: "На вимогу", ar: "عند الطلب", pl: "Na żądanie"),
        Start::Off => t!("Отключена", "Disabled", fr: "Désactivé", ja: "無効", zh: "已禁用", cs: "Zakázáno", de: "Deaktiviert", tr: "Devre dışı", tw: "已停用", ko: "사용 안 함", uk: "Вимкнено", ar: "معطّل", pl: "Wyłączone", pt: "Desativado", es: "Desactivado"),
    }
}

fn shown(a: &App, all: &[Service]) -> Vec<usize> {
    (0..all.len()).filter(|&k| (all[k].added || !a.added) && all[k].found(&a.query)).collect()
}

fn picked(a: &App) -> Option<Service> {
    let n = a.service.as_ref()?;
    a.services.as_ref()?.iter().find(|s| s.name == n.0).cloned()
}

fn view_h(a: &App, h: f32) -> f32 {
    h - 20.0 - TOP - if picked(a).is_some() { PANEL + 12.0 } else { 0.0 }
}

pub(super) fn max_scroll(a: &App, h: f32) -> f32 {
    let n = a.services.as_ref().map_or(0, |v| shown(a, v).len());
    (n as f32 * ROW + 8.0 - view_h(a, h)).max(0.0)
}

fn line(a: &mut App, i: &Ink, q: R, s: &Service) {
    let on = a.service.as_ref().is_some_and(|p| p.0 == s.name);
    if on { a.gfx.fill(q, 9.0, i.accent.a(0.28)) } else if a.over(q) { a.gfx.fill(q, 9.0, i.wash.a(0.05)) }
    a.hit(q, Act::Service(s.name.clone()));
    let c = match s.state { State::On => C::hex(0x30D158), State::Off => i.wash.a(0.25), _ => C::hex(0xFF9F0A) };
    a.gfx.disc(q.x + 16.0, q.y + ROW / 2.0, 4.5, c);
    let dim = if s.start == Start::Off { i.dim } else { i.text };
    a.gfx.text(&s.title, r(q.x + 32.0, q.y, q.w - 32.0 - 220.0, ROW), 13.0, NORMAL, At::Left, dim);
    a.gfx.text(state(s.state), r(q.right() - 212.0, q.y, 96.0, ROW), 12.0, NORMAL, At::Left, if s.state == State::On { i.text } else { i.dim });
    a.gfx.text(start(s.start), r(q.right() - 112.0, q.y, 100.0, ROW), 12.0, NORMAL, At::Right, i.dim);
}

fn panel(a: &mut App, i: &Ink, q: R, s: &Service, about: &str) {
    card(a, i, q);
    let w = q.w - 32.0;
    a.gfx.text(&s.title, r(q.x + 16.0, q.y + 10.0, w, 22.0), 15.0, SEMI, At::Left, i.text);
    a.gfx.text(&format!("{}  ·  {}", s.name, state(s.state)), r(q.x + 16.0, q.y + 31.0, w, 18.0), 11.5, NORMAL, At::Left, i.dim);
    wrapped(a, about, r(q.x + 16.0, q.y + 53.0, w, 34.0), 2, i.text.a(0.85));
    let y = q.bottom() - 42.0;
    if vital(&s.name) {
        a.gfx.text(t!("Windows без этого не работает или не защищена", "Windows needs this to run or to be safe", fr: "Windows en a besoin pour tourner ou vous protéger", ja: "Windows の動作や安全に必要です", pt: "O Windows precisa disto para funcionar ou ficar seguro", zh: "Windows 的运行或安全需要此项", cs: "Systém Windows to potřebuje k běhu nebo zabezpečení", es: "Windows lo necesita para funcionar o para estar seguro", de: "Windows braucht das zum Laufen oder für die Sicherheit", tr: "Windows'un çalışması veya güvenliği için gerekli", tw: "Windows 的執行或安全需要此項目", ko: "Windows의 실행이나 보안에 필요합니다", uk: "Потрібно для роботи або безпеки Windows", ar: "يحتاج Windows إلى هذا ليعمل أو ليبقى آمنًا", pl: "System Windows potrzebuje tego do działania lub bezpieczeństwa"), r(q.x + 16.0, y, w, 30.0), 12.0, NORMAL, At::Left, i.dim);
        return;
    }
    if a.busy.is_some() {
        a.gfx.text(t!("Секунду…", "One moment…", fr: "Un instant…", ja: "お待ちください…", pt: "Um momento…", zh: "请稍候…", cs: "Okamžik…", es: "Un momento…", de: "Einen Moment…", tr: "Bir saniye…", tw: "請稍候…", ko: "잠시만요…", uk: "Хвилинку…", ar: "لحظة…", pl: "Chwileczkę…"), r(q.x + 16.0, y, w, 30.0), 12.5, NORMAL, At::Left, i.dim);
        return;
    }
    let ask = |t| Act::Change(Change::Service(s.name.clone(), t));
    let auto = matches!(s.start, Start::Auto | Start::Later);
    let b = r(q.x + 16.0, y, (w * 0.56).min(350.0), 30.0);
    choice(a, i, b, [
        (start(if s.start == Start::Later { Start::Later } else { Start::Auto }), auto, if auto { Act::None } else { ask(Todo::Auto) }),
        (start(Start::Demand), s.start == Start::Demand, if s.start == Start::Demand { Act::None } else { ask(Todo::Demand) }),
        (start(Start::Off), s.start == Start::Off, if s.start == Start::Off { Act::None } else { ask(Todo::Never) }),
    ]);
    let v = match s.state {
        State::Off if s.start == Start::Off => vec![],
        State::Off => vec![(t!("Запустить", "Start", fr: "Démarrer", ja: "開始", pt: "Iniciar", zh: "启动", es: "Iniciar", de: "Starten", tr: "Başlat", tw: "啟動", ko: "시작", uk: "Запустити", ar: "ابدأ", pl: "Uruchom", cs: "Spustit"), Some(i.accent), ask(Todo::Run))],
        State::Busy => vec![],
        _ => vec![(t!("Остановить", "Stop", fr: "Arrêter", ja: "停止", pt: "Parar", zh: "停止", cs: "Zastavit", es: "Detener", de: "Beenden", tr: "Durdur", tw: "停止", ko: "중지", uk: "Зупинити", ar: "إيقاف", pl: "Zatrzymaj"), None, ask(Todo::Stop)), (t!("Перезапустить", "Restart", fr: "Relancer", ja: "再起動", pt: "Reiniciar", zh: "重新启动", cs: "Restartovat", es: "Reiniciar", de: "Neu starten", tr: "Yeniden başlat", tw: "重新啟動", ko: "다시 시작", uk: "Перезапустити", ar: "إعادة التشغيل", pl: "Uruchom ponownie"), None, ask(Todo::Again))],
    };
    buttons(a, i, q.right() - 16.0, y, v);
}

pub(super) fn paint(a: &mut App, i: &Ink, q: R) {
    let all = a.services.clone();
    let about = match &all {
        Some(v) => tf!("Работают {} из {}", "{} of {} are running", fr: "{} en marche sur {}", ja: "実行中 {} / {}", pt: "{} de {} em execução", zh: "正在运行 {} / {}", cs: "Spuštěno {} z {}", es: "{} de {} en marcha", de: "{} von {} laufen", tr: "Çalışan: {} / {}", tw: "執行中 {} / {}", ko: "실행 중 {} / {}", uk: "Працює {} із {}", ar: "قيد التشغيل: {} من {}", pl: "Działa {} z {}", v.iter().filter(|s| s.state == State::On).count(), v.len()),
        None => String::new(),
    };
    head(a, i, q, Page::Services.title(), &about, "");
    search(a, i, q, t!("Введите название", "Type a name", fr: "Tapez un nom", ja: "名前を入力", pt: "Digite um nome", zh: "输入名称", cs: "Zadejte název", es: "Escriba un nombre", de: "Name eingeben", tr: "Ad yazın", tw: "輸入名稱", ko: "이름 입력", uk: "Введіть назву", ar: "اكتب اسمًا", pl: "Wpisz nazwę"));
    let added = a.added;
    choice(a, i, r(q.right() - 220.0, HEAD, 220.0, 32.0), [
        (t!("Программ", "Of programs", fr: "Des applis", ja: "プログラムのもの", pt: "De programas", zh: "来自程序", cs: "Od programů", es: "De programas", de: "Von Programmen", tr: "Programların", tw: "來自程式", ko: "프로그램의 서비스", uk: "Від програм", ar: "الخاصة بالبرامج", pl: "Od programów"), added, Act::Added(true)),
        (t!("Все", "All", fr: "Tous", ja: "すべて", pt: "Todos", zh: "全部", cs: "Vše", es: "Todo", de: "Alle", tr: "Tümü", tw: "全部", ko: "모두", uk: "Усі", ar: "الكل", pl: "Wszystkie"), !added, Act::Added(false)),
    ]);
    let view = r(q.x, TOP, q.w, view_h(a, q.h + 20.0));
    card(a, i, view);
    let Some(all) = all else { return };
    let v = shown(a, &all);
    rows(a, i, view, v.len(), ROW, |a, q, k| line(a, i, q, &all[v[k]]));
    if let (Some(s), Some((_, about))) = (picked(a), a.service.clone()) {
        panel(a, i, r(q.x, q.h - PANEL, q.w, PANEL), &s, &about);
    }
}
