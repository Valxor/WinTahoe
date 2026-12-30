//! A page for each part of the PC: its graph, the numbers that matter, and what it is made of.
use super::*;
use crate::data::{Battery, SPAN};
use super::overview::most;

/// The top of a graph of speeds: a little over the highest one, never under 100 KB/s.
pub(super) fn top(v: &[&Vec<f32>]) -> f32 {
    v.iter().flat_map(|v| v.iter()).copied().fold(100_000.0, f32::max) * 1.15
}

pub(super) fn bar(a: &mut App, i: &Ink, q: R, k: f32, c: C) {
    a.gfx.fill(q, q.h / 2.0, i.wash.a(0.10));
    if k > 0.004 { a.gfx.fill(r(q.x, q.y, (q.w * k.min(1.0)).max(q.h), q.h), q.h / 2.0, c); }
}

pub(super) fn battery_state(b: &Battery) -> String {
    match (b.charging, b.plugged, b.seconds) {
        (true, ..) => t!("Заряжается", "Charging", fr: "En charge", zh: "正在充电", es: "Cargando", de: "Wird geladen", tr: "Şarj oluyor", tw: "充電中", uk: "Заряджається", ar: "جارٍ الشحن", pl: "Ładowanie", ja: "充電中", pt: "Carregando", cs: "Nabíjení", ko: "충전 중").into(),
        (_, true, _) => t!("От сети", "Plugged in", fr: "Sur secteur", ja: "電源に接続", pt: "Na tomada", zh: "已接通电源", cs: "Připojeno k napájení", es: "Conectado", de: "Am Netz", tr: "Prize takılı", tw: "已接上電源", ko: "전원 연결됨", uk: "Від мережі", ar: "موصول بالكهرباء", pl: "Podłączony do zasilania").into(),
        (.., Some(s)) => tf!("Осталось {}", "{} left", fr: "Encore {}", ja: "残り {}", pt: "Restam {}", zh: "剩余 {}", cs: "Zbývá {}", es: "Quedan {}", de: "Noch {}", tr: "Kalan: {}", tw: "剩餘 {}", ko: "{} 남음", uk: "Залишилося {}", ar: "المتبقي: {}", pl: "Pozostało {}", span(u64::from(s))),
        _ => t!("От батареи", "On battery", fr: "Sur batterie", zh: "使用电池", es: "Con batería", de: "Akkubetrieb", tr: "Pilde", tw: "使用電池", uk: "Від батареї", ar: "على البطارية", pl: "Na baterii", ja: "バッテリー駆動", pt: "Na bateria", cs: "Na baterii", ko: "배터리 사용 중").into(),
    }
}

/// The big graph: one or two lines over a faint grid.
fn plot(a: &mut App, i: &Ink, q: R, lines: &[(&Vec<f32>, C)], max: f32, label: &str) {
    card(a, i, q);
    let g = r(q.x + 16.0, q.y + 30.0, q.w - 32.0, q.h - 54.0);
    for k in 0..=4 {
        let y = (g.y + g.h * k as f32 / 4.0).round() + 0.5;
        a.gfx.line((g.x, y), (g.right(), y), i.wash.a(if k == 4 { 0.14 } else { 0.06 }), 1.0);
    }
    a.gfx.text(label, r(g.x, q.y + 8.0, g.w, 18.0), 11.0, NORMAL, At::Left, i.dim);
    let foot = r(g.x, g.bottom() + 3.0, g.w, 18.0);
    a.gfx.text(t!("60 с назад", "60 s ago", fr: "il y a 60 s", ja: "60 秒前", pt: "há 60 s", zh: "60 秒前", cs: "před 60 s", es: "hace 60 s", de: "vor 60 s", tr: "60 sn önce", tw: "60 秒前", ko: "60초 전", uk: "60 с тому", ar: "قبل 60 ث", pl: "60 s temu"), foot, 11.0, NORMAL, At::Left, i.dim);
    a.gfx.text(t!("сейчас", "now", fr: "maintenant", ja: "現在", pt: "agora", zh: "现在", cs: "nyní", es: "ahora", de: "jetzt", tr: "şimdi", tw: "現在", ko: "지금", uk: "зараз", ar: "الآن", pl: "teraz"), foot, 11.0, NORMAL, At::Right, i.dim);
    for (k, (v, c)) in lines.iter().enumerate() {
        a.gfx.graph(v, SPAN, max, g, *c, k == 0);
    }
}

