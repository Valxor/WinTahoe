//! What the panel says.
use crate::{t, tf};

pub(super) fn title(restart: bool) -> &'static str {
    if restart {
        t!("Автоматическая перезагрузка", "Automatic Restart", ar: "إعادة التشغيل التلقائية", ja: "自動再起動", pt: "Reinício automático", zh: "自动重启", es: "Reinicio automático", de: "Automatischer Neustart", fr: "Redémarrage automatique", tr: "Otomatik Yeniden Başlatma", tw: "自動重新啟動", ko: "자동 다시 시작", uk: "Автоматичне перезавантаження", pl: "Automatyczne ponowne uruchamianie", cs: "Automatický restart")
    } else {
        t!("Выключение по расписанию", "Schedule Shut Down", ar: "جدولة إيقاف التشغيل", ja: "シャットダウンの予約", pt: "Programar desligamento", zh: "定时关机", es: "Programar el apagado", de: "Ausschalten planen", fr: "Programmer l’arrêt", tr: "Kapatmayı Zamanla", tw: "排程關機", ko: "종료 예약", uk: "Запланувати вимкнення", pl: "Zaplanuj wyłączenie", cs: "Naplánovat vypnutí")
    }
}

pub(super) fn time() -> &'static str { t!("Время", "Time", ar: "الوقت", ja: "時刻", pt: "Hora", zh: "时间", es: "Hora", de: "Uhrzeit", fr: "Heure", tr: "Saat", tw: "時間", ko: "시간", uk: "Час", pl: "Godzina", cs: "Čas") }

pub(super) fn every() -> &'static str { t!("Каждые (часов)", "Every (hours)", ar: "كل (ساعات)", ja: "間隔 (時間)", pt: "A cada (horas)", zh: "每隔（小时）", es: "Cada (horas)", de: "Alle (Stunden)", fr: "Toutes les (heures)", tr: "Her (saat)", tw: "每隔（小時）", ko: "간격(시간)", uk: "Кожні (годин)", pl: "Co (godzin)", cs: "Každých (hodin)") }

pub(super) fn from() -> &'static str { t!("Начиная с", "Starting at", ar: "ابتداءً من", ja: "開始時刻", pt: "A partir das", zh: "开始时间", es: "A partir de las", de: "Ab", fr: "À partir de", tr: "Başlangıç", tw: "開始時間", ko: "시작 시각", uk: "Починаючи з", pl: "Od godziny", cs: "Od") }

pub(super) fn next() -> &'static str { t!("Следующая перезагрузка:", "Next restart:", ar: "إعادة التشغيل التالية:", ja: "次回の再起動:", pt: "Próximo reinício:", zh: "下次重启：", es: "Próximo reinicio:", de: "Nächster Neustart:", fr: "Prochain redémarrage :", tr: "Sonraki yeniden başlatma:", tw: "下次重新啟動：", ko: "다음 다시 시작:", uk: "Наступне перезавантаження:", pl: "Następne ponowne uruchomienie:", cs: "Další restart:") }

pub(super) fn passed() -> &'static str { t!("Это время уже прошло", "This time has passed", ar: "لقد انقضى هذا الوقت", ja: "この時刻は過ぎています", pt: "Este horário já passou", zh: "该时间已过", es: "Esta hora ya ha pasado", de: "Dieser Zeitpunkt ist vorbei", fr: "Cette heure est déjà passée", tr: "Bu saat geçti", tw: "該時間已過", ko: "이미 지난 시간입니다", uk: "Цей час уже минув", pl: "Ten czas już minął", cs: "Tento čas už uplynul") }

pub(super) fn hours() -> String { let n = crate::power::plan::MOST_HOURS; tf!("От 1 до {n} часов", "From 1 to {n} hours", ar: "من 1 إلى {n} ساعة", ja: "1～{n} 時間", pt: "De 1 a {n} horas", zh: "1 到 {n} 小时", es: "De 1 a {n} horas", de: "1 bis {n} Stunden", fr: "De 1 à {n} heures", tr: "1 ile {n} saat arası", tw: "1 到 {n} 小時", ko: "1~{n}시간", uk: "Від 1 до {n} годин", pl: "Od 1 do {n} godzin", cs: "Od 1 do {n} hodin") }

