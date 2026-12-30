//! The programs: a table that opens into processes, a search, and what is known about the picked one with its buttons.
use super::*;
use crate::model::{Group, vital};

const ROW: f32 = 36.0;
const SUB: f32 = 26.0;
const TOP: f32 = HEAD + 84.0; // where the lines begin: under the search and the column titles
const PANEL: f32 = 118.0;
const COLS: [(Col, f32); 5] = [(Col::Cpu, 92.0), (Col::Mem, 92.0), (Col::Gpu, 74.0), (Col::Io, 96.0), (Col::Net, 96.0)];

/// The columns: the network only when it was measured, and there is room for it.
fn cols(a: &App) -> &'static [(Col, f32)] {
    if a.sample.traffic && a.wide { &COLS } else { &COLS[..4] }
}

fn title(c: Col) -> &'static str {
    match c {
        Col::Name => t!("Название", "Name", fr: "Nom", ja: "名前", pt: "Nome", zh: "名称", es: "Nombre", de: "Name", tr: "Ad", tw: "名稱", ko: "이름", ar: "الاسم", pl: "Nazwa", cs: "Název", uk: "Назва"),
        Col::Cpu => t!("Процессор", "Processor", fr: "Processeur", ja: "プロセッサ", pt: "Processador", zh: "处理器", es: "Procesador", de: "Prozessor", tr: "İşlemci", tw: "處理器", uk: "Процесор", ar: "المعالج", pl: "Procesor", cs: "Procesor", ko: "프로세서"),
        Col::Mem => t!("Память", "Memory", fr: "Mémoire", ja: "メモリ", pt: "Memória", zh: "内存", es: "Memoria", de: "Arbeitsspeicher", tr: "Bellek", tw: "記憶體", uk: "Пам'ять", ar: "الذاكرة", pl: "Pamięć", cs: "Paměť", ko: "메모리"),
        Col::Gpu => t!("Видео", "Graphics", fr: "Graphique", ja: "グラフィックス", pt: "Gráficos", zh: "图形", cs: "Grafika", es: "Gráficos", de: "Grafik", tr: "Grafik", tw: "圖形", ko: "그래픽", uk: "Графіка", ar: "الرسومات", pl: "Grafika"),
        Col::Io => t!("Чт./зап.", "Read/write", fr: "Lect./écr.", ja: "読み書き", pt: "Leit./grav.", zh: "读/写", cs: "Čtení/zápis", es: "Lect./escr.", de: "Lesen/Schr.", tr: "Oku/yaz", tw: "讀/寫", ko: "읽기/쓰기", uk: "Чит./запис", ar: "قراءة/كتابة", pl: "Odczyt/zapis"),
        Col::Net => t!("Сеть", "Network", fr: "Réseau", ja: "ネットワーク", pt: "Rede", zh: "网络", cs: "Síť", es: "Red", de: "Netzwerk", tr: "Ağ", tw: "網路", ko: "네트워크", uk: "Мережа", ar: "الشبكة", pl: "Sieć"),
    }
}

pub(super) fn icon(a: &mut App, i: &Ink, g: &Group, q: R) {
    match a.library.get(&g.path).and_then(|x| x.icon) {
        Some(p) => a.gfx.picture(&g.key, &p, q),
        None => {
            a.gfx.fill(q, q.w * 0.26, i.wash.a(0.12));
            a.gfx.glyph("\u{E713}", q, q.w * 0.55, i.dim);
        }
    }
}

fn list_h(a: &App) -> f32 {
    a.groups.iter().map(|g| ROW + if a.unfolded.contains(&g.key) { g.procs.len() as f32 * SUB } else { 0.0 }).sum()
}

fn view_h(a: &App, h: f32) -> f32 {
    h - 20.0 - TOP - if a.picked().is_some() { PANEL + 12.0 } else { 0.0 }
}

pub(crate) fn max_scroll(a: &App, h: f32) -> f32 {
    (list_h(a) + 8.0 - view_h(a, h)).max(0.0)
}