/// Small cards with a name and a number each, `cols` in a row. Gives back where they end.
fn facts(a: &mut App, i: &Ink, q: R, cols: usize, v: &[(&str, String)]) -> f32 {
    let (gap, h) = (12.0, 62.0);
    let w = (q.w - gap * (cols - 1) as f32) / cols as f32;
    for (k, (n, val)) in v.iter().enumerate() {
        let c = r(q.x + (k % cols) as f32 * (w + gap), q.y + (k / cols) as f32 * (h + gap), w, h);
        card(a, i, c);
        a.gfx.text(n, r(c.x + 14.0, c.y + 10.0, w - 24.0, 18.0), 11.5, NORMAL, At::Left, i.dim);
        a.gfx.text(val, r(c.x + 14.0, c.y + 29.0, w - 24.0, 22.0), 15.0, SEMI, At::Left, i.text);
    }
    q.y + v.len().div_ceil(cols) as f32 * (h + gap)
}

/// How many of `n` small cards go side by side.
fn fit(w: f32, n: usize) -> usize {
    let most = (w / 118.0) as usize;
    if n <= most { n } else { n.div_ceil(2) }
}

/// A card of named bars.
fn bars(a: &mut App, i: &Ink, q: R, title: &str, v: &[(String, String, f32)], c: C) {
    card(a, i, q);
    a.gfx.text(title, r(q.x + 16.0, q.y + 10.0, q.w - 32.0, 20.0), 12.5, SEMI, At::Left, i.dim);
    for (k, (n, val, share)) in v.iter().enumerate() {
        let y = q.y + 38.0 + k as f32 * 38.0;
        if y + 34.0 > q.bottom() { break; }
        a.gfx.text(n, r(q.x + 16.0, y, q.w * 0.5, 18.0), 12.5, NORMAL, At::Left, i.text);
        a.gfx.text(val, r(q.x + q.w * 0.4, y, q.w * 0.6 - 16.0, 18.0), 12.0, NORMAL, At::Right, i.dim);
        bar(a, i, r(q.x + 16.0, y + 21.0, q.w - 32.0, 6.0), *share, c);
    }
}

fn cores(a: &mut App, i: &Ink, s: &Sample, q: R) {
    card(a, i, q);
    a.gfx.text(t!("Ядра", "Cores", fr: "Cœurs", ja: "コア", pt: "Núcleos", zh: "内核", cs: "Jádra", es: "Núcleos", de: "Kerne", tr: "Çekirdekler", tw: "核心", ko: "코어", uk: "Ядра", ar: "الأنوية", pl: "Rdzenie"), r(q.x + 16.0, q.y + 10.0, 200.0, 20.0), 12.5, SEMI, At::Left, i.dim);
    let n = s.cores.len().max(1);
    let per = if n > 16 { n.div_ceil(2) } else { n.min(8) };
    let rows = n.div_ceil(per);
    let (gap, g) = (8.0, r(q.x + 16.0, q.y + 36.0, q.w - 32.0, q.h - 50.0));
    let (w, h) = ((g.w - gap * (per - 1) as f32) / per as f32, (g.h - gap * (rows - 1) as f32) / rows as f32);
    if h < 14.0 { return; }
    for (k, v) in a.hist.cores.iter().enumerate() {
        let c = r(g.x + (k % per) as f32 * (w + gap), g.y + (k / per) as f32 * (h + gap), w, h);
        a.gfx.fill(c, 7.0, i.wash.a(0.05));
        a.gfx.graph(v, SPAN, 100.0, c.inset(3.0, 3.0), Page::Cpu.color(), true);
    }
}

