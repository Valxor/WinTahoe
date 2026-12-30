//! The temperatures: a card for each part, with its last minute. What this PC does not tell says why.
use super::*;
use crate::{admin, data::{Machine, SPAN, heat::{SITE, inside}}};

/// Up to where a part is fine, and from where it is too hot.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind { Cpu, Gpu, Ram, Disk, Board }

impl Kind {
    fn limits(self) -> (f32, f32) {
        match self {
            Kind::Cpu => (75.0, 90.0),
            Kind::Gpu => (75.0, 87.0),
            Kind::Ram => (55.0, 75.0),
            Kind::Disk => (50.0, 65.0),
            Kind::Board => (60.0, 80.0),
        }
    }

    fn color(self, t: f32) -> C {
        let (warm, hot) = self.limits();
        C::hex(if t >= hot { 0xFF453A } else if t >= warm { 0xFF9F0A } else { 0x30D158 })
    }

    fn glyph(self) -> &'static str {
        match self {
            Kind::Cpu => Page::Cpu.glyph(),
            Kind::Gpu => Page::Gpu.glyph(),
            Kind::Ram => Page::Mem.glyph(),
            Kind::Disk => Page::Disk.glyph(),
            Kind::Board => "\u{E9CA}",
        }
    }
}

struct Part {
    kind: Kind,
    title: String,
    name: String,
    heat: Option<f32>,
    extra: String,
    inside: bool, // a part of the processor
}

/// The key of a part in the history.
fn key(title: &str, name: &str) -> String {
    format!("{title}|{name}")
}

fn parts(s: &Sample, m: &Machine) -> Vec<Part> {
    let h = &s.heat;
    let part = |kind, title: &str, name: &str, heat, extra| Part { kind, title: title.into(), name: name.into(), heat, extra, inside: false };
    let mut v = vec![part(Kind::Cpu, Page::Cpu.title(), &m.cpu, h.cpu, h.watts.map_or(String::new(), |w| format!("{} W", decimal(w, 1))))];
    for g in &s.gpus {
        let within = inside(&g.name, g.dedicated_max);
        let note = if within { t!("в процессоре", "in the processor", fr: "dans le processeur", ja: "プロセッサ内", pt: "no processador", zh: "在处理器内", cs: "v procesoru", es: "en el procesador", de: "im Prozessor", tr: "işlemcide", tw: "在處理器內", ko: "프로세서 내부", uk: "у процесорі", ar: "في المعالج", pl: "w procesorze").to_string() } else { String::new() };
        v.push(Part { inside: within, ..part(Kind::Gpu, Page::Gpu.title(), &g.name, g.heat, note) });
    }
    v.push(part(Kind::Ram, Page::Mem.title(), &m.ram, h.ram, String::new()));
    for d in &h.disks { v.push(part(Kind::Disk, Page::Disk.title(), &d.name, d.heat, String::new())); }
    for (k, t) in h.board.iter().enumerate() {
        v.push(part(Kind::Board, t!("Корпус", "Inside the case", fr: "Intérieur du PC", ja: "PC 内部", pt: "Dentro do gabinete", zh: "机箱内部", cs: "Uvnitř skříně", es: "Dentro de la caja", de: "Im Gehäuse", tr: "Kasanın içi", tw: "機殼內部", ko: "케이스 내부", uk: "Усередині корпусу", ar: "داخل الهيكل", pl: "Wewnątrz obudowy"), &tf!("Датчик {}", "Sensor {}", fr: "Capteur {}", ja: "センサー {}", pt: "Sensor {}", zh: "传感器 {}", cs: "Senzor {}", es: "Sensor {}", de: "Sensor {}", tr: "Algılayıcı {}", tw: "感測器 {}", ko: "센서 {}", uk: "Датчик {}", ar: "المستشعر {}", pl: "Czujnik {}", k + 1), Some(*t), String::new()));
    }
    v
}

/// What the graphs of this page are drawn from: a name and a temperature of each part.
pub(crate) fn readings(s: &Sample, m: &Machine) -> Vec<(String, f32)> {
    parts(s, m).into_iter().filter_map(|p| Some((key(&p.title, &p.name), p.heat?))).collect()
}