fn tools(a: &mut App, i: &Ink, q: R) {
    search(a, i, q, t!("Введите название или номер", "Type a name or a number", fr: "Tapez un nom ou un numéro", ja: "名前または番号を入力", pt: "Digite um nome ou número", zh: "输入名称或编号", cs: "Zadejte název nebo číslo", es: "Escriba un nombre o un número", de: "Name oder Nummer eingeben", tr: "Ad veya numara yazın", tw: "輸入名稱或編號", ko: "이름 또는 번호 입력", uk: "Введіть назву або номер", ar: "اكتب اسمًا أو رقمًا", pl: "Wpisz nazwę lub numer"));
    let only = a.only;
    choice(a, i, r(q.right() - 220.0, HEAD, 220.0, 32.0), [
        (t!("С окнами", "With windows", fr: "Avec fenêtre", ja: "ウィンドウあり", pt: "Com janela", zh: "有窗口", cs: "S okny", es: "Con ventanas", de: "Mit Fenstern", tr: "Pencereli", tw: "有視窗", ko: "창 있음", uk: "З вікнами", ar: "ذات نوافذ", pl: "Z oknami"), only, Act::Only(true)),
        (t!("Все", "All", fr: "Tout", ja: "すべて", pt: "Todos", zh: "全部", cs: "Vše", es: "Todo", de: "Alle", tr: "Tümü", tw: "全部", ko: "모두", uk: "Усі", ar: "الكل", pl: "Wszystkie"), !only, Act::Only(false)),
    ]);
}

/// A number of the table over a tint that grows with it; a zero is only a dash.
fn cell(a: &mut App, i: &Ink, q: R, text: &str, weight: f32, c: C, size: f32) {
    if weight > 0.04 {
        a.gfx.fill(r(q.x + 6.0, q.y + 5.0, q.w - 8.0, q.h - 10.0), 7.0, c.a(0.10 + 0.34 * weight.min(1.0)));
    }
    let (text, ink) = if weight <= 0.0 { ("–", i.dim.a(0.6)) } else { (text, i.text) };
    a.gfx.text(text, r(q.x, q.y, q.w - 10.0, q.h), size, NORMAL, At::Right, ink);
}

fn cells(a: &mut App, i: &Ink, q: R, v: (f32, u64, f32, f64, f64), size: f32) {
    let total = a.sample.mem_total.max(1) as f32;
    let mut x = q.right() - cols(a).iter().map(|c| c.1).sum::<f32>();
    for &(col, w) in cols(a) {
        let c = r(x, q.y, w, q.h);
        match col {
            Col::Cpu => cell(a, i, c, &share(v.0), if v.0 < 0.05 { 0.0 } else { (v.0 / 40.0).max(0.01) }, Page::Cpu.color(), size),
            Col::Mem => cell(a, i, c, &bytes(v.1), (v.1 as f32 / total * 5.0).max(0.01), Page::Mem.color(), size),
            Col::Gpu => cell(a, i, c, &share(v.2), if v.2 < 0.05 { 0.0 } else { (v.2 / 50.0).max(0.01) }, Page::Gpu.color(), size),
            Col::Net => cell(a, i, c, &rate(v.4), if v.4 < 1024.0 { 0.0 } else { (v.4 as f32 / 5e6).max(0.01) }, Page::Net.color(), size),
            _ => cell(a, i, c, &rate(v.3), if v.3 < 1024.0 { 0.0 } else { (v.3 as f32 / 5e7).max(0.01) }, Page::Disk.color(), size),
        }
        x += w;
    }
}