pub(super) fn paint(a: &mut App, s: &Sample, i: &Ink, q: R, p: Page) {
    let c = p.color();
    let big = r(q.x, HEAD, q.w, ((q.h - HEAD) * 0.42).clamp(150.0, 300.0));
    let y = big.bottom() + 12.0;
    let below = r(q.x, y, q.w, q.h - y);
    let hist = std::mem::take(&mut a.hist);
    let m = a.machine.clone();
    let rest = |y: f32| r(q.x, y, q.w, q.h - y);
    match p {
        Page::Cpu => {
            head(a, i, q, p.title(), &m.cpu, &percent(s.cpu));
            plot(a, i, big, &[(&hist.cpu, c)], 100.0, "100 %");
            let mut v = vec![
                (t!("Частота", "Speed", fr: "Vitesse", ja: "速度", pt: "Velocidade", zh: "速度", cs: "Rychlost", es: "Velocidad", tr: "Hız", tw: "速度", ko: "속도", ar: "السرعة", de: "Geschwindigkeit", uk: "Швидкість", pl: "Szybkość"), format!("{} GHz", decimal(m.base_mhz as f32 * s.mhz / 100_000.0, 2))),
                (t!("Ядра", "Cores", fr: "Cœurs", ja: "コア", pt: "Núcleos", zh: "内核", cs: "Jádra", es: "Núcleos", de: "Kerne", tr: "Çekirdekler", tw: "核心", ko: "코어", uk: "Ядра", ar: "الأنوية", pl: "Rdzenie"), tf!("{} / {} потоков", "{} / {} threads", fr: "{} / {} threads", ja: "{} / {} スレッド", pt: "{} / {} threads", zh: "{} / {} 线程", cs: "{} / {} vláken", es: "{} / {} hilos", de: "{} / {} Threads", tr: "{} / {} iş parçacığı", tw: "{} / {} 執行緒", ko: "{} / {} 스레드", uk: "{} / {} потоків", ar: "{} / {} مؤشر ترابط", pl: "{} / {} wątków", m.physical, m.logical)),
                (t!("Процессы", "Processes", fr: "Processus", ja: "プロセス", pt: "Processos", zh: "进程", es: "Procesos", de: "Prozesse", tr: "İşlemler", tw: "處理程序", uk: "Процеси", ar: "العمليات", pl: "Procesy", cs: "Procesy", ko: "프로세스"), s.procs.len().to_string()),
                (t!("Потоки", "Threads", fr: "Threads", ja: "スレッド", pt: "Threads", zh: "线程", es: "Subprocesos", de: "Threads", tr: "İş parçacıkları", tw: "執行緒", uk: "Потоки", pl: "Wątki", cs: "Vlákna", ko: "스레드", ar: "مؤشرات الترابط"), s.threads.to_string()),
            ];
            v.push((t!("Дескрипторы", "Handles", fr: "Handles", ja: "ハンドル", pt: "Identificadores", zh: "句柄", es: "Identificadores", de: "Handles", tr: "Tanıtıcılar", tw: "控制代碼", uk: "Дескриптори", pl: "Dojścia", cs: "Popisovače", ko: "핸들", ar: "المقابض"), s.handles.to_string()));
            if let Some(t) = s.heat.cpu { v.push((t!("Температура", "Temperature", fr: "Température", ja: "温度", pt: "Temperatura", zh: "温度", cs: "Teplota", es: "Temperatura", de: "Temperatur", tr: "Sıcaklık", tw: "溫度", ko: "온도", uk: "Температура", ar: "درجة الحرارة", pl: "Temperatura"), degrees(t))) }
            let y = facts(a, i, below, fit(q.w, v.len()), &v);
            a.hist = hist;
            return cores(a, i, s, rest(y));
        }
        Page::Mem => {
            let share = |v: u64, of: u64| v as f32 / of.max(1) as f32;
            head(a, i, q, p.title(), &if m.ram.is_empty() { tf!("{} установлено", "{} installed", fr: "{} installés", ja: "搭載 {}", pt: "{} instalados", zh: "已安装 {}", cs: "Nainstalováno: {}", es: "{} instalados", de: "{} installiert", tr: "{} takılı", tw: "已安裝 {}", ko: "{} 설치됨", uk: "Встановлено: {}", ar: "المثبت: {}", pl: "Zainstalowano: {}", bytes(s.mem_total)) } else { m.ram.clone() }, &percent(share(s.mem_used, s.mem_total) * 100.0));
            plot(a, i, big, &[(&hist.mem, c)], 100.0, &bytes(s.mem_total));
            let mut v = vec![
                (t!("Занято", "In use", fr: "Utilisée", ja: "使用中", pt: "Em uso", zh: "使用中", es: "En uso", de: "In Verwendung", tr: "Kullanımda", tw: "使用中", uk: "Використовується", ar: "قيد الاستخدام", pl: "W użyciu", cs: "Používá se", ko: "사용 중"), bytes(s.mem_used)),
                (t!("Доступно", "Available", fr: "Disponible", ja: "利用可能", pt: "Disponível", zh: "可用", es: "Disponible", de: "Verfügbar", tr: "Kullanılabilir", tw: "可用", uk: "Доступно", ar: "متوفر", pl: "Dostępne", cs: "K dispozici", ko: "사용 가능"), bytes(s.mem_total - s.mem_used)),
                (t!("Кэш", "Cached", fr: "En cache", ja: "キャッシュ済み", pt: "Em cache", zh: "已缓存", es: "En caché", de: "Zwischengespeichert", tr: "Önbelleğe alınmış", tw: "已快取", uk: "Кешовано", ar: "مخزّن مؤقتًا", pl: "Buforowane", cs: "V mezipaměti", ko: "캐시됨"), bytes(s.mem_cached)),
            ];
            if m.ram_mhz > 0 { v.push((t!("Частота", "Frequency", fr: "Fréquence", ja: "周波数", pt: "Frequência", zh: "频率", cs: "Frekvence", es: "Frecuencia", de: "Takt", tr: "Frekans", tw: "頻率", ko: "주파수", uk: "Частота", ar: "التردد", pl: "Częstotliwość"), format!("{} MHz", m.ram_mhz))) }
            if m.ram_best > m.ram_mhz && m.ram_mhz > 0 { v.push((t!("Модули могут", "Modules can do", fr: "Max des barrettes", ja: "モジュールの上限", pt: "Máximo dos módulos", zh: "内存条最高", cs: "Maximum modulů", es: "Máximo de los módulos", de: "Module schaffen", tr: "Modüllerin üst sınırı", tw: "模組最高", ko: "모듈 최대", uk: "Максимум модулів", ar: "أقصى ما تدعمه الوحدات", pl: "Maksimum modułów"), format!("{} MHz", m.ram_best))) }
            if let Some(t) = s.heat.ram { v.push((t!("Температура", "Temperature", fr: "Température", ja: "温度", pt: "Temperatura", zh: "温度", cs: "Teplota", es: "Temperatura", de: "Temperatur", tr: "Sıcaklık", tw: "溫度", ko: "온도", uk: "Температура", ar: "درجة الحرارة", pl: "Temperatura"), degrees(t))) }
            let y = facts(a, i, below, fit(q.w, v.len()), &v);
            let two = r(q.x, y, q.w, 118.0);
            bars(a, i, two, t!("Распределение", "Breakdown", fr: "Répartition", ja: "内訳", pt: "Divisão", zh: "明细", cs: "Rozdělení", es: "Desglose", de: "Aufteilung", tr: "Dağılım", tw: "明細", ko: "내역", uk: "Розподіл", ar: "التوزيع", pl: "Podział"), &[
                (t!("Физическая память", "Physical memory", fr: "Mémoire physique", ja: "物理メモリ", pt: "Memória física", zh: "物理内存", cs: "Fyzická paměť", es: "Memoria física", de: "Physischer Speicher", tr: "Fiziksel bellek", tw: "實體記憶體", ko: "실제 메모리", uk: "Фізична пам’ять", ar: "الذاكرة الفعلية", pl: "Pamięć fizyczna").into(), tf!("{} из {}", "{} of {}", fr: "{} sur {}", ja: "{} / {}", pt: "{} de {}", zh: "{} / {}", es: "{} de {}", de: "{} von {}", tr: "{} / {}", tw: "{} / {}", uk: "{} із {}", ar: "{} من {}", pl: "{} z {}", cs: "{} z {}", ko: "{} / {}", bytes(s.mem_used), bytes(s.mem_total)), share(s.mem_used, s.mem_total)),
                (t!("С файлом подкачки", "With the page file", fr: "Avec le fichier d’échange", ja: "ページ ファイル込み", pt: "Com o arquivo de paginação", zh: "含页面文件", cs: "Včetně stránkovacího souboru", es: "Con el archivo de paginación", de: "Mit Auslagerungsdatei", tr: "Disk belleği dosyasıyla", tw: "含分頁檔", ko: "페이지 파일 포함", uk: "Разом із файлом підкачки", ar: "مع ملف ترحيل الصفحات", pl: "Z plikiem stronicowania").into(), tf!("{} из {}", "{} of {}", fr: "{} sur {}", ja: "{} / {}", pt: "{} de {}", zh: "{} / {}", es: "{} de {}", de: "{} von {}", tr: "{} / {}", tw: "{} / {}", uk: "{} із {}", ar: "{} من {}", pl: "{} z {}", cs: "{} z {}", ko: "{} / {}", bytes(s.commit.0), bytes(s.commit.1)), share(s.commit.0, s.commit.1)),
            ], c);
            if q.h - two.bottom() > 90.0 { most(a, i, rest(two.bottom() + 12.0), t!("Больше всего занимают", "Using the most", fr: "Les plus gourmands", ja: "使用量が多い順", pt: "Os que mais usam", zh: "占用最多", cs: "Nejnáročnější", es: "Los que más usan", de: "Größte Nutzung", tr: "En çok kullananlar", tw: "用量最多", ko: "가장 많이 쓰는 앱", uk: "Найвибагливіші", ar: "الأكثر استخدامًا", pl: "Największe użycie"), Col::Mem, |g| bytes(g.mem), c); }
        }
        Page::Gpu => {
            let names: Vec<&str> = s.gpus.iter().map(|g| g.name.as_str()).collect();
            head(a, i, q, p.title(), &names.join("  ·  "), &percent(s.gpu));
            plot(a, i, big, &[(&hist.gpu, c)], 100.0, "100 %");
            let half = (q.w - 12.0) / 2.0;
            let cards: Vec<_> = s.gpus.iter().flat_map(|g| {
                let mem = if g.dedicated_max > 256 << 20 { (tf!("{} из {}", "{} of {}", fr: "{} sur {}", ja: "{} / {}", pt: "{} de {}", zh: "{} / {}", es: "{} de {}", de: "{} von {}", tr: "{} / {}", tw: "{} / {}", uk: "{} із {}", ar: "{} من {}", pl: "{} z {}", cs: "{} z {}", ko: "{} / {}", bytes(g.dedicated), bytes(g.dedicated_max)), g.dedicated as f32 / g.dedicated_max as f32) } else { (bytes(g.dedicated + g.shared), (g.dedicated + g.shared) as f32 / (s.mem_total.max(2) / 2) as f32) };
                [(g.name.clone(), g.heat.map_or(percent(g.load), |t| format!("{}  ·  {}", degrees(t), percent(g.load))), g.load / 100.0), (t!("Память карты", "Its memory", fr: "Sa mémoire", ja: "専用メモリ", pt: "Memória da placa", zh: "显存", cs: "Její paměť", es: "Su memoria", de: "Ihr Speicher", tr: "Belleği", tw: "顯示記憶體", ko: "전용 메모리", uk: "Її пам’ять", ar: "ذاكرتها", pl: "Jej pamięć").to_string(), mem.0, mem.1)]
            }).collect();
            bars(a, i, r(q.x, y, half, below.h), t!("Карты", "Cards", fr: "Cartes", ja: "カード", pt: "Placas", zh: "显卡", cs: "Karty", es: "Tarjetas", de: "Karten", tr: "Kartlar", tw: "顯示卡", ko: "카드", uk: "Карти", ar: "البطاقات", pl: "Karty"), &cards, c);
            let mut work: Vec<_> = s.engines.iter().filter(|e| e.1 >= 0.5 || matches!(e.0.as_str(), "3D" | "Copy" | "VideoDecode" | "VideoEncode")).map(|e| (engine(&e.0), percent(e.1), e.1 / 100.0)).collect();
            work.sort_by(|a, b| b.2.total_cmp(&a.2).then_with(|| a.0.cmp(&b.0)));
            bars(a, i, r(q.x + half + 12.0, y, half, below.h), t!("Чем занята", "What it does", fr: "Ce qu’elle fait", ja: "動作", pt: "O que faz", zh: "作用", es: "Qué hace", de: "Was es tut", tr: "Ne yapıyor?", tw: "用途", uk: "Що робить", ar: "ماذا يفعل", pl: "Co robi", cs: "Co dělá", ko: "하는 일"), &work, c);
        }
        Page::Disk => {
            head(a, i, q, p.title(), t!("Чтение и запись всех дисков", "Reading and writing on all disks", fr: "Lecture et écriture de tous les disques", ja: "全ディスクの読み書き", pt: "Leitura e gravação em todos os discos", zh: "所有磁盘的读写", cs: "Čtení a zápis na všech discích", es: "Lectura y escritura en todos los discos", de: "Lesen und Schreiben auf allen Datenträgern", tr: "Tüm disklerde okuma ve yazma", tw: "所有磁碟的讀寫", ko: "모든 디스크의 읽기 및 쓰기", uk: "Читання й запис на всіх дисках", ar: "القراءة والكتابة على كل الأقراص", pl: "Odczyt i zapis na wszystkich dyskach"), &percent(s.disk));
            let max = top(&[&hist.disk_read, &hist.disk_write]);
            plot(a, i, big, &[(&hist.disk_read, c), (&hist.disk_write, C::hex(0xFF375F))], max, &rate(f64::from(max)));
            let mut v = vec![
                (t!("Активность", "Active time", fr: "Activité", ja: "アクティブな時間", pt: "Tempo ativo", zh: "活动时间", es: "Tiempo activo", de: "Aktive Zeit", tr: "Etkin süre", tw: "作用時間", uk: "Час активності", pl: "Czas aktywności", cs: "Doba aktivity", ko: "활성 시간", ar: "وقت النشاط"), percent(s.disk)),
                (t!("Чтение (оранжевый)", "Reading (orange)", fr: "Lecture (orange)", ja: "読み取り (オレンジ)", pt: "Leitura (laranja)", zh: "读取（橙色）", cs: "Čtení (oranžová)", es: "Lectura (naranja)", de: "Lesen (orange)", tr: "Okuma (turuncu)", tw: "讀取（橘色）", ko: "읽기(주황)", uk: "Читання (помаранчевий)", ar: "القراءة (برتقالي)", pl: "Odczyt (pomarańczowy)"), rate(s.disk_read)),
                (t!("Запись (розовый)", "Writing (pink)", fr: "Écriture (rose)", ja: "書き込み (ピンク)", pt: "Gravação (rosa)", zh: "写入（粉色）", cs: "Zápis (růžová)", es: "Escritura (rosa)", de: "Schreiben (rosa)", tr: "Yazma (pembe)", tw: "寫入（粉紅）", ko: "쓰기(분홍)", uk: "Запис (рожевий)", ar: "الكتابة (وردي)", pl: "Zapis (różowy)"), rate(s.disk_write)),
            ];
            for d in s.heat.disks.iter().filter(|d| d.heat.is_some()).take(2) { v.push((&d.name, degrees(d.heat.unwrap_or(0.0)))) }
            let y = facts(a, i, below, fit(q.w, v.len()), &v);
            let v: Vec<_> = s.volumes.iter().map(|v| (format!("{}:", v.letter), tf!("{} свободно из {}", "{} free of {}", fr: "{} libres sur {}", ja: "{} 空き / {}", pt: "{} livres de {}", zh: "{} 可用，共 {}", es: "{} libres de {}", de: "{} frei von {}", tr: "{} boş / {}", tw: "可用 {}，共 {}", uk: "{} вільно з {}", ar: "{} حرة من {}", pl: "{} wolne z {}", cs: "{} volných z {}", ko: "{} 사용 가능 / 전체 {}", bytes(v.free), bytes(v.total)), 1.0 - v.free as f32 / v.total.max(1) as f32)).collect();
            let half = (q.w - 12.0) / 2.0;
            bars(a, i, r(q.x, y, half, q.h - y), t!("Место", "Space", fr: "Espace", ja: "容量", pt: "Espaço", zh: "空间", cs: "Místo", es: "Espacio", de: "Speicherplatz", tr: "Alan", tw: "空間", ko: "공간", uk: "Місце", ar: "المساحة", pl: "Miejsce"), &v, c);
            most(a, i, r(q.x + half + 12.0, y, half, q.h - y), t!("Больше всего читают и пишут", "Reading and writing most", fr: "Ceux qui lisent et écrivent le plus", ja: "読み書きが多い順", pt: "Os que mais leem e gravam", zh: "读写最多", cs: "Nejvíce čtou a zapisují", es: "Los que más leen y escriben", de: "Lesen und schreiben am meisten", tr: "En çok okuyup yazanlar", tw: "讀寫最多", ko: "읽기/쓰기가 가장 많은 앱", uk: "Найбільше читають і записують", ar: "الأكثر قراءة وكتابة", pl: "Najwięcej odczytują i zapisują"), Col::Io, |g| rate(g.io), c);
        }
        Page::Net => {
            head(a, i, q, p.title(), &format!("{}  ·  {}", s.net_name, s.ip), &rate(s.net_down));
            let max = top(&[&hist.down, &hist.up]);
            plot(a, i, big, &[(&hist.down, c), (&hist.up, C::hex(0xFF375F))], max, &rate(f64::from(max)));
            let y = facts(a, i, below, 4, &[
                (t!("Приём (голубой)", "Down (blue)", fr: "Réception (bleu)", ja: "受信 (青)", pt: "Recebimento (azul)", zh: "下载（蓝色）", cs: "Příjem (modrá)", es: "Bajada (azul)", de: "Empfangen (blau)", tr: "Alma (mavi)", tw: "下載（藍色）", ko: "받기(파랑)", uk: "Отримання (синій)", ar: "الاستقبال (أزرق)", pl: "Odbieranie (niebieski)"), rate(s.net_down)),
                (t!("Отправка (розовый)", "Up (pink)", fr: "Envoi (rose)", ja: "送信 (ピンク)", pt: "Envio (rosa)", zh: "上传（粉色）", cs: "Odesílání (růžová)", es: "Subida (rosa)", de: "Senden (rosa)", tr: "Gönderme (pembe)", tw: "上傳（粉紅）", ko: "보내기(분홍)", uk: "Надсилання (рожевий)", ar: "الإرسال (وردي)", pl: "Wysyłanie (różowy)"), rate(s.net_up)),
                (t!("Принято с запуска", "Received since start", fr: "Reçu depuis l’allumage", ja: "起動後の受信量", pt: "Recebido desde o início", zh: "开机后已接收", cs: "Přijato od spuštění", es: "Recibido desde el inicio", de: "Seit dem Start empfangen", tr: "Açılıştan beri alınan", tw: "開機後已接收", ko: "시작 후 받은 양", uk: "Отримано від запуску", ar: "المستلم منذ بدء التشغيل", pl: "Odebrano od uruchomienia"), bytes(s.net_total.0)),
                (t!("Отправлено с запуска", "Sent since start", fr: "Envoyé depuis l’allumage", ja: "起動後の送信量", pt: "Enviado desde o início", zh: "开机后已发送", cs: "Odesláno od spuštění", es: "Enviado desde el inicio", de: "Seit dem Start gesendet", tr: "Açılıştan beri gönderilen", tw: "開機後已傳送", ko: "시작 후 보낸 양", uk: "Надіслано від запуску", ar: "المرسل منذ بدء التشغيل", pl: "Wysłano od uruchomienia"), bytes(s.net_total.1)),
            ]);
            programs(a, s, i, rest(y), c);
        }
        _ => if let Some(b) = &s.battery {
            head(a, i, q, p.title(), &battery_state(b), &format!("{} %", b.percent));
            let big = r(q.x, HEAD, q.w, 74.0);
            card(a, i, big);
            bar(a, i, r(big.x + 20.0, big.y + 28.0, big.w - 40.0, 18.0), f32::from(b.percent) / 100.0, if b.percent <= 20 && !b.plugged { i.bad } else { c });
            let mut v = vec![(t!("Состояние", "State", fr: "État", ja: "状態", pt: "Estado", zh: "状态", cs: "Stav", es: "Estado", de: "Status", tr: "Durum", tw: "狀態", ko: "상태", uk: "Стан", ar: "الحالة", pl: "Stan"), battery_state(b))];
            if b.watts.abs() > 0.05 {
                v.push((if b.watts > 0.0 { t!("Расход", "Drawing", fr: "Consommation", ja: "消費電力", pt: "Consumo", zh: "功耗", cs: "Odběr", es: "Consumo", de: "Verbrauch", tr: "Tüketim", tw: "耗電功率", ko: "소비 전력", uk: "Споживання", ar: "الاستهلاك", pl: "Pobór mocy") } else { t!("Зарядка", "Charging at", fr: "Puissance de charge", ja: "充電電力", pt: "Carregando a", zh: "充电功率", cs: "Výkon nabíjení", es: "Potencia de carga", de: "Ladeleistung", tr: "Şarj gücü", tw: "充電功率", ko: "충전 전력", uk: "Потужність заряджання", ar: "قدرة الشحن", pl: "Moc ładowania") }, format!("{} W", decimal(b.watts.abs(), 1))));
            }
            if let Some((full, now)) = b.health {
                v.push((t!("Сейчас в батарее", "In it now", fr: "Énergie restante", ja: "現在の残量", pt: "Energia agora", zh: "当前电量", cs: "Nyní obsahuje", es: "Energía ahora", de: "Aktuell enthalten", tr: "Şu anki enerji", tw: "目前電量", ko: "현재 잔량", uk: "Зараз у ній", ar: "الطاقة الآن", pl: "Obecnie w niej"), format!("{} Wh", decimal(now, 1))));
                v.push((t!("Когда полная", "When full", fr: "Une fois pleine", ja: "満充電時", pt: "Quando cheia", zh: "充满时", cs: "Při plném nabití", es: "Al completo", de: "Voll geladen", tr: "Doluyken", tw: "充滿時", ko: "완충 시", uk: "Повний заряд", ar: "عند الامتلاء", pl: "Po naładowaniu"), format!("{} Wh", decimal(full, 1))));
            }
            let y = facts(a, i, r(q.x, big.bottom() + 12.0, q.w, below.h), v.len(), &v);
            most(a, i, r(q.x, y, q.w, (q.h - y).min(330.0)), t!("Больше всего расходуют энергию", "Using the most energy", fr: "Ce qui fatigue le plus la batterie", ja: "電力消費が多い順", pt: "Os que mais gastam energia", zh: "耗电最多", cs: "Největší spotřeba energie", es: "Los que más energía gastan", de: "Größter Energieverbrauch", tr: "En çok enerji harcayanlar", tw: "耗電最多", ko: "전력을 가장 많이 쓰는 앱", uk: "Найбільше споживають енергії", ar: "الأكثر استهلاكًا للطاقة", pl: "Zużywają najwięcej energii"), Col::Cpu, |g| share(g.cpu), c);
        },
    }
    a.hist = hist;
}

