//! The first page: every part of the PC as a card, and who uses it most.
use super::*;
use crate::model::{Group, sort};

/// `text` and a temperature, if there is one.
fn with(text: String, heat: Option<f32>) -> String {
    match heat { Some(t) => format!("{}  ·  {text}", degrees(t)), None => text }
}

fn big(p: Page, s: &Sample) -> (String, String) {
    let free = |v: &crate::data::Volume| tf!("{} свободно", "{} free", fr: "{} libres", ja: "空き {}", pt: "{} livres", zh: "可用 {}", cs: "Volné: {}", es: "{} libres", de: "{} frei", tr: "{} boş", tw: "可用 {}", ko: "{} 사용 가능", uk: "Вільно: {}", ar: "المتاح: {}", pl: "Wolne: {}", bytes(v.free));
    match p {
        Page::Cpu => (percent(s.cpu), with(tf!("Процессов: {}", "{} processes", fr: "{} processus", ja: "プロセス {}", pt: "{} processos", zh: "{} 个进程", cs: "Procesy: {}", es: "{} procesos", de: "{} Prozesse", tr: "{} işlem", tw: "{} 個處理程序", ko: "프로세스 {}개", uk: "Процесів: {}", ar: "العمليات: {}", pl: "Procesy: {}", s.procs.len()), s.heat.cpu)),
        Page::Mem => (percent(s.mem_used as f32 * 100.0 / s.mem_total.max(1) as f32), with(tf!("{} из {}", "{} of {}", fr: "{} sur {}", ja: "{} / {}", pt: "{} de {}", zh: "{} / {}", es: "{} de {}", de: "{} von {}", tr: "{} / {}", tw: "{} / {}", uk: "{} із {}", ar: "{} من {}", pl: "{} z {}", cs: "{} z {}", ko: "{} / {}", bytes(s.mem_used), bytes(s.mem_total)), s.heat.ram)),
        Page::Gpu => (percent(s.gpu), s.gpus.iter().max_by(|a, b| a.load.total_cmp(&b.load)).map_or(String::new(), |g| with(g.name.clone(), g.heat))),
        Page::Disk => (percent(s.disk), s.volumes.first().map_or(String::new(), |v| with(format!("{}:  {}", v.letter, free(v)), s.heat.disks.iter().filter_map(|d| d.heat).reduce(f32::max)))),
        Page::Net => (rate(s.net_down), format!("↑ {}", rate(s.net_up))),
        Page::Battery => s.battery.as_ref().map_or(Default::default(), |b| (format!("{} %", b.percent), hardware::battery_state(b))),
        _ => Default::default(),
    }
}

fn tile(a: &mut App, s: &Sample, i: &Ink, q: R, p: Page) {
    card(a, i, q);
    if a.over(q) { a.gfx.fill(q, 14.0, i.wash.a(0.035)) }
    let (value, about) = big(p, s);
    let c = p.color();
    a.gfx.glyph(p.glyph(), r(q.x + 12.0, q.y + 10.0, 20.0, 20.0), 14.0, c);
    a.gfx.text(p.title(), r(q.x + 38.0, q.y + 10.0, q.w - 50.0, 20.0), 12.5, SEMI, At::Left, i.dim);
    a.gfx.text(&value, r(q.x + 14.0, q.y + 34.0, q.w - 28.0, 32.0), 24.0, SEMI, At::Left, i.text);
    a.gfx.text(&about, r(q.x + 14.0, q.y + 65.0, q.w - 28.0, 18.0), 11.5, NORMAL, At::Left, i.dim);
    let g = r(q.x + 14.0, q.y + 92.0, q.w - 28.0, q.h - 106.0);
    let h = &a.hist;
    match p {
        Page::Cpu => a.gfx.graph(&h.cpu, crate::data::SPAN, 100.0, g, c, true),
        Page::Mem => a.gfx.graph(&h.mem, crate::data::SPAN, 100.0, g, c, true),
        Page::Gpu => a.gfx.graph(&h.gpu, crate::data::SPAN, 100.0, g, c, true),
        Page::Disk => a.gfx.graph(&h.disk, crate::data::SPAN, 100.0, g, c, true),
        Page::Net => a.gfx.graph(&h.down, crate::data::SPAN, hardware::top(&[&h.down, &h.up]), g, c, true),
        Page::Battery => if let Some(b) = &s.battery { hardware::bar(a, i, r(g.x, g.bottom() - 10.0, g.w, 10.0), f32::from(b.percent) / 100.0, c) },
        _ => {}
    }
    a.hit(q, Act::Go(p));
}

