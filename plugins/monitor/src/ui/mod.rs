//! The window's picture: the sidebar and the page. Each paint notes what can be clicked where (`hits`).
mod apps;
mod hardware;
pub(crate) mod heat;
mod overview;
mod services;
mod startup;
mod widgets;

use crate::{App, admin::Change, data::Sample, format::*, gfx::*, model::Col};
use std::sync::Arc;
use widgets::*;

/// How far the page can scroll in a window `h` high.
pub(crate) fn max_scroll(a: &App, h: f32) -> f32 {
    match a.page {
        Page::Apps => apps::max_scroll(a, h),
        Page::Startup => startup::max_scroll(a, h),
        Page::Services => services::max_scroll(a, h),
        Page::Heat => heat::max_scroll(a, h),
        _ => 0.0,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Page { Overview, Apps, Startup, Services, Cpu, Mem, Gpu, Disk, Net, Battery, Heat }

#[derive(Clone, PartialEq, Debug)]
pub(crate) enum Act {
    Go(Page),
    Sort(Col),
    Only(bool), // only programs with a window
    Pick(String),
    Unfold(String),
    Clear,
    Folder,
    Quit,
    Force,
    Service(String), // pick it
    Added(bool), // only services that programs brought
    Change(Change),
    Elevate,
    Link(&'static str),
    None,
}

impl Page {
    /// The parts of the PC, each with a graph.
    pub const PARTS: [Page; 6] = [Page::Cpu, Page::Mem, Page::Gpu, Page::Disk, Page::Net, Page::Battery];
    pub const ALL: [Page; 11] = [Page::Overview, Page::Apps, Page::Startup, Page::Services, Page::Cpu, Page::Mem, Page::Gpu, Page::Disk, Page::Net, Page::Heat, Page::Battery];

    pub fn title(self) -> &'static str {
        match self {
            Page::Overview => t!("Обзор", "Overview", fr: "Vue d’ensemble", ja: "概要", pt: "Visão geral", zh: "概览", cs: "Přehled", es: "Resumen", de: "Übersicht", tr: "Genel bakış", tw: "概觀", ko: "개요", uk: "Огляд", ar: "نظرة عامة", pl: "Przegląd"),
            Page::Apps => t!("Приложения", "Applications", fr: "Applications", ja: "アプリ", pt: "Aplicativos", zh: "应用", cs: "Aplikace", es: "Aplicaciones", de: "Anwendungen", tr: "Uygulamalar", tw: "應用程式", ko: "앱", uk: "Програми", ar: "التطبيقات", pl: "Aplikacje"),
            Page::Startup => t!("Автозагрузка", "Startup", fr: "Démarrage", ja: "スタートアップ", pt: "Inicialização", zh: "启动项", es: "Inicio", de: "Autostart", tr: "Başlangıç", tw: "開機啟動", uk: "Автозавантаження", ar: "بدء التشغيل", pl: "Autostart", cs: "Po spuštění", ko: "시작 프로그램"),
            Page::Services => t!("Службы", "Services", fr: "Services", ja: "サービス", pt: "Serviços", zh: "服务", es: "Servicios", de: "Dienste", tr: "Hizmetler", tw: "服務", uk: "Служби", ar: "الخدمات", pl: "Usługi", cs: "Služby", ko: "서비스"),
            Page::Cpu => t!("Процессор", "Processor", fr: "Processeur", ja: "プロセッサ", pt: "Processador", zh: "处理器", es: "Procesador", de: "Prozessor", tr: "İşlemci", tw: "處理器", uk: "Процесор", ar: "المعالج", pl: "Procesor", cs: "Procesor", ko: "프로세서"),
            Page::Mem => t!("Память", "Memory", fr: "Mémoire", ja: "メモリ", pt: "Memória", zh: "内存", es: "Memoria", de: "Arbeitsspeicher", tr: "Bellek", tw: "記憶體", uk: "Пам'ять", ar: "الذاكرة", pl: "Pamięć", cs: "Paměť", ko: "메모리"),
            Page::Gpu => t!("Видеокарта", "Graphics", fr: "Carte graphique", ja: "グラフィックス", pt: "Placa de vídeo", zh: "显卡", cs: "Grafická karta", es: "Gráficos", de: "Grafik", tr: "Grafik", tw: "顯示卡", ko: "그래픽", uk: "Графіка", ar: "الرسومات", pl: "Grafika"),
            Page::Disk => t!("Диск", "Disk", fr: "Disque", ja: "ディスク", pt: "Disco", zh: "磁盘", cs: "Disk", es: "Disco", de: "Datenträger", tr: "Disk", tw: "磁碟", ko: "디스크", uk: "Диск", ar: "القرص", pl: "Dysk"),
            Page::Net => t!("Сеть", "Network", fr: "Réseau", ja: "ネットワーク", pt: "Rede", zh: "网络", cs: "Síť", es: "Red", de: "Netzwerk", tr: "Ağ", tw: "網路", ko: "네트워크", uk: "Мережа", ar: "الشبكة", pl: "Sieć"),
            Page::Heat => t!("Температура", "Temperatures", fr: "Températures", ja: "温度", pt: "Temperaturas", zh: "温度", cs: "Teploty", es: "Temperaturas", de: "Temperaturen", tr: "Sıcaklıklar", tw: "溫度", ko: "온도", uk: "Температури", ar: "درجات الحرارة", pl: "Temperatury"),
            Page::Battery => t!("Батарея", "Battery", fr: "Batterie", ja: "バッテリー", pt: "Bateria", zh: "电池", es: "Batería", de: "Akku", tr: "Pil", tw: "電池", ko: "배터리", uk: "Батарея", ar: "البطارية", pl: "Bateria", cs: "Baterie"),
        }
    }

    /// What names the page on the command line.
    pub fn word(self) -> &'static str {
        ["overview", "apps", "startup", "services", "cpu", "memory", "gpu", "disk", "network", "battery", "heat"][self as usize]
    }

    fn glyph(self) -> &'static str {
        match self {
            Page::Overview => "\u{E80A}",
            Page::Apps => "\u{E71D}",
            Page::Startup => "\u{E7E8}",
            Page::Services => "\u{E713}",
            Page::Cpu => "\u{E950}",
            Page::Mem => "\u{E964}",
            Page::Gpu => "\u{E7F4}",
            Page::Disk => "\u{EDA2}",
            Page::Net => "\u{E774}",
            Page::Heat => "\u{E9CA}",
            Page::Battery => "\u{E83F}",
        }
    }

    /// The colour of the page's tile and graphs.
    pub fn color(self) -> C {
        C::hex(match self {
            Page::Overview => 0x8E8E93,
            Page::Apps => 0x5E5CE6,
            Page::Startup => 0xFF375F,
            Page::Services => 0xAC8E68,
            Page::Cpu => 0x0A84FF,
            Page::Mem => 0xBF5AF2,
            Page::Gpu => 0x30D158,
            Page::Disk => 0xFF9F0A,
            Page::Net => 0x40C8E0,
            Page::Heat => 0xFF6B3D,
            Page::Battery => 0x32D74B,
        })
    }

    pub fn shown(self, s: &Sample) -> bool {
        match self {
            Page::Gpu => !s.gpus.is_empty(),
            Page::Battery => s.battery.is_some(),
            _ => true,
        }
    }

    /// The number beside the page in the sidebar.
    fn value(self, s: &Sample) -> String {
        match self {
            Page::Overview | Page::Apps | Page::Startup | Page::Services => String::new(),
            Page::Cpu => percent(s.cpu),
            Page::Mem => percent(s.mem_used as f32 * 100.0 / s.mem_total.max(1) as f32),
            Page::Gpu => percent(s.gpu),
            Page::Disk => percent(s.disk),
            Page::Net => rate(s.net_down + s.net_up),
            Page::Heat => s.heat.cpu.or_else(|| s.gpus.iter().filter_map(|g| g.heat).reduce(f32::max)).map_or(String::new(), degrees),
            Page::Battery => s.battery.as_ref().map_or(String::new(), |b| format!("{} %", b.percent)),
        }
    }
}

