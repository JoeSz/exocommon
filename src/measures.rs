//! The measures of the common look: how round, how high, what shadow. They stand in `skins/look.toml`, not in the programs, so that nothing has to be compiled to
//! change one. That file is also built in: without it, and for each line that is missing or wrong in it, that value counts.

use std::path::{Path, PathBuf};
use std::sync::RwLock;

/// The file with the measures, beside the skins.
pub const FILE: &str = "look.toml";
const USUAL: &str = include_str!("../skins/look.toml");

/// Something in the file that cannot be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wrong {
    /// The whole file: what TOML says about it, in English.
    File(String),
    /// "menu.rund": there is no such value.
    Unknown(String),
    /// "menu.round": it is no number, or not between these two.
    Beyond(String, String, String),
    /// The font: it has to be a name in quotation marks.
    NoText(String),
}

macro_rules! measures {
    ($($field:ident = $name:literal, $least:literal ..= $most:literal;)*) => {
        #[derive(Debug, Clone, PartialEq)]
        pub struct Measures {
            /// Of all letters. Empty: that of the system.
            pub font: String,
            $(pub $field: f32,)*
        }

        /// The name in the file, and between which values it has to be.
        const NAMES: &[(&str, f32, f32)] = &[$(($name, $least as f32, $most as f32),)*];

        impl Measures {
            const NONE: Measures = Measures { font: String::new(), $($field: 0.0,)* };

            fn all(&mut self) -> Vec<&mut f32> {
                vec![$(&mut self.$field,)*]
            }
        }

        /// Carries them over into the struct of the same name that Slint has made in the program.
        #[doc(hidden)]
        #[macro_export]
        macro_rules! __exo_measures {
            () => {{
                let now = $crate::measures::now();
                ExoMeasures { font: now.font.as_str().into(), $($field: now.$field,)* }
            }};
        }
    };
}

measures! {
    letters_beside = "letters.beside", 0 ..= 8;
    letters_line_height = "letters.line-height", 0.8 ..= 2;
    colour_quiet_light = "colour.quiet-light", 20 ..= 100;
    colour_quiet_dark = "colour.quiet-dark", 20 ..= 100;
    colour_line_light = "colour.line-light", 0 ..= 100;
    colour_line_dark = "colour.line-dark", 0 ..= 100;
    button_letters = "button.letters", -4 ..= 8;
    button_row = "button.row", 1.2 ..= 4;
    button_round = "button.round", 0 ..= 30;
    button_strength = "button.strength", 0 ..= 60;
    button_pointed = "button.pointed", 0 ..= 60;
    field_letters = "field.letters", -4 ..= 8;
    field_row = "field.row", 1.2 ..= 4;
    field_round = "field.round", 0 ..= 30;
    field_strength = "field.strength", 0 ..= 60;
    menu_letters = "menu.letters", -4 ..= 8;
    menu_row = "menu.row", 1.2 ..= 4;
    menu_round = "menu.round", 0 ..= 30;
    menu_entry_round = "menu.entry-round", 0 ..= 30;
    menu_padding = "menu.padding", 0 ..= 30;
    menu_least_width = "menu.least-width", 0 ..= 600;
    menu_overlap = "menu.overlap", 0 ..= 60;
    menu_lighter_dark = "menu.lighter-dark", 0 ..= 50;
    menu_lighter_light = "menu.lighter-light", 0 ..= 100;
    menu_edge = "menu.edge", 0 ..= 100;
    menu_chosen = "menu.chosen", 0 ..= 100;
    menu_shadow_blur = "menu.shadow-blur", 0 ..= 60;
    menu_shadow_right = "menu.shadow-right", 0 ..= 20;
    menu_shadow_down = "menu.shadow-down", 0 ..= 30;
    menu_shadow_light = "menu.shadow-light", 0 ..= 100;
    menu_shadow_dark = "menu.shadow-dark", 0 ..= 100;
    page_heading = "page.heading", 0.8 ..= 2;
    page_note = "page.note", 0.6 ..= 1.2;
    page_gap = "page.gap", 0 ..= 30;
    page_round = "page.round", 0 ..= 30;
    side_letters = "side.letters", -4 ..= 8;
    side_row = "side.row", 1.2 ..= 4;
    side_round = "side.round", 0 ..= 30;
    tip_letters = "tip.letters", -4 ..= 8;
    tip_round = "tip.round", 0 ..= 30;
    tip_strength = "tip.strength", 0 ..= 60;
    message_letters = "message.letters", -4 ..= 8;
    message_row = "message.row", 1.2 ..= 6;
    message_round = "message.round", 0 ..= 40;
    message_shadow_blur = "message.shadow-blur", 0 ..= 60;
    message_shadow_down = "message.shadow-down", 0 ..= 30;
    message_shadow_light = "message.shadow-light", 0 ..= 100;
    message_shadow_dark = "message.shadow-dark", 0 ..= 100;
    bar_row = "bar.row", 1.2 ..= 4;
    bar_icon = "bar.icon", 0.8 ..= 3;
    bar_gap = "bar.gap", 0 ..= 30;
    bar_round = "bar.round", 0 ..= 30;
    bar_chosen = "bar.chosen", 0 ..= 60;
    bar_pointed = "bar.pointed", 0 ..= 60;
    tab_letters = "tab.letters", -4 ..= 8;
    tab_row = "tab.row", 1.2 ..= 4;
    tab_round = "tab.round", 0 ..= 30;
    tab_chosen = "tab.chosen", 0 ..= 60;
    tab_pointed = "tab.pointed", 0 ..= 60;
    row_letters = "row.letters", -4 ..= 8;
    row_row = "row.row", 1.2 ..= 4;
    row_round = "row.round", 0 ..= 30;
    row_deeper = "row.deeper", 0 ..= 60;
    row_chosen = "row.chosen", 0 ..= 60;
    row_pointed = "row.pointed", 0 ..= 60;
    panel_strength = "panel.strength", 0 ..= 60;
    panel_round = "panel.round", 0 ..= 30;
    panel_padding = "panel.padding", 0 ..= 40;
    card_strength = "card.strength", 0 ..= 60;
    card_edge = "card.edge", 0 ..= 100;
    card_round = "card.round", 0 ..= 40;
    card_padding = "card.padding", 0 ..= 40;
    card_shadow_blur = "card.shadow-blur", 0 ..= 60;
    card_shadow_right = "card.shadow-right", 0 ..= 20;
    card_shadow_down = "card.shadow-down", 0 ..= 30;
    card_shadow_light = "card.shadow-light", 0 ..= 100;
    card_shadow_dark = "card.shadow-dark", 0 ..= 100;
}

