//! The list of applications: the processes of one program are one line, which opens to show them. No Windows calls here.
use crate::data::Proc;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Col {
    Name,
    Cpu,
    Mem,
    Gpu,
    Io,
    Net,
}

/// One program and its processes, the hungriest first.
#[derive(Clone, Debug)]
pub(crate) struct Group {
    pub key: String,
    pub name: String,
    pub path: String,
    pub procs: Vec<Proc>,
    pub cpu: f32,
    pub gpu: f32,
    pub mem: u64,
    pub io: f64,
    pub net: f64,
    pub links: u32,
    pub window: bool,
}

/// `name` gives a program's own name (from its file), if it is known.
pub(crate) fn groups(procs: &[Proc], name: impl Fn(&str) -> Option<String>) -> Vec<Group> {
    let mut by: HashMap<String, Vec<Proc>> = HashMap::new();
    for p in procs {
        let key = if p.path.is_empty() { p.image.to_lowercase() } else { p.path.to_lowercase() };
        by.entry(key).or_default().push(p.clone());
    }
    by.into_iter().map(|(key, mut procs)| {
        procs.sort_by_key(|p| std::cmp::Reverse(p.mem));
        let first = &procs[0];
        let plain = || {
            let i = &first.image;
            if i.to_lowercase().ends_with(".exe") { i[..i.len() - 4].to_string() } else { i.clone() }
        };
        Group {
            name: name(&key).filter(|n| !n.is_empty()).unwrap_or_else(plain),
            path: first.path.clone(),
            cpu: procs.iter().map(|p| p.cpu).sum::<f32>().min(100.0),
            gpu: procs.iter().map(|p| p.gpu).fold(0.0, f32::max),
            mem: procs.iter().map(|p| p.mem).sum(),
            io: procs.iter().map(|p| p.io).sum(),
            net: procs.iter().map(|p| p.net).sum(),
            links: procs.iter().map(|p| p.links).sum(),
            window: procs.iter().any(|p| p.window),
            key,
            procs,
        }
    }).collect()
}

/// Names go up, numbers go down, unless `flip`. Equal ones by name, so that idle lines do not dance.
pub(crate) fn sort(v: &mut [Group], col: Col, flip: bool) {
    let name = |a: &Group, b: &Group| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then_with(|| a.key.cmp(&b.key));
    v.sort_by(|a, b| {
        let tenth = |x: f32| (x * 10.0).round() as i64; // what the table shows
        let o = match col {
            Col::Name => name(a, b),
            Col::Cpu => tenth(b.cpu).cmp(&tenth(a.cpu)),
            Col::Mem => b.mem.cmp(&a.mem),
            Col::Gpu => tenth(b.gpu).cmp(&tenth(a.gpu)),
            Col::Io => ((b.io / 1024.0) as u64).cmp(&((a.io / 1024.0) as u64)),
            Col::Net => ((b.net / 1024.0) as u64, b.links).cmp(&((a.net / 1024.0) as u64, a.links)),
        };
        (if flip { o.reverse() } else { o }).then_with(|| name(a, b))
    });
}

