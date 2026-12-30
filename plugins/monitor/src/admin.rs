//! Changes to the startup entries and the services, off the window's thread. What belongs to the whole PC takes an
//! administrator: Windows then asks as always, and an elevated copy of this program makes that one change and ends.
use crate::data::{services::{self, Todo}, startup};
use windows_sys::Win32::{
    Foundation::{CloseHandle, GetLastError, HWND},
    System::Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject},
    UI::{Shell::*, WindowsAndMessaging::SW_SHOWNORMAL},
};

/// `--change startup on|off <key>` or `--change service <word> <name>`.
pub(crate) const FLAG: &str = "--change";
const DENIED: u32 = 5;
const DECLINED: u32 = 1223;

#[derive(Clone, PartialEq, Debug)]
pub(crate) enum Change {
    Startup(String, bool),
    Service(String, Todo),
}

impl Change {
    fn words(&self) -> [&str; 3] {
        match self {
            Change::Startup(k, on) => ["startup", if *on { "on" } else { "off" }, k],
            Change::Service(n, t) => ["service", t.word(), n],
        }
    }

    fn of(words: &[String]) -> Option<Change> {
        let [kind, what, who] = words else { return None };
        match (kind.as_str(), what.as_str()) {
            ("startup", "on" | "off") => Some(Change::Startup(who.clone(), what == "on")),
            ("service", w) => Some(Change::Service(who.clone(), Todo::of(w)?)),
            _ => None,
        }
    }

    /// Only what the pages list is touched. Err: a Win32 error.
    fn make(&self) -> Result<(), u32> {
        match self {
            Change::Startup(k, on) => startup::list().iter().find(|e| e.key() == *k).ok_or(2u32)?.set(*on),
            Change::Service(n, t) => services::act(n, *t),
        }
    }

    pub fn run(&self, owner: isize) -> Result<(), u32> {
        match self.make() {
            Err(DENIED) if !winrust_common::launch::elevated() => {
                let args = [FLAG].iter().chain(&self.words()).map(|a| winrust_common::launch::quoted_arg(a)).collect::<Vec<_>>().join(" ");
                match elevated(owner, &args, true)? { 0 => Ok(()), e => Err(e) }
            }
            r => r,
        }
    }
}

/// The elevated copy: 0 or a Win32 error as its exit code. Its words come from a process without rights.
pub(crate) fn run_cli(words: &[String]) -> u32 {
    match Change::of(words) {
        Some(c) => c.make().err().unwrap_or(0),
        None => 87, // ERROR_INVALID_PARAMETER
    }
}

/// Starts this program as administrator, after Windows asked. With `wait` gives back its exit code.
pub(crate) fn elevated(owner: isize, args: &str, wait: bool) -> Result<u32, u32> {
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let exe = std::env::current_exe().map_err(|_| 2u32)?;
    let (verb, exe, args) = (wide("runas"), wide(&exe.to_string_lossy()), wide(args));
    unsafe {
        let mut i: SHELLEXECUTEINFOW = std::mem::zeroed();
        i.cbSize = size_of::<SHELLEXECUTEINFOW>() as u32;
        i.hwnd = owner as HWND;
        i.fMask = SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC; // the calling thread has no message loop
        (i.lpVerb, i.lpFile, i.lpParameters, i.nShow) = (verb.as_ptr(), exe.as_ptr(), args.as_ptr(), SW_SHOWNORMAL);
        if ShellExecuteExW(&mut i) == 0 { return Err(GetLastError()); }
        if i.hProcess.is_null() { return Err(6); }
        let mut code = 0;
        if wait {
            WaitForSingleObject(i.hProcess, INFINITE);
            GetExitCodeProcess(i.hProcess, &mut code);
        }
        CloseHandle(i.hProcess);
        Ok(code)
    }
}

