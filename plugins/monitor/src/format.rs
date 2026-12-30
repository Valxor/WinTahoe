//! Numbers as people read them.

/// "1,2" or "1.2" as the language writes it.
fn number(v: f64, digits: usize, comma: bool) -> String {
    let s = format!("{v:.digits$}");
    if comma { s.replace('.', ",") } else { s }
}

fn comma() -> bool {
    use winrust_common::Lang::*;
    !matches!(lang!(), En | Ja | Zh | ZhTw | Ko)
}

fn scaled(v: f64) -> String {
    let units = [t!("Б", "B", fr: "o", ja: "B", pt: "B", zh: "B", cs: "B", es: "B", de: "B", tr: "B", tw: "B", ko: "B", uk: "Б", ar: "بايت", pl: "B"), t!("КБ", "KB", fr: "Ko", ja: "KB", pt: "KB", zh: "KB", cs: "kB", es: "KB", de: "KB", tr: "KB", tw: "KB", ko: "KB", uk: "КБ", ar: "كيلوبايت", pl: "KB"), t!("МБ", "MB", fr: "Mo", ja: "MB", pt: "MB", zh: "MB", cs: "MB", es: "MB", de: "MB", tr: "MB", tw: "MB", ko: "MB", uk: "МБ", pl: "MB", ar: "ميغابايت"), t!("ГБ", "GB", fr: "Go", ja: "GB", pt: "GB", zh: "GB", cs: "GB", es: "GB", de: "GB", tr: "GB", tw: "GB", ko: "GB", uk: "ГБ", ar: "غيغابايت", pl: "GB"), t!("ТБ", "TB", fr: "To", ja: "TB", pt: "TB", zh: "TB", cs: "TB", es: "TB", de: "TB", tr: "TB", tw: "TB", ko: "TB", uk: "ТБ", ar: "تيرابايت", pl: "TB")];
    let (mut v, mut i) = (v.max(0.0), 0);
    while v >= 1000.0 && i < 4 {
        v /= 1024.0;
        i += 1;
    }
    let digits = usize::from(i >= 3 && v < 100.0 || i == 2 && v < 10.0);
    format!("{} {}", number(v, digits, comma()), units[i])
}

pub(crate) fn bytes(v: u64) -> String {
    scaled(v as f64)
}

pub(crate) fn rate(v: f64) -> String {
    format!("{}{}", scaled(v), t!("/с", "/s", ja: "/秒", pt: "/s", zh: "/秒", cs: "/s", es: "/s", de: "/s", fr: "/s", tr: "/sn", tw: "/秒", ko: "/초", uk: "/с", ar: "/ث", pl: "/s"))
}

pub(crate) fn percent(v: f32) -> String {
    format!("{:.0} %", v)
}

/// The same with a tenth: small shares of a process would all be 0.
pub(crate) fn share(v: f32) -> String {
    format!("{} %", number(f64::from(v), 1, comma()))
}

/// A temperature.
pub(crate) fn degrees(v: f32) -> String {
    format!("{v:.0} °C")
}

pub(crate) fn decimal(v: f32, digits: usize) -> String {
    number(f64::from(v), digits, comma())
}

/// "3 j 4 h", "4 h 12 min", "12 min", "40 s".
pub(crate) fn span(secs: u64) -> String {
    let (d, h, m) = (secs / 86400, secs / 3600 % 24, secs / 60 % 60);
    let day = t!("д", "d", fr: "j", ja: "日", pt: "d", zh: "天", cs: "d", es: "d", de: "T", tr: "g", tw: "天", ko: "일", uk: "д", ar: "ي", pl: "d");
    let (hour, min) = (t!("ч", "h", ja: "時間", pt: "h", zh: "小时", cs: "h", es: "h", de: "Std.", fr: "h", tr: "sa", tw: "小時", ko: "시간", uk: "год", ar: "س", pl: "godz."), t!("мин", "min", ja: "分", pt: "min", zh: "分钟", cs: "min", es: "min", de: "Min.", fr: "min", tr: "dk", tw: "分鐘", ko: "분", uk: "хв", ar: "د", pl: "min"));
    if d > 0 { format!("{d} {day} {h} {hour}") } else if h > 0 { format!("{h} {hour} {m} {min}") } else if m > 0 { format!("{m} {min}") } else { format!("{secs} {}", t!("с", "s", ja: "秒", pt: "s", zh: "秒", cs: "s", es: "s", de: "s", fr: "s", tr: "sn", tw: "秒", ko: "초", uk: "с", ar: "ث", pl: "s")) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_change_unit_before_they_get_long() {
        assert_eq!(bytes(0), "0 Б");
        assert_eq!(bytes(999), "999 Б");
        assert_eq!(bytes(1000), "1 КБ");
        assert_eq!(bytes(5 << 20), "5,0 МБ");
        assert_eq!(bytes(345 << 20), "345 МБ");
        assert_eq!(bytes(1000 << 20), "1,0 ГБ");
        assert_eq!(bytes(16 << 30), "16,0 ГБ");
        assert_eq!(rate(2048.0), "2 КБ/с");
    }

    #[test]
    fn shares_and_spans() {
        assert_eq!((percent(12.4), share(0.04), share(3.25)), ("12 %".into(), "0,0 %".into(), "3,2 %".into()));
        assert_eq!([span(40), span(750), span(3600 * 4 + 720), span(86400 * 3 + 3600)], ["40 с", "12 мин", "4 ч 12 мин", "3 д 1 ч"]);
    }
}