/// The programs that use the most of something.
pub(super) fn most(a: &mut App, i: &Ink, q: R, title: &str, col: Col, value: fn(&Group) -> String, color: C) {
    card(a, i, q);
    a.gfx.text(title, r(q.x + 16.0, q.y + 10.0, q.w - 32.0, 20.0), 12.5, SEMI, At::Left, i.dim);
    let mut v = a.groups.clone();
    sort(&mut v, col, false);
    if col == Col::Net { v.retain(|g| g.net >= 1024.0 || g.links > 0) }
    let room = ((q.h - 44.0) / 34.0).floor().clamp(0.0, 8.0) as usize;
    for (k, g) in v.iter().take(room).enumerate() {
        let row = r(q.x + 8.0, q.y + 36.0 + k as f32 * 34.0, q.w - 16.0, 34.0);
        if a.over(row) { a.gfx.fill(row, 8.0, i.wash.a(0.06)) }
        apps::icon(a, i, g, r(row.x + 8.0, row.y + 7.0, 20.0, 20.0));
        let val = value(g);
        let vw = a.gfx.width(&val, 12.5, SEMI) + 4.0;
        a.gfx.text(&g.name, r(row.x + 38.0, row.y, row.w - 52.0 - vw, 34.0), 12.5, NORMAL, At::Left, i.text);
        a.gfx.text(&val, r(row.right() - vw - 8.0, row.y, vw, 34.0), 12.5, SEMI, At::Right, color);
        a.hit(row, Act::Pick(g.key.clone()));
    }
}

pub(super) fn paint(a: &mut App, s: &Sample, i: &Ink, q: R) {
    let pc = std::env::var("COMPUTERNAME").unwrap_or_default();
    head(a, i, q, Page::Overview.title(), &tf!("{}, включён {}", "{}, on for {}", fr: "{}, allumé depuis {}", ja: "{}、起動から {}", pt: "{}, ligado há {}", zh: "{}，已开机 {}", cs: "{}, zapnuto {}", es: "{}, encendido desde hace {}", de: "{}, an seit {}", tr: "{}, açık kalma süresi {}", tw: "{}，已開機 {}", ko: "{}, 켜진 지 {}", uk: "{}, увімкнено {}", ar: "{}، قيد التشغيل منذ {}", pl: "{}, włączony od {}", pc, span(s.uptime)), "");
    let pages: Vec<Page> = Page::PARTS.into_iter().filter(|p| p.shown(s)).collect();
    let (gap, cols) = (12.0, 3);
    let w = (q.w - gap * (cols - 1) as f32) / cols as f32;
    let h = ((q.h - HEAD) * 0.29).clamp(140.0, 190.0);
    for (k, &p) in pages.iter().enumerate() {
        tile(a, s, i, r(q.x + (k % cols) as f32 * (w + gap), HEAD + (k / cols) as f32 * (h + gap), w, h), p);
    }
    let y = HEAD + pages.len().div_ceil(cols) as f32 * (h + gap);
    let (half, left) = ((q.w - gap) / 2.0, q.h - y);
    if left > 80.0 {
        most(a, i, r(q.x, y, half, left), t!("Больше всего нагружают процессор", "Using the processor most", fr: "Les plus gourmands en processeur", ja: "プロセッサ使用量が多い順", pt: "Os que mais usam o processador", zh: "处理器占用最多", cs: "Nejvíce využívají procesor", es: "Los que más usan el procesador", de: "Größte Prozessornutzung", tr: "İşlemciyi en çok kullananlar", tw: "處理器用量最多", ko: "프로세서를 가장 많이 쓰는 앱", uk: "Найбільше використовують процесор", ar: "الأكثر استخدامًا للمعالج", pl: "Najbardziej obciążają procesor"), Col::Cpu, |g| share(g.cpu), Page::Cpu.color());
        most(a, i, r(q.x + half + gap, y, half, left), t!("Больше всего занимают память", "Using the memory most", fr: "Les plus gourmands en mémoire", ja: "メモリ使用量が多い順", pt: "Os que mais usam a memória", zh: "内存占用最多", cs: "Nejvíce využívají paměť", es: "Los que más usan la memoria", de: "Größte Speichernutzung", tr: "Belleği en çok kullananlar", tw: "記憶體用量最多", ko: "메모리를 가장 많이 쓰는 앱", uk: "Найбільше використовують пам’ять", ar: "الأكثر استخدامًا للذاكرة", pl: "Najbardziej obciążają pamięć"), Col::Mem, |g| bytes(g.mem), Page::Mem.color());
    }
}
