//! The icon beside the clock, the same in all Exo programs.
//!
//! A program says `export { ExoTray } from "@exo/tray.slint";` in its .slint file, switches the feature "system-tray" of Slint on, and writes
//! `exocommon::tray_icon!();` once. After that there is `ExoTrayIcon`.

use crate::looks::base64;
use crate::skin::Rgb;

/// What the user has chosen there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tray {
    /// A click on the icon, or "Open the window".
    Window,
    /// One of the program's own entries, by its key.
    Chosen(String),
    Quit,
}

/// One line of the menu. Without a key it only tells something.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub key: String,
    pub name: String,
}

impl Entry {
    pub fn new(key: &str, name: impl Into<String>) -> Entry {
        // (A menu shows one line, and not a whole question.)
        let name = name.into().split_whitespace().collect::<Vec<_>>().join(" ");
        let short = if name.chars().count() > 60 { name.chars().take(58).chain(['…']).collect() } else { name };
        Entry { key: key.to_owned(), name: short }
    }
}

/// A menu within the menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Submenu {
    pub name: String,
    pub entries: Vec<Entry>,
}

/// How the icon can look: in one colour as it fits to the taskbar, always light, always dark, or as the program itself. Nothing else changes it: not the skin, and not whether the windows are
/// light or dark. (For the settings file; the list is `Maker::tray_look`.)
pub const LOOKS: [&str; 4] = ["auto", "light", "dark", "colour"];

/// The icons in one colour; `lined` gives them theirs.
pub const VIEWER: &str = include_str!("../ui/icons/clock-viewer.svg");
pub const BROWSER: &str = include_str!("../ui/icons/clock-browser.svg");
pub const MOTION: &str = include_str!("../ui/icons/clock-motion.svg");

/// Whether the place beside the clock is dark now. It has a setting of its own in Windows and in KDE. `system`: whether the programs are dark, for a desktop that does not
/// tell it. A program asks now and then: the user can change it at any time.
pub fn on_dark(system: bool) -> bool {
    crate::panel::dark().unwrap_or(system)
}

/// The picture for the place beside the clock: the lines in light or dark, or the coloured one. `dark`: what [`on_dark`] says; only "auto" asks for it.
pub fn dressed(look: &str, dark: bool, line: &str, coloured: &str) -> String {
    let ink = match look {
        "colour" => return coloured.to_owned(),
        "light" => "#f2f2f2",
        "dark" => "#2b2e33",
        _ if dark => "#f2f2f2",
        _ => "#2b2e33",
    };
    line.replace("#444444", ink)
}

/// The icon of the program with a dot at its corner: something goes on, somebody waits.
pub fn dotted(svg: &str, dot: Option<Rgb>) -> String {
    let Some(dot) = dot else { return svg.to_owned() };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64"><image x="0" y="0" width="64" height="64" href="data:image/svg+xml;base64,{}"/><circle cx="49" cy="49" r="14" fill="{}" stroke="#ffffff" stroke-width="4"/></svg>"##,
        base64(svg.as_bytes()),
        dot.text()
    )
}

/// Whether this desktop has a place for such icons. Without one (GNOME without its extension) a window that only hides could not be found again: then the
/// program has to end with its window. Asked when the window is closed, because the panel can come and go.
#[cfg(target_os = "linux")]
pub fn place() -> bool {
    let ask = || -> zbus::Result<bool> {
        let bus = zbus::blocking::Connection::session()?;
        let name = "org.kde.StatusNotifierWatcher";
        let there: bool = bus.call_method(Some("org.freedesktop.DBus"), "/org/freedesktop/DBus", Some("org.freedesktop.DBus"), "NameHasOwner", &name)?.body().deserialize()?;
        if !there {
            return Ok(false);
        }
        let host = bus.call_method(Some(name), "/StatusNotifierWatcher", Some("org.freedesktop.DBus.Properties"), "Get", &(name, "IsStatusNotifierHostRegistered"))?;
        host.body().deserialize::<zbus::zvariant::Value>()?.try_into().map_err(zbus::Error::from)
    };
    ask().unwrap_or(false)
}

/// Windows and the Mac always have one.
#[cfg(not(target_os = "linux"))]
pub fn place() -> bool {
    true
}

