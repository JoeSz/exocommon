//! What can be set: pages with lines, as the program lists them. Here is everything that the window needs to know about them, and what the user does with
//! them; nothing here draws, so it can be tested without a window.

use std::collections::BTreeMap;

use crate::near::{near, plain};
use crate::skin::Rgb;
use crate::words;

/// The value of a line.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Value {
    /// It has none: a head, a note, a button.
    #[default]
    None,
    On(bool),
    /// The place in a list.
    At(usize),
    Number(i32),
    Pair(i32, i32),
    Text(String),
    /// Folders.
    Many(Vec<String>),
    /// The entries of a list that can be sorted, by their ids, and whether each is on.
    Order(Vec<(String, bool)>),
    /// A table.
    Rows(Vec<Vec<String>>),
}

impl Value {
    /// Of a list in which nothing is chosen yet: it shows its hint.
    pub const NOT_CHOSEN: Value = Value::At(usize::MAX);

    pub fn is_on(&self) -> bool {
        matches!(self, Value::On(true))
    }

    pub fn at(&self) -> usize {
        if let Value::At(at) = self { *at } else { 0 }
    }

    pub fn number(&self) -> i32 {
        if let Value::Number(number) = self { *number } else { 0 }
    }

    pub fn many(&self) -> &[String] {
        if let Value::Many(all) = self { all } else { &[] }
    }

    pub fn order(&self) -> &[(String, bool)] {
        if let Value::Order(all) = self { all } else { &[] }
    }

    pub fn rows(&self) -> &[Vec<String>] {
        if let Value::Rows(all) = self { all } else { &[] }
    }

    pub fn text(&self) -> &str {
        if let Value::Text(text) = self { text } else { "" }
    }
}

macro_rules! from {
    ($($kind:ty => $make:expr),*) => { $(impl From<$kind> for Value { fn from(value: $kind) -> Value { ($make)(value) } })* };
}
from!(Vec<(String, bool)> => Value::Order, Vec<Vec<String>> => Value::Rows, Vec<String> => Value::Many, bool => Value::On, usize => Value::At, i32 => Value::Number, String => Value::Text, &str => |text: &str| Value::Text(text.to_owned()), (i32, i32) => |(a, b)| Value::Pair(a, b));

/// How a line looks. (The numbers are those of ExoLine in ui/look.slint.)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Head = 0,
    Note = 1,
    Switch = 2,
    /// A list that opens.
    List = 3,
    /// A few short names next to each other.
    Pills = 4,
    Number = 5,
    Text = 6,
    /// A folder or a file: typed, or looked for ([`Event::Browse`]).
    Folder = 7,
    /// Only buttons.
    Buttons = 8,
    /// Two numbers, as "800 x 600".
    Pair = 9,
    /// With an icon, perhaps a switch, and what can be done with it: a plugin, a model, a server.
    Item = 10,
    LongText = 11,
    Skins = 12,
    Colours = 13,
    /// A combination of keys, as "Ctrl+Print": pressed after a click.
    Keys = 14,
    /// Several folders, each of which can be taken out, and a button for one more ([`Event::Browse`]).
    Folders = 15,
    /// Only to look at: a QR code, for example.
    Picture = 16,
    /// Something that has to be seen, in a colour, perhaps with a button.
    Banner = 17,
    /// A number, by dragging.
    Slider = 18,
    /// One of several, below each other, each with its explanation.
    Ways = 19,
    /// Opens and closes the lines after it.
    Fold = 20,
    /// Entries that can be dragged to another place, and switched on and off: the buttons of a toolbar.
    Order = 21,
    /// One colour, "#6aa6ff".
    Color = 22,
    /// Leads to another page.
    Go = 23,
    Table = 24,
    /// Sets of icons, each with a few of them ([`Settings::icon_sets`]).
    Icons = 25,
}

/// How it is with something that takes long. (Done it is by itself, at 100.)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Run {
    #[default]
    Goes,
    Paused,
    Stuck,
}

/// Something in a list that can be sorted. A line between two of them is [`Entry::LINE`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Entry {
    pub id: String,
    pub name: String,
    /// The name of one of the icons here, or a whole SVG of the program.
    pub icon: String,
    /// Not in the colour of the text.
    pub coloured: bool,
    /// The user has made it: it can be taken out.
    pub own: bool,
}

impl Entry {
    /// The id of a line between two entries. It may be there several times.
    pub const LINE: &'static str = "|";

    pub fn new(id: &str, name: impl Into<String>, icon: &str) -> Entry {
        Entry { id: id.to_owned(), name: name.into(), icon: icon.to_owned(), ..Entry::default() }
    }
}

impl Line {
    /// Of its bar: 0 goes on (or there is none), 1 paused, 2 done, 3 stuck.
    pub fn state(&self) -> usize {
        match self.run {
            _ if self.percent < 0 || self.level => 0,
            _ if self.percent >= 100 => 2,
            Run::Goes => 0,
            Run::Paused => 1,
            Run::Stuck => 3,
        }
    }

    /// Those that are there now.
    pub fn buttons_now(&self) -> &[String] {
        if self.state() == 2 { &self.done_buttons } else { &self.buttons }
    }
}

/// One thing on a page.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub key: String,
    pub kind: Kind,
    pub name: String,
    pub what: String,
    /// `what` says that something is wrong.
    pub bad: bool,
    pub value: Value,
    pub names: Vec<String>,
    /// Names of icons (icons.rs), one for each of `names`.
    pub icons: Vec<String>,
    /// The icons are pictures in their own colours, so large, and the names are only told to a screen reader. 0: usual icons.
    pub picture: i32,
    pub hint: String,
    pub least: i32,
    pub most: i32,
    pub step: i32,
    pub unit: String,
    pub buttons: Vec<String>,
    /// What is needed seldom, behind three dots.
    pub menu: Vec<String>,
    pub icon: String,
    pub badge: String,
    /// Of the badge: 0 quiet, 1 good, 2 bad.
    pub tone: i32,
    /// Of a field, in pixels.
    pub wide: i32,
    /// The field stands below the name, as wide as the page.
    pub full: bool,
    /// It can only be marked and copied.
    pub read_only: bool,
    /// How much of it is done, 0 to 100; -1: no bar.
    pub percent: i32,
    pub run: Run,
    /// The buttons that stand there instead of the others once it is done.
    pub done_buttons: Vec<String>,
    /// The bar only shows how full something is: 100 is not the end of anything.
    pub level: bool,
    pub shown: bool,
    pub enabled: bool,
    /// Counts at once, also in a window with "OK": the looks.
    pub at_once: bool,
    /// As in a window without "OK": it counts at once, "Cancel" does not bring it back, and what the program lists is right.
    pub without_ok: bool,
    /// What it is if nobody has changed it: another value has an arrow that leads back.
    pub usual: Option<Value>,
    /// Why the value cannot be used; empty: it can.
    pub wrong: String,
    /// A password: shown only after a click.
    pub secret: bool,
    /// A key for a service: its last letters are always shown, so that one can be told from another.
    pub api_key: bool,
    /// The last letters of a key that lies somewhere safe already: the window does not get the key itself.
    pub stored: Option<String>,
    /// With "OK" the program hears each change as [`Event::Draft`], to say what is wrong.
    pub checked: bool,
    /// One for each of `names`: what it means.
    pub whats: Vec<String>,
    pub entries: Vec<Entry>,
    /// Lines between the entries may be added.
    pub separators: bool,
    /// The key of the fold in which it stands.
    pub inside: String,
    /// Not 0: the program puts it into its own part, with `Lines { part: 1; }`.
    pub part: i32,
    /// So often it was set by the program.
    pub turn: i32,
    pub id: i32,
}

/// What the user has done. The program hears it after everything here is right already.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// (In a window with "OK" only for lines that count at once.)
    Changed { key: String, value: Value },
    /// Changed, but not kept yet: only for lines with `.checked()` in a window with "OK".
    Draft { key: String, value: Value },
    /// The place of the button.
    Pressed { key: String, button: usize },
    Menu { key: String, at: usize },
    /// Show the dialog of the system, then `enter` what was chosen (or `add` it, if the line has several folders).
    Browse { key: String },
    /// Another page is shown: its key.
    Opened { page: String },
    /// None: back to that of the skin. `part`: as in `Colors::all`; None: all of them. `done`: not only while the mouse moves.
    Colour { part: Option<usize>, value: Option<Rgb>, done: bool },
    /// "OK": everything that is different now.
    Kept(Vec<(String, Value)>),
    /// "Cancel", Esc, or the window was closed. (What had counted at once was told to be back before.)
    Dropped,
    /// Close the window.
    Close,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Page {
    pub key: String,
    pub title: String,
    /// The name of one of the icons here, or a whole SVG of the program ("<svg ...").
    pub icon: String,
    pub coloured: bool,
    /// A new group begins.
    pub first: bool,
    /// Below the last page that is not below another one.
    pub below: bool,
    /// The program draws a part of its own, under this name; so many of the lines stand above it.
    pub own: String,
    pub own_after: usize,
    /// More that is found there by the search, though it is no line.
    pub also: Vec<String>,
    pub lines: Vec<Line>,
}

/// For the page about the looks: a skin with the colours that are to be shown.
#[derive(Debug, Clone, PartialEq)]
pub struct SkinCard {
    pub name: String,
    /// window, text, field, button, accent
    pub colors: [Rgb; 5],
    /// A whole SVG that the program has drawn; empty: the usual small picture in these colours.
    pub picture: String,
}