/// The colours of the window, light or dark as the style is.
#[derive(Clone, Copy)]
pub(crate) struct Ink {
    pub ground: C,
    pub side: C,
    pub card: C,
    pub text: C,
    pub dim: C,
    pub wash: C, // text colour, to be thinned: hover, lines
    pub accent: C,
    pub bad: C,
}

pub(crate) fn ink() -> Ink {
    use winrust_common::style;
    let (p, light) = (style::pal(), style::style().light());
    let (side, card) = if light { (0xFFFFFF, 0xFFFFFF) } else { (0x262628, 0x29292B) };
    Ink { ground: C::of(p.bg), side: C::hex(side), card: C::hex(card), text: C::of(p.text), dim: C::of(p.dim), wash: C::of(p.text), accent: C::of(p.accent), bad: C::hex(0xFF453A) }
}

const SIDE: f32 = 222.0; // the sidebar, from the window's left edge
const PAD: f32 = 24.0;
pub(crate) const HEAD: f32 = 84.0; // the page's title
/// The traffic lights: left edge and middle, logical px.
pub(crate) const LIGHTS: (i32, i32) = (22, 26);

fn sidebar(a: &mut App, s: &Sample, i: &Ink, h: f32) {
    // it reaches the window's edges: its outline is the window's own, rounded by Windows
    a.gfx.fill(r(0.0, 0.0, SIDE, h), 0.0, i.side);
    a.gfx.fill(r(SIDE - 1.0, 0.0, 1.0, h), 0.0, i.wash.a(0.10));
    let mut y = 52.0;
    for p in Page::ALL.into_iter().filter(|p| p.shown(s)) {
        if p == Page::Cpu {
            a.gfx.text(t!("Этот компьютер", "This PC", fr: "Ce PC", ja: "PC", pt: "Este Computador", zh: "此电脑", es: "Este equipo", de: "Dieser PC", tr: "Bu Bilgisayar", tw: "本機", ko: "내 PC", uk: "Цей ПК", ar: "هذا الكمبيوتر", pl: "Ten komputer", cs: "Tento počítač"), r(22.0, y + 8.0, 150.0, 18.0), 11.0, SEMI, At::Left, i.dim);
            y += 32.0;
        }
        let row = r(16.0, y, SIDE - 32.0, 34.0);
        let on = a.page == p;
        if on { a.gfx.fill(row, 9.0, i.accent) } else if a.over(row) { a.gfx.fill(row, 9.0, i.wash.a(0.07)) }
        let tile = r(row.x + 8.0, y + 6.0, 22.0, 22.0);
        a.gfx.fill(tile, 6.5, if on { C(1.0, 1.0, 1.0, 0.22) } else { p.color() });
        a.gfx.glyph(p.glyph(), tile, 12.0, C(1.0, 1.0, 1.0, 1.0));
        let (fg, dim) = if on { (C(1.0, 1.0, 1.0, 1.0), C(1.0, 1.0, 1.0, 0.85)) } else { (i.text, i.dim) };
        let v = p.value(s);
        let vw = a.gfx.width(&v, 11.5, NORMAL);
        a.gfx.text(p.title(), r(row.x + 39.0, y, row.w - 39.0 - vw - 12.0, 34.0), 13.0, NORMAL, At::Left, fg);
        a.gfx.text(&v, r(row.right() - vw - 11.0, y, vw + 2.0, 34.0), 11.5, NORMAL, At::Right, dim);
        a.hit(row, Act::Go(p));
        y += 37.0;
    }
}