/// Makes `ExoTrayIcon` for a program that exports `ExoTray`.
///
/// ```ignore
/// let mut icon = ExoTrayIcon::new("ExoAgent", language, |what| match what { Tray::Window => .., Tray::Chosen(key) => .., Tray::Quit => .. });
/// icon.show(settings.tray, picture)?;
/// icon.entries(vec![Entry::new("new", "New chat")]);
/// ```
#[macro_export]
macro_rules! tray_icon {
    () => {
        pub struct ExoTrayIcon {
            icon: Option<ExoTray>,
            program: &'static str,
            language: usize,
            tell: ::std::rc::Rc<dyn Fn($crate::Tray)>,
            entries: ::std::rc::Rc<::std::cell::RefCell<Vec<$crate::tray::Entry>>>,
            menus: ::std::rc::Rc<::std::cell::RefCell<Vec<$crate::tray::Submenu>>>,
            now: String,
        }

        #[allow(dead_code)]
        impl ExoTrayIcon {
            /// `tell` hears what the user has chosen. `language`: "en", "de", "hu".
            pub fn new(program: &'static str, language: &str, tell: impl Fn($crate::Tray) + 'static) -> ExoTrayIcon {
                ExoTrayIcon { icon: None, program, language: $crate::words::language(language), tell: ::std::rc::Rc::new(tell), entries: Default::default(), menus: Default::default(), now: String::new() }
            }

            /// As the settings say; `picture` is the icon that the user has chosen for the program.
            pub fn show(&mut self, on: bool, picture: ::slint::Image) -> Result<(), ::slint::PlatformError> {
                if !on {
                    self.icon = None;
                    return Ok(());
                }
                if self.icon.is_none() {
                    let icon = ExoTray::new()?;
                    icon.set_program(self.program.into());
                    let (tell, entries, menus) = (self.tell.clone(), self.entries.clone(), self.menus.clone());
                    icon.on_chosen(move |menu, at| {
                        let at = at.max(0) as usize;
                        let entry = if menu < 0 { entries.borrow().get(at).cloned() } else { menus.borrow().get(menu as usize).and_then(|menu| menu.entries.get(at).cloned()) };
                        let key = entry.map(|entry| entry.key).filter(|key| !key.is_empty());
                        if let Some(key) = key {
                            tell($crate::Tray::Chosen(key));
                        }
                    });
                    let tell = self.tell.clone();
                    icon.on_come(move || tell($crate::Tray::Window));
                    let tell = self.tell.clone();
                    icon.on_quit(move || tell($crate::Tray::Quit));
                    self.icon = Some(icon);
                }
                self.fill();
                if let Some(icon) = &self.icon {
                    icon.set_picture(picture);
                }
                Ok(())
            }

            pub fn is_shown(&self) -> bool {
                self.icon.is_some()
            }

            pub fn language(&mut self, language: &str) {
                let language = $crate::words::language(language);
                if self.language != language {
                    self.language = language;
                    self.fill();
                }
            }

            /// The program's own part of the menu, above "Open the window" and "Quit".
            pub fn entries(&mut self, entries: Vec<$crate::tray::Entry>) {
                if *self.entries.borrow() != entries {
                    *self.entries.borrow_mut() = entries;
                    self.fill();
                }
            }

            /// Menus within the menu, below the entries.
            pub fn menus(&mut self, menus: Vec<$crate::tray::Submenu>) {
                if *self.menus.borrow() != menus {
                    *self.menus.borrow_mut() = menus;
                    self.fill();
                }
            }

            /// What goes on; shown when the mouse is over the icon.
            pub fn now(&mut self, text: &str) {
                if self.now != text {
                    self.now = text.to_owned();
                    self.fill();
                }
            }

            fn fill(&self) {
                let Some(icon) = &self.icon else { return };
                let (show, quit) = $crate::words::tray(self.language);
                icon.set_show_text(show.into());
                icon.set_quit_text(quit.into());
                icon.set_now(self.now.as_str().into());
                let entries = |all: &[$crate::tray::Entry]| ::slint::ModelRc::new(::slint::VecModel::from(all.iter().map(|entry| ExoTrayEntry { name: entry.name.as_str().into(), enabled: !entry.key.is_empty() }).collect::<Vec<_>>()));
                icon.set_entries(entries(&self.entries.borrow()));
                let menus: Vec<ExoTrayMenu> = self.menus.borrow().iter().map(|menu| ExoTrayMenu { name: menu.name.as_str().into(), entries: entries(&menu.entries) }).collect();
                icon.set_menus(::slint::ModelRc::new(::slint::VecModel::from(menus)));
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_line_each() {
        assert_eq!(Entry::new("a", "Two\n lines").name, "Two lines");
        let long = Entry::new("a", "x".repeat(200)).name;
        assert!(long.chars().count() < 61 && long.ends_with('…'));
    }

    #[test]
    fn in_one_colour() {
        for line in [VIEWER, BROWSER, MOTION] {
            assert!(line.contains("#444444"));
            assert!(dressed("auto", true, line, "own").contains("#f2f2f2") && dressed("auto", false, line, "own").contains("#2b2e33"));
            assert!(dressed("light", false, line, "own").contains("#f2f2f2") && dressed("dark", true, line, "own").contains("#2b2e33"));
            assert_eq!(dressed("colour", true, line, "own"), "own");
        }
    }

    #[test]
    fn a_dot_on_the_icon() {
        let plain = "<svg xmlns=\"http://www.w3.org/2000/svg\"/>";
        assert_eq!(dotted(plain, None), plain);
        let dotted = dotted(plain, Some(Rgb([240, 160, 32])));
        assert!(dotted.contains("#f0a020") && dotted.contains("base64,"), "{dotted}");
    }
}
