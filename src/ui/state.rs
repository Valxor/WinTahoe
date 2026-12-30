//! Ids, selection and the progress shared with the install thread.
use super::*;

// clickable things
pub(crate) const ID_MAIN: usize = 0; // the primary button of the page
pub(crate) const ID_ROLLBACK: usize = 1;
pub(crate) const ID_OK: usize = 2;
pub(crate) const ID_CANCEL: usize = 3;
pub(crate) const ID_SWITCH: usize = 4;
pub(crate) const ID_SWITCH2: usize = 5;
pub(crate) const ID_LANG: usize = 6;
pub(crate) const ID_BACK: usize = 10;
pub(crate) const ID_TRY: usize = 13; // "try without installing" on the first page, nothing installed yet
pub(crate) const ID_UPD_PAGE: usize = 15; // "Update" picks among the installed components (#539)
pub(crate) const ID_GEAR: usize = 50; // + plugin index: its settings panel
pub(crate) const ID_CHECK: usize = 100; // + plugin index: toggles the component
pub(crate) const STARTING: usize = usize::MAX - 1; // JOB before apply() picks its first step

pub(crate) const HEAD: u32 = rgb(30, 30, 32); // footer and title bar
pub(crate) const ON_ACCENT: u32 = rgb(255, 255, 255); // text and ticks on the accent colour

thread_local! {
    pub(crate) static PAGE: Cell<u8> = const { Cell::new(0) }; // HELLO greeting, 0 choosing, 2 working, 3 done
    pub(crate) static DRAGGED: Cell<Dragged> = const { Cell::new(None) }; // see selection::drag
    pub(crate) static REMOVING_ALL: Cell<bool> = const { Cell::new(false) }; // the job is "remove WinTahoe"
    pub(crate) static UPD_ONLY: Cell<bool> = const { Cell::new(false) }; // picks components to update (#539)
}
/// Ticks of the "update selected" mode, apart from SELECTED: leaving the mode keeps the install / remove choice as it was.
pub(crate) static PICK: [std::sync::atomic::AtomicBool; PLUGINS.len()] = [const { std::sync::atomic::AtomicBool::new(false) }; PLUGINS.len()];

pub(crate) fn open_update_page() {
    UPD_ONLY.set(true);
    updatable().for_each(|i| PICK[i].store(STALE[i].load(Relaxed), Relaxed));
    MSG.lock().unwrap().0.clear();
    PAGE.set(0);
    HOVER.set(None);
}

pub(crate) fn updatable() -> impl Iterator<Item = usize> {
    rows().filter(|&i| INSTALLED[i].load(Relaxed))
}

pub(crate) fn any_stale() -> bool {
    updatable().any(|i| STALE[i].load(Relaxed))
}

pub(crate) fn picked() -> Vec<usize> {
    updatable().filter(|&i| STALE[i].load(Relaxed) && PICK[i].load(Relaxed)).collect()
}

pub(crate) static RESULTS: Mutex<Vec<(usize, bool, Option<String>)>> = Mutex::new(Vec::new());

/// The components of WinTahoe, in install order.
pub(crate) fn rows() -> impl Iterator<Item = usize> {
    (0..PLUGINS.len()).filter(|&i| PLUGINS[i].offered)
}

/// Something is there to remove, an old component of WinRust included.
pub(crate) fn any_installed() -> bool {
    INSTALLED.iter().any(|f| f.load(Relaxed))
}

pub(crate) fn diff() -> (Vec<usize>, Vec<usize>) {
    let list: Vec<usize> = rows().collect();
    plan(&list, |i| INSTALLED[i].load(Relaxed), |i| SELECTED[i].load(Relaxed))
}

pub(crate) fn reset_selection() {
    UPD_ONLY.set(false);
    DRAGGED.set(None);
    PICK.iter().for_each(|p| p.store(false, Relaxed));
    let fresh = !rows().any(|i| INSTALLED[i].load(Relaxed));
    for i in rows() {
        SELECTED[i].store(preselected(INSTALLED[i].load(Relaxed), fresh), Relaxed);
    }
}

pub(crate) static STEPS: Mutex<Vec<(usize, bool)>> = Mutex::new(Vec::new());