fn line(a: &mut App, i: &Ink, q: R, g: &Group, y: f32) -> f32 {
    let row = r(q.x + 6.0, y, q.w - 12.0, ROW);
    let picked = a.pick.as_deref() == Some(g.key.as_str());
    if picked { a.gfx.fill(row, 9.0, i.accent.a(0.28)) } else if a.over(row) { a.gfx.fill(row, 9.0, i.wash.a(0.05)) }
    a.hit(row, Act::Pick(g.key.clone()));
    let many = g.procs.len() > 1;
    let open = a.unfolded.contains(&g.key);
    if many {
        let c = r(row.x + 2.0, y, 22.0, ROW);
        a.gfx.glyph(if open { "\u{E70D}" } else { "\u{E76C}" }, c, 9.0, i.dim);
        a.hit(c, Act::Unfold(g.key.clone()));
    }
    icon(a, i, g, r(row.x + 26.0, y + 7.0, 22.0, 22.0));
    let nums = cols(a).iter().map(|c| c.1).sum::<f32>();
    let room = row.w - nums - 60.0;
    let count = if many { g.procs.len().to_string() } else { String::new() };
    let nw = a.gfx.width(&g.name, 13.0, NORMAL).min(room - if many { 34.0 } else { 0.0 }) + 1.0;
    a.gfx.text(&g.name, r(row.x + 58.0, y, nw, ROW), 13.0, NORMAL, At::Left, i.text);
    if many {
        let c = r(row.x + 58.0 + nw + 7.0, y + 10.0, a.gfx.width(&count, 10.5, SEMI) + 12.0, 16.0);
        a.gfx.fill(c, 8.0, i.wash.a(0.10));
        a.gfx.text(&count, c, 10.5, SEMI, At::Mid, i.dim);
    }
    cells(a, i, row, (g.cpu, g.mem, g.gpu, g.io, g.net), 12.5);
    let mut y = y + ROW;
    if open {
        for p in &g.procs {
            let sub = r(row.x, y, row.w, SUB);
            a.gfx.text(&format!("{}  ·  {}", p.image, p.pid), r(row.x + 58.0, y, room, SUB), 11.5, NORMAL, At::Left, i.dim);
            cells(a, i, sub, (p.cpu, p.mem, p.gpu, p.io, p.net), 11.5);
            y += SUB;
        }
    }
    y
}

