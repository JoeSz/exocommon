//! Light or dark, the skins and the colours that the user has changed: what every program does with them, once. The program keeps `scheme`, `skin` and `own` in
//! its settings file, and paints itself with [`Looks::colors`].

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::measures::{self, Wrong};
use crate::settings::{CardSize, Colour, Event, Maker, Settings, SkinCard, Value};
use crate::skin::{self, Colors, OwnColors, Problem, Rgb, Skin};
use crate::words;

/// For the small picture of the look without a skin, if that is the look of the system.
const NEUTRAL: [[u32; 5]; 2] = [[0xf2f3f5, 0x1e2229, 0xffffff, 0xfafbfc, 0x456da7], [0x1e2128, 0xe6e8ec, 0x14161b, 0x2a2e37, 0x6aa6ff]];

/// A look that is no skin: the program's own colours, or those of the system.
#[derive(Debug, Clone)]
pub struct Plain {
    /// As it stands in the file for "skin".
    pub id: String,
    pub name: String,
    /// Light and dark. None: those of the system.
    pub colors: Option<[Colors; 2]>,
}

impl Plain {
    pub fn new(id: &str, name: &str, colors: Option<[Colors; 2]>) -> Plain {
        Plain { id: id.to_owned(), name: name.to_owned(), colors }
    }
}

/// What the program draws the small picture of a skin from.
#[derive(Debug)]
pub struct Sample<'a> {
    /// None: one of the looks without a skin.
    pub skin: Option<&'a Skin>,
    /// Those that the skin leaves open are None, but for the first five.
    pub colors: Colors,
    pub dark: bool,
}

impl Sample<'_> {
    /// An icon of the skin, or this one of the program, to be put into the picture.
    pub fn icon(&self, names: &[&str], ours: &str, x: i32, y: i32, side: i32) -> String {
        let theirs = self.skin.and_then(|skin| skin.icon(names, self.colors.text.unwrap_or(Rgb([128; 3]))));
        // (As a picture of its own: what one icon calls "a" is something else in the next one.)
        format!("<image x=\"{x}\" y=\"{y}\" width=\"{side}\" height=\"{side}\" href=\"data:image/svg+xml;base64,{}\"/>", base64(theirs.as_deref().unwrap_or(ours.as_bytes())))
    }
}

pub(crate) fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let part = |three: &[u8]| {
        let all = three.iter().fold(0u32, |sum, byte| sum << 8 | u32::from(*byte)) << (8 * (3 - three.len()));
        (0..4).map(|at| if at > three.len() { '=' } else { char::from(LETTERS[(all >> (18 - 6 * at) & 63) as usize]) }).collect::<String>()
    };
    bytes.chunks(3).map(part).collect()
}

#[derive(Debug, Clone)]
pub struct Looks {
    /// They stand before the skins. The first one also counts when the chosen skin is not there any more.
    pub plain: Vec<Plain>,
    skins: Vec<(String, Skin)>,
    /// Where they are looked for, and what is wrong with those that cannot be used.
    folders: Vec<PathBuf>,
    bad: Vec<(String, Problem)>,
    /// The same for the files with the measures (look.toml).
    unmeasured: std::cell::RefCell<Vec<(PathBuf, Wrong)>>,
    /// For which skin the measures were read last.
    measured: std::cell::RefCell<Option<String>>,
    /// The folder for more of them, shown to the user with a button that opens it: the program hears `Pressed`, "skins-folder", 0. None: not shown.
    pub folder: Option<PathBuf>,
    /// What the program calls the place around its picture ("Around the video"), the last colour of a skin. None: it has none, and the colour is not shown.
    pub canvas: Option<String>,
    /// The program draws the picture of each skin itself, as an SVG of this size: usually what it looks like, small. None: the usual one, the same in all programs.
    pub picture: Option<(CardSize, fn(&Sample) -> String)>,
    /// The chosen skin by the name of its folder, or the id of one of `plain`.
    pub skin: String,
    /// Whose icons are used: empty those of the chosen skin, [`Looks::OWN`] those of the program, otherwise the folder of a skin.
    pub icons: String,
    /// A few of the program's own icons as SVGs (a folder, the search, saving, the settings; #444444 in them, as in Papirus, becomes the colour of the text), to be shown where the icons are chosen. Empty: they cannot be chosen there.
    pub own_icons: Vec<String>,
    /// The pictures of the icons are only made once somebody looks at that page: until then nothing is read from the disk for them.
    looked_at: bool,
    /// By the skin, and whether it is dark.
    strips: std::cell::RefCell<BTreeMap<(String, bool), String>>,
    /// 0 like the system, 1 light, 2 dark.
    pub scheme: usize,
    /// By the names of the skins, as they stand in the file: `[own-colors."paper".dark]`.
    pub own: BTreeMap<String, OwnColors>,
    /// As it was before the user began to change it, for "Cancel".
    kept: Option<BTreeMap<String, OwnColors>>,
}