/// Why there is no number, and what can be done about it.
fn missing(p: &Part, admin: bool, ready: bool) -> (&'static str, Option<(&'static str, Act)>) {
    if !ready { return (t!("Секунду…", "One moment…", fr: "Un instant…", ja: "お待ちください…", pt: "Um momento…", zh: "请稍候…", cs: "Okamžik…", es: "Un momento…", de: "Einen Moment…", tr: "Bir saniye…", tw: "請稍候…", ko: "잠시만요…", uk: "Хвилинку…", ar: "لحظة…", pl: "Chwileczkę…"), None); }
    match p.kind {
        Kind::Gpu if p.inside => (t!("Она внутри процессора: у них одна температура.", "It is inside the processor: they share one temperature.", fr: "Elle est dans le processeur : c’est la même température.", ja: "プロセッサに内蔵されているため、温度は共通です。", pt: "Fica dentro do processador: os dois têm a mesma temperatura.", zh: "它在处理器内部：两者温度相同。", cs: "Je uvnitř procesoru: mají společnou teplotu.", es: "Está dentro del procesador: comparten la temperatura.", de: "Sie steckt im Prozessor: Beide haben dieselbe Temperatur.", tr: "İşlemcinin içinde: ikisinin sıcaklığı ortaktır.", tw: "它在處理器內：兩者溫度相同。", ko: "프로세서 안에 있어 온도가 같습니다.", uk: "Вона всередині процесора: температура в них спільна.", ar: "إنها داخل المعالج: لهما درجة حرارة واحدة.", pl: "Jest w procesorze: mają wspólną temperaturę."), None),
        Kind::Cpu | Kind::Ram if !admin => (t!("Windows говорит это только администратору.", "Windows only tells an administrator.", fr: "Windows ne le dit qu’à un administrateur.", ja: "Windows は管理者にだけ通知します。", pt: "O Windows só informa a um administrador.", zh: "Windows 只向管理员提供。", cs: "Systém Windows to sdělí jen správci.", es: "Windows solo se lo dice a un administrador.", de: "Windows verrät das nur einem Administrator.", tr: "Windows bunu yalnızca yöneticiye söyler.", tw: "Windows 只提供給系統管理員。", ko: "Windows는 관리자에게만 알려 줍니다.", uk: "Windows повідомляє це лише адміністратору.", ar: "لا يخبر Windows بذلك إلا المسؤول.", pl: "System Windows podaje to tylko administratorowi."), Some((t!("Показать", "Show it", fr: "Afficher", ja: "表示", pt: "Mostrar", zh: "显示", cs: "Zobrazit", es: "Mostrar", de: "Anzeigen", tr: "Göster", tw: "顯示", ko: "표시", uk: "Показати", ar: "إظهار", pl: "Pokaż"), Act::Elevate))),
        Kind::Cpu => (t!("Этому ПК нужен бесплатный драйвер PawnIO. Некоторые игры с античитом его не любят.", "This PC needs the free PawnIO driver. Some games with anti-cheat do not like it.", fr: "Ce PC a besoin du pilote gratuit PawnIO. Certains jeux avec anti-triche ne l’aiment pas.", ja: "この PC には無料の PawnIO ドライバーが必要です。アンチチートのあるゲームの一部では問題になることがあります。", pt: "Este PC precisa do driver gratuito PawnIO. Alguns jogos com anti-cheat não gostam dele.", zh: "此电脑需要免费的 PawnIO 驱动程序。某些带反作弊的游戏可能不兼容。", cs: "Tento počítač potřebuje bezplatný ovladač PawnIO. Některým hrám s ochranou proti podvádění vadí.", es: "Este PC necesita el controlador gratuito PawnIO. A algunos juegos con antitrampas no les gusta.", de: "Dieser PC braucht den kostenlosen Treiber PawnIO. Manche Spiele mit Anti-Cheat mögen ihn nicht.", tr: "Bu bilgisayar ücretsiz PawnIO sürücüsünü gerektiriyor. Hile korumalı bazı oyunlar onu sevmez.", tw: "此電腦需要免費的 PawnIO 驅動程式。某些有反作弊的遊戲可能不相容。", ko: "이 PC에는 무료 PawnIO 드라이버가 필요합니다. 안티치트가 있는 일부 게임에서는 문제가 될 수 있습니다.", uk: "Цьому ПК потрібен безкоштовний драйвер PawnIO. Деяким іграм з античитом він не подобається.", ar: "يحتاج هذا الكمبيوتر إلى برنامج التشغيل المجاني PawnIO. بعض الألعاب ذات الحماية من الغش لا تقبله.", pl: "Ten komputer potrzebuje bezpłatnego sterownika PawnIO. Niektóre gry z ochroną przed oszustwami go nie lubią."), Some((t!("Сайт PawnIO", "PawnIO site", fr: "Site de PawnIO", ja: "PawnIO のサイト", pt: "Site do PawnIO", zh: "PawnIO 网站", cs: "Web PawnIO", es: "Sitio de PawnIO", de: "PawnIO-Website", tr: "PawnIO sitesi", tw: "PawnIO 網站", ko: "PawnIO 사이트", uk: "Сайт PawnIO", ar: "موقع PawnIO", pl: "Strona PawnIO"), Act::Link(SITE)))),
        Kind::Ram => (t!("У этих модулей нет датчика, который можно прочитать.", "These modules have no sensor that can be read.", fr: "Ces barrettes n’ont pas de capteur lisible.", ja: "これらのモジュールには読み取れるセンサーがありません。", pt: "Estes módulos não têm sensor que possa ser lido.", zh: "这些内存条没有可读取的传感器。", cs: "Tyto moduly nemají čitelný senzor.", es: "Estos módulos no tienen un sensor legible.", de: "Diese Module haben keinen auslesbaren Sensor.", tr: "Bu modüllerde okunabilen bir algılayıcı yok.", tw: "這些模組沒有可讀取的感測器。", ko: "이 모듈에는 읽을 수 있는 센서가 없습니다.", uk: "У цих модулів немає датчика, який можна прочитати.", ar: "لا تحتوي هذه الوحدات على مستشعر قابل للقراءة.", pl: "Te moduły nie mają czujnika, który da się odczytać."), None),
        Kind::Gpu => (t!("Спит или не говорит.", "It sleeps, or does not tell.", fr: "En veille, ou elle ne le dit pas.", ja: "休止中か、通知していません。", pt: "Está em repouso ou não informa.", zh: "正在休眠，或不提供温度。", cs: "Spí, nebo ji nesděluje.", es: "Está en reposo o no la indica.", de: "Sie schläft oder meldet sie nicht.", tr: "Uykuda ya da bildirmiyor.", tw: "正在休眠，或未提供溫度。", ko: "절전 중이거나 온도를 알려 주지 않습니다.", uk: "Вона спить або не повідомляє.", ar: "في وضع السكون أو لا تبلّغ عنها.", pl: "Jest uśpiona albo jej nie podaje."), None),
        _ => (t!("Этот диск её не сообщает.", "This disk does not tell.", fr: "Ce disque ne la donne pas.", ja: "このディスクは温度を通知しません。", pt: "Este disco não informa.", zh: "此磁盘不提供温度。", cs: "Tento disk ji nesděluje.", es: "Este disco no la indica.", de: "Dieser Datenträger meldet sie nicht.", tr: "Bu disk bildirmiyor.", tw: "此磁碟未提供溫度。", ko: "이 디스크는 온도를 알려 주지 않습니다.", uk: "Цей диск її не повідомляє.", ar: "لا يبلّغ هذا القرص عنها.", pl: "Ten dysk jej nie podaje."), None),
    }
}

