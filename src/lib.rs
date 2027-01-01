//! What the Exo programs have in common: the settings window, the skins, and the icon beside the clock.
//!
//! The window is written once, in `ui/`. A program only lists what can be set ([`Settings`]) and hears what the user has changed ([`Event`]);
//! [`settings_window!`] ties both to the window. How to use it: docs/use.en.md, and the small program in `sample/`.

/// How large the letters of a program can be, and how large they usually are.
pub const LETTERS: std::ops::RangeInclusive<i32> = 10..=24;
pub const USUAL_LETTERS: i32 = 14;

pub mod icons;
pub mod keys;
pub mod looks;
pub mod measures;
pub mod menus;
pub mod near;
mod panel;
pub mod settings;
pub mod skin;
pub mod storage;
pub mod tray;
mod window;
pub mod words;

/// The menus of the package on Windows, too, instead of those of the system. To be called first of all in `main`, before there is a second thread.
pub fn own_menus() {
    // SAFETY: nothing else runs yet, see above.
    #[allow(unused_unsafe)]
    unsafe {
        std::env::set_var("SLINT_NO_MUDA", "1");
    }
}

pub use exocommon_place as place;
pub use looks::{Heard, Looks, Plain, Sample};
pub use settings::{CardSize, Colour, Entry, Event, Kind, Line, Run, Settings, SkinCard, Value};
pub use tray::Tray;