/// What an event has meant for the looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Heard {
    /// It was about something else.
    Nothing,
    /// Paint everything anew.
    Seen,
    /// The same, and write it into the settings file.
    Keep,
}

impl Looks {
    /// `folders`: where skins are looked for; the first of a name counts. What cannot be read is told on the page.
    pub fn new(folders: &[PathBuf], plain: Vec<Plain>) -> Looks {
        let mut looks = Looks { skin: plain.first().map_or(String::new(), |one| one.id.clone()), plain, skins: vec![], folders: folders.to_vec(), bad: vec![], unmeasured: Default::default(), measured: Default::default(), folder: None, canvas: None, picture: None, icons: String::new(), own_icons: vec![], looked_at: false, strips: Default::default(), scheme: 0, own: BTreeMap::new(), kept: None };
        looks.look_again();
        looks
    }

    /// Reads all skins from the disk, and the measures of the look.
    pub fn look_again(&mut self) {
        (self.skins, self.bad) = (vec![], vec![]);
        self.strips.borrow_mut().clear();
        self.measured.take();
        for one in skin::find(&self.folders) {
            match one.skin {
                Ok(skin) => self.skins.push((one.id, skin)),
                Err(why) => self.bad.push((one.id, why)),
            }
        }
    }

    /// The chosen skin. None: one of `plain`, or it is not there any more. (Everything that paints asks here: so the measures are always those of this skin, too.)
    pub fn chosen(&self) -> Option<&Skin> {
        let plain = self.plain.iter().any(|one| one.id == self.skin);
        let chosen = self.skins.iter().find(|(id, _)| !plain && *id == self.skin).map(|(_, skin)| skin);
        if self.measured.borrow().as_ref() != Some(&self.skin) {
            let file = PathBuf::from(&self.skin).join(measures::FILE);
            let (measured, wrong) = measures::open(&self.folders, chosen.and_then(Skin::look).map(|text| (file, text)));
            measures::set(measured);
            *self.unmeasured.borrow_mut() = wrong;
            *self.measured.borrow_mut() = Some(self.skin.clone());
        }
        chosen
    }

    /// In `icons`: those of the program itself, whatever the skin is.
    pub const OWN: &'static str = "*own";

    /// The skin whose icons are used: usually the chosen one, but the user can take those of another one. None: the program's own.
    pub fn icons_from(&self) -> Option<&Skin> {
        match self.icons.as_str() {
            "" => self.chosen(),
            Looks::OWN => None,
            // (It is not there any more: as usual.)
            id => self.skins.iter().find(|(one, _)| one == id).map(|(_, skin)| skin).or_else(|| self.chosen()),
        }
    }

    /// What can be chosen, in the order of the window.
    fn icon_ids(&self) -> Vec<String> {
        let own = (!self.own_icons.is_empty()).then(|| Looks::OWN.to_owned());
        std::iter::once(String::new()).chain(own).chain(self.skins.iter().filter(|(_, skin)| skin.has_icons()).map(|(id, _)| id.clone())).collect()
    }