/// How large the pictures of the skins are that the program has drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CardSize {
    pub width: i32,
    pub height: i32,
    /// The frame of the chosen one goes around its name, too.
    pub around: bool,
}

/// A colour of the chosen skin.
#[derive(Debug, Clone, PartialEq)]
pub struct Colour {
    /// Its place in `Colors::all`.
    pub part: usize,
    pub value: Rgb,
    /// The user has changed it.
    pub own: bool,
    pub name: String,
}

/// Something that was looked for.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    pub name: String,
    pub page: usize,
}

#[derive(Debug, Clone, Default)]
pub struct Settings {
    pages: Vec<Page>,
    page: usize,
    /// Pages whose own pages are folded away.
    folded: Vec<String>,
    /// Folds within the pages that are open.
    unfolded: Vec<String>,
    /// With "Cancel" and "OK".
    pub asks: bool,
    pub language: usize,
    /// Of every line that was changed since the window was opened: how it was before.
    before: BTreeMap<String, Value>,
    pub skins: Vec<SkinCard>,
    /// The sets of icons that can be chosen: the name, and a few of them as one SVG.
    pub icon_sets: Vec<(String, String)>,
    pub card: CardSize,
    pub colours: Vec<Colour>,
    wanted: String,
    count: i32,
    /// What somebody is writing just now, in a field that he has not left yet.
    typing: Option<Typing>,
    /// Another page is shown, so many times.
    pub shown: i32,
}

/// A field, and what stands in it.
#[derive(Debug, Clone)]
enum Typing {
    Text(i32, String),
    Cell(i32, usize, usize, String),
    Color(i32, String),
    /// One of the colours of the skin.
    Colour(usize, String),
}

impl Typing {
    /// (None: it belongs to no line.)
    fn line(&self) -> Option<i32> {
        match self {
            Typing::Text(id, _) | Typing::Cell(id, ..) | Typing::Color(id, _) => Some(*id),
            Typing::Colour(..) => None,
        }
    }

    fn same_field(&self, other: &Typing) -> bool {
        match (self, other) {
            (Typing::Text(a, _), Typing::Text(b, _)) | (Typing::Color(a, _), Typing::Color(b, _)) => a == b,
            (Typing::Cell(a, row, column, _), Typing::Cell(b, other_row, other_column, _)) => (a, row, column) == (b, other_row, other_column),
            (Typing::Colour(a, _), Typing::Colour(b, _)) => a == b,
            _ => false,
        }
    }
}

/// Adds lines to a page, one after the other. What was added last can be made more precise: `.unit("ms")`, `.hidden()`.
pub struct Maker<'a> {
    page: &'a mut Page,
    count: &'a mut i32,
    /// New lines come here; None: at the end.
    at: Option<usize>,
    part: i32,
    inside: String,
}

impl Line {
    /// Whether dots are shown for a secret while nobody writes in its field, and the letters after them.
    pub fn veiled(&self) -> Option<String> {
        let text = self.value.text();
        match &self.stored {
            _ if !self.secret => None,
            Some(tail) if text.is_empty() => Some(tail.clone()),
            _ if text.is_empty() => None,
            // (Of a short one that would be too much.)
            _ if self.api_key && text.chars().count() >= 12 => Some(text.chars().skip(text.chars().count() - 4).collect()),
            _ => Some(String::new()),
        }
    }
}

impl Settings {
    /// Everything counts at once.
    pub fn new(language: &str) -> Settings {
        Settings { language: words::language(language), ..Settings::default() }
    }

    /// Nothing counts before "OK" was pressed, but the looks.
    pub fn with_ok(language: &str) -> Settings {
        Settings { asks: true, ..Settings::new(language) }
    }