/// What to tell when a change failed. None: the person said no to Windows' question, and knows.
pub(crate) fn why(error: u32) -> Option<String> {
    Some(match error {
        DECLINED => return None,
        DENIED => t!("Windows защищает это даже от администратора.", "Windows protects this, even from an administrator.", fr: "Windows protège ce réglage, même contre un administrateur.", ja: "これは Windows が管理者からも保護しています。", pt: "O Windows protege isto, até mesmo de um administrador.", zh: "Windows 会保护此项，连管理员也不能更改。", cs: "Systém Windows to chrání, i před správcem.", es: "Windows protege esto, incluso de un administrador.", de: "Windows schützt das, selbst vor einem Administrator.", tr: "Windows bunu yöneticiye karşı bile korur.", tw: "Windows 會保護此項目，連系統管理員也無法變更。", ko: "Windows가 관리자로부터도 보호하는 항목입니다.", uk: "Windows захищає це навіть від адміністратора.", ar: "يحمي Windows هذا، حتى من المسؤول.", pl: "System Windows chroni to nawet przed administratorem.").into(),
        2 | 1060 => t!("Этого больше нет.", "This is no longer there.", fr: "Cet élément n’existe plus.", ja: "これはもう存在しません。", pt: "Isto não existe mais.", zh: "此项已不存在。", cs: "Tato položka už neexistuje.", es: "Esto ya no existe.", de: "Das gibt es nicht mehr.", tr: "Bu artık yok.", tw: "此項目已不存在。", ko: "이 항목은 더 이상 없습니다.", uk: "Цього вже немає.", ar: "لم يعد هذا موجودًا.", pl: "Tego już nie ma.").into(),
        1051 => t!("От этой службы зависят другие работающие службы: сначала остановите их.", "Other running services depend on this one: stop them first.", fr: "D’autres services en marche dépendent de celui-ci : arrêtez-les d’abord.", ja: "実行中のほかのサービスがこれに依存しています。先にそれらを停止してください。", pt: "Outros serviços em execução dependem deste: pare-os primeiro.", zh: "其他正在运行的服务依赖此服务：请先停止它们。", cs: "Závisí na ní jiné spuštěné služby: nejprve je zastavte.", es: "Otros servicios en marcha dependen de este: deténgalos primero.", de: "Andere laufende Dienste hängen davon ab: Beenden Sie diese zuerst.", tr: "Çalışan başka hizmetler buna bağlı: önce onları durdurun.", tw: "其他執行中的服務依賴此服務：請先停止它們。", ko: "실행 중인 다른 서비스가 이 서비스에 의존합니다. 먼저 그 서비스들을 중지하세요.", uk: "Від неї залежать інші запущені служби: спершу зупиніть їх.", ar: "تعتمد خدمات أخرى قيد التشغيل على هذه: أوقفها أولًا.", pl: "Zależą od niej inne działające usługi: najpierw je zatrzymaj.").into(),
        1052 => t!("Эту службу нельзя остановить.", "This service cannot be stopped.", fr: "Ce service n’accepte pas d’être arrêté.", ja: "このサービスは停止できません。", pt: "Este serviço não pode ser parado.", zh: "此服务无法停止。", cs: "Tuto službu nelze zastavit.", es: "Este servicio no se puede detener.", de: "Dieser Dienst lässt sich nicht beenden.", tr: "Bu hizmet durdurulamaz.", tw: "此服務無法停止。", ko: "이 서비스는 중지할 수 없습니다.", uk: "Цю службу не можна зупинити.", ar: "لا يمكن إيقاف هذه الخدمة.", pl: "Tej usługi nie można zatrzymać.").into(),
        1053 => t!("Служба не ответила вовремя.", "The service did not answer in time.", fr: "Le service n’a pas répondu à temps.", ja: "サービスが時間内に応答しませんでした。", pt: "O serviço não respondeu a tempo.", zh: "服务未及时响应。", cs: "Služba neodpověděla včas.", es: "El servicio no respondió a tiempo.", de: "Der Dienst hat nicht rechtzeitig geantwortet.", tr: "Hizmet zamanında yanıt vermedi.", tw: "服務未及時回應。", ko: "서비스가 제시간에 응답하지 않았습니다.", uk: "Служба не відповіла вчасно.", ar: "لم تستجب الخدمة في الوقت المناسب.", pl: "Usługa nie odpowiedziała na czas.").into(),
        1058 => t!("Служба отключена: сначала выберите «По требованию».", "The service is disabled: choose “On demand” first.", fr: "Ce service est désactivé : choisissez d’abord « À la demande ».", ja: "サービスは無効です。先に「必要なとき」を選んでください。", pt: "O serviço está desativado: escolha primeiro “Sob demanda”.", zh: "服务已禁用：请先选择“按需”。", cs: "Služba je zakázaná: nejprve zvolte „Na vyžádání“.", es: "El servicio está desactivado: elija primero «A petición».", de: "Der Dienst ist deaktiviert: Wählen Sie zuerst „Bei Bedarf“.", tr: "Hizmet devre dışı: önce “İstendiğinde”yi seçin.", tw: "服務已停用：請先選擇「視需要」。", ko: "서비스가 사용 안 함 상태입니다. 먼저 ‘필요할 때’를 선택하세요.", uk: "Службу вимкнено: спершу виберіть «На вимогу».", ar: "الخدمة معطلة: اختر «عند الطلب» أولًا.", pl: "Usługa jest wyłączona: najpierw wybierz „Na żądanie”.").into(),
        1067 => t!("Служба запустилась и сразу завершилась: сейчас ей нечего делать.", "The service started and ended at once: it has nothing to do now.", fr: "Le service a démarré puis s’est arrêté aussitôt : il n’a rien à faire pour l’instant.", ja: "サービスは開始してすぐに終了しました。今はすることがありません。", pt: "O serviço iniciou e terminou em seguida: não tem nada a fazer agora.", zh: "服务启动后立即结束：目前没有要做的事。", cs: "Služba se spustila a hned skončila: teď nemá co dělat.", es: "El servicio se inició y terminó enseguida: ahora no tiene nada que hacer.", de: "Der Dienst wurde gestartet und sofort beendet: Er hat gerade nichts zu tun.", tr: "Hizmet başladı ve hemen bitti: şu anda yapacak işi yok.", tw: "服務啟動後立即結束：目前沒有要做的事。", ko: "서비스가 시작되자마자 끝났습니다. 지금은 할 일이 없습니다.", uk: "Служба запустилася й одразу завершилася: зараз їй нема чого робити.", ar: "بدأت الخدمة ثم انتهت فورًا: ليس لديها ما تفعله الآن.", pl: "Usługa uruchomiła się i od razu zakończyła: nie ma teraz nic do zrobienia.").into(),
        1260 => t!("Это решает администратор компьютера.", "This is decided by the PC's administrator.", fr: "C’est l’administrateur du PC qui décide de ce réglage.", ja: "この設定は PC の管理者が決めています。", pt: "Quem decide isso é o administrador do PC.", zh: "此设置由电脑管理员决定。", cs: "O tom rozhoduje správce počítače.", es: "Esto lo decide el administrador del PC.", de: "Darüber entscheidet der Administrator des PCs.", tr: "Buna bilgisayarın yöneticisi karar verir.", tw: "此設定由電腦管理員決定。", ko: "이 설정은 PC 관리자가 결정합니다.", uk: "Це вирішує адміністратор ПК.", ar: "مسؤول الكمبيوتر هو من يقرر هذا.", pl: "Decyduje o tym administrator komputera.").into(),
        e => tf!("Windows не выполнила это: ошибка {}.", "Windows did not do it: error {}.", fr: "Windows ne l’a pas fait : erreur {}.", ja: "Windows が実行できませんでした: エラー {}。", pt: "O Windows não fez isso: erro {}.", zh: "Windows 未能完成：错误 {}。", cs: "Systém Windows to neprovedl: chyba {}.", es: "Windows no lo hizo: error {}.", de: "Windows hat es nicht ausgeführt: Fehler {}.", tr: "Windows bunu yapmadı: hata {}.", tw: "Windows 未能完成：錯誤 {}。", ko: "Windows에서 처리하지 못했습니다: 오류 {}.", uk: "Windows цього не зробила: помилка {}.", ar: "لم ينفذ Windows ذلك: الخطأ {}.", pl: "System Windows tego nie zrobił: błąd {}.", e),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cli(w: &[&str]) -> u32 {
        run_cli(&w.iter().map(|s| s.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn a_change_reads_back_what_it_wrote() {
        for c in [Change::Startup("0|My App".into(), false), Change::Startup("2|x".into(), true), Change::Service("Spooler".into(), Todo::Again)] {
            assert_eq!(Change::of(&c.words().map(String::from)), Some(c));
        }
    }

    #[test]
    fn the_elevated_copy_refuses_what_the_pages_do_not_offer() {
        assert_eq!([cli(&[]), cli(&["startup", "maybe", "0|x"]), cli(&["service", "delete", "Spooler"]), cli(&["file", "on", "x"])], [87; 4]);
        assert_eq!(cli(&["startup", "off", "2|no such entry of WinRust's tests"]), 2);
        assert_eq!(cli(&["service", "stop", "EventLog"]), 5, "a service Windows needs");
    }

    #[test]
    fn a_no_to_windows_question_is_not_an_error_to_show() {
        assert_eq!(why(1223), None);
        assert!(why(31).unwrap().contains("31"));
    }
}