/// The one value that is no number.
const FONT: &str = "letters.font";

/// What stands in one file.
#[derive(Default)]
struct Given {
    /// It is the file of the programs: `usual = true`.
    usual: bool,
    font: Option<String>,
    /// By their place in `NAMES`.
    values: Vec<(usize, f32)>,
    wrong: Vec<Wrong>,
}

fn read(text: &str) -> Given {
    let table: toml::Table = match toml::from_str(text) {
        Ok(table) => table,
        Err(err) => return Given { wrong: vec![Wrong::File(err.message().to_owned())], ..Given::default() },
    };
    let Given { mut usual, mut font, mut values, mut wrong } = Given::default();
    for (group, inside) in &table {
        if let (true, Some(yes)) = (group == "usual", inside.as_bool()) {
            usual = yes;
            continue;
        }
        let Some(inside) = inside.as_table() else {
            wrong.push(Wrong::Unknown(group.clone()));
            continue;
        };
        for (key, value) in inside {
            let name = format!("{group}.{key}");
            if name == FONT {
                match value.as_str() {
                    Some(text) => font = Some(text.trim().to_owned()),
                    None => wrong.push(Wrong::NoText(name)),
                }
                continue;
            }
            let Some(at) = NAMES.iter().position(|(one, ..)| *one == name) else {
                wrong.push(Wrong::Unknown(name));
                continue;
            };
            let (_, least, most) = NAMES[at];
            match value.as_float().or(value.as_integer().map(|number| number as f64)).map(|number| number as f32) {
                Some(number) if (least..=most).contains(&number) => values.push((at, number)),
                _ => wrong.push(Wrong::Beyond(name, least.to_string(), most.to_string())),
            }
        }
    }
    Given { usual, font, values, wrong }
}

/// What the programs have in them.
pub fn usual() -> Measures {
    let mut usual = Measures::NONE;
    for (at, value) in read(USUAL).values {
        *usual.all()[at] = value;
    }
    usual
}

/// The values that count: first those of the user, out of the file in one of these folders (the first folder that has one); then those of the chosen skin (where its file
/// is, and what stands in it); then the usual ones. The file that lies beside a program says itself that it only repeats the usual ones (`usual = true`): of such a one only
/// that counts which was changed in it, so it does not matter in which order the folders come, and a skin can still change everything else.
pub fn open(folders: &[PathBuf], skin: Option<(PathBuf, String)>) -> (Measures, Vec<(PathBuf, Wrong)>) {
    let (mut all, mut wrong) = (usual(), vec![]);
    let known: Vec<f32> = usual().all().into_iter().map(|one| *one).collect();
    let mut taken = vec![false; NAMES.len()];
    let mut named = false;
    let mut files = vec![];
    for file in folders.iter().map(|folder| folder.join(FILE)) {
        match text_of(&file) {
            Ok(Some(text)) => files.push((file, text)),
            Ok(None) => {}
            Err(why) => wrong.push((file, Wrong::File(why))),
        }
    }
    for (file, text) in files.into_iter().chain(skin) {
        let Given { usual, font, values, wrong: bad } = read(&text);
        if let Some(font) = font.filter(|font| !named && !(usual && font.is_empty())) {
            all.font = font;
            named = true;
        }
        for (at, value) in values {
            if !taken[at] && !(usual && value == known[at]) {
                *all.all()[at] = value;
                taken[at] = true;
            }
        }
        wrong.extend(bad.into_iter().map(|one| (file.clone(), one)));
    }
    (all, wrong)
}