/// What is known about the picked program, and what can be done with it.
fn panel(a: &mut App, i: &Ink, q: R, g: &Group) {
    card(a, i, q);
    icon(a, i, g, r(q.x + 16.0, q.y + 14.0, 36.0, 36.0));
    let maker = a.library.get(&g.path).map(|x| x.company).unwrap_or_default();
    let title = r(q.x + 64.0, q.y + 12.0, q.w - 90.0, 22.0);
    a.gfx.text(&g.name, title, 15.0, SEMI, At::Left, i.text);
    let about = if g.path.is_empty() { t!("Часть Windows", "Part of Windows", fr: "Fait partie de Windows", ja: "Windows の一部", pt: "Faz parte do Windows", zh: "Windows 的一部分", cs: "Součást Windows", es: "Forma parte de Windows", de: "Teil von Windows", tr: "Windows'un parçası", tw: "Windows 的一部分", ko: "Windows의 일부", uk: "Частина Windows", ar: "جزء من Windows", pl: "Część systemu Windows").to_string() } else if maker.is_empty() { g.path.clone() } else { format!("{maker}  ·  {}", g.path) };
    a.gfx.text(&about, r(title.x, q.y + 33.0, title.w, 18.0), 11.5, NORMAL, At::Left, i.dim);
    let since = g.procs.iter().map(|p| p.started).filter(|&t| t > 0).min().map(|t| span(crate::now().saturating_sub(t) / 10_000_000)).unwrap_or_default();
    let facts = [
        (t!("Процессов", "Processes", fr: "Processus", ja: "プロセス", pt: "Processos", zh: "进程", es: "Procesos", de: "Prozesse", tr: "İşlemler", tw: "處理程序", uk: "Процесів", ar: "العمليات", pl: "Procesy", cs: "Procesy", ko: "프로세스"), g.procs.len().to_string()),
        (t!("Потоков", "Threads", fr: "Threads", ja: "スレッド", pt: "Threads", zh: "线程", es: "Subprocesos", de: "Threads", tr: "İş parçacıkları", tw: "執行緒", uk: "Потоки", pl: "Wątki", cs: "Vlákna", ko: "스레드", ar: "مؤشرات الترابط"), g.procs.iter().map(|p| p.threads).sum::<u32>().to_string()),
        (t!("Дескрипторов", "Handles", fr: "Handles", ja: "ハンドル", pt: "Identificadores", zh: "句柄", es: "Identificadores", de: "Handles", tr: "Tanıtıcılar", tw: "控制代碼", uk: "Дескриптори", pl: "Dojścia", cs: "Popisovače", ko: "핸들", ar: "المقابض"), g.procs.iter().map(|p| p.handles).sum::<u32>().to_string()),
        (t!("Соединений", "Connections", fr: "Connexions", ja: "接続", pt: "Conexões", zh: "连接", es: "Conexiones", de: "Verbindungen", tr: "Bağlantılar", tw: "連線", uk: "Підключення", ar: "الاتصالات", pl: "Połączenia", cs: "Připojení", ko: "연결"), g.links.to_string()),
        (t!("Работает", "Running for", fr: "Lancé depuis", ja: "起動してから", pt: "Em execução há", zh: "已运行", cs: "Běží", es: "En marcha desde hace", de: "Läuft seit", tr: "Çalışma süresi", tw: "已執行", ko: "실행 시간", uk: "Працює", ar: "يعمل منذ", pl: "Działa od"), since),
    ];
    let mut x = q.x + 18.0;
    for (n, v) in facts {
        let w = a.gfx.width(n, 11.0, NORMAL).max(a.gfx.width(&v, 13.0, SEMI)) + 26.0;
        a.gfx.text(n, r(x, q.y + 62.0, w, 16.0), 11.0, NORMAL, At::Left, i.dim);
        a.gfx.text(&v, r(x, q.y + 79.0, w, 20.0), 13.0, SEMI, At::Left, i.text);
        x += w;
    }
    let y = q.bottom() - 46.0;
    if vital(g) {
        a.gfx.text(t!("Windows без этого не работает", "Windows needs this to run", fr: "Windows en a besoin pour tourner", ja: "Windows の動作に必要です", pt: "O Windows precisa disto para funcionar", zh: "Windows 运行需要此项", cs: "Systém Windows to potřebuje ke svému běhu", es: "Windows lo necesita para funcionar", de: "Windows braucht das zum Laufen", tr: "Windows'un çalışması için gerekli", tw: "Windows 執行需要此項目", ko: "Windows 실행에 필요합니다", uk: "Потрібно для роботи Windows", ar: "يحتاج Windows إلى هذا ليعمل", pl: "System Windows potrzebuje tego do działania"), r(q.right() - 316.0, y, 300.0, 30.0), 12.0, NORMAL, At::Right, i.dim);
        return;
    }
    let force = if a.armed { t!("Точно завершить?", "Really force quit?", fr: "Sûr ? Cliquez encore", ja: "本当に強制終了しますか?", pt: "Forçar mesmo?", zh: "确定强制退出？", cs: "Opravdu vynutit?", es: "¿Forzar de verdad?", de: "Wirklich sofort beenden?", tr: "Gerçekten zorlansın mı?", tw: "確定強制結束？", ko: "정말 강제 종료할까요?", uk: "Справді завершити?", ar: "فرض الإنهاء فعلًا؟", pl: "Na pewno wymusić?") } else { t!("Завершить сразу", "Force quit", fr: "Forcer à quitter", ja: "強制終了", pt: "Forçar encerramento", zh: "强制退出", cs: "Vynutit ukončení", es: "Forzar salida", de: "Sofort beenden", tr: "Çıkmaya zorla", tw: "強制結束", ko: "강제 종료", uk: "Завершити примусово", ar: "فرض الإنهاء", pl: "Wymuś zakończenie") };
    let mut v = vec![(force, a.armed.then_some(i.bad), Act::Force)];
    if g.window { v.push((t!("Закрыть", "Quit", fr: "Quitter", ja: "終了", pt: "Sair", zh: "退出", cs: "Ukončit", es: "Salir", de: "Beenden", tr: "Çık", tw: "結束", ko: "종료", uk: "Завершити", ar: "إنهاء", pl: "Zakończ"), None, Act::Quit)); }
    if !g.path.is_empty() { v.push((t!("Папка", "Folder", fr: "Dossier", ja: "フォルダー", pt: "Pasta", zh: "文件夹", es: "Carpeta", de: "Ordner", tr: "Klasör", tw: "資料夾", uk: "Тека", ar: "المجلد", pl: "Folder", cs: "Složka", ko: "폴더"), None, Act::Folder)); }
    buttons(a, i, q.right() - 16.0, y, v);
}