    /// The pages stand in the order in which they are made here.
    pub fn page(&mut self, key: &str, title: impl Into<String>, icon: &str) -> Maker<'_> {
        self.pages.push(Page { key: key.to_owned(), title: title.into(), icon: icon.to_owned(), coloured: false, first: false, below: false, own: String::new(), own_after: usize::MAX, also: vec![], lines: vec![] });
        let page = self.pages.last_mut().expect("it was just added");
        Maker { page, count: &mut self.count, at: None, part: 0, inside: String::new() }
    }

    /// A page that several programs have ("general", "view", "favourites", "programs", "system", "plugins", "status"): with the same name and icon in all of them.
    pub fn common(&mut self, key: &str) -> Maker<'_> {
        let (title, icon) = words::page(key, self.language).unwrap_or((key, "general"));
        let title = title.to_owned();
        self.page(key, title, icon)
    }

    /// The usual page about the looks: light or dark, the languages (empty: none are shown), the skins, their colours. Its lines are called "scheme", "language" and
    /// "skin". More can be added at the end, or with `.before("skins")` above the skins.
    pub fn appearance(&mut self, scheme: usize, languages: &[&str], language: usize, skin: usize) -> Maker<'_> {
        let l = self.language;
        let mut page = self.common("appearance").head(words::GENERAL[l]);
        page = page.pills("scheme", words::SCHEME[l], "", &words::SCHEMES.map(|name| name[l]), scheme).icons(&["scheme-system", "scheme-light", "scheme-dark"]).at_once();
        if !languages.is_empty() {
            page = page.list("language", words::LANGUAGE[l], "", languages, language).at_once();
        }
        page = page.add(Kind::Head, "skins", "Skin", "", Value::None).add(Kind::Skins, "skin", "", "", Value::At(skin)).at_once();
        // (Looks::fill shows these two when there is something to say.)
        page = page.add(Kind::Note, "skins-bad", "", "", Value::None).bad(true).shown(false);
        page = page.add(Kind::Colours, "colours", words::COLOURS[l], words::COLOURS_WHAT[l], Value::None);
        page = page.add(Kind::Icons, "icons", words::ICONS[l], words::ICONS_WHAT[l], Value::At(0)).at_once().shown(false);
        page.item("skins-folder", "folder", words::MORE_SKINS[l], "", None).buttons(&[words::OPEN_FOLDER[l], words::LOOK_AGAIN[l]]).shown(false)
    }

    /// Another language, or other plugins: everything is listed anew. The page, what was folded away and what was not kept yet stay.
    pub fn again(&mut self, make: impl FnOnce(&mut Settings)) {
        let page = self.page_key().to_owned();
        let mut old: Vec<(String, Line)> = std::mem::take(&mut self.pages).into_iter().flat_map(|page| page.lines.into_iter().map(move |line| (page.key.clone(), line))).collect();
        make(self);
        // (A line that was there stays the same one for the window: what somebody writes in it, and where the keyboard is, does not get lost.)
        for page in &mut self.pages {
            for line in &mut page.lines {
                let Some(at) = old.iter().position(|(on, was)| *on == page.key && was.kind == line.kind && was.key == line.key) else { continue };
                let (_, was) = old.remove(at);
                if self.before.contains_key(&line.key) {
                    line.value = was.value.clone();
                }
                (line.id, line.turn) = (was.id, was.turn + i32::from(was.value != line.value));
            }
        }
        self.page = self.pages.iter().position(|one| one.key == page).unwrap_or(0);
    }

    pub fn page_key(&self) -> &str {
        self.pages.get(self.page).map_or("", |page| &page.key)
    }

    pub fn current(&self) -> Option<&Page> {
        self.pages.get(self.page)
    }

    pub fn page_at(&self) -> usize {
        self.page
    }

    /// Shows this page. False: there is none.
    pub fn open(&mut self, key: &str) -> bool {
        let Some(at) = self.pages.iter().position(|page| page.key == key) else { return false };
        self.go(at);
        true
    }

    fn go(&mut self, at: usize) {
        if at < self.pages.len() {
            self.page = at;
            self.shown += 1;
            self.wanted.clear();
            // (A page that is folded away comes out again.)
            if let Some(above) = self.above(at).map(|above| self.pages[above].key.clone()) {
                self.folded.retain(|key| *key != above);
            }
        }
    }

    /// The page below which this one stands.
    fn above(&self, at: usize) -> Option<usize> {
        if !self.pages.get(at)?.below { None } else { (0..at).rev().find(|one| !self.pages[*one].below) }
    }

    pub fn line(&self, key: &str) -> Option<&Line> {
        self.pages.iter().flat_map(|page| &page.lines).find(|line| line.key == key)
    }

    /// To change something of a line: its explanation, its names, whether it is shown.
    pub fn line_mut(&mut self, key: &str) -> Option<&mut Line> {
        self.pages.iter_mut().flat_map(|page| &mut page.lines).find(|line| line.key == key)
    }

    /// The same setting may stand on two pages.
    fn all_with<'a>(&'a mut self, key: &'a str) -> impl Iterator<Item = &'a mut Line> {
        self.pages.iter_mut().flat_map(|page| &mut page.lines).filter(move |line| !key.is_empty() && line.key == key)
    }

    pub fn get(&self, key: &str) -> Option<&Value> {
        self.line(key).map(|line| &line.value)
    }

    /// From the program: the control shows it.
    pub fn set(&mut self, key: &str, value: impl Into<Value>) {
        let value = value.into();
        let mut ids = Vec::new();
        for line in self.all_with(key) {
            line.value = value.clone();
            line.turn += 1;
            ids.push(line.id);
        }
        // (The field shows this now, and not any more what was being written in it.)
        if self.typing.as_ref().and_then(Typing::line).is_some_and(|id| ids.contains(&id)) {
            self.typing = None;
        }
    }

    /// Says at the line why its value cannot be used; empty: it can. ("OK" does not close the window as long as something is wrong.)
    pub fn wrong(&mut self, key: &str, why: impl Into<String>) {
        let why = why.into();
        self.all_with(key).for_each(|line| line.wrong.clone_from(&why));
    }

    /// Whether it is to be seen: not hidden, and not within a closed fold.
    fn is_seen(&self, line: &Line) -> bool {
        line.shown && (line.inside.is_empty() || self.unfolded.contains(&line.inside))
    }

    pub fn is_unfolded(&self, key: &str) -> bool {
        self.unfolded.iter().any(|one| one == key)
    }

    pub fn show(&mut self, key: &str, shown: bool) {
        self.all_with(key).for_each(|line| line.shown = shown);
    }

    pub fn enable(&mut self, key: &str, enabled: bool) {
        self.all_with(key).for_each(|line| line.enabled = enabled);
    }

    /// Whether something is not kept yet.
    pub fn is_changed(&self) -> bool {
        self.before.iter().any(|(key, before)| self.get(key).is_some_and(|now| now != before))
    }

    // ---- What the window shows

    /// The pages of the list at the left: their places, and whether each is the last one of its branch.
    pub fn listed(&self) -> Vec<(usize, &Page, bool)> {
        let hidden = |at: usize| self.above(at).is_some_and(|above| self.folded.contains(&self.pages[above].key));
        (0..self.pages.len()).filter(|at| !hidden(*at)).map(|at| (at, &self.pages[at], self.pages.get(at + 1).is_none_or(|next| !next.below))).collect()
    }

    pub fn has_below(&self, at: usize) -> bool {
        !self.pages[at].below && self.pages.get(at + 1).is_some_and(|next| next.below)
    }

    pub fn is_open(&self, at: usize) -> bool {
        !self.folded.contains(&self.pages[at].key)
    }

    /// The same in two parts: above the program's own part, and below it.
    pub fn lines_around(&self) -> [Vec<&Line>; 2] {
        let Some(page) = self.current() else { return [vec![], vec![]] };
        let (above, below) = page.lines.split_at(page.own_after.min(page.lines.len()));
        [above, below].map(|part| part.iter().filter(|line| self.is_seen(line)).collect())
    }

    /// The lines that are to be seen now.
    pub fn lines(&self) -> Vec<&Line> {
        self.current().into_iter().flat_map(|page| &page.lines).filter(|line| self.is_seen(line)).collect()
    }

    /// What has all the words, in any order: first what is called like that, then what only says it in its explanation, last what is nearly called like that.
    pub fn found(&self) -> Vec<Found> {
        let words: Vec<String> = plain(&self.wanted).split_whitespace().map(str::to_owned).collect();
        if words.is_empty() {
            return Vec::new();
        }
        let has = |text: &str| {
            let text = plain(text);
            words.iter().all(|word| text.contains(word.as_str()))
        };
        let mut all: Vec<(u8, Found)> = Vec::new();
        for (at, page) in self.pages.iter().enumerate() {
            let mut add = |rank: u8, name: &str| all.push((rank, Found { name: name.to_owned(), page: at }));
            // (With a letter that is wrong or missing.)
            let nearly = |text: &str| near(text, &self.wanted).is_some();
            if has(&page.title) {
                add(0, &page.title);
            } else if nearly(&page.title) {
                add(4, &page.title);
            }
            for line in page.lines.iter().filter(|line| line.shown && !line.name.is_empty() && line.kind != Kind::Head) {
                if has(&line.name) {
                    add(1, &line.name);
                } else if has(&format!("{} {} {}", line.name, line.what, line.names.join(" "))) {
                    add(3, &line.name);
                } else if !has(&page.title) && has(&format!("{} {}", page.title, line.name)) {
                    add(2, &line.name);
                } else if nearly(&line.name) {
                    add(4, &line.name);
                }
            }
            for name in &page.also {
                if has(name) {
                    add(1, name);
                } else if nearly(name) {
                    add(4, name);
                }
            }
        }
        all.sort_by_key(|(rank, _)| *rank);
        // (What is only nearly called like that counts when there is nothing better.)
        if all.first().is_some_and(|(rank, _)| *rank < 4) {
            all.retain(|(rank, _)| *rank < 4);
        }
        all.into_iter().map(|(_, found)| found).collect()
    }

    pub fn page_title(&self, at: usize) -> &str {
        self.pages.get(at).map_or("", |page| &page.title)
    }

    // ---- What the user does. All of these are called by the window (window.rs).

    fn by_id(&mut self, id: i32) -> Option<&mut Line> {
        self.pages.iter_mut().flat_map(|page| &mut page.lines).find(|line| line.id == id)
    }

    /// Takes over what was written in a field that was not left yet. A field that goes away with its page never says that it was left, and a button does not take
    /// the keyboard away from it: so this comes before everything else that the user does. (And before the program ends.)
    pub fn finish(&mut self) -> Vec<Event> {
        match self.typing.take() {
            Some(Typing::Text(id, text)) => self.changed(id, Value::Text(text)),
            Some(Typing::Cell(id, row, column, text)) => self.cell(id, row, column, &text, true),
            Some(Typing::Color(id, text)) => self.color_typed(id, &text, true),
            Some(Typing::Colour(place, text)) => self.colour_typed(place, &text, true),
            None => vec![],
        }
    }

    /// Something is being written. (In another field than before: that one is finished.)
    fn write(&mut self, new: Typing) -> Vec<Event> {
        let events = if self.typing.as_ref().is_some_and(|old| !old.same_field(&new)) { self.finish() } else { vec![] };
        self.typing = Some(new);
        events
    }

    /// The control shows it already.
    pub fn changed(&mut self, id: i32, value: Value) -> Vec<Event> {
        // (Of the same line: this is newer.)
        let mut events = if self.typing.as_ref().is_some_and(|typing| typing.line() != Some(id)) { self.finish() } else { vec![] };
        self.typing = None;
        events.extend(self.takes(id, value));
        events
    }

    fn takes(&mut self, id: i32, value: Value) -> Vec<Event> {
        let asks = self.asks;
        let Some(line) = self.by_id(id) else { return vec![] };
        if line.value == value {
            return vec![];
        }
        let asks = asks && !line.without_ok;
        line.wrong.clear();
        let (key, at_once, checked) = (line.key.clone(), line.at_once || !asks, line.checked);
        let before = std::mem::replace(&mut line.value, value.clone());
        for other in self.all_with(&key).filter(|other| other.id != id) {
            other.value = value.clone();
            other.turn += 1;
        }
        // (Without "OK" there is nothing to take back, and what the program says later is right.)
        if asks {
            self.before.entry(key.clone()).or_insert(before);
        }
        match (at_once, checked) {
            (true, _) => vec![Event::Changed { key, value }],
            (_, true) => vec![Event::Draft { key, value }],
            _ => vec![],
        }
    }

    /// As if the user had typed it: what was chosen in a dialog. (With `set` a window with "OK" would not know that something is different.)
    pub fn enter(&mut self, key: &str, value: impl Into<Value>) -> Vec<Event> {
        let Some(id) = self.line(key).map(|line| line.id) else { return vec![] };
        let events = self.changed(id, value.into());
        self.by_id(id).into_iter().for_each(|line| line.turn += 1);
        events
    }

    /// One more folder. (One that is there already is not added.)
    pub fn add(&mut self, key: &str, folder: &str) -> Vec<Event> {
        let mut all = self.get(key).map_or(vec![], |value| value.many().to_vec());
        if folder.is_empty() || all.iter().any(|one| one == folder) {
            return vec![];
        }
        all.push(folder.to_owned());
        self.enter(key, all)
    }

    pub fn taken_out(&mut self, id: i32, at: usize) -> Vec<Event> {
        let Some(line) = self.by_id(id) else { return vec![] };
        let mut all = line.value.many().to_vec();
        if at < all.len() {
            all.remove(at);
        }
        self.changed(id, all.into())
    }

    /// Keys were pressed. None: that is no combination yet. Empty text: the key is taken away.
    pub fn caught(&mut self, id: i32, text: &str, [control, alt, shift, meta]: [bool; 4]) -> Option<Vec<Event>> {
        let name = if text.is_empty() { String::new() } else { crate::keys::name(text, control, alt, shift, meta)? };
        Some(self.changed(id, Value::Text(name)))
    }

    /// Back to what is usual.
    pub fn usual_again(&mut self, id: i32) -> Vec<Event> {
        let Some((key, usual)) = self.by_id(id).and_then(|line| Some((line.key.clone(), line.usual.clone()?))) else { return vec![] };
        self.enter(&key, usual)
    }

    /// Opens or closes the lines that stand within this one.
    pub fn unfold(&mut self, id: i32) -> Vec<Event> {
        let events = self.finish();
        let Some(key) = self.by_id(id).map(|line| line.key.clone()) else { return events };
        if self.is_unfolded(&key) { self.unfolded.retain(|one| *one != key) } else { self.unfolded.push(key) }
        events
    }

    /// An entry was dragged to another place.
    pub fn placed(&mut self, id: i32, from: usize, to: usize) -> Vec<Event> {
        self.sorted(id, |all| {
            if from < all.len() {
                let one = all.remove(from);
                all.insert(to.min(all.len()), one);
            }
        })
    }

    pub fn entry_on(&mut self, id: i32, at: usize, on: bool) -> Vec<Event> {
        self.sorted(id, |all| all.get_mut(at).into_iter().for_each(|one| one.1 = on))
    }

    /// A line between two entries, or an entry that the user has made, is taken out.
    pub fn entry_out(&mut self, id: i32, at: usize) -> Vec<Event> {
        self.sorted(id, |all| if at < all.len() { drop(all.remove(at)) })
    }

    /// A line below this entry.
    pub fn separated(&mut self, id: i32, at: usize) -> Vec<Event> {
        self.sorted(id, |all| all.insert((at + 1).min(all.len()), (Entry::LINE.to_owned(), true)))
    }

    fn sorted(&mut self, id: i32, change: impl FnOnce(&mut Vec<(String, bool)>)) -> Vec<Event> {
        let Some(line) = self.by_id(id) else { return vec![] };
        let mut all = line.value.order().to_vec();
        change(&mut all);
        self.changed(id, all.into())
    }

    /// A field of a table. (Told when it is left, as with every text.)
    pub fn cell(&mut self, id: i32, row: usize, column: usize, text: &str, done: bool) -> Vec<Event> {
        if !done && !self.asks {
            return self.write(Typing::Cell(id, row, column, text.to_owned()));
        }
        // (Another field of the same table may not have been left yet.)
        if self.typing.as_ref().is_some_and(|typing| typing.same_field(&Typing::Cell(id, row, column, String::new()))) {
            self.typing = None;
        }
        let mut events = self.finish();
        events.extend(self.tabled(id, false, |all| all.get_mut(row).and_then(|row| row.get_mut(column)).into_iter().for_each(|cell| text.clone_into(cell))));
        events
    }

    pub fn row_added(&mut self, id: i32) -> Vec<Event> {
        let mut events = self.finish();
        let columns = self.by_id(id).map_or(0, |line| line.names.len());
        events.extend(self.tabled(id, true, |all| all.push(vec![String::new(); columns])));
        events
    }

    pub fn row_out(&mut self, id: i32, at: usize) -> Vec<Event> {
        let mut events = self.finish();
        events.extend(self.tabled(id, true, |all| if at < all.len() { drop(all.remove(at)) }));
        events
    }

    fn tabled(&mut self, id: i32, anew: bool, change: impl FnOnce(&mut Vec<Vec<String>>)) -> Vec<Event> {
        let Some(line) = self.by_id(id) else { return vec![] };
        let mut all = line.value.rows().to_vec();
        change(&mut all);
        line.turn += i32::from(anew);
        self.changed(id, all.into())
    }

    /// From the picker. Half a colour, or a word that is none, brings the old one back.
    pub fn color_typed(&mut self, id: i32, text: &str, done: bool) -> Vec<Event> {
        if !done {
            return self.write(Typing::Color(id, text.to_owned()));
        }
        match Rgb::typed(text) {
            Some(color) => {
                let events = self.changed(id, Value::Text(color.text()));
                self.by_id(id).into_iter().for_each(|line| line.turn += 1);
                events
            }
            None => {
                self.typing = None;
                self.by_id(id).into_iter().for_each(|line| line.turn += 1);
                vec![]
            }
        }
    }

    /// `second`: the other one of a pair.
    pub fn counted(&mut self, id: i32, second: bool, number: i32) -> Vec<Event> {
        let Some(line) = self.by_id(id) else { return vec![] };
        let value = match (&line.value, second) {
            (Value::Pair(first, _), true) => Value::Pair(*first, number),
            (Value::Pair(_, other), false) => Value::Pair(number, *other),
            _ => Value::Number(number),
        };
        self.changed(id, value)
    }

    /// While somebody types nobody is told: `done` comes when the field is left, or with Enter.
    pub fn written(&mut self, id: i32, text: &str, done: bool) -> Vec<Event> {
        // (With "OK" it is taken at once: the button may be pressed before the field was left.)
        if done || self.asks { self.changed(id, Value::Text(text.to_owned())) } else { self.write(Typing::Text(id, text.to_owned())) }
    }

    pub fn skin_chosen(&mut self, at: usize) -> Vec<Event> {
        let id = self.pages.iter().flat_map(|page| &page.lines).find(|line| line.kind == Kind::Skins).map(|line| line.id);
        id.map_or_else(Vec::new, |id| self.changed(id, Value::At(at)))
    }

    /// `place`: in `colours`.
    pub fn coloured(&mut self, place: usize, value: Option<Rgb>, done: bool) -> Vec<Event> {
        let mut events = self.finish();
        events.extend(self.colours.get(place).map(|colour| Event::Colour { part: Some(colour.part), value, done }));
        events
    }

    /// One of the colours of the skin as a text. (That is no colour: the field shows the old one again.)
    pub fn colour_typed(&mut self, place: usize, text: &str, done: bool) -> Vec<Event> {
        let new = Typing::Colour(place, text.to_owned());
        if !done {
            return self.write(new);
        }
        if self.typing.as_ref().is_some_and(|old| old.same_field(&new)) {
            self.typing = None;
        }
        Rgb::typed(text).map_or_else(Vec::new, |value| self.coloured(place, Some(value), true))
    }

    pub fn pressed(&mut self, id: i32, button: usize) -> Vec<Event> {
        // (A line that leads to a page has its key.)
        if let Some(page) = self.by_id(id).filter(|line| line.kind == Kind::Go).map(|line| line.key.clone()).and_then(|key| self.pages.iter().position(|page| page.key == key)) {
            return self.page_chosen(page);
        }
        let mut events = self.finish();
        events.extend(self.by_id(id).map(|line| Event::Pressed { key: line.key.clone(), button: if line.state() == 2 { line.buttons.len() + button } else { button } }));
        events
    }

    pub fn menu(&mut self, id: i32, at: usize) -> Vec<Event> {
        let mut events = self.finish();
        events.extend(self.by_id(id).map(|line| Event::Menu { key: line.key.clone(), at }));
        events
    }

    pub fn browse(&mut self, id: i32) -> Vec<Event> {
        let mut events = self.finish();
        events.extend(self.by_id(id).map(|line| Event::Browse { key: line.key.clone() }));
        events
    }

    pub fn page_chosen(&mut self, at: usize) -> Vec<Event> {
        let mut events = self.finish();
        if at == self.page || at >= self.pages.len() {
            return events;
        }
        self.go(at);
        events.push(Event::Opened { page: self.page_key().to_owned() });
        events
    }

    /// With the arrows: the next one, or the one before, of those that are seen.
    pub fn moved(&mut self, by: i32) -> Vec<Event> {
        let seen: Vec<usize> = self.listed().iter().map(|(at, ..)| *at).collect();
        let Some(now) = seen.iter().position(|at| *at == self.page) else { return vec![] };
        let next = (now as i32 + by).clamp(0, seen.len() as i32 - 1) as usize;
        self.page_chosen(seen[next])
    }

    pub fn fold(&mut self, at: usize) -> Vec<Event> {
        let Some(key) = self.pages.get(at).map(|page| page.key.clone()) else { return vec![] };
        if self.folded.contains(&key) {
            self.folded.retain(|one| *one != key);
            return vec![];
        }
        self.folded.push(key);
        // (The chosen page may not be out of sight.)
        if self.above(self.page) == Some(at) { self.page_chosen(at) } else { vec![] }
    }

    pub fn look_for(&mut self, text: &str) {
        self.wanted = text.trim().to_owned();
    }

    pub fn found_chosen(&mut self, at: usize) -> Vec<Event> {
        let Some(Found { name, page }) = self.found().get(at).cloned() else { return vec![] };
        // (It may stand within a fold.)
        let folds: Vec<String> = self.pages[page].lines.iter().filter(|line| line.name == name && !line.inside.is_empty()).map(|line| line.inside.clone()).collect();
        folds.into_iter().for_each(|key| if !self.is_unfolded(&key) { self.unfolded.push(key) });
        if page == self.page {
            let events = self.finish();
            self.go(page);
            return events;
        }
        self.page_chosen(page)
    }

    pub fn ok(&mut self) -> Vec<Event> {
        let mut events = self.finish();
        // (The user is led to what is wrong.)
        if let Some(page) = self.pages.iter().position(|page| page.lines.iter().any(|line| line.shown && !line.wrong.is_empty())) {
            events.extend(self.page_chosen(page));
            return events;
        }
        let before = std::mem::take(&mut self.before);
        let changed = before.into_iter().filter_map(|(key, before)| Some((self.get(&key).filter(|now| **now != before)?.clone(), key))).map(|(value, key)| (key, value)).collect();
        events.extend([Event::Kept(changed), Event::Close]);
        events
    }

    /// Everything is as it was when the window was opened. (Without "OK" there is nothing to take back.)
    pub fn cancel(&mut self) -> Vec<Event> {
        if !self.asks {
            let mut events = self.finish();
            events.push(Event::Close);
            return events;
        }
        self.typing = None;
        let before = std::mem::take(&mut self.before);
        let mut events = Vec::new();
        for (key, value) in before {
            let Some(line) = self.line(&key).filter(|line| line.value != value) else { continue };
            if line.at_once {
                events.push(Event::Changed { key: key.clone(), value: value.clone() });
            }
            self.set(&key, value);
        }
        events.extend([Event::Dropped, Event::Close]);
        events
    }
}

