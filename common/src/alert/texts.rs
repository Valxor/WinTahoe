//! What the buttons of a message box say.
use crate::t;

pub fn yes() -> &'static str {
    t!("Да", "Yes", ar: "نعم", ja: "はい", pt: "Sim", zh: "是", es: "Sí", de: "Ja", fr: "Oui", tr: "Evet", tw: "是", ko: "예", uk: "Так", pl: "Tak", cs: "Ano")
}

pub fn no() -> &'static str {
    t!("Нет", "No", ar: "لا", ja: "いいえ", pt: "Não", zh: "否", es: "No", de: "Nein", fr: "Non", tr: "Hayır", tw: "否", ko: "아니요", uk: "Ні", pl: "Nie", cs: "Ne")
}

pub fn cancel() -> &'static str {
    t!("Отмена", "Cancel", ar: "إلغاء", ja: "キャンセル", pt: "Cancelar", zh: "取消", es: "Cancelar", de: "Abbrechen", fr: "Annuler", tr: "İptal", tw: "取消", ko: "취소", uk: "Скасувати", pl: "Anuluj", cs: "Zrušit")
}

pub fn retry() -> &'static str {
    t!("Повторить", "Try Again", ar: "إعادة المحاولة", ja: "再試行", pt: "Tentar novamente", zh: "重试", es: "Reintentar", de: "Wiederholen", fr: "Réessayer", tr: "Yeniden Dene", tw: "重試", ko: "다시 시도", uk: "Повторити", pl: "Ponów", cs: "Zkusit znovu")
}

pub fn close() -> &'static str {
    t!("Закрыть", "Close", ar: "إغلاق", ja: "閉じる", pt: "Fechar", zh: "关闭", es: "Cerrar", de: "Schließen", fr: "Fermer", tr: "Kapat", tw: "關閉", ko: "닫기", uk: "Закрити", pl: "Zamknij", cs: "Zavřít")
}
