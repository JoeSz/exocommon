//! The keys of an entry of a menu. Slint knows them only in the menu bar; in all other menus they stand in the title: behind a tab, or in brackets as the
//! programs had it before ("Copy (Ctrl+C)"). The menu shows them in a column of their own.

use std::sync::atomic::{AtomicBool, Ordering};

static INSIDE: AtomicBool = AtomicBool::new(cfg!(windows));

/// The menus of this program are drawn inside its window, and not as windows of their own: so with "winit" (always on Windows), not with Qt. Slint does not tell which of the two it has
/// taken. A program that chooses winit on Linux says it here; then a menu is never higher than the window, and is scrolled.
pub fn inside() {
    INSIDE.store(true, Ordering::Relaxed);
}

#[doc(hidden)]
pub fn are_inside() -> bool {
    // (With slint-winit/ they have windows of their own on Windows; asked while such a menu opens, so it is known by then.)
    !exocommon_own_menus::are_windows() && (INSIDE.load(Ordering::Relaxed) || std::env::var("SLINT_BACKEND").is_ok_and(|name| name.starts_with("winit")))
}

const KEYS: [&str; 40] = [
    "ctrl", "strg", "alt", "altgr", "shift", "umschalt", "meta", "super", "win", "cmd", "del", "entf", "delete", "ins", "einfg", "insert", "enter", "return", "eingabe", "esc", "escape", "tab", "space", "szóköz", "leertaste", "leer", "home", "pos1",
    "end", "ende", "pgup", "pgdn", "pageup", "pagedown", "bild↑", "bild↓", "backspace", "print", "druck", "pause",
];

fn is_key(text: &str) -> bool {
    let one = |part: &str| {
        let small = part.trim().to_lowercase();
        KEYS.contains(&small.as_str()) || small.chars().count() == 1 || small.strip_prefix('f').and_then(|number| number.parse::<u8>().ok()).is_some_and(|number| (1..=24).contains(&number))
    };
    // ("(5)" is a number, and "(A)" could be anything: alone only what has a name.)
    let parts: Vec<&str> = text.split('+').collect();
    match parts.as_slice() {
        [alone] => alone.trim().chars().count() > 1 && one(alone),
        [.., "", ""] => parts[..parts.len() - 2].iter().all(|part| one(part)),
        _ => parts.iter().all(|part| one(part)),
    }
}

/// The name and the keys of an entry.
pub fn entry(title: &str) -> (&str, &str) {
    if let Some((name, keys)) = title.split_once('\t') {
        return (name.trim_end(), keys.trim());
    }
    let found = title.trim_end().strip_suffix(')').and_then(|rest| rest.rsplit_once('('));
    match found {
        Some((name, keys)) if !name.trim().is_empty() && is_key(keys) => (name.trim_end(), keys.trim()),
        _ => (title, ""),
    }
}

#[cfg(test)]
mod tests {
    use super::entry;

    #[test]
    fn keys_beside_the_name() {
        assert_eq!(entry("Large preview (F3)"), ("Large preview", "F3"));
        assert_eq!(entry("Másolás mappába… (Ctrl+Shift+C)"), ("Másolás mappába…", "Ctrl+Shift+C"));
        assert_eq!(entry("Größer (Strg++)"), ("Größer", "Strg++"));
        assert_eq!(entry("Open\tEnter"), ("Open", "Enter"));
        assert_eq!(entry("Lejátszás (Szóköz)"), ("Lejátszás", "Szóköz"));
        // Not everything in brackets is a key.
        for plain in ["Stars (5)", "Language (German)", "Copy (as text)", "(F3)", "Disk (C)", "Open", ""] {
            assert_eq!(entry(plain), (plain, ""), "{plain}");
        }
    }
}