/// A plain name for the parts of Windows whose own says little. `key` is that of a group.
pub(crate) fn plain(key: &str) -> Option<&'static str> {
    if let Some(ours) = winrust_common::names::program(key) { return Some(ours); }
    let file = key.rsplit('\\').next().unwrap_or("");
    if file != key && !key.contains("\\windows\\") { return None; } // any program may be called so
    Some(match file {
        "system" => t!("Ядро Windows", "Windows kernel", fr: "Noyau de Windows", ja: "Windows カーネル", pt: "Kernel do Windows", zh: "Windows 内核", cs: "Jádro Windows", es: "Núcleo de Windows", de: "Windows-Kernel", tr: "Windows çekirdeği", tw: "Windows 核心", ko: "Windows 커널", uk: "Ядро Windows", ar: "نواة Windows", pl: "Jądro Windows"),
        "registry" => t!("Реестр Windows", "Windows registry", fr: "Registre de Windows", ja: "Windows レジストリ", pt: "Registro do Windows", zh: "Windows 注册表", cs: "Registr Windows", es: "Registro de Windows", de: "Windows-Registrierung", tr: "Windows kayıt defteri", tw: "Windows 登錄", ko: "Windows 레지스트리", uk: "Реєстр Windows", ar: "سجل Windows", pl: "Rejestr Windows"),
        "memory compression" => t!("Сжатая память", "Compressed memory", fr: "Mémoire compressée", ja: "圧縮メモリ", pt: "Memória compactada", zh: "压缩内存", cs: "Komprimovaná paměť", es: "Memoria comprimida", de: "Komprimierter Speicher", tr: "Sıkıştırılmış bellek", tw: "壓縮的記憶體", ko: "압축된 메모리", uk: "Стиснена пам’ять", ar: "الذاكرة المضغوطة", pl: "Pamięć skompresowana"),
        "secure system" => t!("Защита Windows", "Windows secure system", fr: "Système sécurisé", ja: "セキュア システム", pt: "Sistema seguro do Windows", zh: "Windows 安全系统", cs: "Zabezpečený systém Windows", es: "Sistema seguro de Windows", de: "Sicheres Windows-System", tr: "Windows güvenli sistemi", tw: "Windows 安全系統", ko: "Windows 보안 시스템", uk: "Захищена система Windows", ar: "نظام Windows الآمن", pl: "Bezpieczny system Windows"),
        "msmpeng.exe" => t!("Антивирус Defender", "Defender antivirus", fr: "Antivirus Defender", ja: "Defender ウイルス対策", pt: "Antivírus Defender", zh: "Defender 防病毒", cs: "Antivirus Defender", es: "Antivirus Defender", de: "Defender Antivirus", tr: "Defender virüsten koruma", tw: "Defender 防毒軟體", ko: "Defender 바이러스 백신", uk: "Антивірус Defender", ar: "برنامج Defender لمكافحة الفيروسات", pl: "Program antywirusowy Defender"),
        "nissrv.exe" => t!("Defender (сеть)", "Defender (network)", fr: "Defender (réseau)", ja: "Defender (ネットワーク)", pt: "Defender (rede)", zh: "Defender（网络）", cs: "Defender (síť)", es: "Defender (red)", de: "Defender (Netzwerk)", tr: "Defender (ağ)", tw: "Defender（網路）", ko: "Defender(네트워크)", uk: "Defender (мережа)", ar: "Defender (الشبكة)", pl: "Defender (sieć)"),
        "audiodg.exe" => t!("Звук Windows", "Windows sound", fr: "Son de Windows", ja: "Windows サウンド", pt: "Som do Windows", zh: "Windows 声音", cs: "Zvuk Windows", es: "Sonido de Windows", de: "Windows-Sound", tr: "Windows sesi", tw: "Windows 音效", ko: "Windows 소리", uk: "Звук Windows", ar: "صوت Windows", pl: "Dźwięk Windows"),
        "dwm.exe" => t!("Отрисовка окон", "Window drawing", fr: "Affichage des fenêtres", ja: "ウィンドウの描画", pt: "Desenho das janelas", zh: "窗口绘制", cs: "Vykreslování oken", es: "Dibujo de ventanas", de: "Fensterdarstellung", tr: "Pencere çizimi", tw: "視窗繪製", ko: "창 그리기", uk: "Малювання вікон", ar: "رسم النوافذ", pl: "Rysowanie okien"),
        "svchost.exe" => t!("Службы Windows", "Windows services", fr: "Services Windows", ja: "Windows サービス", pt: "Serviços do Windows", zh: "Windows 服务", cs: "Služby Windows", es: "Servicios de Windows", de: "Windows-Dienste", tr: "Windows hizmetleri", tw: "Windows 服務", ko: "Windows 서비스", uk: "Служби Windows", ar: "خدمات Windows", pl: "Usługi Windows"),
        "csrss.exe" => t!("Сеанс Windows", "Windows session", fr: "Session Windows", ja: "Windows セッション", pt: "Sessão do Windows", zh: "Windows 会话", cs: "Relace Windows", es: "Sesión de Windows", de: "Windows-Sitzung", tr: "Windows oturumu", tw: "Windows 工作階段", ko: "Windows 세션", uk: "Сеанс Windows", ar: "جلسة Windows", pl: "Sesja Windows"),
        "lsass.exe" => t!("Вход и пароли", "Sign-in and passwords", fr: "Connexion et mots de passe", ja: "サインインとパスワード", pt: "Login e senhas", zh: "登录和密码", cs: "Přihlášení a hesla", es: "Inicio de sesión y contraseñas", de: "Anmeldung und Kennwörter", tr: "Oturum açma ve parolalar", tw: "登入與密碼", ko: "로그인 및 암호", uk: "Вхід і паролі", ar: "تسجيل الدخول وكلمات المرور", pl: "Logowanie i hasła"),
        "searchindexer.exe" => t!("Поиск Windows", "Windows search", fr: "Recherche Windows", ja: "Windows Search", pt: "Pesquisa do Windows", zh: "Windows 搜索", cs: "Vyhledávání Windows", es: "Búsqueda de Windows", de: "Windows-Suche", tr: "Windows arama", tw: "Windows 搜尋", ko: "Windows 검색", uk: "Пошук Windows", ar: "بحث Windows", pl: "Wyszukiwanie Windows"),
        _ => return None,
    })
}