impl<'a> Maker<'a> {
    // ---- The page

    /// What is added from now on stands above the line with this key.
    pub fn before(mut self, key: &str) -> Self {
        self.at = self.page.lines.iter().position(|line| line.key == key);
        self
    }

    /// A thin line above it in the list.
    pub fn group(self) -> Self {
        self.page.first = true;
        self
    }

    /// Below the page before it, with the lines of a tree: the page of a plugin.
    pub fn below(self) -> Self {
        self.page.below = true;
        self
    }

    /// Another icon than that with which the page was made.
    pub fn icon(self, icon: &str) -> Self {
        self.page.icon = icon.to_owned();
        self
    }

    /// The icon has colours of its own.
    pub fn coloured(self) -> Self {
        self.page.coloured = true;
        self
    }

    /// The program draws something here, below the lines so far: `if Exo.own == "name": ...`. What is added afterwards stands below it. One for each page.
    pub fn own(self, name: &str) -> Self {
        self.page.own = name.to_owned();
        self.page.own_after = self.at.unwrap_or(self.page.lines.len());
        self
    }

    /// The lines from now on stand within the program's own part, where it says `Lines { part: 1; }` (or 2, ...): for a page with several parts of its own.
    pub fn within(mut self, part: i32) -> Self {
        self.part = part;
        self
    }