/// Who uses the network: how much needs an administrator, how many connections does not.
fn programs(a: &mut App, s: &Sample, i: &Ink, q: R, c: C) {
    if s.traffic {
        return most(a, i, q, t!("Больше всего пользуются сетью", "Using the network most", fr: "Ceux qui utilisent le plus internet", ja: "ネットワーク使用量が多い順", pt: "Os que mais usam a rede", zh: "网络占用最多", cs: "Nejvíce využívají síť", es: "Los que más usan la red", de: "Größte Netzwerknutzung", tr: "Ağı en çok kullananlar", tw: "網路用量最多", ko: "네트워크를 가장 많이 쓰는 앱", uk: "Найбільше використовують мережу", ar: "الأكثر استخدامًا للشبكة", pl: "Najbardziej obciążają sieć"), Col::Net, |g| if g.net < 1024.0 { "–".into() } else { rate(g.net) }, c);
    }
    most(a, i, q, t!("Подключены к сети", "Connected now", fr: "Applications connectées", ja: "現在接続中", pt: "Conectados agora", zh: "当前已连接", cs: "Nyní připojené", es: "Conectadas ahora", de: "Jetzt verbunden", tr: "Şu anda bağlı", tw: "目前已連線", ko: "현재 연결됨", uk: "Зараз підключені", ar: "متصلة الآن", pl: "Teraz połączone"), Col::Net, |g| if g.links == 1 { t!("1 соединение", "1 connection", fr: "1 connexion", ja: "接続 1 件", pt: "1 conexão", zh: "1 个连接", cs: "1 připojení", es: "1 conexión", de: "1 Verbindung", tr: "1 bağlantı", tw: "1 個連線", ko: "연결 1개", uk: "1 з’єднання", ar: "اتصال واحد", pl: "1 połączenie").into() } else { tf!("Соединений: {}", "{} connections", fr: "{} connexions", ja: "接続 {} 件", pt: "{} conexões", zh: "{} 个连接", cs: "Připojení: {}", es: "{} conexiones", de: "{} Verbindungen", tr: "{} bağlantı", tw: "{} 個連線", ko: "연결 {}개", uk: "З’єднань: {}", ar: "الاتصالات: {}", pl: "Połączenia: {}", g.links) }, c);
    if a.busy.is_none() {
        let t = t!("Показать скорость каждой", "Show each one's speed", fr: "Voir le débit de chacune", ja: "それぞれの速度を表示", pt: "Mostrar a velocidade de cada um", zh: "显示各自的速度", cs: "Zobrazit rychlost každé", es: "Mostrar la velocidad de cada una", de: "Geschwindigkeit einzeln anzeigen", tr: "Her birinin hızını göster", tw: "顯示各自的速度", ko: "각각의 속도 표시", uk: "Показати швидкість кожної", ar: "عرض سرعة كل منها", pl: "Pokaż szybkość każdej");
        let w = a.gfx.width(t, 12.5, SEMI) + 56.0;
        let b = r(q.right() - w - 10.0, q.y + 7.0, w, 26.0);
        button(a, i, b, &format!("      {t}"), None, Act::Elevate);
        a.gfx.glyph("\u{EA18}", r(b.x + 12.0, b.y, 18.0, 26.0), 12.0, i.text);
    }
}