    /// A few icons side by side.
    fn strip(&self, id: &str, dark: bool) -> String {
        const SHOWN: [&[&str]; 4] = [&["folder"], &["edit-find", "system-search"], &["document-save", "document-open"], &["settings", "settings-configure", "configure", "view-more"]];
        let key = (if id.is_empty() { format!("\n{}", self.skin) } else { id.to_owned() }, dark);
        if let Some(known) = self.strips.borrow().get(&key) {
            return known.clone();
        }
        let skin = match id {
            "" => self.chosen(),
            Looks::OWN => None,
            id => self.skins.iter().find(|(one, _)| one == id).map(|(_, skin)| skin),
        };
        let ink = Rgb::from_u32(NEUTRAL[usize::from(dark)][1]);
        let all: String = SHOWN.iter().enumerate().filter_map(|(at, names)| {
            let svg = skin.and_then(|skin| skin.icon(names, ink)).or_else(|| self.own_icons.get(at).map(|svg| svg.replace("#444444", &ink.text()).into_bytes()))?;
            Some(format!("<image x=\"{}\" y=\"1\" width=\"22\" height=\"22\" href=\"data:image/svg+xml;base64,{}\"/>", at * 27, base64(&svg)))
        }).collect();
        let strip = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"104\" height=\"24\" viewBox=\"0 0 104 24\">{all}</svg>");
        self.strips.borrow_mut().insert(key, strip.clone());
        strip
    }

    /// The skin that is called like this in English: for programs whose files had the names, not the folders.
    pub fn named(&self, name: &str) -> Option<&str> {
        let skins = self.skins.iter().find(|(_, skin)| skin.name("en") == name).map(|(id, _)| id.as_str());
        self.plain.iter().find(|one| one.name == name).map(|one| one.id.as_str()).or(skins)
    }

    /// Whether there is a skin, or a look without one, with this id.
    pub fn has(&self, id: &str) -> bool {
        self.plain.iter().any(|one| one.id == id) || self.skins.iter().any(|(skin, _)| skin == id)
    }

    /// Its place in the list that the window shows.
    pub fn place(&self) -> usize {
        self.plain.iter().map(|one| &one.id).chain(self.skins.iter().map(|(id, _)| id)).position(|id| *id == self.skin).unwrap_or(0)
    }

    /// `system`: whether the system is dark now.
    pub fn is_dark(&self, system: bool) -> bool {
        self.of_skin(self.chosen(), system)
    }

    fn unchanged(&self, dark: bool) -> Colors {
        let plain = || self.plain.iter().find(|one| one.id == self.skin).or(self.plain.first()).map(|one| Self::of_plain(one, dark)).unwrap_or_default();
        self.chosen().map_or_else(plain, |skin| skin.colors(dark))
    }

    fn of_plain(plain: &Plain, dark: bool) -> Colors {
        plain.colors.as_ref().map(|both| both[usize::from(dark)].clone()).unwrap_or_default()
    }

    /// What everything is to be painted with. A colour that is None is that of the system.
    pub fn colors(&self, system: bool) -> Colors {
        let dark = self.is_dark(system);
        let colors = self.unchanged(dark);
        self.own.get(&self.skin).map_or(colors.clone(), |own| colors.with(own.of(dark)))
    }

    /// The page about the looks, without languages. (With them: [`Settings::appearance`].)
    pub fn fill_page<'a>(&self, settings: &'a mut Settings) -> Maker<'a> {
        settings.appearance(self.scheme, &[], 0, self.place())
    }

    /// The skins and the colours into the page about the looks.
    pub fn fill(&self, settings: &mut Settings, language: &str, system: bool) {
        let card = |name: &str, skin: Option<&Skin>, colors: Colors| {
            let usual = NEUTRAL[usize::from(self.of_skin(skin, system))].map(Rgb::from_u32);
            let own = [colors.window, colors.text, colors.field, colors.button, colors.accent];
            let five = std::array::from_fn(|at| own[at].unwrap_or(usual[at]));
            let [window, text, field, button, accent] = five.map(Some);
            let sample = Sample { skin, dark: self.of_skin(skin, system), colors: Colors { window, text, field, button, accent, ..colors.clone() } };
            SkinCard { name: name.to_owned(), colors: five, picture: self.picture.map_or(String::new(), |(_, draw)| draw(&sample)) }
        };
        let plain = self.plain.iter().map(|one| card(&one.name, None, Self::of_plain(one, self.of_skin(None, system))));
        settings.skins = plain.chain(self.skins.iter().map(|(_, skin)| card(skin.name(language), Some(skin), skin.colors(self.of_skin(Some(skin), system))))).collect();
        settings.card = self.picture.map(|(size, _)| size).unwrap_or_default();
        let (now, own) = (self.colors(system), self.own.get(&self.skin).map(|own| own.of(self.is_dark(system)).all()).unwrap_or_default());
        let l = settings.language;
        // (What the system decides cannot be shown here; and only those that this program uses.)
        let name = |part: usize| if part == 6 { self.canvas.clone() } else { Some(words::part(part, l).to_owned()) };
        settings.colours = now.all().into_iter().enumerate().filter_map(|(part, value)| Some(Colour { part, value: value?, own: own[part].is_some(), name: name(part)? })).collect();
        settings.show("colours", !settings.colours.is_empty());
        let ids = self.icon_ids();
        settings.show("icons", ids.len() > 1 && self.looked_at);
        if self.looked_at {
            let dark = self.is_dark(system);
            let name = |id: &str| match id {
                "" => words::ICONS_OF_SKIN[l].to_owned(),
                Looks::OWN => self.plain.first().map_or(String::new(), |plain| plain.name.clone()),
                id => self.skins.iter().find(|(one, _)| one == id).map_or(String::new(), |(_, skin)| skin.name(language).to_owned()),
            };
            settings.icon_sets = ids.iter().map(|id| (name(id), self.strip(id, dark))).collect();
        }
        let icons = ids.iter().position(|id| *id == self.icons).unwrap_or(0);
        // (A skin that is always the same has nothing to choose from.)
        let always = self.chosen().and_then(Skin::always_dark);
        settings.enable("scheme", always.is_none());
        if let Some(line) = settings.line_mut("scheme") {
            line.what = always.map_or(String::new(), |dark| words::ALWAYS[usize::from(dark)][l].to_owned());
        }
        let _ = self.chosen();
        settings.show("skins-bad", !self.bad.is_empty() || !self.unmeasured.borrow().is_empty());
        if let Some(line) = settings.line_mut("skins-bad") {
            let why = |problem: &Problem| match problem {
                Problem::TooNew => words::TOO_NEW[l].to_owned(),
                Problem::Wrong(why) => why.clone(),
            };
            let measure = |(file, wrong): &(PathBuf, Wrong)| {
                let why = match wrong {
                    Wrong::File(why) => why.clone(),
                    Wrong::Unknown(name) => format!("{name}: {}", words::NO_SUCH_MEASURE[l]),
                    Wrong::NoText(name) => format!("{name}: {}", words::NO_NAME[l]),
                    Wrong::Beyond(name, least, most) => format!("{name}: {}", words::MEASURE_BETWEEN[l].replacen("{}", least, 1).replacen("{}", most, 1)),
                };
                format!("{}: {why}", file.display())
            };
            line.what = self.bad.iter().map(|(id, problem)| format!("{id}: {}", why(problem))).chain(self.unmeasured.borrow().iter().map(measure)).collect::<Vec<_>>().join("\n");
        }
        settings.show("skins-folder", self.folder.is_some());
        if let (Some(line), Some(folder)) = (settings.line_mut("skins-folder"), &self.folder) {
            line.what = format!("{} {}", words::MORE_SKINS_WHAT[l], folder.display());
        }
        for (key, at) in [("scheme", self.scheme), ("skin", self.place()), ("icons", icons)] {
            if settings.get(key).is_some_and(|value| value.at() != at) {
                settings.set(key, at);
            }
        }
    }

    /// Whether this one would be dark now.
    fn of_skin(&self, skin: Option<&Skin>, system: bool) -> bool {
        skin.and_then(Skin::always_dark).unwrap_or(match self.scheme {
            1 => false,
            2 => true,
            _ => system,
        })
    }

    /// `asks`: the window has "OK" ([`Settings::asks`]), so nothing is kept before it.
    pub fn hear(&mut self, event: &Event, asks: bool, system: bool) -> Heard {
        let keep = if asks { Heard::Seen } else { Heard::Keep };
        match event {
            Event::Changed { key, value: Value::At(at) } if key == "scheme" => {
                self.scheme = (*at).min(2);
                keep
            }
            Event::Changed { key, value: Value::At(at) } if key == "skin" => {
                let id = self.plain.iter().map(|one| &one.id).chain(self.skins.iter().map(|(id, _)| id)).nth(*at).cloned();
                id.map_or(Heard::Nothing, |id| {
                    self.skin = id;
                    keep
                })
            }
            Event::Changed { key, value: Value::At(at) } if key == "icons" => self.icon_ids().get(*at).cloned().map_or(Heard::Nothing, |id| {
                self.icons = id;
                keep
            }),
            Event::Opened { page } if page == "appearance" && !self.looked_at => {
                self.looked_at = true;
                Heard::Seen
            }
            Event::Pressed { key, button: 1 } if key == "skins-folder" => {
                self.look_again();
                Heard::Seen
            }
            Event::Colour { part, value, done } => {
                self.kept.get_or_insert_with(|| self.own.clone());
                self.change(*part, *value, system);
                if *done { keep } else { Heard::Seen }
            }
            Event::Kept(_) => {
                self.kept = None;
                Heard::Keep
            }
            Event::Dropped => match self.kept.take() {
                Some(own) => {
                    self.own = own;
                    Heard::Seen
                }
                None => Heard::Nothing,
            },
            _ => Heard::Nothing,
        }
    }

    fn change(&mut self, part: Option<usize>, value: Option<Rgb>, system: bool) {
        let dark = self.is_dark(system);
        let usual = self.unchanged(dark).all();
        let own = self.own.entry(self.skin.clone()).or_default().of_mut(dark);
        match part {
            None => *own = Colors::default(),
            Some(part) => {
                if let Some(place) = own.place(part) {
                    // (The colour that the skin has anyway is no change.)
                    *place = value.filter(|value| usual[part] != Some(*value));
                }
            }
        }
        self.own.retain(|_, own| !own.is_empty());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn looks(name: &str) -> (Looks, PathBuf) {
        let folder = std::env::temp_dir().join(format!("exocommon-looks-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        for (id, text) in [("night", "[dark]\nwindow = \"#101010\"\naccent = \"#ff0000\"\n"), ("paper", "[light]\nwindow = \"#ffffff\"\ntext = \"#111111\"\n[dark]\nwindow = \"#202020\"\ntext = \"#eeeeee\"\n")] {
            std::fs::create_dir_all(folder.join(id)).unwrap();
            std::fs::write(folder.join(id).join("skin.toml"), format!("api = 1\nname = \"{id}\"\n{text}")).unwrap();
        }
        (Looks::new(&[folder.clone()], vec![Plain::new("", "Usual", None)]), folder)
    }

    fn changed(key: &str, at: usize) -> Event {
        Event::Changed { key: key.into(), value: Value::At(at) }
    }

    /// Those that all programs bring along (skins/). (Only where the source is: the tests also run elsewhere.)
    #[test]
    fn our_own_skins() {
        let folder = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/skins"));
        if !folder.is_dir() {
            return;
        }
        let looks = Looks::new(&[folder.clone()], vec![Plain::new("", "Usual", None)]);
        assert!(looks.bad.is_empty() && looks.skins.len() == std::fs::read_dir(&folder).unwrap().flatten().filter(|one| one.path().is_dir()).count(), "{:?}", looks.bad);
        assert!(looks.skins.iter().all(|(id, _)| folder.join(id).join("LICENSE.txt").is_file() || !folder.join(id).join("icons").exists()), "icons say where they are from");
    }

    #[test]
    fn icons_of_another_skin() {
        let folder = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/skins"));
        if !folder.is_dir() {
            return;
        }
        let mut looks = Looks::new(&[folder], vec![Plain::new("", "Papirus", None)]);
        looks.own_icons = vec!["<svg xmlns=\"http://www.w3.org/2000/svg\"/>".to_owned()];
        let mut settings = Settings::new("en");
        looks.fill_page(&mut settings);
        looks.fill(&mut settings, "en", true);
        assert!(settings.icon_sets.is_empty() && !settings.line("icons").unwrap().shown, "nothing is read before somebody looks");
        assert_eq!(looks.hear(&Event::Opened { page: "appearance".into() }, false, true), Heard::Seen);
        assert_eq!(looks.hear(&Event::Opened { page: "appearance".into() }, false, true), Heard::Nothing);
        looks.fill(&mut settings, "en", true);
        let names: Vec<&str> = settings.icon_sets.iter().map(|(name, _)| name.as_str()).collect();
        assert!(names[..2] == ["Like the skin", "Papirus"] && names.contains(&"Breeze") && !names.contains(&"Midnight"), "only those with icons: {names:?}");
        assert!(settings.icon_sets.iter().skip(2).all(|(_, svg)| svg.matches("<image").count() == 4), "each shows four");
        // Without a skin, and with the icons of one; then the other way round.
        assert!(looks.icons_from().is_none());
        let breeze = names.iter().position(|name| *name == "Breeze").unwrap();
        assert_eq!(looks.hear(&changed("icons", breeze), false, true), Heard::Keep);
        assert!(looks.icons == "breeze" && looks.icons_from().unwrap().name("en") == "Breeze" && looks.chosen().is_none());
        looks.skin = "garuda".to_owned();
        assert_eq!(looks.hear(&changed("icons", 1), false, true), Heard::Keep);
        assert!(looks.icons_from().is_none() && looks.chosen().is_some());
        looks.icons = "gone".to_owned();
        assert_eq!(looks.icons_from().unwrap().name("en"), "Garuda", "it is not there any more");
    }

    #[test]
    fn skins_and_schemes() {
        let (mut looks, folder) = looks("schemes");
        assert_eq!((looks.colors(true), looks.is_dark(true), looks.place()), (Colors::default(), true, 0));
        assert_eq!(looks.hear(&changed("skin", 1), false, false), Heard::Keep);
        assert!(looks.skin == "night" && looks.is_dark(false), "it is always dark");
        looks.hear(&changed("skin", 2), false, false);
        assert_eq!((looks.is_dark(false), looks.colors(false).window), (false, Rgb::typed("ffffff")));
        looks.hear(&changed("scheme", 2), false, false);
        assert_eq!((looks.is_dark(false), looks.colors(false).window), (true, Rgb::typed("202020")));
        let mut settings = Settings::new("en");
        settings.appearance(0, &[], 0, 0);
        looks.fill(&mut settings, "en", false);
        assert_eq!((settings.skins.len(), settings.get("skin"), settings.get("scheme")), (3, Some(&Value::At(2)), Some(&Value::At(2))));
        assert_eq!(settings.colours.iter().map(|one| one.part).collect::<Vec<_>>(), [0, 1], "only what this skin has");
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn two_without_a_skin() {
        let (mut looks, folder) = looks("plain");
        let own = [0xfafafa, 0x222222].map(|value| Colors { window: Some(Rgb::from_u32(value)), ..Colors::default() });
        looks.plain = vec![Plain::new("", "Papirus", Some(own)), Plain::new("*system", "System", None)];
        assert_eq!((looks.colors(false).window, looks.colors(true).window), (Some(Rgb::from_u32(0xfafafa)), Some(Rgb::from_u32(0x222222))));
        assert_eq!((looks.hear(&changed("skin", 1), false, false), looks.skin.as_str(), looks.colors(false), looks.place()), (Heard::Keep, "*system", Colors::default(), 1));
        looks.hear(&changed("skin", 3), false, false);
        assert_eq!((looks.skin.as_str(), looks.place()), ("paper", 3));
        assert_eq!((looks.named("Papirus"), looks.named("night"), looks.named("x"), looks.has(""), looks.has("gone")), (Some(""), Some("night"), None, true, false));
        looks.skin = "gone".into();
        assert_eq!((looks.colors(false).window, looks.place()), (Some(Rgb::from_u32(0xfafafa)), 0), "the first one, when the skin is not there any more");
        let mut settings = Settings::new("en");
        looks.fill_page(&mut settings);
        looks.fill(&mut settings, "en", false);
        assert_eq!(settings.skins.iter().map(|one| one.name.as_str()).collect::<Vec<_>>(), ["Papirus", "System", "night", "paper"]);
        assert!(settings.card == CardSize::default() && settings.skins[0].picture.is_empty());
        looks.picture = Some((CardSize { width: 120, height: 72, around: true }, |sample| format!("<svg {} {:?}>{}</svg>", sample.dark, sample.colors.accent, sample.icon(&["folder"], "ours", 1, 2, 3))));
        looks.fill(&mut settings, "en", false);
        assert!(settings.card.around && settings.skins[2].picture.starts_with("<svg true Some(Rgb([255, 0, 0]))><image x=\"1\"") && settings.skins[2].picture.contains("base64,b3Vycw=="));
        assert_eq!((base64(b"any"), base64(b"an"), base64(b"")), ("YW55".to_owned(), "YW4=".to_owned(), String::new()));
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn what_the_page_says() {
        let (mut looks, folder) = looks("page");
        let mut settings = Settings::new("en");
        looks.fill_page(&mut settings);
        looks.fill(&mut settings, "en", false);
        let shown = |settings: &Settings, key: &str| settings.line(key).filter(|line| line.shown).map(|line| line.what.clone());
        assert_eq!((shown(&settings, "skins-bad"), shown(&settings, "skins-folder")), (None, None));
        // One more was put there that cannot be read, and one with a colour for the place around the picture.
        for (id, text) in [("broken", "what is this"), ("film", "api = 1\nname = \"film\"\n[dark]\nwindow = \"#101010\"\ncanvas = \"#000000\"\n")] {
            std::fs::create_dir_all(folder.join(id)).unwrap();
            std::fs::write(folder.join(id).join("skin.toml"), text).unwrap();
        }
        looks.folder = Some(folder.clone());
        assert_eq!(looks.hear(&Event::Pressed { key: "skins-folder".into(), button: 1 }, false, false), Heard::Seen);
        looks.skin = "film".into();
        looks.fill(&mut settings, "en", false);
        assert!(shown(&settings, "skins-bad").unwrap().starts_with("broken: ") && shown(&settings, "skins-folder").unwrap().contains("exocommon-looks"));
        assert_eq!((settings.line("scheme").unwrap().enabled, settings.line("scheme").unwrap().what.as_str()), (false, "This skin is always dark."));
        assert_eq!(settings.colours.iter().map(|one| one.name.as_str()).collect::<Vec<_>>(), ["Window"]);
        looks.canvas = Some("Around the video".into());
        looks.fill(&mut settings, "en", false);
        assert_eq!(settings.colours.last().map(|one| one.name.as_str()), Some("Around the video"));
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn colours_with_cancel_and_ok() {
        let (mut looks, folder) = looks("colours");
        looks.skin = "paper".into();
        let red = Rgb::typed("aa0000");
        let event = |value, done| Event::Colour { part: Some(1), value, done };
        assert_eq!(looks.hear(&event(red, false), true, false), Heard::Seen);
        assert_eq!(looks.hear(&event(red, true), true, false), Heard::Seen, "not before OK");
        assert_eq!((looks.colors(false).text, looks.colors(true).text), (red, Rgb::typed("eeeeee")), "only of the light look");
        assert_eq!((looks.hear(&Event::Dropped, true, false), looks.own.len()), (Heard::Seen, 0));
        looks.hear(&event(red, true), true, false);
        assert_eq!((looks.hear(&Event::Kept(vec![]), true, false), looks.hear(&Event::Dropped, true, false)), (Heard::Keep, Heard::Nothing));
        assert_eq!(looks.colors(false).text, red);
        // The colour of the skin again: nothing is left.
        assert_eq!(looks.hear(&event(Rgb::typed("111111"), true), false, false), Heard::Keep);
        assert!(looks.own.is_empty());
        looks.hear(&event(red, true), false, false);
        looks.hear(&Event::Colour { part: None, value: None, done: true }, false, false);
        assert!(looks.own.is_empty());
        let _ = std::fs::remove_dir_all(folder);
    }
}