pub(super) fn paint(a: &mut App, i: &Ink, q: R) {
    a.wide = q.w > 700.0;
    let n: usize = a.groups.iter().map(|g| g.procs.len()).sum();
    head(a, i, q, Page::Apps.title(), &tf!("Приложений: {}, процессов: {}", "{} applications, {} processes", fr: "{} applications, {} processus", ja: "アプリ {}、プロセス {}", pt: "{} aplicativos, {} processos", zh: "{} 个应用，{} 个进程", cs: "Aplikace: {}, procesy: {}", es: "{} aplicaciones, {} procesos", de: "{} Anwendungen, {} Prozesse", tr: "{} uygulama, {} işlem", tw: "{} 個應用程式，{} 個處理程序", ko: "앱 {}개, 프로세스 {}개", uk: "Програм: {}, процесів: {}", ar: "التطبيقات: {}، العمليات: {}", pl: "Aplikacje: {}, procesy: {}", a.groups.len(), n), "");
    tools(a, i, q);
    let picked = a.picked().cloned();
    let list = r(q.x, HEAD + 46.0, q.w, q.h - HEAD - 46.0 - if picked.is_some() { PANEL + 12.0 } else { 0.0 });
    card(a, i, list);
    let view = r(list.x, TOP, list.w, list.bottom() - TOP);
    // the lines first: only those in view, and only there they can be clicked
    a.gfx.clip(view);
    a.clip = Some(view);
    let groups = std::mem::take(&mut a.groups);
    let mut y = TOP + 4.0 - a.scroll;
    for g in &groups {
        let h = ROW + if a.unfolded.contains(&g.key) { g.procs.len() as f32 * SUB } else { 0.0 };
        if y + h < view.y || y > view.bottom() { y += h } else { y = line(a, i, list, g, y) }
    }
    a.groups = groups;
    a.clip = None;
    a.gfx.unclip();
    if a.groups.is_empty() {
        a.gfx.text(t!("Ничего не найдено", "Nothing found", fr: "Rien trouvé", ja: "見つかりません", pt: "Nada encontrado", zh: "未找到任何内容", cs: "Nic nenalezeno", es: "No se encontró nada", de: "Nichts gefunden", tr: "Bir şey bulunamadı", tw: "找不到任何項目", ko: "검색 결과가 없습니다", uk: "Нічого не знайдено", ar: "لم يتم العثور على شيء", pl: "Nic nie znaleziono"), r(view.x, view.y + 20.0, view.w, 30.0), 13.0, NORMAL, At::Mid, i.dim);
    }
    // the titles of the columns
    a.gfx.line((list.x + 1.0, TOP - 0.5), (list.right() - 1.0, TOP - 0.5), i.wash.a(0.09), 1.0);
    let nums = cols(a).iter().map(|c| c.1).sum::<f32>();
    let (y, mut x) = (HEAD + 46.0, list.right() - 6.0 - nums);
    let put = |a: &mut App, c: Col, q: R, at: At| {
        let on = a.sort == c;
        let arrow = if !on { "" } else if (c == Col::Name) != a.flip { "↑ " } else { "↓ " };
        a.gfx.text(&format!("{arrow}{}", title(c)), q, 11.5, if on { SEMI } else { NORMAL }, at, if on { i.text } else { i.dim });
        a.hit(q, Act::Sort(c));
    };
    put(a, Col::Name, r(list.x + 64.0, y, list.w - nums - 80.0, 38.0), At::Left);
    for &(c, w) in cols(a) {
        put(a, c, r(x, y, w - 10.0, 38.0), At::Right);
        x += w;
    }
    let all = list_h(a) + 8.0;
    thumb(a, i, view, all);
    if let Some(g) = picked {
        panel(a, i, r(q.x, q.h - PANEL, q.w, PANEL), &g);
    }
}
