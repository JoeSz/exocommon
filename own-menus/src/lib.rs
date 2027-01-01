//! Whether the menus of this program are windows of their own on Windows: then they may be higher than the window of the program. slint-winit/ says it when it makes the first one, and
//! `exocommon::menus` asks. A program that is built without slint-winit/ never hears it, and its menus stay inside the window.

use std::sync::atomic::{AtomicBool, Ordering};

static OWN: AtomicBool = AtomicBool::new(false);

pub fn have_windows() {
    OWN.store(true, Ordering::Relaxed);
}

pub fn are_windows() -> bool {
    OWN.load(Ordering::Relaxed)
}