fn tile(a: &mut App, i: &Ink, q: R, p: &Part, ready: bool) {
    card(a, i, q);
    let c = p.heat.map_or(i.dim, |t| p.kind.color(t));
    a.gfx.glyph(p.kind.glyph(), r(q.x + 12.0, q.y + 10.0, 20.0, 20.0), 14.0, c);
    a.gfx.text(&p.title, r(q.x + 38.0, q.y + 10.0, q.w - 50.0, 20.0), 12.5, SEMI, At::Left, i.text);
    a.gfx.text(&p.name, r(q.x + 14.0, q.y + 32.0, q.w - 28.0, 17.0), 11.5, NORMAL, At::Left, i.dim);
    let Some(t) = p.heat else {
        let (why, what) = missing(p, a.admin, ready);
        let lines = if q.h > 150.0 { 3 } else { 2 };
        wrapped(a, why, r(q.x + 14.0, q.y + 58.0, q.w - 28.0, 17.0 * lines as f32), lines, i.dim);
        if let Some((text, act)) = what.filter(|_| a.busy.is_none()) {
            let w = a.gfx.width(text, 12.5, SEMI) + 28.0;
            button(a, i, r(q.x + 14.0, q.bottom() - 38.0, w, 26.0), text, None, act);
        }
        return;
    };
    a.gfx.text(&degrees(t), r(q.x + 14.0, q.y + 50.0, q.w - 28.0, 32.0), 24.0, SEMI, At::Left, i.text);
    a.gfx.text(&p.extra, r(q.x + 14.0, q.y + 52.0, q.w - 28.0, 28.0), 12.0, NORMAL, At::Right, i.dim);
    let g = r(q.x + 14.0, q.y + 90.0, q.w - 28.0, q.h - 104.0);
    if let Some(h) = a.hist.heat.get(&key(&p.title, &p.name)) {
        // from the temperature of a room up
        let v: Vec<f32> = h.iter().map(|t| (t - 20.0).max(0.0)).collect();
        a.gfx.graph(&v, SPAN, p.kind.limits().1 - 10.0, g, c, true);
    }
}

fn columns(w: f32) -> usize {
    if w > 700.0 { 3 } else { 2 }
}

const GAP: f32 = 12.0;
const HIGH: f32 = 168.0;

pub(super) fn max_scroll(a: &App, h: f32) -> f32 {
    let n = parts(&a.sample, &a.machine).len().div_ceil(if a.wide { 3 } else { 2 });
    (n as f32 * (HIGH + GAP) - GAP - (h - 20.0 - HEAD)).max(0.0)
}