/// What the counters call an engine, in plain words.
fn engine(k: &str) -> String {
    match k.to_ascii_lowercase().as_str() {
        "3d" => t!("Изображение (3D)", "Drawing (3D)", fr: "Affichage (3D)", ja: "描画 (3D)", pt: "Desenho (3D)", zh: "绘制（3D）", cs: "Vykreslování (3D)", es: "Dibujo (3D)", de: "Darstellung (3D)", tr: "Çizim (3B)", tw: "繪製（3D）", ko: "그리기(3D)", uk: "Малювання (3D)", ar: "الرسم (ثلاثي الأبعاد)", pl: "Rysowanie (3D)").into(),
        "copy" => t!("Копирование", "Copying", fr: "Copie", ja: "コピー中", pt: "Copiando", zh: "正在复制", es: "Copiando", de: "Kopieren", tr: "Kopyalanıyor", tw: "正在複製", uk: "Копіювання", ar: "جارٍ النسخ", pl: "Kopiowanie", cs: "Kopírování", ko: "복사").into(),
        "videodecode" => t!("Чтение видео", "Playing video", fr: "Lecture vidéo", ja: "ビデオ再生", pt: "Reprodução de vídeo", zh: "视频播放", cs: "Přehrávání videa", es: "Reproducción de vídeo", de: "Videowiedergabe", tr: "Video oynatma", tw: "影片播放", ko: "비디오 재생", uk: "Відтворення відео", ar: "تشغيل الفيديو", pl: "Odtwarzanie wideo").into(),
        "videoencode" => t!("Запись видео", "Recording video", fr: "Encodage vidéo", ja: "ビデオ録画", pt: "Gravação de vídeo", zh: "视频录制", cs: "Záznam videa", es: "Grabación de vídeo", de: "Videoaufnahme", tr: "Video kaydı", tw: "影片錄製", ko: "비디오 녹화", uk: "Запис відео", ar: "تسجيل الفيديو", pl: "Nagrywanie wideo").into(),
        "videoprocessing" => t!("Обработка видео", "Processing video", fr: "Traitement vidéo", ja: "ビデオ処理", pt: "Processamento de vídeo", zh: "视频处理", cs: "Zpracování videa", es: "Procesamiento de vídeo", de: "Videoverarbeitung", tr: "Video işleme", tw: "影片處理", ko: "비디오 처리", uk: "Обробка відео", ar: "معالجة الفيديو", pl: "Przetwarzanie wideo").into(),
        k if k.starts_with("compute") => t!("Вычисления", "Computing", fr: "Calculs", ja: "計算", pt: "Cálculo", zh: "计算", cs: "Výpočty", es: "Cálculo", de: "Berechnungen", tr: "Hesaplama", tw: "運算", ko: "연산", uk: "Обчислення", ar: "الحوسبة", pl: "Obliczenia").into(),
        _ => k.to_string(),
    }
}