/// None: there is no such file, and that is all right.
fn text_of(file: &Path) -> Result<Option<String>, String> {
    match std::fs::read_to_string(file) {
        Ok(text) => Ok(Some(text)),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err.to_string()),
    }
}

static NOW: RwLock<Option<Measures>> = RwLock::new(None);

/// Those that all windows of the program use: what `Looks` has read last.
pub fn now() -> Measures {
    NOW.read().ok().and_then(|now| now.clone()).unwrap_or_else(usual)
}

pub(crate) fn set(measures: Measures) {
    if let Ok(mut now) = NOW.write() {
        *now = Some(measures);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_is_whole() {
        let Given { values, wrong, .. } = read(USUAL);
        assert_eq!(wrong, []);
        let missing: Vec<&str> = NAMES.iter().enumerate().filter(|(at, _)| !values.iter().any(|(one, _)| one == at)).map(|(_, name)| name.0).collect();
        assert!(missing.is_empty(), "{missing:?}");
        assert_eq!((usual().button_row, usual().menu_round, usual().message_shadow_dark, usual().font.as_str()), (2.0, 8.0, 38.0, ""));
    }

    /// A window that nobody has dressed yet looks the same: the values in the .slint file are those of this one.
    #[test]
    fn the_window_has_the_same() {
        let slint = include_str!("../ui/menu_colors.slint");
        let given = slint.split("measures: {").nth(1).and_then(|rest| rest.split('}').next()).expect("its values");
        let given: Vec<f32> = given.split(',').filter_map(|one| one.split_once(':')).filter(|(name, _)| name.trim() != "font").map(|(_, value)| value.trim().trim_end_matches("px").parse().expect("a number")).collect();
        assert_eq!(given, usual().all().into_iter().map(|one| *one).collect::<Vec<_>>());
    }

    #[test]
    fn what_the_user_has_changed_counts() {
        let folder = std::env::temp_dir().join(format!("exo-measures-{}", std::process::id()));
        let (ours, theirs) = (folder.join("ours"), folder.join("theirs"));
        for one in [&ours, &theirs] {
            std::fs::create_dir_all(one).unwrap();
        }
        assert_eq!(open(&[ours.clone(), theirs.clone()], None), (usual(), vec![]), "no file at all");
        std::fs::write(ours.join(FILE), USUAL).unwrap();
        std::fs::write(theirs.join(FILE), "[letters]\nfont = \"Inter\"\n[menu]\nround = 0\nshadow-blur = 99\nrund = 3\n").unwrap();
        for folders in [[ours.clone(), theirs.clone()], [theirs.clone(), ours.clone()]] {
            let (all, wrong) = open(&folders, None);
            assert_eq!((all.menu_round, all.menu_shadow_blur, all.menu_entry_round, all.font.as_str()), (0.0, 8.0, 6.0, "Inter"));
            assert_eq!(wrong.iter().map(|(_, one)| one.clone()).collect::<Vec<_>>(), [Wrong::Unknown("menu.rund".into()), Wrong::Beyond("menu.shadow-blur".into(), "0".into(), "60".into())]);
        }
        // The skin: below what the user wants, and above the usual ones. (He can also want exactly the usual one.)
        std::fs::write(theirs.join(FILE), "[menu]\nround = 8\npadding = 9\n").unwrap();
        let skin = || Some((PathBuf::from("bold/look.toml"), "[menu]\nround = 0\npadding = 1\n[button]\nround = 0\nletter = 1\n".to_owned()));
        for folders in [[ours.clone(), theirs.clone()], [theirs.clone(), ours.clone()]] {
            let (all, wrong) = open(&folders, skin());
            assert_eq!((all.menu_round, all.menu_padding, all.button_round, all.field_round), (8.0, 9.0, 0.0, 6.0));
            assert_eq!(wrong, [(PathBuf::from("bold/look.toml"), Wrong::Unknown("button.letter".into()))]);
        }
        std::fs::write(theirs.join(FILE), "[menu\n").unwrap();
        let (all, wrong) = open(&[theirs, ours], None);
        assert!(all == usual() && matches!(wrong[..], [(_, Wrong::File(_))]));
        std::fs::remove_dir_all(folder).unwrap();
    }
}