    /// The search finds this, too: something in the program's own part.
    pub fn also(self, names: &[&str]) -> Self {
        self.page.also.extend(names.iter().map(|name| (*name).to_owned()));
        self
    }

    // ---- The lines

    pub fn add(mut self, kind: Kind, key: &str, name: impl Into<String>, what: impl Into<String>, value: Value) -> Self {
        *self.count += 1;
        let line = Line {
            key: key.to_owned(), kind, name: name.into(), what: what.into(), bad: false, value, names: vec![], icons: vec![], picture: 0, hint: String::new(), least: 0, most: 100, step: 1, unit: String::new(),
            buttons: vec![], menu: vec![], icon: String::new(), badge: String::new(), tone: 0, wide: 230, full: false, read_only: false, percent: -1, run: Run::Goes, done_buttons: vec![], level: false, shown: true, enabled: true, at_once: false, without_ok: false, part: self.part, inside: self.inside.clone(), usual: None, wrong: String::new(), secret: false, api_key: false, stored: None, checked: false, whats: vec![], entries: vec![], separators: false, turn: 0, id: *self.count,
        };
        let at = self.at.unwrap_or(self.page.lines.len());
        self.page.lines.insert(at, line);
        if !self.page.own.is_empty() && at < self.page.own_after {
            self.page.own_after += 1;
        }
        self.at = self.at.map(|at| at + 1);
        self
    }

    /// The name of a part of the page.
    pub fn head(self, name: impl Into<String>) -> Self {
        self.add(Kind::Head, "", name, "", Value::None)
    }

    pub fn note(self, text: impl Into<String>) -> Self {
        self.add(Kind::Note, "", "", text, Value::None)
    }

    pub fn switch(self, key: &str, name: impl Into<String>, what: impl Into<String>, on: bool) -> Self {
        self.add(Kind::Switch, key, name, what, Value::On(on))
    }

    /// The two switches about the icon beside the clock, called the same in all programs: "tray", and "tray-stays" (the program stays there when its window is
    /// closed; None: this program has no such choice).
    pub fn tray(self, language: usize, on: bool, stays: Option<bool>) -> Self {
        self.tray_usually(language, on, stays, true)
    }

    /// The same for a program that has the icon only if the user wants it (`usual` false).
    pub fn tray_usually(self, language: usize, on: bool, stays: Option<bool>, usual: bool) -> Self {
        let [name, what, stays_name, stays_what] = words::TRAY.map(|texts| texts[language]);
        let this = self.switch("tray", name, what, on).usual(usual);
        match stays {
            Some(stays) => this.switch("tray-stays", stays_name, stays_what, stays).usual(true).enabled(on),
            None => this,
        }
    }

    /// "tray-look": how the icon there looks, one of [`crate::tray::LOOKS`] by its place.
    pub fn tray_look(self, language: usize, look: &str, tray: bool) -> Self {
        let [name, what] = words::TRAY_LOOK.map(|texts| texts[language]);
        let at = crate::tray::LOOKS.iter().position(|one| *one == look).unwrap_or(0);
        self.list("tray-look", name, what, &words::TRAY_LOOKS.map(|texts| texts[language]), at).usual(0usize).enabled(tray)
    }

    /// "windows": whether the program may have several windows at once. With the icon beside the clock it has one, which comes up from there: then there is
    /// nothing to choose, and what was chosen stays for later.
    pub fn windows(self, language: usize, several: bool, tray: bool) -> Self {
        let [name, off, one] = words::WINDOWS.map(|texts| texts[language]);
        self.switch("windows", name, if tray { one } else { off }, several && !tray).usual(!tray).enabled(!tray)
    }

    /// "letters": the size of the texts, from which all other sizes follow (`ExoLook` in look.slint).
    pub fn letters(self, language: usize, size: i32) -> Self {
        let [name, what] = words::LETTERS.map(|texts| texts[language]);
        self.number("letters", name, what, crate::LETTERS, size.clamp(*crate::LETTERS.start(), *crate::LETTERS.end())).unit("px").usual(crate::USUAL_LETTERS)
    }

    fn names(mut self, names: &[impl AsRef<str>]) -> Self {
        self.last().names = names.iter().map(|name| name.as_ref().to_owned()).collect();
        self
    }

    /// One of several, in a list that opens.
    pub fn list(self, key: &str, name: impl Into<String>, what: impl Into<String>, names: &[impl AsRef<str>], at: usize) -> Self {
        self.add(Kind::List, key, name, what, Value::At(at)).names(names)
    }

    /// One of two to four short ones, next to each other.
    pub fn pills(self, key: &str, name: impl Into<String>, what: impl Into<String>, names: &[impl AsRef<str>], at: usize) -> Self {
        self.add(Kind::Pills, key, name, what, Value::At(at)).names(names)
    }

    /// One of a few pictures: `all` has the name and the whole SVG of each, `size` is in pixels.
    pub fn pictures(mut self, key: &str, name: impl Into<String>, what: impl Into<String>, all: &[(&str, &str)], size: i32, at: usize) -> Self {
        self = self.add(Kind::Pills, key, name, what, Value::At(at));
        (self.last().names, self.last().icons) = all.iter().map(|(name, svg)| ((*name).to_owned(), (*svg).to_owned())).unzip();
        self.last().picture = size;
        self
    }

    pub fn number(mut self, key: &str, name: impl Into<String>, what: impl Into<String>, range: std::ops::RangeInclusive<i32>, value: i32) -> Self {
        self = self.add(Kind::Number, key, name, what, Value::Number(value));
        (self.last().least, self.last().most) = (*range.start(), *range.end());
        self
    }

    /// Two numbers in one line, as "800 x 600".
    pub fn pair(mut self, key: &str, name: impl Into<String>, what: impl Into<String>, range: std::ops::RangeInclusive<i32>, value: (i32, i32)) -> Self {
        self = self.add(Kind::Pair, key, name, what, value.into());
        (self.last().least, self.last().most) = (*range.start(), *range.end());
        self
    }

    pub fn text(self, key: &str, name: impl Into<String>, what: impl Into<String>, hint: &str, value: &str) -> Self {
        self.add(Kind::Text, key, name, what, value.into()).hint(hint)
    }

    pub fn long_text(mut self, key: &str, name: impl Into<String>, what: impl Into<String>, rows: i32, value: &str) -> Self {
        self = self.add(Kind::LongText, key, name, what, value.into());
        self.last().most = rows;
        self
    }

    pub fn folder(self, key: &str, name: impl Into<String>, what: impl Into<String>, hint: &str, value: &str) -> Self {
        self.add(Kind::Folder, key, name, what, value.into()).hint(hint).wide(260)
    }

    /// A combination of keys: "Ctrl+Print", or several as "Ctrl+Y, Ctrl+S". One that is pressed takes the place of all of them.
    pub fn keys(self, key: &str, name: impl Into<String>, what: impl Into<String>, keys: &str) -> Self {
        self.add(Kind::Keys, key, name, what, keys.into())
    }

    pub fn folders(self, key: &str, name: impl Into<String>, what: impl Into<String>, all: &[impl AsRef<str>]) -> Self {
        self.add(Kind::Folders, key, name, what, Value::Many(all.iter().map(|one| one.as_ref().to_owned()).collect()))
    }

    /// Something that has to be seen. `tone`: 0 only said, 1 good, 2 bad, 3 a warning. With `.buttons()`.
    pub fn banner(mut self, key: &str, text: impl Into<String>, tone: i32) -> Self {
        self = self.add(Kind::Banner, key, "", text, Value::None);
        self.last().tone = tone;
        self
    }

    pub fn slider(mut self, key: &str, name: impl Into<String>, what: impl Into<String>, range: std::ops::RangeInclusive<i32>, value: i32) -> Self {
        self = self.add(Kind::Slider, key, name, what, Value::Number(value));
        (self.last().least, self.last().most) = (*range.start(), *range.end());
        self
    }

    /// One of several, below each other: `all` has the name of each and what it means.
    pub fn ways(mut self, key: &str, name: impl Into<String>, what: impl Into<String>, all: &[(impl AsRef<str>, impl AsRef<str>)], at: usize) -> Self {
        self = self.add(Kind::Ways, key, name, what, Value::At(at));
        (self.last().names, self.last().whats) = all.iter().map(|(name, what)| (name.as_ref().to_owned(), what.as_ref().to_owned())).unzip();
        self
    }

