//! What opens with Windows, each with its switch.
use super::*;
use crate::{admin::Change, data::startup::{Entry, Origin}, model};

const ROW: f32 = 54.0;
const TOP: f32 = HEAD + 46.0;

/// The name its file carries, else that of the entry without ".lnk".
fn name(a: &App, e: &Entry) -> String {
    let own = || e.name.strip_suffix(".lnk").unwrap_or(&e.name).to_string();
    if matches!(e.origin, Origin::Store(_)) { return own(); }
    model::plain(&e.exe.to_lowercase()).map(String::from).or_else(|| a.library.get(&e.exe).map(|x| x.name).filter(|n| !n.is_empty())).unwrap_or_else(own)
}

fn shown(a: &App, all: &[Entry]) -> Vec<usize> {
    let mut v: Vec<(String, usize)> = all.iter().enumerate().map(|(k, e)| (name(a, e), k)).filter(|(n, k)| all[*k].found(&a.query, n)).collect();
    v.sort_by_key(|(n, k)| (n.to_lowercase(), *k));
    v.into_iter().map(|x| x.1).collect()
}

pub(super) fn max_scroll(a: &App, h: f32) -> f32 {
    let n = a.startup.as_ref().map_or(0, |v| shown(a, v).len());
    (n as f32 * ROW + 8.0 - (h - 20.0 - TOP)).max(0.0)
}

fn line(a: &mut App, i: &Ink, q: R, e: &Entry) {
    if a.over(q) { a.gfx.fill(q, 9.0, i.wash.a(0.04)) }
    let file = a.library.get(&e.exe);
    let icon = r(q.x + 10.0, q.y + 11.0, 32.0, 32.0);
    match file.as_ref().and_then(|x| x.icon.clone()) {
        Some(p) => a.gfx.picture(&e.exe.to_lowercase(), &p, icon),
        None => {
            a.gfx.fill(icon, 8.0, i.wash.a(0.12));
            a.gfx.glyph("\u{E7E8}", icon, 15.0, i.dim);
        }
    }
    let key = e.key();
    let busy = a.busy.as_deref() == Some(key.as_str());
    let ask = e.for_all() && !a.admin;
    let t = r(q.x + 54.0, q.y + 9.0, q.w - 54.0 - 100.0, 19.0);
    let name = name(a, e);
    a.gfx.text(&name, t, 13.0, SEMI, At::Left, if e.on { i.text } else { i.dim });
    let from = match (&e.origin, e.for_all()) {
        (Origin::Store(_), _) => t!("Приложение из Store", "Store app", fr: "Appli du Store", ja: "ストア アプリ", pt: "Aplicativo da Store", zh: "应用商店应用", cs: "Aplikace ze Storu", es: "Aplicación de la Store", de: "Store-App", tr: "Mağaza uygulaması", tw: "市集應用程式", ko: "스토어 앱", uk: "Застосунок зі Store", ar: "تطبيق المتجر", pl: "Aplikacja ze Sklepu"),
        (_, true) => t!("Для всех пользователей", "For everyone on this PC", fr: "Pour tous les utilisateurs", ja: "この PC の全ユーザー", pt: "Para todos neste PC", zh: "此电脑的所有用户", cs: "Pro všechny na tomto počítači", es: "Para todos en este PC", de: "Für alle auf diesem PC", tr: "Bu bilgisayardaki herkes için", tw: "此電腦的所有使用者", ko: "이 PC의 모든 사용자", uk: "Для всіх на цьому ПК", ar: "لكل مستخدمي هذا الكمبيوتر", pl: "Dla wszystkich na tym komputerze"),
        _ => t!("Только для меня", "Only for me", fr: "Pour moi seulement", ja: "自分だけ", pt: "Só para mim", zh: "仅限我", cs: "Jen pro mě", es: "Solo para mí", de: "Nur für mich", tr: "Yalnızca benim için", tw: "僅限我", ko: "나만", uk: "Лише для мене", ar: "لي فقط", pl: "Tylko dla mnie"),
    };
    let maker = file.map(|x| x.company).unwrap_or_default();
    let gone = t!("Программы больше нет", "Its program is gone", fr: "Programme introuvable : ne sert plus à rien", ja: "プログラムが見つかりません", pt: "O programa não existe mais", zh: "其程序已不存在", cs: "Program už neexistuje", es: "Su programa ya no existe", de: "Das Programm gibt es nicht mehr", tr: "Programı artık yok", tw: "其程式已不存在", ko: "프로그램이 없어졌습니다", uk: "Програми вже немає", ar: "لم يعد برنامجه موجودًا", pl: "Programu już nie ma");
    let about = if e.dead() { format!("{gone}  ·  {}", e.command) } else if maker.is_empty() { format!("{from}  ·  {}", e.command) } else { format!("{maker}  ·  {from}") };
    a.gfx.text(&about, r(t.x, q.y + 28.0, t.w, 17.0), 11.5, NORMAL, At::Left, i.dim);
    if ask { a.gfx.glyph("\u{EA18}", r(q.right() - 84.0, q.y + 17.0, 20.0, 20.0), 12.0, i.dim); }
    let act = a.busy.is_none().then_some( Act::Change(Change::Startup(key, !e.on)));
    // while Windows asks it already shows what is wanted
    switch(a, i, q.right() - 12.0, q.y + ROW / 2.0, e.on != busy, act);
}

pub(super) fn paint(a: &mut App, i: &Ink, q: R) {
    let all = a.startup.clone();
    let on = all.as_ref().map_or(0, |v| v.iter().filter(|e| e.on).count());
    let about = match &all {
        Some(v) => tf!("Открываются вместе с Windows: {} из {}", "{} of {} open with Windows", fr: "{} sur {} s’ouvrent en même temps que Windows", ja: "Windows と同時に起動: {} / {}", pt: "{} de {} abrem com o Windows", zh: "随 Windows 打开：{} / {}", cs: "Se systémem Windows se otevírá {} z {}", es: "{} de {} se abren con Windows", de: "{} von {} öffnen sich mit Windows", tr: "Windows ile açılan: {} / {}", tw: "隨 Windows 開啟：{} / {}", ko: "Windows와 함께 열림: {} / {}", uk: "З Windows відкривається {} із {}", ar: "تُفتح مع Windows: {} من {}", pl: "Z Windows otwiera się {} z {}", on, v.len()),
        None => String::new(),
    };
    head(a, i, q, Page::Startup.title(), &about, "");
    search(a, i, q, t!("Введите название", "Type a name", fr: "Tapez un nom", ja: "名前を入力", pt: "Digite um nome", zh: "输入名称", cs: "Zadejte název", es: "Escriba un nombre", de: "Name eingeben", tr: "Ad yazın", tw: "輸入名稱", ko: "이름 입력", uk: "Введіть назву", ar: "اكتب اسمًا", pl: "Wpisz nazwę"));
    let view = r(q.x, TOP, q.w, q.h - TOP);
    card(a, i, view);
    let Some(all) = all else { return };
    let v = shown(a, &all);
    rows(a, i, view, v.len(), ROW, |a, q, k| line(a, i, q, &all[v[k]]));
}
