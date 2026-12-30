//! How each component of the little desktop stands: its state, what the buttons say and what is under the pointer.
use super::*;

pub(crate) const LIT: u32 = rgb(100, 180, 255); // the accent as text on a dark ground
pub(crate) const SOFT: u32 = rgb(236, 244, 255); // small text on the wallpaper

/// How a component looks now.
pub(crate) struct Look {
    pub(crate) on: bool,
    pub(crate) word: Option<(&'static str, bool)>,
    pub(crate) faded: bool,
    pub(crate) now: bool,
}

/// Everything `look` needs, read once per paint.
pub(crate) struct State {
    pub(crate) page: u8,
    pub(crate) upd: bool,
    pub(crate) rm: Vec<usize>,
    pub(crate) add: Vec<usize>,
    pub(crate) steps: Vec<(usize, bool)>,
    pub(crate) results: Vec<(usize, bool, Option<String>)>,
    pub(crate) job: usize,
}
impl State {
    pub(crate) fn read() -> State {
        let (rm, add) = diff();
        State { page: PAGE.get(), upd: UPD_ONLY.get(), rm, add, steps: STEPS.lock().unwrap().clone(), results: RESULTS.lock().unwrap().clone(), job: JOB.load(Relaxed) }
    }

    pub(crate) fn look(&self, i: usize) -> Look {
        let installed = INSTALLED[i].load(Relaxed);
        let here = || t!("Установлен", "Installed", ar: "المثبتة", ja: "インストール済み", pt: "Instalado", zh: "已安装", es: "Instalado", de: "Installiert", fr: "Installé", tr: "Yüklü", tw: "已安裝", uk: "Установлено", pl: "Zainstalowano", cs: "Nainstalováno", ko: "설치됨");
        let mut l = Look { on: installed, word: None, faded: false, now: false };
        if self.page != 0 {
            if let Some((_, install, err)) = self.results.iter().find(|r| r.0 == i) {
                l.word = Some(match err {
                    Some(_) => (t!("Ошибка", "Failed", ar: "فشل", ja: "失敗", pt: "Falhou", zh: "失败", es: "Falló", de: "Fehlgeschlagen", fr: "Échec", tr: "Başarısız", tw: "失敗", uk: "Помилка", pl: "Niepowodzenie", cs: "Selhalo", ko: "실패"), true),
                    None if *install => (here(), false),
                    None => (t!("Удалён", "Removed", ar: "أُزيل", ja: "削除済み", pt: "Removido", zh: "已移除", es: "Quitado", de: "Entfernt", fr: "Supprimé", tr: "Kaldırıldı", tw: "已移除", uk: "Видалено", pl: "Usunięto", cs: "Odebráno", ko: "제거됨"), false),
                });
            } else if let Some(&(_, install)) = self.steps.iter().find(|s| s.0 == i) {
                l.now = self.job == i;
                l.word = Some((if !l.now { t!("В очереди", "Queued", ar: "في الانتظار", ja: "待機中", pt: "Na fila", zh: "已排队", es: "En cola", de: "In der Warteschlange", fr: "En attente", tr: "Sırada", tw: "已排入佇列", uk: "У черзі", pl: "W kolejce", cs: "Čeká", ko: "대기 중") } else if install { t!("Установка…", "Installing…", ar: "جارٍ التثبيت…", ja: "インストール中…", pt: "Instalando…", zh: "正在安装…", es: "Instalando…", de: "Installation läuft …", fr: "Installation…", tr: "Yükleniyor…", tw: "正在安裝…", uk: "Установлення…", pl: "Instalowanie…", cs: "Instaluji…", ko: "설치 중…") } else { t!("Удаление…", "Removing…", ar: "جارٍ الإزالة…", ja: "削除中…", pt: "Removendo…", zh: "正在移除…", es: "Quitando…", de: "Wird entfernt …", fr: "Suppression…", tr: "Kaldırılıyor…", tw: "正在移除…", uk: "Видалення…", pl: "Usuwanie…", cs: "Odebírání…", ko: "제거 중…") }, false));
            }
        } else if self.upd {
            let stale = STALE[i].load(Relaxed);
            l.faded = !stale;
            l.on = if stale { PICK[i].load(Relaxed) } else { installed };
            if installed {
                l.word = Some((if !stale { t!("Актуально", "Up to date", ar: "محدّث", ja: "最新です", pt: "Atualizado", zh: "已是最新", es: "Al día", de: "Aktuell", fr: "À jour", tr: "Güncel", tw: "已是最新版本", ko: "최신 상태입니다", uk: "Актуально", pl: "Aktualne", cs: "Aktuální") } else if l.on { t!("Будет обновлён", "Will be updated", fr: "Sera mis à jour", ar: "سيُحدّث", ja: "更新されます", pt: "Será atualizado", zh: "将被更新", es: "Se actualizarán", tw: "將會更新", uk: "Буде оновлено", de: "Wird aktualisiert", pl: "Zostanie zaktualizowane", cs: "Bude aktualizováno", tr: "Güncellenecek", ko: "업데이트 예정") } else { t!("Не меняется", "Left as it is", fr: "Laissé tel quel", ar: "تُرك كما هو", ja: "変更なし", pt: "Fica como está", zh: "保持不变", es: "Se deja como está", tw: "保持不變", uk: "Не змінюється", de: "Bleibt unverändert", pl: "Bez zmian", cs: "Zůstane beze změny", tr: "Olduğu gibi kalır", ko: "그대로 둠") }, false));
            }
        } else {
            l.on = SELECTED[i].load(Relaxed);
            l.word = if self.rm.contains(&i) {
                Some((t!("Будет удалён", "Will be removed", ar: "سيُزال", ja: "削除されます", pt: "Será removido", zh: "将被移除", es: "Se quitará", de: "Wird entfernt", fr: "Sera supprimé", tr: "Kaldırılacak", tw: "將會移除", uk: "Буде видалено", pl: "Zostanie usunięte", cs: "Odebere se", ko: "제거 예정"), true))
            } else if self.add.contains(&i) {
                Some((t!("Будет установлен", "Will be installed", ar: "سيُثبّت", ja: "インストールされます", pt: "Será instalado", zh: "将被安装", es: "Se instalará", de: "Wird installiert", fr: "Sera installé", tr: "Yüklenecek", tw: "將會安裝", uk: "Буде встановлено", pl: "Zostanie zainstalowane", cs: "Nainstaluje se", ko: "설치 예정"), false))
            } else {
                installed.then(|| (here(), false))
            };
        }
        l
    }
}

pub(super) fn part_at(inside: impl Fn(Box4) -> bool) -> Option<usize> {
    rows().find(|&i| inside(part_box(PLUGINS[i].name)))
}

pub(crate) fn part_box(name: &str) -> Box4 {
    place(name).unwrap_or(if name == "topbar" { DOCK } else { [0.0; 4] })
}

/// The gear of a component with settings: in the search bar, and left of the Dock.
pub(super) fn gear_box(name: &str) -> Box4 {
    let b = part_box(name);
    let (x, y) = (if name == "topbar" { b[0] - 40.0 } else { b[2] - 50.0 }, (b[1] + b[3]) / 2.0);
    [x, y - 14.0, x + 28.0, y + 14.0]
}

pub(super) fn gear_at(inside: impl Fn(Box4) -> bool) -> Option<usize> {
    rows().find(|&i| PLUGINS[i].settings && inside(gear_box(PLUGINS[i].name)))
}

pub(super) fn primary() -> (String, u8) {
    if PAGE.get() == 3 {
        return (t!("Закрыть", "Close", ar: "إغلاق", ja: "閉じる", pt: "Fechar", zh: "关闭", es: "Cerrar", de: "Schließen", fr: "Fermer", tr: "Kapat", tw: "關閉", uk: "Закрити", pl: "Zamknij", cs: "Zavřít", ko: "닫기").into(), 0);
    }
    if UPD_ONLY.get() {
        let n_pick = picked().len();
        return if n_pick == 0 { (t!("Ничего не выбрано", "Nothing selected", fr: "Rien de sélectionné", ar: "لم يُحدّد شيء", ja: "未選択", pt: "Nada selecionado", zh: "未选择", es: "No hay nada seleccionado", tw: "未選取任何項目", uk: "Нічого не вибрано", de: "Nichts ausgewählt", pl: "Nic nie wybrano", cs: "Nic není vybráno", tr: "Hiçbir şey seçilmedi", ko: "선택한 항목 없음").into(), 3) } else { (tf!("Обновить ({n_pick})", "Update ({n_pick})", fr: "Mettre à jour ({n_pick})", ar: "تحديث ({n_pick})", ja: "更新 ({n_pick})", pt: "Atualizar ({n_pick})", zh: "更新（{n_pick}）", es: "Actualizar ({n_pick})", tw: "更新（{n_pick}）", uk: "Оновити ({n_pick})", de: "Aktualisieren ({n_pick})", pl: "Zaktualizuj ({n_pick})", cs: "Aktualizovat ({n_pick})", tr: "Güncelle ({n_pick})", ko: "업데이트 ({n_pick})"), 0) };
    }
    let (rm, add) = diff();
    match (rm.len(), add.len()) {
        (0, 0) if !rows().any(|i| INSTALLED[i].load(Relaxed)) => (t!("Ничего не выбрано", "Nothing selected", fr: "Rien de sélectionné", de: "Nichts ausgewählt", ar: "لم يُحدّد شيء", ja: "未選択", pt: "Nada selecionado", zh: "未选择", es: "No hay nada seleccionado", tw: "未選取任何項目", uk: "Нічого не вибрано", pl: "Nic nie wybrano", cs: "Nic není vybráno", tr: "Hiçbir şey seçilmedi", ko: "선택한 항목 없음").into(), 3),
        (0, 0) if any_stale() => (t!("Обновить…", "Update…", fr: "Mettre à jour…", de: "Aktualisieren…", ar: "تحديث…", ja: "更新…", pt: "Atualizar…", zh: "更新…", es: "Actualizar…", tw: "更新…", uk: "Оновити…", pl: "Zaktualizuj…", cs: "Aktualizovat…", tr: "Güncelle…", ko: "업데이트…").into(), 0),
        (0, 0) => (t!("Всё актуально", "Up to date", ar: "محدّث", ja: "最新です", pt: "Atualizado", zh: "已是最新", es: "Al día", de: "Aktuell", fr: "À jour", tr: "Güncel", tw: "已是最新版本", ko: "최신 상태입니다", uk: "Усе актуально", pl: "Aktualne", cs: "Aktuální").into(), 3),
        (0, a) => (tf!("Установить ({a})", "Install ({a})", ar: "تثبيت ({a})", ja: "インストール ({a})", pt: "Instalar ({a})", zh: "安装（{a}）", es: "Instalar ({a})", de: "Installieren ({a})", fr: "Installer ({a})", tr: "Yükle ({a})", tw: "安裝（{a}）", uk: "Установити ({a})", pl: "Zainstaluj ({a})", cs: "Nainstalovat ({a})", ko: "설치({a})"), 0),
        (r, 0) => (tf!("Удалить ({r})", "Remove ({r})", ar: "إزالة ({r})", ja: "削除 ({r})", pt: "Remover ({r})", zh: "移除（{r}）", es: "Quitar ({r})", de: "Entfernen ({r})", fr: "Supprimer ({r})", tr: "Kaldır ({r})", tw: "移除（{r}）", uk: "Видалити ({r})", pl: "Usuń ({r})", cs: "Odebrat ({r})", ko: "제거({r})"), 2),
        (r, a) => (tf!("Применить +{a} −{r}", "Apply +{a} −{r}", ar: "تطبيق +{a} −{r}", ja: "適用 +{a} −{r}", pt: "Aplicar +{a} −{r}", zh: "应用 +{a} −{r}", es: "Aplicar +{a} −{r}", de: "Anwenden +{a} −{r}", fr: "Appliquer +{a} −{r}", tr: "Uygula +{a} -{r}", tw: "套用 +{a} −{r}", uk: "Застосувати +{a} −{r}", pl: "Zastosuj +{a} −{r}", cs: "Použít +{a} −{r}", ko: "적용 +{a} −{r}"), 0),
    }
}

pub(super) fn secondary() -> Option<(usize, &'static str)> {
    match PAGE.get() {
        3 => Some((ID_BACK, t!("К параметрам", "Options", fr: "Options", ar: "الخيارات", ja: "オプション", pt: "Opções", zh: "选项", es: "Opciones", de: "Zu den Optionen", tr: "Seçenekler", tw: "選項", uk: "До параметрів", pl: "Opcje", cs: "Možnosti", ko: "옵션"))),
        0 if UPD_ONLY.get() => Some((ID_BACK, t!("Назад", "Back", ar: "رجوع", ja: "戻る", pt: "Voltar", zh: "上一步", es: "Atrás", de: "Zurück", fr: "Retour", tr: "Geri", tw: "上一步", ko: "뒤로", uk: "Назад", pl: "Wstecz", cs: "Zpět"))),
        0 if any_stale() && diff() != (vec![], vec![]) => Some((ID_UPD_PAGE, t!("Обновить…", "Update…", fr: "Mettre à jour…", de: "Aktualisieren…", ar: "تحديث…", ja: "更新…", pt: "Atualizar…", zh: "更新…", es: "Actualizar…", tw: "更新…", uk: "Оновити…", pl: "Zaktualizuj…", cs: "Aktualizovat…", tr: "Güncelle…", ko: "업데이트…"))),
        _ => None,
    }
}

pub(crate) fn pulse() -> f32 {
    let t = clock(1200);
    if t < 0.5 { t * 2.0 } else { 2.0 - t * 2.0 }
}

pub(crate) fn clock(ms: u128) -> f32 {
    (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis()) % ms) as f32 / ms as f32
}