    /// The lines from now on are only shown when this one is open; until `.fold_end()`.
    pub fn fold(mut self, key: &str, name: impl Into<String>, what: impl Into<String>) -> Self {
        self.inside.clear();
        self = self.add(Kind::Fold, key, name, what, Value::None);
        self.inside = key.to_owned();
        self
    }

    pub fn fold_end(mut self) -> Self {
        self.inside.clear();
        self
    }

    /// Entries that can be sorted by dragging, each with a switch: the buttons of a toolbar. `now`: their order, and which are on; what is missing there comes last,
    /// switched off.
    pub fn order(mut self, key: &str, name: impl Into<String>, what: impl Into<String>, all: &[Entry], now: &[(String, bool)]) -> Self {
        let mut sorted: Vec<(String, bool)> = now.iter().filter(|(id, _)| id == Entry::LINE || all.iter().any(|one| one.id == *id)).cloned().collect();
        let missing: Vec<_> = all.iter().filter(|one| !sorted.iter().any(|(id, _)| *id == one.id)).map(|one| (one.id.clone(), false)).collect();
        sorted.extend(missing);
        self = self.add(Kind::Order, key, name, what, Value::Order(sorted));
        self.last().entries = all.to_vec();
        self
    }

    /// Lines between the entries of a list can be added and taken out.
    pub fn separators(mut self) -> Self {
        self.last().separators = true;
        self
    }

    /// One colour, "#6aa6ff".
    pub fn color(self, key: &str, name: impl Into<String>, what: impl Into<String>, color: &str) -> Self {
        self.add(Kind::Color, key, name, what, color.into())
    }

    /// Leads to the page with this key. (If there is none, the program hears `Pressed`.)
    pub fn go(self, page: &str, name: impl Into<String>, what: impl Into<String>) -> Self {
        self.add(Kind::Go, page, name, what, Value::None)
    }

    /// Rows with a text in each column; one more can be added, and each can be taken out.
    pub fn table(self, key: &str, name: impl Into<String>, what: impl Into<String>, columns: &[impl AsRef<str>], rows: &[Vec<String>]) -> Self {
        let rows = rows.iter().map(|row| (0..columns.len()).map(|at| row.get(at).cloned().unwrap_or_default()).collect()).collect();
        self.add(Kind::Table, key, name, what, Value::Rows(rows)).names(columns)
    }

    /// Only to look at. `svg`: the whole text of it.
    pub fn picture(mut self, key: &str, svg: &str, size: (i32, i32)) -> Self {
        self = self.add(Kind::Picture, key, "", "", Value::None);
        self.last().icon = svg.to_owned();
        (self.last().wide, self.last().picture) = size;
        self
    }

    pub fn button(self, key: &str, name: impl Into<String>, what: impl Into<String>, label: &str) -> Self {
        self.add(Kind::Buttons, key, name, what, Value::None).buttons(&[label])
    }

    /// Something that is only told: a name, and what there is to say about it. (With `level` a bar below it.)
    pub fn line(self, key: &str, name: impl Into<String>, what: impl Into<String>) -> Self {
        self.add(Kind::Buttons, key, name, what, Value::None)
    }

    /// `on` None: it has no switch.
    pub fn item(mut self, key: &str, icon: &str, name: impl Into<String>, what: impl Into<String>, on: Option<bool>) -> Self {
        self = self.add(Kind::Item, key, name, what, on.map_or(Value::None, Value::On));
        self.last().icon = icon.to_owned();
        self
    }

    // ---- More about the last line

    fn last(&mut self) -> &mut Line {
        let at = self.at.unwrap_or(self.page.lines.len()).wrapping_sub(1);
        self.page.lines.get_mut(at).expect("first a line, then what is special about it")
    }

    pub fn icons(mut self, names: &[&str]) -> Self {
        self.last().icons = names.iter().map(|name| (*name).to_owned()).collect();
        self
    }

    pub fn step(mut self, step: i32) -> Self {
        self.last().step = step;
        self
    }

    pub fn unit(mut self, unit: &str) -> Self {
        self.last().unit = unit.to_owned();
        self
    }

    pub fn hint(mut self, hint: &str) -> Self {
        self.last().hint = hint.to_owned();
        self
    }

    /// The width of the field, in pixels.
    pub fn wide(mut self, wide: i32) -> Self {
        self.last().wide = wide;
        self
    }

    /// The field stands below the name, as wide as the page.
    pub fn full(mut self) -> Self {
        self.last().full = true;
        self
    }

    /// Can only be marked and copied: a command, for example.
    pub fn read_only(mut self) -> Self {
        self.last().read_only = true;
        self
    }

    /// What it is if nobody has changed it: if it is something else, an arrow leads back.
    pub fn usual(mut self, value: impl Into<Value>) -> Self {
        self.last().usual = Some(value.into());
        self
    }

    /// Why the value cannot be used. (Later: [`Settings::wrong`].)
    pub fn wrong(mut self, why: &str) -> Self {
        self.last().wrong = why.to_owned();
        self
    }

    /// A password: only shown after a click. How long it is cannot be seen either.
    pub fn secret(mut self) -> Self {
        self.last().secret = true;
        self
    }

    /// A key for a service: as a password, but its last four letters are shown.
    pub fn api_key(mut self) -> Self {
        (self.last().secret, self.last().api_key) = (true, true);
        self
    }

    /// It lies in the keyring already: the field is empty and only shows that there is one. `tail`: its last letters, or nothing for a password. What is typed
    /// takes its place.
    pub fn stored(mut self, tail: &str) -> Self {
        (self.last().secret, self.last().stored) = (true, Some(tail.to_owned()));
        self
    }

    /// The program wants to hear each change also before "OK", as [`Event::Draft`], to say what is wrong with it.
    pub fn checked(mut self) -> Self {
        self.last().checked = true;
        self
    }

    /// A bar below it, 0 to 100; -1: none.
    /// At 100 it is done: it says so, and its buttons go away (there is nothing left to pause); `done_buttons` are there then.
    pub fn progress(mut self, percent: i32) -> Self {
        self.last().percent = percent;
        self
    }

    /// Paused, or stuck (say why with the text of the line).
    pub fn run(mut self, run: Run) -> Self {
        self.last().run = run;
        self
    }

    /// Once it is done, for example "Once more". In `Pressed` they come after the usual ones: with one usual button the first of these is number 1.
    pub fn done_buttons(mut self, names: &[&str]) -> Self {
        self.last().done_buttons = names.iter().map(|name| (*name).to_owned()).collect();
        self
    }

    /// A bar that only shows how full something is, as a disk: without a state.
    pub fn level(mut self, percent: i32) -> Self {
        (self.last().percent, self.last().level) = (percent, true);
        self
    }

    /// Beside what the line has already. (Also beside a heading.)
    pub fn buttons(mut self, names: &[&str]) -> Self {
        self.last().buttons = names.iter().map(|name| (*name).to_owned()).collect();
        self
    }

    pub fn menu(mut self, names: &[&str]) -> Self {
        self.last().menu = names.iter().map(|name| (*name).to_owned()).collect();
        self
    }

    /// `tone`: 0 quiet, 1 good, 2 bad
    pub fn badge(mut self, text: &str, tone: i32) -> Self {
        (self.last().badge, self.last().tone) = (text.to_owned(), tone);
        self
    }

    /// The explanation says that something is wrong.
    pub fn bad(mut self, bad: bool) -> Self {
        self.last().bad = bad;
        self
    }

    pub fn shown(mut self, shown: bool) -> Self {
        self.last().shown = shown;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.last().enabled = enabled;
        self
    }

    /// Counts at once, also in a window with "OK"; "Cancel" brings it back.
    pub fn at_once(mut self) -> Self {
        self.last().at_once = true;
        self
    }