/// Puts `v` in the order the keys had before; new ones come last.
pub(crate) fn keep_order(v: &mut [Group], before: &[String]) {
    let at: HashMap<&str, usize> = before.iter().enumerate().map(|(i, k)| (k.as_str(), i)).collect();
    v.sort_by_key(|g| at.get(g.key.as_str()).copied().unwrap_or(usize::MAX));
}

/// Whether the search finds the program: in its name, its file or by the number of one of its processes.
pub(crate) fn found(g: &Group, query: &str) -> bool {
    let q = query.trim().to_lowercase();
    q.is_empty() || g.name.to_lowercase().contains(&q) || g.key.rsplit('\\').next().is_some_and(|f| f.contains(&q)) || g.procs.iter().any(|p| p.pid.to_string() == q)
}

/// Programs Windows cannot live without: ending one stops the whole PC.
pub(crate) fn vital(g: &Group) -> bool {
    const VITAL: [&str; 11] = ["system", "registry", "memory compression", "secure system", "smss.exe", "csrss.exe", "wininit.exe", "winlogon.exe", "services.exe", "lsass.exe", "svchost.exe"];
    let file = g.key.rsplit('\\').next().unwrap_or("");
    let windows = g.path.is_empty() || g.key.contains("\\windows\\system32\\");
    windows && VITAL.contains(&file)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(pid: u32, path: &str, cpu: f32, mem: u64) -> Proc {
        Proc { pid, path: path.into(), image: path.rsplit('\\').next().unwrap().into(), cpu, mem, ..Proc::default() }
    }

    fn some() -> Vec<Group> {
        groups(&[p(4, "System", 0.1, 1), p(10, r"C:\A\Chrome.exe", 3.0, 50), p(11, r"c:\a\chrome.EXE", 4.0, 70), p(12, r"C:\B\zed.exe", 1.0, 200)], |k| k.ends_with("chrome.exe").then(|| "Google Chrome".into()))
    }

    fn names(v: &[Group]) -> Vec<&str> {
        v.iter().map(|g| g.name.as_str()).collect()
    }

    #[test]
    fn the_processes_of_a_program_are_one_line_with_their_sum() {
        let v = some();
        let c = v.iter().find(|g| g.name == "Google Chrome").unwrap();
        assert_eq!((v.len(), c.procs.len(), c.cpu, c.mem, c.procs[0].pid), (3, 2, 7.0, 120, 11));
        assert!(v.iter().any(|g| g.name == "zed"), "without a name of its own: the file");
    }

    #[test]
    fn numbers_go_down_names_go_up_and_a_second_click_turns_them() {
        let mut v = some();
        sort(&mut v, Col::Mem, false);
        assert_eq!(names(&v), ["zed", "Google Chrome", "System"]);
        sort(&mut v, Col::Cpu, false);
        assert_eq!(names(&v), ["Google Chrome", "zed", "System"]);
        sort(&mut v, Col::Name, false);
        assert_eq!(names(&v), ["Google Chrome", "System", "zed"]);
        sort(&mut v, Col::Name, true);
        assert_eq!(names(&v), ["zed", "System", "Google Chrome"]);
    }

    #[test]
    fn the_order_holds_while_it_is_asked_to() {
        let mut v = some();
        sort(&mut v, Col::Mem, false);
        let before: Vec<String> = v.iter().map(|g| g.key.clone()).filter(|k| k != "system").collect();
        sort(&mut v, Col::Name, false);
        keep_order(&mut v, &before);
        assert_eq!(names(&v), ["zed", "Google Chrome", "System"]);
    }

    #[test]
    fn search_takes_name_file_and_number() {
        let v = some();
        let hits = |q: &str| v.iter().filter(|g| found(g, q)).count();
        assert_eq!([hits(""), hits("GOOGLE"), hits("chrome.exe"), hits("12"), hits("nope")], [3, 1, 1, 1, 0]);
    }

    #[test]
    fn a_part_of_windows_has_a_plain_name_and_a_program_keeps_its_own() {
        assert_eq!(plain("system"), Some("Ядро Windows"));
        assert_eq!(plain(r"c:\windows\system32\dwm.exe"), Some("Отрисовка окон"));
        assert_eq!((plain(r"c:\games\dwm.exe"), plain(r"c:\windows\notepad.exe")), (None, None));
    }

    #[test]
    fn only_windows_own_parts_are_vital() {
        let g = |path: &str| groups(&[p(1, path, 0.0, 0)], |_| None).remove(0);
        assert!(vital(&g(r"C:\Windows\System32\lsass.exe")));
        assert!(!vital(&g(r"C:\Users\x\lsass.exe")), "a program that only borrows the name");
        assert!(!vital(&g(r"C:\Windows\System32\notepad.exe")));
        let mut sys = p(4, "System", 0.0, 0);
        sys.path.clear();
        assert!(vital(&groups(&[sys], |_| None)[0]));
    }
}
