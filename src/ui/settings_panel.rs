//! The settings panel of a component (menu bar: the OneDrive icon and the widgets, search: Windows' own search).
use super::*;

fn two_rows(i: usize) -> bool {
    PLUGINS[i].name == "topbar" && feeds_policy_supported()
}

pub(crate) unsafe fn close_settings_if_outside(hwnd: HWND, lp: isize) {
    let Some(i) = SETTINGS.get() else { return };
    let (x, y) = ((lp & 0xFFFF) as i16 as f32, ((lp >> 16) & 0xFFFF) as i16 as f32);
    let mut rc: RECT = zeroed();
    let s = scale();
    GetClientRect(hwnd, &mut rc);
    let b = settings_boxes_for(rc.right as f32 / s, two_rows(i)).0;
    if x < b[0] * s || x > b[2] * s || y < b[1] * s || y > b[3] * s {
        SETTINGS.set(None);
        HOVER.set(None);
        InvalidateRect(hwnd, null(), 0);
    }
}

pub(crate) fn hit_settings_panel(w: f32, i: usize, inside: impl Fn(Box4) -> bool) -> Option<usize> {
    let two_rows = two_rows(i);
    let (_, _, closeb) = settings_boxes_for(w, two_rows);
    if inside(switch_box_row(w, two_rows, 0)) {
        Some(ID_SWITCH)
    } else if two_rows && inside(switch_box_row(w, true, 1)) {
        Some(ID_SWITCH2)
    } else if inside(closeb) {
        Some(ID_CANCEL)
    } else {
        None
    }
}

pub(crate) unsafe fn click_settings_panel(hwnd: HWND, i: usize, id: usize) {
    if id == ID_SWITCH && PLUGINS[i].name == "rust-search" {
        switch_windows_search(hwnd);
    } else if id == ID_SWITCH {
        if let Err(e) = set_od_hidden(!od_hidden()) {
            *MSG.lock().unwrap() = (tf!("Ошибка: {e}", "Error: {e}", ja: "エラー: {e}", pt: "Erro: {e}", zh: "错误：{e}", es: "Error: {e}", de: "Fehler: {e}", fr: "Erreur\u{00a0}: {e}", tr: "Hata: {e}", tw: "錯誤：{e}", uk: "Помилка: {e}", pl: "Błąd: {e}", ar: "خطأ: {e}", cs: "Chyba: {e}", ko: "오류: {e}"), false);
        }
    } else if id == ID_SWITCH2 && PLUGINS[i].name == "topbar" {
        if let Err(e) = set_feeds_hidden(!feeds_hidden()) {
            *MSG.lock().unwrap() = (tf!("Ошибка: {e}", "Error: {e}", ja: "エラー: {e}", pt: "Erro: {e}", zh: "错误：{e}", es: "Error: {e}", de: "Fehler: {e}", fr: "Erreur\u{00a0}: {e}", tr: "Hata: {e}", tw: "錯誤：{e}", uk: "Помилка: {e}", pl: "Błąd: {e}", ar: "خطأ: {e}", cs: "Chyba: {e}", ko: "오류: {e}"), false);
        }
    } else if id == ID_CANCEL {
        SETTINGS.set(None);
    }
    HOVER.set(None);
    InvalidateRect(hwnd, null(), 0);
}

