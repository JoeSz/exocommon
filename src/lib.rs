//! What the Exo programs have in common: the settings window, the skins, and the icon beside the clock.
//!
//! The window is written once, in `ui/`. A program only lists what can be set ([`Settings`]) and hears what the user has changed ([`Event`]);
//! [`settings_window!`] ties both to the window. How to use it: docs/use.en.md, and the small program in `sample/`.

pub mod icons;
pub mod keys;
pub mod looks;
pub mod near;
pub mod settings;
pub mod skin;
pub mod tray;
mod window;
pub mod words;

pub use looks::{Heard, Looks, Plain, Sample};
pub use settings::{CardSize, Colour, Entry, Event, Kind, Line, Run, Settings, SkinCard, Value};
pub use tray::Tray;
