//! Keys as text: "Ctrl+Shift+N" in the settings file, and as it is written on keyboards. (First made for ExoMotion.)

/// Keys without a letter of their own: how Slint gives them (`slint::platform::Key`), and their names.
const NAMED: [(char, &str); 27] = [
    ('\u{f702}', "Left"), ('\u{f703}', "Right"), ('\u{f700}', "Up"), ('\u{f701}', "Down"), ('\u{1b}', "Esc"), ('\n', "Enter"), ('\t', "Tab"), ('\u{8}', "Backspace"), ('\u{7f}', "Delete"),
    ('\u{f727}', "Insert"), ('\u{f729}', "Home"), ('\u{f72b}', "End"), ('\u{f72c}', "PageUp"), ('\u{f72d}', "PageDown"), ('\u{f704}', "F1"), ('\u{f705}', "F2"), ('\u{f706}', "F3"), ('\u{f707}', "F4"),
    ('\u{f708}', "F5"), ('\u{f709}', "F6"), ('\u{f70a}', "F7"), ('\u{f70b}', "F8"), ('\u{f70c}', "F9"), ('\u{f70d}', "F10"), ('\u{f70e}', "F11"), ('\u{f70f}', "F12"), (' ', "Space"),
];

/// "Ctrl+Shift+N" for what was pressed. None: nothing that could be a shortcut, such as Ctrl alone.
pub fn name(text: &str, control: bool, alt: bool, shift: bool, meta: bool) -> Option<String> {
    let mut letters = text.chars();
    let letter = letters.next().filter(|_| letters.next().is_none())?;
    let (key, shift) = if let Some((_, name)) = NAMED.iter().find(|(own, _)| *own == letter) {
        ((*name).to_owned(), shift)
    } else {
        // (The other special keys of Slint are among the letters for private use, or control letters.)
        if letter.is_control() || letter.is_whitespace() || ('\u{e000}'..='\u{f8ff}').contains(&letter) {
            return None;
        }
        // Where + and = lie depends on the keyboard: the sign counts, not whether Shift was needed for it.
        (letter.to_uppercase().collect(), shift && letter.is_alphabetic())
    };
    let before: String = [(meta, "Meta+"), (control, "Ctrl+"), (shift, "Shift+"), (alt, "Alt+")].into_iter().filter(|(held, _)| *held).map(|(_, name)| name).collect();
    Some(before + &key)
}

/// As it is written on keyboards in this language. Several of them stand beside each other as "Ctrl+Y, Ctrl+S".
pub fn shown(keys: &str, language: usize) -> String {
    keys.split(", ").map(|key| one(key, language)).collect::<Vec<_>>().join(", ")
}

fn one(key: &str, language: usize) -> String {
    let (mut rest, mut text) = (key, String::new());
    for (name, german) in [("Meta+", "Meta+"), ("Ctrl+", "Strg+"), ("Shift+", "Umschalt+"), ("Alt+", "Alt+")] {
        if let Some(after) = rest.strip_prefix(name).filter(|after| !after.is_empty()) {
            text += if language == 1 { german } else { name };
            rest = after;
        }
    }
    text + match (rest, language) {
        ("Left", _) => "←",
        ("Right", _) => "→",
        ("Up", _) => "↑",
        ("Down", _) => "↓",
        ("Space", 2) => "Szóköz",
        ("Space", 1) => "Leertaste",
        ("Delete", 1) => "Entf",
        ("Insert", 1) => "Einfg",
        ("Home", 1) => "Pos1",
        ("End", 1) => "Ende",
        ("PageUp", 1) => "Bild↑",
        ("PageDown", 1) => "Bild↓",
        ("Backspace", 1) => "Rücktaste",
        ("PageUp", _) => "Page Up",
        ("PageDown", _) => "Page Down",
        (other, _) => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_of_keys() {
        for (text, held, wanted) in [("n", (true, false, true, false), Some("Ctrl+Shift+N")), ("+", (true, false, true, false), Some("Ctrl++")), ("\u{f702}", (false, true, false, false), Some("Alt+Left")), (" ", (false, false, false, true), Some("Meta+Space")),
            ("\u{11}", (true, false, false, false), None), ("\u{f7f1}", (false, false, false, false), None), ("", (true, false, false, false), None), ("é", (false, false, false, false), Some("É"))] {
            assert_eq!(name(text, held.0, held.1, held.2, held.3).as_deref(), wanted, "{text:?}");
        }
        assert_eq!((shown("Ctrl+Shift+Left, Space", 1), shown("Ctrl++, Ctrl+,", 2), shown("", 0)), ("Strg+Umschalt+←, Leertaste".to_owned(), "Ctrl++, Ctrl+,".to_owned(), String::new()));
    }
}