    /// As in a window without "OK": for what is asked about and done on the page itself.
    pub fn without_ok(mut self) -> Self {
        self.last().without_ok = true;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make(all: &mut Settings) {
        all.page("general", "General", "general").head("Program").switch("tray", "Icon in the tray", "Beside the clock.", true).number("rest", "Pause", "", 0..=60, 5).unit("s").text("name", "Name", "", "", "a");
        all.appearance(0, &["English", "Deutsch"], 0, 1);
        all.page("plugins", "Plugins", "plugins").group().item("ocr", "models", "Text in pictures", "Reads it.", Some(false)).buttons(&["Load"]);
        all.page("ocr-page", "Text in pictures", "").below().pair("size", "Size", "", 1..=9000, (800, 600));
        all.page("cloud", "Cloud", "").below().own("cloud").also(&["Nextcloud"]);
        all.page("about", "Status", "status").group();
    }

    fn settings(asks: bool) -> Settings {
        let mut all = if asks { Settings::with_ok("en") } else { Settings::new("en") };
        make(&mut all);
        all
    }

    fn id(all: &Settings, key: &str) -> i32 {
        all.line(key).unwrap().id
    }

    fn changed(key: &str, value: impl Into<Value>) -> Event {
        Event::Changed { key: key.into(), value: value.into() }
    }

    #[test]
    fn at_once() {
        let mut all = settings(false);
        let (tray, name, size) = (id(&all, "tray"), id(&all, "name"), id(&all, "size"));
        assert_eq!(all.changed(tray, false.into()), [changed("tray", false)]);
        assert_eq!((all.changed(tray, false.into()), all.changed(999, true.into())), (vec![], vec![]), "nothing new, nothing known");
        // Half a word is not told.
        assert_eq!((all.written(name, "ab", false), all.written(name, "abc", true), all.written(name, "abc", true)), (vec![], vec![changed("name", "abc")], vec![]));
        assert_eq!((all.counted(size, true, 700), all.counted(size, false, 900)), (vec![changed("size", (800, 700))], vec![changed("size", (900, 700))]));
        assert_eq!(all.cancel(), [Event::Close]);
        assert!(!all.get("tray").unwrap().is_on(), "nothing is taken back");
    }

    #[test]
    fn something_that_takes_long() {
        let mut all = Settings::new("en");
        all.page("index", "Index", "").button("index", "Index", "", "Pause").progress(62).done_buttons(&["Once more"]).button("disk", "Disk", "", "Clean up").level(100);
        let (index, disk) = (id(&all, "index"), id(&all, "disk"));
        let pressed = |all: &mut Settings, id| all.pressed(id, 0).pop();
        assert_eq!((all.line("index").unwrap().state(), pressed(&mut all, index)), (0, Some(Event::Pressed { key: "index".into(), button: 0 })));
        let line = all.line_mut("index").unwrap();
        for (percent, run, state) in [(62, Run::Paused, 1), (62, Run::Stuck, 3), (100, Run::Goes, 2), (100, Run::Paused, 2)] {
            (line.percent, line.run) = (percent, run);
            assert_eq!(line.state(), state);
        }
        assert_eq!(line.buttons_now(), ["Once more"]);
        assert_eq!(pressed(&mut all, index), Some(Event::Pressed { key: "index".into(), button: 1 }));
        assert_eq!((all.line("disk").unwrap().state(), pressed(&mut all, disk)), (0, Some(Event::Pressed { key: "disk".into(), button: 0 })), "full is not done");
    }

    #[test]
    fn what_is_being_written_is_not_lost() {
        let mut all = settings(false);
        let (name, tray, ocr) = (id(&all, "name"), id(&all, "tray"), id(&all, "ocr"));
        // Another page, before the field has said that it was left. (It says so later, or never.)
        assert!(all.written(name, "abc", false).is_empty());
        let other = all.pages.len() - 1;
        let events = all.page_chosen(other);
        assert_eq!((&events[0], events.len()), (&changed("name", "abc"), 2));
        assert!(all.written(name, "abc", true).is_empty() && all.finish().is_empty(), "told once");
        // A button, a switch and closing the window hear of it before themselves.
        all.written(name, "d", false);
        assert_eq!(all.pressed(ocr, 0), [changed("name", "d"), Event::Pressed { key: "ocr".into(), button: 0 }]);
        all.written(name, "e", false);
        assert_eq!(all.changed(tray, false.into()), [changed("name", "e"), changed("tray", false)]);
        all.written(name, "f", false);
        assert_eq!(all.cancel(), [changed("name", "f"), Event::Close]);
        // Listed anew in between: it is still known. What the program sets is newer.
        all.written(name, "g", false);
        assert_eq!(all.finish(), [changed("name", "g")]);
        all.written(name, "h", false);
        all.set("name", "of the program");
        assert!(all.finish().is_empty() && all.get("name").unwrap().text() == "of the program");
    }

    #[test]
    fn half_a_row_and_half_a_colour_are_not_lost() {
        let mut all = Settings::new("en");
        all.page("programs", "Programs", "").table("programs", "Programs", "", &["Name", "Command"], &[vec![String::new(); 2]]).color("back", "Background", "", "#404040");
        let (table, back) = (id(&all, "programs"), id(&all, "back"));
        all.cell(table, 0, 0, "GIMP", false);
        assert_eq!(all.cell(table, 0, 1, "gimp", false).len(), 1, "from one field to the next");
        all.row_added(table);
        assert_eq!(all.get("programs").unwrap().rows(), [["GIMP", "gimp"], ["", ""]]);
        all.color_typed(back, "#ffffff", false);
        assert_eq!(all.finish(), [changed("back", "#ffffff")]);
        all.color_typed(back, "#ff", false);
        assert!(all.finish().is_empty(), "that is no colour yet");
        all.colours = vec![Colour { part: 4, value: Rgb([1, 2, 3]), own: false, name: "Accent".into() }];
        all.colour_typed(0, "#0a0b0c", false);
        assert_eq!(all.finish(), [Event::Colour { part: Some(4), value: Some(Rgb([10, 11, 12])), done: true }]);
    }

    #[test]
    fn only_with_ok() {
        let mut all = settings(true);
        let (tray, name, rest, scheme) = (id(&all, "tray"), id(&all, "name"), id(&all, "rest"), id(&all, "scheme"));
        assert!(all.changed(tray, false.into()).is_empty() && all.is_changed());
        // The looks are seen at once.
        assert_eq!((all.changed(scheme, Value::At(2)), all.skin_chosen(3)), (vec![changed("scheme", 2usize)], vec![changed("skin", 3usize)]));
        let turn = all.line("tray").unwrap().turn;
        assert_eq!(all.cancel(), [changed("scheme", 0usize), changed("skin", 1usize), Event::Dropped, Event::Close]);
        assert!(all.get("tray").unwrap().is_on() && all.line("tray").unwrap().turn > turn && !all.is_changed(), "the control has to show it, too");
        // There and back again is no change; what is still being typed counts.
        all.counted(rest, false, 7);
        all.counted(rest, false, 5);
        all.written(name, "new", false);
        assert_eq!(all.ok(), [Event::Kept(vec![("name".into(), "new".into())]), Event::Close]);
        assert_eq!(all.cancel(), [Event::Dropped, Event::Close], "what was kept stays");
        assert_eq!(all.get("name").unwrap().text(), "new");
    }

    #[test]
    fn pages_as_a_tree() {
        let mut all = settings(false);
        let seen = |all: &Settings| all.listed().iter().map(|(_, page, last)| format!("{}{}", page.key, if page.below && *last { "." } else { "" })).collect::<Vec<_>>();
        assert_eq!(seen(&all), ["general", "appearance", "plugins", "ocr-page", "cloud.", "about"]);
        assert!(all.has_below(2) && !all.has_below(1) && !all.has_below(3));
        assert_eq!((all.moved(-1), all.moved(1)), (vec![], vec![Event::Opened { page: "appearance".into() }]));
        assert!(all.open("cloud") && !all.open("nothing"));
        assert_eq!(all.fold(2), [Event::Opened { page: "plugins".into() }], "the chosen one would be out of sight");
        assert_eq!((seen(&all), all.moved(1)), (vec!["general".into(), "appearance".into(), "plugins".into(), "about".to_owned()], vec![Event::Opened { page: "about".into() }]));
        all.open("ocr-page");
        assert_eq!(seen(&all).len(), 6, "it comes out again");
    }

    #[test]
    fn a_search() {
        let mut all = settings(false);
        let mut names = |text: &str| {
            all.look_for(text);
            all.found().into_iter().map(|one| one.name).collect::<Vec<_>>()
        };
        assert_eq!((names("tray"), names("clock BESIDE"), names("deutsch")), (vec!["Icon in the tray".to_owned()], vec!["Icon in the tray".to_owned()], vec!["Language".to_owned()]));
        assert_eq!((names("next"), names(" "), names("xyz")), (vec!["Nextcloud".to_owned()], vec![], vec![]));
        assert_eq!(names("pictures"), ["Text in pictures"; 2], "the page, and the line on the page of the plugins");
        assert_eq!((names("clodu"), names("langage")), (vec!["Cloud".to_owned()], vec!["Language".to_owned()]), "nearly");
        assert_eq!((names("PICTÜRES sizé"), names("skin").len()), (vec!["Size".to_owned()], 1), "page and line together, and accents do not matter");
        all.look_for("nextcloud");
        assert_eq!(all.found_chosen(0), [Event::Opened { page: "cloud".into() }]);
        assert!(all.found().is_empty(), "the list comes back");
    }

    #[test]
    fn listed_anew() {
        let mut all = settings(true);
        let tray = id(&all, "tray");
        all.changed(tray, false.into());
        all.open("cloud");
        all.again(make);
        assert_eq!((all.page_key(), all.get("tray"), all.is_changed()), ("cloud", Some(&Value::On(false)), true));
        assert_eq!((id(&all, "tray"), all.line("tray").unwrap().turn), (tray, 0), "still the same line: nothing has to be drawn anew");
        all.show("tray", false);
        all.open("general");
        assert!(!all.lines().iter().any(|line| line.key == "tray") && all.lines().len() == 3);
    }

    #[test]
    fn on_two_pages() {
        for asks in [false, true] {
            let mut all = settings(asks);
            all.page("bars", "Bars", "").switch("tray", "Icon in the tray", "", true);
            let both = |all: &Settings| all.pages.iter().flat_map(|page| &page.lines).filter(|line| line.key == "tray").map(|line| (line.value.is_on(), line.shown, line.turn)).collect::<Vec<_>>();
            let tray = id(&all, "tray");
            all.changed(tray, false.into());
            assert_eq!(both(&all), [(false, true, 0), (false, true, 1)], "the other one has to show it");
            all.show("tray", false);
            all.cancel();
            assert_eq!(both(&all).iter().map(|one| (one.0, one.1)).collect::<Vec<_>>(), [(asks, false); 2]);
        }
    }

    #[test]
    fn nothing_chosen_and_pictures() {
        let mut all = Settings::new("en");
        all.page("general", "General", "").list("with", "Opened with", "", &["A", "B"], 0).hint("Choose").pictures("icon", "Icon", "", &[("Red", "<svg a"), ("Blue", "<svg b")], 34, 1);
        all.set("with", Value::NOT_CHOSEN);
        let with = id(&all, "with");
        assert_eq!((all.get("with").unwrap().at() as i32, all.changed(with, Value::At(0))), (-1, vec![changed("with", 0usize)]), "the first one can be chosen, too");
        let icon = all.line("icon").unwrap();
        assert_eq!((icon.names.join(" "), icon.icons[1].as_str(), icon.picture), ("Red Blue".to_owned(), "<svg b", 34));
    }

    #[test]
    fn usual_and_wrong() {
        let mut all = Settings::with_ok("en");
        all.page("general", "General", "").number("size", "Size", "", 1..=30, 17).usual(15);
        all.page("server", "Server", "").text("address", "Address", "", "", "http://a").checked();
        let (size, address) = (id(&all, "size"), id(&all, "address"));
        all.usual_again(size);
        assert_eq!((all.get("size"), all.is_changed()), (Some(&Value::Number(15)), true));
        assert_eq!(all.written(address, "a;b", false), [Event::Draft { key: "address".into(), value: "a;b".into() }]);
        all.wrong("address", "That is no address.");
        assert_eq!(all.ok(), [Event::Opened { page: "server".into() }], "it does not close, but shows what is wrong");
        all.written(address, "http://b", false);
        assert!(all.line("address").unwrap().wrong.is_empty() && all.ok().contains(&Event::Close));
    }

    #[test]
    fn secrets() {
        let mut all = Settings::new("en");
        all.page("keys", "Keys", "").text("plain", "", "", "", "abc").text("password", "", "", "", "correct horse battery").secret().text("key", "", "", "", "sk-0123456789é4f2").api_key().text("short", "", "", "", "sk-123").api_key().text("new", "", "", "", "").api_key().text("ring", "", "", "", "").stored("4f2a");
        let veiled = ["plain", "password", "key", "short", "new", "ring"].map(|key| all.line(key).unwrap().veiled());
        assert_eq!(veiled, [None, Some(String::new()), Some("é4f2".to_owned()), Some(String::new()), None, Some("4f2a".to_owned())]);
        let ring = id(&all, "ring");
        assert_eq!(all.written(ring, "sk-new-key-0000", true), [changed("ring", "sk-new-key-0000")], "what is typed takes its place");
    }

    #[test]
    fn folds_and_ways_to_pages() {
        let mut all = Settings::new("en");
        all.page("general", "General", "").fold("seldom", "Seldom", "").switch("deep", "Deep thing", "", true).fold_end().go("looks", "Colours", "").go("nowhere", "Help", "");
        all.page("looks", "Looks", "");
        let keys = |all: &Settings| all.lines().iter().map(|line| line.key.clone()).collect::<Vec<_>>().join(" ");
        assert_eq!(keys(&all), "seldom looks nowhere");
        all.look_for("deep");
        all.found_chosen(0);
        assert_eq!(keys(&all), "seldom deep looks nowhere", "what was looked for is shown");
        all.unfold(id(&all, "seldom"));
        assert_eq!(keys(&all), "seldom looks nowhere");
        assert_eq!((all.pressed(id(&all, "nowhere"), 0), all.pressed(id(&all, "looks"), 0)), (vec![Event::Pressed { key: "nowhere".into(), button: 0 }], vec![Event::Opened { page: "looks".into() }]));
    }

    #[test]
    fn sorted_by_dragging() {
        let entries = ["open", "save", "print"].map(|id| Entry::new(id, id, ""));
        let mut all = Settings::new("en");
        all.page("bar", "Bar", "").order("bar", "Buttons", "", &entries, &[("save".to_owned(), true), ("|".to_owned(), true), ("gone".to_owned(), true), ("open".to_owned(), true)]);
        let bar = id(&all, "bar");
        let now = |all: &Settings| all.get("bar").unwrap().order().iter().map(|(id, on)| format!("{id}{}", if *on { "" } else { "-" })).collect::<Vec<_>>().join(" ");
        assert_eq!(now(&all), "save | open print-", "unknown ones are left out, new ones come last");
        all.placed(bar, 3, 0);
        all.entry_on(bar, 0, true);
        assert_eq!(now(&all), "print save | open");
        all.separated(bar, 0);
        all.entry_out(bar, 3);
        assert_eq!(all.placed(bar, 0, 9), [changed("bar", vec![("|".to_owned(), true), ("save".to_owned(), true), ("open".to_owned(), true), ("print".to_owned(), true)])]);
    }

    #[test]
    fn a_table_and_a_colour() {
        let mut all = Settings::new("en");
        all.page("programs", "Programs", "").table("programs", "Programs", "", &["Name", "Command"], &[vec!["GIMP".to_owned()]]).color("back", "Background", "", "#404040");
        let (table, back) = (id(&all, "programs"), id(&all, "back"));
        assert!(all.cell(table, 0, 1, "gi", false).is_empty(), "half a word is not told");
        all.cell(table, 0, 1, "gimp", true);
        all.row_added(table);
        assert_eq!(all.get("programs").unwrap().rows(), [["GIMP", "gimp"], ["", ""]]);
        assert_eq!(all.row_out(table, 0), [changed("programs", vec![vec![String::new(), String::new()]])]);
        assert_eq!((all.color_typed(back, "abc", true), all.color_typed(back, "red", true)), (vec![changed("back", "#aabbcc")], vec![]));
    }

    #[test]
    fn chosen_in_a_dialog() {
        let mut all = Settings::with_ok("en");
        all.page("general", "General", "").folder("folder", "Folder", "", "", "/a").folders("watched", "Folders", "", &["/a", "/b"]).keys("key", "Key", "", "Ctrl+A");
        assert!(all.enter("folder", "/c").is_empty() && all.is_changed() && all.line("folder").unwrap().turn == 1);
        let (watched, key) = (id(&all, "watched"), id(&all, "key"));
        all.add("watched", "/c");
        all.add("watched", "/a");
        all.taken_out(watched, 0);
        assert!(all.caught(key, "\u{11}", [true, false, false, false]).is_none(), "Ctrl alone");
        all.caught(key, "p", [true, false, false, false]).unwrap();
        let kept = vec![("folder".to_owned(), "/c".into()), ("key".to_owned(), "Ctrl+P".into()), ("watched".to_owned(), Value::Many(vec!["/b".into(), "/c".into()]))];
        assert_eq!(all.ok()[0], Event::Kept(kept));
        assert!(all.caught(key, "", [false; 4]).is_some() && all.get("key").unwrap().text().is_empty(), "taken away");
    }

    #[test]
    fn the_program_is_right() {
        let mut all = settings(false);
        let tray = id(&all, "tray");
        all.changed(tray, false.into());
        // It was switched on again in a menu of the program, and everything is listed anew.
        all.again(make);
        assert!(all.get("tray").unwrap().is_on() && !all.is_changed());
        assert_eq!((id(&all, "tray"), all.line("tray").unwrap().turn), (tray, 1), "the same line, but the control has to show it");
    }

    #[test]
    fn more_about_the_looks() {
        let mut all = Settings::new("en");
        all.appearance(0, &[], 0, 0).before("skins").switch("clear", "Clear menus", "", true).number("size", "Size", "", 8..=20, 10).unit("pt");
        let keys: Vec<_> = all.pages[0].lines.iter().map(|line| line.key.as_str()).collect();
        assert_eq!(keys, ["", "scheme", "clear", "size", "skins", "skin", "skins-bad", "colours", "icons", "skins-folder"]);
        assert_eq!((all.line("size").unwrap().unit.as_str(), all.lines().len()), ("pt", 7));
    }

    #[test]
    fn a_part_between_the_lines() {
        let mut all = Settings::new("en");
        all.page("index", "Index", "").switch("on", "On", "", true).switch("hidden", "", "", true).shown(false).own("state").text("skip", "Skip", "", "", "").before("on").head("First");
        let keys = |all: &Settings| all.lines_around().map(|part| part.iter().map(|line| line.key.clone()).collect::<Vec<_>>().join(" "));
        assert_eq!(keys(&all), [" on", "skip"]);
        all.page("plain", "Plain", "").switch("a", "A", "", true);
        all.open("plain");
        assert_eq!(keys(&all), ["a", ""]);
        // Above the skins; and two parts with lines between them.
        all.appearance(0, &[], 0, 0).before("skins").own("layouts");
        all.open("appearance");
        assert!(keys(&all)[0].ends_with("scheme") && keys(&all)[1].starts_with("skins skin"), "{:?}", keys(&all));
        all.page("ai", "AI", "").own("ai").within(1).switch("a", "A", "", true).within(0).switch("b", "B", "", true);
        all.open("ai");
        assert_eq!(all.lines_around()[1].iter().map(|line| line.part).collect::<Vec<_>>(), [1, 0]);
    }

    #[test]
    fn buttons_and_colours() {
        let mut all = settings(false);
        let ocr = id(&all, "ocr");
        assert_eq!((all.pressed(ocr, 0), all.browse(ocr)), (vec![Event::Pressed { key: "ocr".into(), button: 0 }], vec![Event::Browse { key: "ocr".into() }]));
        all.colours = vec![Colour { part: 4, value: Rgb([1, 2, 3]), own: false, name: "Accent".into() }];
        assert_eq!(all.coloured(0, None, true), [Event::Colour { part: Some(4), value: None, done: true }]);
        assert!(all.coloured(1, None, true).is_empty());
    }
}