pub(crate) unsafe fn paint_settings_panel(ui: &Ui, w: f32, i: usize, hover: Option<usize>) {
    let hot = |id: usize| hover == Some(id);
    let two_rows = two_rows(i);
    let (d, _, closeb) = settings_boxes_for(w, two_rows);
    ui.round(d, 16.0, PANEL, BORDER);
    ui.text(&tf!("Настройки: {}", "{} settings", ar: "إعدادات {}", ja: "{} の設定", pt: "Configurações de {}", zh: "{} 设置", es: "Configuración de {}", de: "{}-Einstellungen", fr: "Paramètres de {}", tr: "{} ayarları", tw: "{} 設定", uk: "Налаштування: {}", pl: "{} – ustawienia", cs: "Nastavení: {}", ko: "{} 설정", PLUGINS[i].title.get()), [d[0] + 24.0, d[1] + 22.0, d[2] - 24.0, d[1] + 50.0], 16.0, 600, TEXT, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    let group = [d[0] + 24.0, d[1] + 72.0, d[2] - 24.0, d[1] + 72.0 + 64.0];
    let inner = rgb(56, 56, 56);
    ui.round(group, 10.0, inner, inner);
    let (sw, t) = (switch_box_row(w, two_rows, 0), group[1]);
    let (label, sub, on) = if PLUGINS[i].name == "rust-search" {
        (t!("Оставить поиск Windows включённым", "Keep Windows Search on", ar: "إبقاء Windows Search مفعّلًا", ja: "Windows 検索を有効のままにする", pt: "Manter a pesquisa do Windows ativa", zh: "保持 Windows 搜索启用", es: "Mantener activa la búsqueda de Windows", de: "Windows-Suche eingeschaltet lassen", fr: "Garder la recherche Windows active", tr: "Windows aramasını açık tut", tw: "保持 Windows 搜尋啟用", ko: "Windows 검색을 켜 둔 채로 사용", uk: "Залишити пошук Windows увімкненим", pl: "Pozostaw Wyszukiwanie Windows włączone", cs: "Ponechat Windows Search zapnuté"), t!("Работает рядом с поиском WinTahoe, а не заменяется им", "It works next to WinTahoe's search instead of being replaced", ar: "يعمل بجانب بحث WinTahoe بدلًا من استبداله", ja: "置き換えずに、WinTahoe の検索と並べて使えます", pt: "Funciona ao lado da pesquisa da WinTahoe em vez de ser substituída", zh: "与 WinTahoe 搜索并存，而不是被取代", es: "Funciona junto a la búsqueda de WinTahoe en vez de ser reemplazada", de: "Sie läuft neben der WinTahoe-Suche, statt ersetzt zu werden", fr: "Elle fonctionne à côté de celle de WinTahoe au lieu d’être remplacée", tr: "WinTahoe aramasının yerine geçmesi yerine onunla birlikte çalışır", tw: "與 WinTahoe 搜尋並存，而不是被取代", ko: "WinTahoe 검색으로 바뀌지 않고 함께 작동합니다", uk: "Працює поруч із пошуком WinTahoe, а не замінюється ним", pl: "Działa obok wyszukiwarki WinTahoe, zamiast być zastąpione", cs: "Funguje vedle hledání WinTahoe místo toho, aby bylo nahrazeno"), keep_windows_search())
    } else {
        (t!("Скрыть значок OneDrive", "Hide the OneDrive icon", ar: "إخفاء أيقونة OneDrive", ja: "OneDrive アイコンを隠す", pt: "Ocultar o ícone do OneDrive", zh: "隐藏 OneDrive 图标", es: "Ocultar el ícono de OneDrive", de: "OneDrive-Symbol ausblenden", fr: "Masquer l’icône OneDrive", tr: "OneDrive simgesini gizle", tw: "隱藏 OneDrive 圖示", uk: "Приховати значок OneDrive", pl: "Ukryj ikonę OneDrive", cs: "Skrýt ikonu OneDrive", ko: "OneDrive 아이콘 숨기기"), t!("Синхронизация продолжает работать", "Sync keeps working", ar: "تستمر المزامنة في العمل", ja: "同期は引き続き動作します", pt: "A sincronização continua funcionando", zh: "同步功能仍可正常使用", es: "La sincronización sigue funcionando", de: "Die Synchronisierung läuft weiter", fr: "La synchronisation continue de fonctionner", tr: "Eşitleme çalışmaya devam eder", tw: "同步處理功能仍可正常運作", uk: "Синхронізація продовжує працювати", pl: "Synchronizacja nadal działa", cs: "Synchronizace funguje dál", ko: "동기화는 계속 작동합니다"), od_hidden())
    };
    ui.text(label, [group[0] + 16.0, t + 12.0, sw[0] - 12.0, t + 32.0], 14.0, 500, TEXT, DT_LEFT | DT_SINGLELINE | DT_VCENTER);
    ui.text(sub, [group[0] + 16.0, t + 32.0, sw[0] - 12.0, t + 52.0], 12.0, 400, DIM, DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
    switch(ui, sw, on, BUSY.load(Relaxed));
    if two_rows {
        let g2 = [d[0] + 24.0, d[1] + 72.0 + 74.0, d[2] - 24.0, d[1] + 72.0 + 74.0 + 64.0];
        ui.round(g2, 10.0, inner, inner);
        let (sw2, t2) = (switch_box_row(w, true, 1), g2[1]);
        let l2 = t!("Отключить ленту и виджеты Windows", "Disable Windows Feeds / Widgets", es: "Desactivar Noticias y Widgets de Windows", de: "Windows-Feeds / Widgets deaktivieren", fr: "Désactiver les actualités et widgets Windows", ja: "Windows フィード / ウィジェットを無効化", pt: "Desativar Feeds / Widgets do Windows", zh: "禁用 Windows 资讯和小组件", tw: "停用 Windows 資訊和小工具", ko: "Windows 피드 / 위젯 비활성화", uk: "Вимкнути стрічку й віджети Windows", pl: "Wyłącz Wiadomości i widżety Windows", tr: "Windows Akış / Araç Takımlarını kapat", ar: "تعطيل موجز الأخبار والأدوات المصغّرة في Windows", cs: "Vypnout informační kanály / widgety Windows");
        let s2 = t!("Записывает политику HKLM для системы; удаляется при удалении", "Writes a machine-wide HKLM policy; removed on uninstall", es: "Escribe una política HKLM del sistema; se elimina al desinstalar", de: "Schreibt eine systemweite HKLM-Richtlinie; wird bei Deinstallation entfernt", fr: "Écrit une stratégie HKLM système ; supprimée à la désinstallation", ja: "システム全体の HKLM ポリシーを書き込みます（アンインストール時に削除）", pt: "Grava uma política HKLM do sistema; removida na desinstalação", zh: "写入系统级 HKLM 策略；卸载时自动移除", tw: "寫入系統級 HKLM 原則；解除安裝時自動移除", ko: "시스템 전체 HKLM 정책을 기록합니다(제거 시 삭제됨)", uk: "Записує системну політику HKLM; видаляється під час видалення", pl: "Zapisuje systemową zasadę HKLM; usuwana przy odinstalowaniu", tr: "Sistem genelinde HKLM ilkesi yazar; kaldırılınca silinir", ar: "يكتب سياسة HKLM على مستوى النظام؛ تُزال عند إلغاء التثبيت", cs: "Zapíše zásadu HKLM pro celý počítač; při odinstalaci se odebere");
        ui.text(l2, [g2[0] + 16.0, t2 + 12.0, sw2[0] - 12.0, t2 + 32.0], 14.0, 500, TEXT, DT_LEFT | DT_SINGLELINE | DT_VCENTER);
        ui.text(s2, [g2[0] + 16.0, t2 + 32.0, sw2[0] - 12.0, t2 + 52.0], 12.0, 400, DIM, DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
        switch(ui, sw2, feeds_hidden(), BUSY.load(Relaxed));
    }
    button(ui, closeb, t!("Готово", "Done", ar: "تم", ja: "完了", pt: "Concluído", zh: "完成", es: "Listo", de: "Fertig", fr: "Terminé", tr: "Tamamlandı", tw: "完成", uk: "Готово", pl: "Gotowe", ko: "완료", cs: "Hotovo"), 0, hot(ID_CANCEL));
}
