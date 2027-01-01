//! The texts that belong to the window itself. (Those of the settings come from the program, translated already.)

/// In the order of the languages: English, German, Hungarian.
pub struct Words {
    pub search: [&'static str; 3],
    pub nothing: [&'static str; 3],
    pub cancel: [&'static str; 3],
    pub ok: [&'static str; 3],
    pub browse: [&'static str; 3],
    pub cut: [&'static str; 3],
    pub copy: [&'static str; 3],
    pub paste: [&'static str; 3],
    pub select_all: [&'static str; 3],
    pub all_back: [&'static str; 3],
    pub back: [&'static str; 3],
    pub change: [&'static str; 3],
    pub press: [&'static str; 3],
    pub no_key: [&'static str; 3],
    pub take_away: [&'static str; 3],
    pub close: [&'static str; 3],
    pub more: [&'static str; 3],
    pub drag: [&'static str; 3],
    pub below: [&'static str; 3],
    pub add_folder: [&'static str; 3],
    pub remove: [&'static str; 3],
    pub usual: [&'static str; 3],
    pub reveal: [&'static str; 3],
    pub add_line: [&'static str; 3],
    pub add_row: [&'static str; 3],
}

pub const WORDS: Words = Words {
    search: ["Search", "Suchen", "Keresés"],
    nothing: ["Nothing found.", "Nichts gefunden.", "Nincs találat."],
    cancel: ["Cancel", "Abbrechen", "Mégse"],
    ok: ["OK", "OK", "OK"],
    browse: ["Browse", "Durchsuchen", "Tallózás"],
    cut: ["Cut", "Ausschneiden", "Kivágás"],
    copy: ["Copy", "Kopieren", "Másolás"],
    paste: ["Paste", "Einfügen", "Beillesztés"],
    select_all: ["Select all", "Alles auswählen", "Mindent kijelöl"],
    all_back: ["All back", "Alle zurück", "Mind vissza"],
    back: ["Back to the colour of the skin", "Zurück zur Farbe des Skins", "Vissza a skin színére"],
    change: ["Change", "Ändern", "Módosítás"],
    press: ["Press the new key …", "Neue Taste drücken …", "Nyomd le az új billentyűt …"],
    no_key: ["No key", "Keine Taste", "Nincs billentyű"],
    take_away: ["Take this key away", "Diese Taste entfernen", "Billentyű törlése"],
    close: ["Close", "Schließen", "Bezárás"],
    more: ["More", "Mehr", "További lehetőségek"],
    drag: ["Drag to another place", "An eine andere Stelle ziehen", "Húzd máshová"],
    below: ["Show or hide the pages below", "Unterseiten zeigen oder ausblenden", "Az alatta lévő lapok mutatása vagy elrejtése"],
    add_folder: ["Add a folder …", "Ordner hinzufügen …", "Mappa hozzáadása …"],
    remove: ["Remove", "Entfernen", "Eltávolítás"],
    usual: ["Back to the usual value", "Zurück zum üblichen Wert", "Vissza az alapértékre"],
    reveal: ["Show", "Anzeigen", "Megmutatás"],
    add_line: ["Add a line", "Linie hinzufügen", "Vonal hozzáadása"],
    add_row: ["Add", "Hinzufügen", "Hozzáadás"],
};

/// The pages that several programs have: they are called the same everywhere, and have the same icon. In the order in which they should stand; the program's own
/// pages come between "view" and "plugins".
const PAGES: [(&str, [&str; 3], &str); 9] = [
    ("general", ["General", "Allgemein", "Általános"], "general"), ("appearance", ["Appearance", "Darstellung", "Megjelenés"], "look"), ("view", ["View", "Ansicht", "Nézet"], "view"),
    ("favourites", ["Favourite folders", "Lieblingsordner", "Kedvenc mappák"], "favourites"), ("programs", ["Programs", "Programme", "Programok"], "programs"), ("system", ["System", "System", "Rendszer"], "system"),
    ("plugins", ["Plugins", "Erweiterungen", "Bővítmények"], "plugins"), ("storage", ["Storage", "Speicherorte", "Tárolás"], "folder"), ("status", ["Status", "Status", "Állapot"], "status"),
];

/// The name of a page that several programs have, and its icon.
pub fn page(key: &str, language: usize) -> Option<(&'static str, &'static str)> {
    PAGES.iter().find(|(name, ..)| *name == key).map(|(_, names, icon)| (names[language], *icon))
}

/// The last two entries in the menu of the icon beside the clock.
pub fn tray(language: usize) -> (&'static str, &'static str) {
    [("Open the window", "Quit"), ("Fenster öffnen", "Beenden"), ("Ablak megnyitása", "Kilépés")][language]
}

/// The two switches for it, each with its explanation.
pub(crate) const TRAY: [[&str; 3]; 4] = [
    ["Icon beside the clock", "Symbol neben der Uhr", "Ikon az óra mellett"],
    ["With a small menu. Some desktops (GNOME) need an extension for it.", "Mit einem kleinen Menü. Manche Desktops (GNOME) brauchen dafür eine Erweiterung.", "Kis menüvel. Egyes asztali környezetekhez (GNOME) bővítmény kell hozzá."],
    ["The program stays there when its window is closed", "Das Programm bleibt dort, wenn sein Fenster geschlossen wird", "Bezárt ablaknál ott marad a program"],
    ["Off: it ends with its window.", "Aus: Es endet mit seinem Fenster.", "Kikapcsolva az ablakkal együtt kilép."],
];

pub(crate) const TRAY_LOOK: [[&str; 3]; 2] = [
    ["Colour of that icon", "Farbe dieses Symbols", "Ennek az ikonnak a színe"],
    ["Only for this icon: the skin, and light or dark in the program, do not change it.", "Nur für dieses Symbol: Der Skin und hell oder dunkel im Programm ändern es nicht.", "Csak erre az ikonra vonatkozik: a skin és a program világos vagy sötét beállítása nem hat rá."],
];
pub(crate) const TRAY_LOOKS: [[&str; 3]; 4] = [
    ["One colour, fits to the taskbar", "Einfarbig, passend zur Taskleiste", "Egyszínű, a tálcához igazodik"],
    ["Light, for a dark taskbar", "Hell, für eine dunkle Taskleiste", "Világos, sötét tálcához"],
    ["Dark, for a light taskbar", "Dunkel, für eine helle Taskleiste", "Sötét, világos tálcához"],
    ["Coloured", "Farbig", "Színes"],
];
pub(crate) const LETTERS: [[&str; 3]; 2] = [
    ["Letters", "Schrift", "Betűk"],
    ["Texts, buttons and menus.", "Texte, Knöpfe und Menüs.", "Szövegek, gombok és menük."],
];
pub(crate) const WINDOWS: [[&str; 3]; 3] = [
    ["Several windows at once", "Mehrere Fenster gleichzeitig", "Több ablak egyszerre"],
    ["Off: a new start opens in the window that is there.", "Aus: Ein neuer Start öffnet sich im vorhandenen Fenster.", "Kikapcsolva az új indítás a meglévő ablakban nyílik meg."],
    ["With the icon beside the clock there is always one window: it comes up from there.", "Mit dem Symbol neben der Uhr gibt es immer ein Fenster: Es kommt von dort hervor.", "Az óra melletti ikonnal mindig egy ablak van: onnan jön elő."],
];

/// Of the page about the looks.
pub(crate) const GENERAL: [&str; 3] = ["General", "Allgemein", "Általános"];
pub(crate) const SCHEME: [&str; 3] = ["Light or dark", "Hell oder dunkel", "Világos vagy sötét"];
pub(crate) const SCHEMES: [[&str; 3]; 3] = [["Like the system", "Wie das System", "Mint a rendszer"], ["Light", "Hell", "Világos"], ["Dark", "Dunkel", "Sötét"]];
pub(crate) const LANGUAGE: [&str; 3] = ["Language", "Sprache", "Nyelv"];
/// Of something that takes long: paused, done, stuck.
pub(crate) const STATES: [[&str; 3]; 3] = [["Paused", "Angehalten", "Szünetel"], ["Done", "Fertig", "Kész"], ["Stuck", "Unterbrochen", "Megakadt"]];
pub(crate) const ICONS: [&str; 3] = ["Icons", "Symbole", "Ikonok"];
pub(crate) const ICONS_WHAT: [&str; 3] = [
    "Those of the skin, or of any other one. The colours stay.",
    "Die des Skins oder eines beliebigen anderen. Die Farben bleiben.",
    "A skin sajátja, vagy bármelyik másiké. A színek maradnak.",
];
pub(crate) const ICONS_OF_SKIN: [&str; 3] = ["Like the skin", "Wie der Skin", "Mint a skin"];
pub(crate) const COLOURS: [&str; 3] = ["Colours of this skin", "Farben dieses Skins", "A skin színei"];
pub(crate) const COLOURS_WHAT: [&str; 3] = [
    "Click on one to change it, at any time. Each skin remembers its own, light and dark separately.",
    "Ein Klick darauf ändert sie, jederzeit. Jeder Skin merkt sich seine eigenen, hell und dunkel getrennt.",
    "Kattints rá, és bármikor átírhatod. Minden skin megjegyzi a sajátját, világosban és sötétben külön.",
];
pub(crate) const ALWAYS: [[&str; 3]; 2] = [["This skin is always light.", "Dieser Skin ist immer hell.", "Ez a skin mindig világos."], ["This skin is always dark.", "Dieser Skin ist immer dunkel.", "Ez a skin mindig sötét."]];
pub(crate) const TOO_NEW: [&str; 3] = ["made for a newer version of this program", "für eine neuere Version dieses Programms gemacht", "a program újabb verziójához készült"];
/// A value in look.toml that there is not, and one that is no number between these two.
pub(crate) const NO_SUCH_MEASURE: [&str; 3] = ["there is no such value", "diesen Wert gibt es nicht", "ilyen érték nincs"];
pub(crate) const NO_NAME: [&str; 3] = ["has to be a name in quotation marks", "muss ein Name in Anführungszeichen sein", "idézőjelek közötti név kell"];
pub(crate) const MEASURE_BETWEEN: [&str; 3] = ["has to be a number between {} and {}", "muss eine Zahl zwischen {} und {} sein", "{} és {} közötti szám kell"];
pub(crate) const MORE_SKINS: [&str; 3] = ["More skins", "Weitere Skins", "További skinek"];
pub(crate) const MORE_SKINS_WHAT: [&str; 3] = ["Put them into this folder, each as a folder or a zip file with a skin.toml:", "Legen Sie sie in diesen Ordner, jeweils als Ordner oder Zip-Datei mit einer skin.toml:", "Ebbe a mappába tedd őket, mappaként vagy zip fájlként, bennük egy skin.toml:"];
pub(crate) const OPEN_FOLDER: [&str; 3] = ["Open folder", "Ordner öffnen", "Mappa megnyitása"];
pub(crate) const LOOK_AGAIN: [&str; 3] = ["Look again", "Neu einlesen", "Újraolvasás"];
/// In the order of `Colors::all` in skin.rs. (What the last one is for, only the program knows: `Looks::canvas`.)
pub(crate) const PARTS: [[&str; 3]; 6] = [
    ["Window", "Fenster", "Ablak"], ["Text", "Text", "Szöveg"], ["Fields", "Felder", "Mezők"], ["Buttons", "Knöpfe", "Gombok"], ["Accent", "Akzent", "Kiemelés"], ["Lines", "Linien", "Vonalak"],
];

/// The name of a part of a skin, by its place in `Colors::all`.
pub fn part(at: usize, language: usize) -> &'static str {
    PARTS.get(at).map_or("", |names| names[language])
}

/// How it is with something that takes long; empty while it goes on.
pub fn state(state: usize, language: usize) -> &'static str {
    state.checked_sub(1).and_then(|at| STATES.get(at)).map_or("", |names| names[language])
}

/// "de", "hu" and what begins like that ("de_AT"); everything else is English.
pub fn language(code: &str) -> usize {
    match code.get(..2) {
        Some("de") => 1,
        Some("hu") => 2,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn pages_of_all_programs() {
        assert_eq!((super::page("status", 2), super::page("rules", 0)), (Some(("Állapot", "status")), None));
        assert!(super::PAGES.iter().all(|(.., icon)| crate::icons::icon(icon).is_some()));
    }

    #[test]
    fn which_language() {
        assert_eq!(["de", "hu_HU.UTF-8", "en", "", "d", "é"].map(super::language), [1, 2, 0, 0, 0, 0]);
    }
}
