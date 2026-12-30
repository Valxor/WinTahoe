//! The window: the little desktop, the footer and the dialogs over them.
use super::*;

/// Pixels per logical px: the screen's DPI, shrunk so the whole window fits the work area (small screens, big DPI).
pub(crate) fn scale() -> f32 {
    unsafe {
        let dc = GetDC(null_mut());
        let mut s = GetDeviceCaps(dc, LOGPIXELSX as i32) as f32 / 96.0;
        ReleaseDC(null_mut(), dc);
        let mut wa: RECT = zeroed();
        if SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut wa as *mut _ as *mut _, 0) != 0 {
            let frame = GetSystemMetrics(SM_CYCAPTION) + 2 * GetSystemMetrics(SM_CYFIXEDFRAME) + 8;
            s = s.min(((wa.bottom - wa.top - frame) as f32 / WIN_H).min((wa.right - wa.left - 8) as f32 / WIN_W).max(0.5));
        }
        s
    }
}

pub(crate) unsafe fn paint(hwnd: HWND) {
    let mut ps: PAINTSTRUCT = zeroed();
    let hdc = BeginPaint(hwnd, &mut ps);
    let mut rc: RECT = zeroed();
    GetClientRect(hwnd, &mut rc);
    let (cw, ch) = (rc.right, rc.bottom);
    let mem = CreateCompatibleDC(hdc);
    let bmp = CreateCompatibleBitmap(hdc, cw, ch);
    let ob = SelectObject(mem, bmp);
    let s = scale();
    ground(mem, cw, ch, s);
    let mut g = null_mut::<GpGraphics>();
    GdipCreateFromHDC(mem, &mut g);
    GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
    let ui = Ui { dc: mem, g, s };
    let w = cw as f32 / s;
    let hover = HOVER.get();
    let hot = |id: usize| hover == Some(id);
    let st = State::read();

    if greeting() {
        hello::paint(&ui, hover);
    } else {
        tahoe::paint(&ui, &st, hover);
        footer(&ui, &st, hover);
    }
    paint_buttons(&ui, hwnd);

    // confirmation dialog over the dimmed window
    let dialog = DIALOG.with_borrow(|d| d.as_ref().map(|d| (d.title.clone(), d.text.clone(), d.ok.clone(), d.danger)));
    if let Some((title, text, ok_label, danger)) = dialog {
        ui.shape([0.0, 0.0, w, WIN_H + 1.0], 0.0, argb(0, 160));
        let (d, cancel, okb) = dialog_boxes(w);
        ui.round(d, 26.0, PANEL, BORDER);
        let tl = if danger { d[0] + 54.0 } else { d[0] + 24.0 };
        if danger {
            ui.text_in("\u{E7BA}", [d[0] + 24.0, d[1] + 22.0, tl, d[1] + 50.0], 20.0, 400, rgb(255, 204, 0), DT_LEFT | DT_VCENTER | DT_SINGLELINE, winrust_common::style::icon_face());
        }
        ui.text(&title, [tl, d[1] + 22.0, d[2] - 24.0, d[1] + 50.0], 16.0, 600, TEXT, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        ui.text(&text, [d[0] + 24.0, d[1] + 60.0, d[2] - 24.0, cancel[1] - 14.0], 12.5, 400, DIM, DT_LEFT | DT_WORDBREAK | DT_EDITCONTROL | DT_END_ELLIPSIS);
        button(&ui, cancel, t!("Отмена", "Cancel", ar: "إلغاء الأمر", ja: "キャンセル", pt: "Cancelar", zh: "取消", es: "Cancelar", de: "Abbrechen", fr: "Annuler", tr: "İptal", tw: "取消", uk: "Скасувати", pl: "Anuluj", cs: "Zrušit", ko: "취소"), 1, hot(ID_CANCEL));
        button(&ui, okb, &ok_label, if danger { 2 } else { 0 }, hot(ID_OK));
    }

    if let Some(i) = SETTINGS.get() {
        ui.shape([0.0, 0.0, w, WIN_H + 1.0], 0.0, argb(0, 160));
        paint_settings_panel(&ui, w, i, hover);
    }

    GdipDeleteGraphics(g);
    BitBlt(hdc, 0, 0, cw, ch, mem, 0, 0, SRCCOPY);
    SelectObject(mem, ob);
    DeleteObject(bmp);
    DeleteDC(mem);
    EndPaint(hwnd, &ps);
}

/// The wallpaper, drawn once and copied from then on: some pages move.
pub(crate) unsafe fn ground(to: HDC, w: i32, h: i32, s: f32) {
    thread_local!(static KEPT: Cell<(HDC, i32, i32)> = const { Cell::new((null_mut(), 0, 0)) });
    if (KEPT.get().1, KEPT.get().2) != (w, h) {
        let dc = CreateCompatibleDC(to);
        SelectObject(dc, CreateCompatibleBitmap(to, w, h)); // kept until the program ends: the window has one size
        let mut g = null_mut::<GpGraphics>();
        GdipCreateFromHDC(dc, &mut g);
        GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
        tahoe::wallpaper(&Ui { dc, g, s });
        GdipDeleteGraphics(g);
        KEPT.set((dc, w, h));
    }
    BitBlt(to, 0, 0, w, h, KEPT.get().0, 0, 0, SRCCOPY);
}

pub(crate) unsafe fn footer(ui: &Ui, s: &State, hover: Option<usize>) {
    let hot = |id: usize| hover == Some(id);
    let icons = winrust_common::style::icon_face();
    ui.shape([0.0, DESK_H, WIN_W, WIN_H + 1.0], 0.0, argb(HEAD, 255));
    let link = |id: usize| if hot(id) { TEXT } else { LIT };
    let left = DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS;

    ui.text(&format!("{} {}", i18n::install::PRODUCT, i18n::install::PRODUCT_VERSION), [PAD, UP_T, PAD + 130.0, UP_T + LINK_H], 12.0, 400, lerp(DIM, HEAD, 0.15), left);
    match s.page {
        0 if s.upd => {}
        0 if any_installed() => {
            ui.text(t!("Удалить WinTahoe", "Remove WinTahoe", ar: "إزالة WinTahoe", ja: "WinTahoe を削除", pt: "Remover a WinTahoe", zh: "移除 WinTahoe", es: "Quitar WinTahoe", de: "WinTahoe entfernen", fr: "Désinstaller WinTahoe", tr: "WinTahoe'u kaldır", tw: "移除 WinTahoe", ko: "WinTahoe 제거", uk: "Видалити WinTahoe", pl: "Usuń WinTahoe", cs: "Odebrat WinTahoe"), rollback_box(), 13.0, 400, if hot(ID_ROLLBACK) { TEXT } else { rgb(255, 138, 128) }, left);
        }
        0 => ui.text(t!("Попробовать 15 минут без установки", "Try for 15 minutes without installing", ar: "التجربة لمدة 15 دقيقة دون تثبيت", ja: "インストールせずに 15 分間試す", pt: "Testar por 15 minutos sem instalar", zh: "免安装试用 15 分钟", es: "Probar 15 minutos sin instalar", de: "15 Minuten ohne Installation testen", fr: "Essayer pendant 15 minutes sans installer", tr: "Yüklemeden 15 dakika dene", tw: "免安裝試用 15 分鐘", ko: "설치 없이 15분 동안 사용해 보기", uk: "Спробувати 15 хвилин без встановлення", pl: "Wypróbuj przez 15 minut bez instalacji", cs: "Vyzkoušet na 15 minut bez instalace"), wide_link_box(), 13.0, 600, link(ID_TRY), left),
        _ => {}
    }

    if s.page == 2 {
        let (a, b) = match s.steps.iter().position(|&(i, _)| i == s.job) {
            Some(q) if !REMOVING_ALL.get() => (0.0, (q as f32 + 0.5) / s.steps.len() as f32),
            _ => ((-0.3 + 1.3 * clock(1400)).max(0.0), (1.3 * clock(1400)).min(1.0)),
        };
        let (l, w, t) = (DOCK[0], DOCK[2] - DOCK[0], DESK_H + 32.0);
        ui.shape([l, t, l + w, t + 6.0], 3.0, argb(rgb(72, 72, 76), 255));
        ui.shape([l + w * a, t, l + w * b, t + 6.0], 3.0, argb(ACCENT, 255));
        return;
    }
    let lb = lang_box();
    let open = LANG_OPEN.get().is_some();
    ui.round(lb, (lb[3] - lb[1]) / 2.0, if hot(ID_LANG) || open { rgb(58, 58, 62) } else { rgb(44, 44, 46) }, if open { LIT } else { rgb(72, 72, 76) });
    ui.text(i18n::lang().name(), [lb[0] + 16.0, lb[1], lb[2] - 28.0, lb[3]], 13.0, 400, TEXT, left);
    ui.text_in(if open { "\u{E70D}" } else { "\u{E70E}" }, [lb[2] - 28.0, lb[1], lb[2] - 14.0, lb[3]], 9.0, 400, DIM, DT_RIGHT | DT_SINGLELINE | DT_VCENTER, icons);
    if let Some((id, label)) = secondary() {
        button(ui, back_box(), label, 1, hot(id));
    }
    let (label, kind) = primary();
    button(ui, primary_box(), &label, kind, hot(ID_MAIN));
}