pub(super) fn paint(a: &mut App, s: &Sample, i: &Ink, q: R) {
    a.wide = columns(q.w) == 3;
    let v = parts(s, &a.machine);
    let hot = v.iter().any(|p| p.heat.is_some_and(|t| t >= p.kind.limits().1));
    let about = if hot { t!("Что-то слишком горячее", "Something is too hot", fr: "Quelque chose chauffe trop", ja: "高温になっている部品があります", pt: "Algo está quente demais", zh: "有部件过热", cs: "Něco je příliš horké", es: "Algo está demasiado caliente", de: "Etwas ist zu heiß", tr: "Bir şey çok sıcak", tw: "有元件過熱", ko: "너무 뜨거운 부품이 있습니다", uk: "Щось перегрівається", ar: "هناك ما هو ساخن جدًا", pl: "Coś jest za gorące") } else { t!("Зелёный: всё хорошо, оранжевый: тепло, красный: слишком горячо", "Green: fine, orange: warm, red: too hot", fr: "Vert : tout va bien, orange : ça chauffe, rouge : trop chaud", ja: "緑: 正常、オレンジ: 高め、赤: 高すぎ", pt: "Verde: tudo bem, laranja: morno, vermelho: quente demais", zh: "绿色：正常，橙色：偏热，红色：过热", cs: "Zelená: v pořádku, oranžová: teplé, červená: příliš horké", es: "Verde: bien, naranja: caliente, rojo: demasiado caliente", de: "Grün: in Ordnung, orange: warm, rot: zu heiß", tr: "Yeşil: iyi, turuncu: ılık, kırmızı: çok sıcak", tw: "綠色：正常，橘色：偏熱，紅色：過熱", ko: "초록: 정상, 주황: 따뜻함, 빨강: 너무 뜨거움", uk: "Зелений: добре, помаранчевий: тепло, червоний: перегрів", ar: "أخضر: جيد، برتقالي: دافئ، أحمر: ساخن جدًا", pl: "Zielony: w porządku, pomarańczowy: ciepło, czerwony: za gorąco") };
    head(a, i, q, Page::Heat.title(), about, "");
    let n = columns(q.w);
    let w = (q.w - GAP * (n - 1) as f32) / n as f32;
    let view = r(q.x, HEAD, q.w, q.h - HEAD);
    a.gfx.clip(view);
    a.clip = Some(view);
    for (k, p) in v.iter().enumerate() {
        let c = r(q.x + (k % n) as f32 * (w + GAP), HEAD + (k / n) as f32 * (HIGH + GAP) - a.scroll, w, HIGH);
        if c.bottom() > view.y && c.y < view.bottom() { tile(a, i, c, p, s.heat.ready); }
    }
    a.clip = None;
    a.gfx.unclip();
}

/// Opens a site in the browser of the user.
pub(crate) fn open(site: &'static str) {
    if !winrust_common::launch::url(site) { crate::wnd::say(admin::why(2).unwrap_or_default()); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{Gpu, heat::{Disk, Heat}};

    #[test]
    fn any_pc_has_its_parts_and_only_what_was_told_is_drawn() {
        let m = Machine { cpu: "Ryzen 7".into(), ram: "DDR5".into(), ..Machine::default() };
        let card = |name: &str, heat| Gpu { name: name.into(), heat, ..Gpu::default() };
        let disk = |name: &str, heat| Disk { name: name.into(), heat };
        let s = Sample { gpus: vec![card("Radeon RX 7800 XT", Some(61.0)), card("GeForce", None)], heat: Heat { cpu: None, disks: vec![disk("NVMe", Some(40.0)), disk("USB", None)], board: vec![33.0], ..Heat::default() }, ..Sample::default() };
        let v = parts(&s, &m);
        assert_eq!(v.iter().map(|p| p.kind).collect::<Vec<_>>(), [Kind::Cpu, Kind::Gpu, Kind::Gpu, Kind::Ram, Kind::Disk, Kind::Disk, Kind::Board]);
        assert_eq!(readings(&s, &m).iter().map(|r| r.1).collect::<Vec<_>>(), [61.0, 40.0, 33.0]);
        assert!(matches!(missing(&v[0], false, true).1, Some((_, Act::Elevate))) && matches!(missing(&v[0], true, true).1, Some((_, Act::Link(_)))));
        assert!(missing(&v[5], true, true).1.is_none());
    }

    #[test]
    fn each_part_has_limits_of_its_own() {
        assert_eq!(Kind::Cpu.color(70.0), Kind::Disk.color(40.0));
        assert_eq!(Kind::Cpu.color(95.0), Kind::Disk.color(70.0));
        assert_ne!(Kind::Cpu.color(70.0), Kind::Disk.color(70.0));
    }
}