/// "In 2 d 5 h", "In 5 h 12 min".
pub(super) fn left(minutes: i64) -> String {
    let (d, h, m) = (minutes / 1440, minutes / 60 % 24, minutes % 60);
    if d > 0 {
        tf!("Через {d} д {h} ч", "In {d} d {h} h", ar: "بعد {d} ي {h} س", ja: "{d}日{h}時間後", pt: "Em {d} d {h} h", zh: "{d} 天 {h} 小时后", es: "En {d} d {h} h", de: "In {d} T. {h} Std.", fr: "Dans {d} j {h} h", tr: "{d} g {h} sa sonra", tw: "{d} 天 {h} 小時後", ko: "{d}일 {h}시간 후", uk: "Через {d} д {h} год", pl: "Za {d} d {h} godz.", cs: "Za {d} d {h} h")
    } else if h > 0 {
        tf!("Через {h} ч {m} мин", "In {h} h {m} min", ar: "بعد {h} س {m} د", ja: "{h}時間{m}分後", pt: "Em {h} h {m} min", zh: "{h} 小时 {m} 分钟后", es: "En {h} h {m} min", de: "In {h} Std. {m} Min.", fr: "Dans {h} h {m} min", tr: "{h} sa {m} dk sonra", tw: "{h} 小時 {m} 分鐘後", ko: "{h}시간 {m}분 후", uk: "Через {h} год {m} хв", pl: "Za {h} godz. {m} min", cs: "Za {h} h {m} min")
    } else {
        tf!("Через {m} мин", "In {m} min", ar: "بعد {m} د", ja: "{m}分後", pt: "Em {m} min", zh: "{m} 分钟后", es: "En {m} min", de: "In {m} Min.", fr: "Dans {m} min", tr: "{m} dk sonra", tw: "{m} 分鐘後", ko: "{m}분 후", uk: "Через {m} хв", pl: "Za {m} min", cs: "Za {m} min")
    }
}

pub(super) fn set() -> &'static str { t!("Запланировать", "Schedule", ar: "جدولة", ja: "予約", pt: "Programar", zh: "设定", es: "Programar", de: "Planen", fr: "Programmer", tr: "Zamanla", tw: "排程", ko: "예약", uk: "Запланувати", pl: "Zaplanuj", cs: "Naplánovat") }

pub(super) fn off(restart: bool) -> &'static str {
    if restart {
        t!("Отключить автоматическую перезагрузку", "Turn Off Automatic Restart", ar: "إيقاف إعادة التشغيل التلقائية", ja: "自動再起動をオフにする", pt: "Desativar reinício automático", zh: "关闭自动重启", es: "Desactivar el reinicio automático", de: "Automatischen Neustart ausschalten", fr: "Désactiver le redémarrage automatique", tr: "Otomatik Yeniden Başlatmayı Kapat", tw: "關閉自動重新啟動", ko: "자동 다시 시작 끄기", uk: "Вимкнути автоматичне перезавантаження", pl: "Wyłącz automatyczne uruchamianie", cs: "Vypnout automatický restart")
    } else {
        t!("Отменить выключение", "Cancel the Shutdown", ar: "إلغاء إيقاف التشغيل المجدول", ja: "シャットダウンの予約を取り消す", pt: "Cancelar o desligamento", zh: "取消定时关机", es: "Cancelar el apagado", de: "Geplantes Ausschalten aufheben", fr: "Annuler l’arrêt programmé", tr: "Kapatmayı İptal Et", tw: "取消排程關機", ko: "종료 예약 취소", uk: "Скасувати вимкнення", pl: "Anuluj wyłączenie", cs: "Zrušit vypnutí")
    }
}