/// The three buttons of the window.
fn lights(a: &mut App, i: &Ink) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{HTCLOSE, HTMINBUTTON};
    let l = a.lights;
    for (h, c) in winrust_common::style::light_rects(LIGHTS.0, LIGHTS.1, 96).iter().zip([0xFF5F57, 0xFEBC2E, 0x28C840]) {
        let (x, y, rad) = ((h.1.left + h.1.right) as f32 / 2.0, (h.1.top + h.1.bottom) as f32 / 2.0, (h.1.right - h.1.left) as f32 / 2.0);
        a.gfx.disc(x, y, rad, if l.active || l.hot { C::hex(c).a(if l.held == h.0 { 0.7 } else { 1.0 }) } else { i.wash.a(0.22) });
        if l.hot {
            let (k, m) = (C(0.0, 0.0, 0.0, 0.55), 3.0);
            if h.0 == HTCLOSE {
                a.gfx.line((x - m, y - m), (x + m, y + m), k, 1.4);
                a.gfx.line((x - m, y + m), (x + m, y - m), k, 1.4);
            } else {
                a.gfx.line((x - m - 0.5, y), (x + m + 0.5, y), k, 1.4);
                if h.0 != HTMINBUTTON { a.gfx.line((x, y - m - 0.5), (x, y + m + 0.5), k, 1.4); }
            }
        }
    }
}

pub(crate) fn paint(a: &mut App, w: f32, h: f32) {
    let i = ink();
    let s: Arc<Sample> = a.sample.clone();
    a.hits.clear();
    sidebar(a, &s, &i, h);
    lights(a, &i);
    let q = r(SIDE + PAD - 8.0, 0.0, w - SIDE - 2.0 * PAD + 8.0, h - 20.0);
    match a.page {
        Page::Overview => overview::paint(a, &s, &i, q),
        Page::Apps => apps::paint(a, &i, q),
        Page::Startup => startup::paint(a, &i, q),
        Page::Services => services::paint(a, &i, q),
        Page::Heat => heat::paint(a, &s, &i, q),
        p => hardware::paint(a, &s, &i, q, p),
    }
}
