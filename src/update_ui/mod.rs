//! `WinRust.exe --update`: the update window. It looks like the installer (the same picture, frame and buttons): on the left
//! what is new for this PC, on the right the whole changelog, below the button and the progress.
use crate::*;
use i18n::online::Feed;
use windows_sys::Win32::Graphics::{Gdi::{IntersectClipRect, RestoreDC, SaveDC}, GdiPlus::{CombineModeReplace, GdipResetClip, GdipSetClipRect}};

mod news;
mod paint;
mod state;
mod wnd;

use state::*;
use ui::SOFT;

/// Opens the window and returns when it is closed.
pub(crate) fn run() {
    unsafe { wnd::run() }
}
