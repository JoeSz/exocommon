//! The page "Storage" of the settings, the same in all Exo programs: where the settings and the data of a program lie, each in a folder that the user can choose.
//! What is behind it, and how a program uses it, is in [`exocommon_place::storage`]; here is only what is seen.
//!
//! ```ignore
//! page.list(all.common("storage"), language, &storage, ["How the window looks, keys.", "The index and the small pictures."]);
//! // Event::Changed { key, value }:   if page.changed(&key, &value, &storage) { /* list again */ }
//! // Event::Browse { key }:           if let Some(kind) = page.browses(&key) { /* ask for a folder, then page.named(kind, folder, &storage) */ }
//! // Event::Pressed { key, button }:  match page.pressed(&key, button, &mut storage) { Pressed::No => …, Pressed::Done => /* list again */, Pressed::Restart => … }
//! ```

pub use exocommon_place::storage::*;

use crate::settings::{Maker, Value};

const KEY: &str = "storage:";
const FOLDER: &str = "storage-folder:";
const TAKE: &str = "storage-take:";
const WAIT: &str = "storage-wait:";
const OLD: &str = "storage-old:";

/// What the page remembers while it is open.
#[derive(Debug, Default)]
pub struct StoragePage {
    /// Chosen, but not yet said whether what is there shall come along. An empty place: the folder is still to be named.
    asked: Option<(Kind, String)>,
    wrong: Option<(Kind, Trouble)>,
}

/// What a button has done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pressed {
    /// It was none of this page.
    No,
    /// The page is to be listed again.
    Done,
    /// The user wants the program to start again now, so that the change is done.
    Restart,
}

fn choices(storage: &Storage) -> Vec<&'static str> {
    if storage.can_beside() { vec!["beside", "user", "other"] } else { vec!["user", "other"] }
}

/// The name of one of the two, for a headline or a message.
pub fn name(kind: Kind, language: usize) -> &'static str {
    let names = match kind {
        Kind::Settings => ["Settings", "Einstellungen", "Beállítások"],
        Kind::Data => ["Data", "Daten", "Adatok"],
    };
    names[language]
}

pub fn trouble(trouble: &Trouble, language: usize) -> String {
    let (texts, about) = match trouble {
        Trouble::Exists(path) => (["There is one already, it is not written over: {}", "Dort gibt es das schon, es wird nicht überschrieben: {}", "Ott már van ilyen, nem írom felül: {}"], path.display().to_string()),
        Trouble::ReadOnly(path) => (["Nothing can be written into this folder: {}", "In diesen Ordner kann nichts geschrieben werden: {}", "Ebbe a mappába nem lehet írni: {}"], path.display().to_string()),
        Trouble::NotWhole(path) => (["A whole path is needed: {}", "Ein vollständiger Pfad ist nötig: {}", "Teljes útvonal kell: {}"], path.clone()),
        Trouble::Missing(path) => (["Nothing was deleted, because this is missing at the new place: {}", "Nichts wurde gelöscht, weil das am neuen Ort fehlt: {}", "Semmit nem töröltem, mert ez az új helyen hiányzik: {}"], path.display().to_string()),
        Trouble::NothingOld => (["There is nothing to delete.", "Es gibt nichts zu löschen.", "Nincs mit törölni."], String::new()),
        Trouble::Failed(path, why) => (["It did not work, and everything stayed as it was. {}", "Das hat nicht geklappt, alles ist geblieben, wie es war. {}", "Nem sikerült, minden maradt a régiben. {}"], format!("{}: {why}", path.display())),
    };
    texts[language].replace("{}", &about)
}

/// A short message about what has happened at the start. (`Storage::told`)
pub fn told(told: &Told, language: usize) -> String {
    let (kind, texts, about) = match told {
        Told::Brought(kind, from) => (kind, ["at the new place now. The old files are still in {}", "jetzt am neuen Ort. Die alten Dateien sind noch in {}", "már az új helyen. A régi fájlok még itt vannak: {}"], from.display().to_string()),
        Told::Failed(kind, why) => (kind, ["{}"; 3], trouble(why, language)),
        Told::Busy(kind) => (kind, [
            "still at the old place, because the program is open another time. It is moved at the next start at which it is the only one.",
            "noch am alten Ort, weil das Programm ein weiteres Mal geöffnet ist. Verschoben wird beim nächsten Start, bei dem es das einzige ist.",
            "még a régi helyen, mert a program máshol is nyitva van. Akkor viszem át, amikor legközelebb egyedül indul.",
        ], String::new()),
        Told::Away(kind, folder) => (kind, ["this folder is not there now: {}", "Dieser Ordner ist gerade nicht da: {}", "ez a mappa most nincs meg: {}"], folder.display().to_string()),
    };
    format!("{}: {}", name(*kind, language), texts[language].replace("{}", &about))
}

impl StoragePage {
    /// The lines of the page. `contents`: what the program has in its settings and in its data, in the language of the user.
    pub fn list<'a>(&self, page: Maker<'a>, language: usize, storage: &Storage, contents: [&str; 2]) -> Maker<'a> {
        let t = |texts: [&'static str; 3]| texts[language];
        let choices = choices(storage);
        let names: Vec<&str> = choices.iter().map(|choice| match *choice {
            "beside" => t(["Beside the program", "Neben dem Programm", "A program mellett"]),
            "user" => t(["Your folder for programs", "Ihr Ordner für Programme", "Felhasználói mappa"]),
            _ => t(["Another folder", "Ein anderer Ordner", "Más mappa"]),
        }).collect();
        let at = |choice: &str| choices.iter().position(|one| *one == choice).unwrap_or(choices.len() - 1);
        let ai = storage.ai_folder().filter(|_| storage.leaves_models()).map(|folder| t([
            "The models do not belong to it: this computer has a common folder for AI, {}. They stay where they are.",
            "Die Modelle gehören nicht dazu: Dieser Computer hat einen gemeinsamen KI-Ordner, {}. Sie bleiben, wo sie sind.",
            "A modellek nem tartoznak ide: ezen a gépen közös AI mappa van, {}. Ott maradnak, ahol vannak.",
        ]).replace("{}", &folder.display().to_string()));
        let mut page = page.note(t([
            "Two folders. If you change a place, you are asked whether what is there shall come along. The change is made at the next start, and the old files stay until you delete them here.",
            "Zwei Ordner. Wenn Sie einen Ort ändern, werden Sie gefragt, ob das Vorhandene mitkommen soll. Geändert wird beim nächsten Start, und die alten Dateien bleiben, bis Sie sie hier löschen.",
            "Két mappa. Ha átírsz egy helyet, megkérdezi, átvigye-e a meglévőket. A váltás a következő indításkor történik, a régi fájlok pedig megmaradnak, amíg itt le nem törlöd őket.",
        ]));
        if let Some(ai) = ai {
            page = page.note(ai);
        }
        for (kind, contents) in KINDS.into_iter().zip(contents) {
            let word = kind.word();
            let asked = self.asked.as_ref().filter(|(of, _)| *of == kind).map(|(_, place)| place.as_str());
            let away = storage.away(kind);
            // (The folder in the same line, below the words: as a line of its own it looked like the beginning of the next one.)
            let below = if away.is_some() { contents.to_owned() } else { format!("{contents}\n{}", storage.folder(kind).display()) };
            let now = at(asked.unwrap_or(storage.choice(kind)));
            page = page.list(&format!("{KEY}{word}"), name(kind, language), below, &names, now).without_ok();
            if let Some(away) = away {
                page = page.note(t(["This folder is not there now: {}", "Dieser Ordner ist gerade nicht da: {}", "Ez a mappa most nincs meg: {}"]).replace("{}", &away.display().to_string())).bad(true);
            }
            if choices[now] == "other" {
                let there = asked.filter(|place| !place.is_empty() && !choices.contains(place)).map(str::to_owned);
                let there = there.or_else(|| (asked.is_none()).then(|| away.unwrap_or(storage.folder(kind)).display().to_string())).unwrap_or_default();
                page = page.folder(&format!("{FOLDER}{word}"), t(["Folder", "Ordner", "Mappa"]), "", "", &there).without_ok();
            }
            if kind == Kind::Settings && asked == Some("beside") && storage.has_secrets() {
                page = page.note(t([
                    "Mind: the keys lie there, too, then. Who copies or synchronizes the folder of the program copies them with it.",
                    "Achtung: Dann liegen auch die Schlüssel dort. Wer den Ordner des Programms kopiert oder synchronisiert, kopiert sie mit.",
                    "Figyelem: ilyenkor a kulcsok is oda kerülnek. Aki a program mappáját másolja vagy szinkronizálja, velük együtt másolja.",
                ]));
            }
            if let Some((_, why)) = self.wrong.as_ref().filter(|(of, _)| *of == kind) {
                page = page.note(trouble(why, language)).bad(true);
            }
            if asked.is_some_and(|place| !place.is_empty()) {
                page = page
                    .button(&format!("{TAKE}{word}"), t(["Shall what is there come along?", "Soll das Vorhandene mitkommen?", "Átvigyem a meglévőket?"]), t(["It is copied and compared, and only then the new place counts.", "Es wird kopiert und verglichen, und erst dann zählt der neue Ort.", "Átmásolom és összehasonlítom, és csak utána számít az új hely."]), "")
                    .buttons(&[t(["Take along", "Mitnehmen", "Átviszem"]), t(["Only the new place", "Nur der neue Ort", "Csak az új hely"]), t(["Cancel", "Abbrechen", "Mégsem"])]);
            } else if let Some((choice, along)) = storage.waiting(kind) {
                let to = choices.iter().position(|one| *one == choice).map_or(choice, |at| names[at]);
                let what = if along { t(["{}, with what is there", "{}, mit dem Vorhandenen", "{}, a meglévőkkel együtt"]) } else { t(["{}, without what is there", "{}, ohne das Vorhandene", "{}, a meglévők nélkül"]) };
                page = page
                    .button(&format!("{WAIT}{word}"), t(["At the next start", "Beim nächsten Start", "A következő indításkor"]), what.replace("{}", to), "")
                    .buttons(&[t(["Restart now", "Jetzt neu starten", "Újraindítás most"]), t(["Cancel", "Abbrechen", "Mégsem"])]);
            } else if let Some(old) = storage.old(kind) {
                page = page.button(&format!("{OLD}{word}"), t(["The old files are still there", "Die alten Dateien sind noch da", "A régi fájlok még megvannak"]), old.display().to_string(), t(["Delete the old ones", "Alte löschen", "Régiek törlése"]));
            }
        }
        page
    }

    /// True: it was for this page, which is to be listed again.
    pub fn changed(&mut self, key: &str, value: &Value, storage: &Storage) -> bool {
        if let Some(kind) = key.strip_prefix(FOLDER).and_then(Kind::read) {
            self.named(kind, value.text(), storage);
            return true;
        }
        let Some(kind) = key.strip_prefix(KEY).and_then(Kind::read) else { return false };
        let choices = choices(storage);
        let choice = choices[value.at().min(choices.len() - 1)];
        self.wrong = None;
        self.asked = match choice {
            _ if choice == storage.choice(kind) => None,
            "other" => Some((kind, String::new())),
            _ => Some((kind, choice.to_owned())),
        };
        true
    }

    /// The button beside the field for the folder was pressed: the program asks for one, and says it with [`StoragePage::named`].
    pub fn browses(&self, key: &str) -> Option<Kind> {
        key.strip_prefix(FOLDER).and_then(Kind::read)
    }

    pub fn named(&mut self, kind: Kind, folder: &str, storage: &Storage) {
        let folder = folder.trim();
        let known = storage.choice(kind) == "other" && storage.away(kind).unwrap_or(storage.folder(kind)) == std::path::Path::new(folder);
        // (An empty field was only left again.)
        if !folder.is_empty() && !known {
            (self.asked, self.wrong) = (Some((kind, folder.to_owned())), None);
        }
    }

    pub fn pressed(&mut self, key: &str, button: usize, storage: &mut Storage) -> Pressed {
        let of = |start: &str| key.strip_prefix(start).and_then(Kind::read);
        let (kind, done) = if let Some(kind) = of(TAKE) {
            let Some((_, place)) = self.asked.take().filter(|(of, place)| *of == kind && !place.is_empty()) else { return Pressed::Done };
            (kind, if button < 2 { storage.later(kind, &place, button == 0) } else { Ok(()) })
        } else if let Some(kind) = of(WAIT) {
            if button == 0 {
                return Pressed::Restart;
            }
            (kind, storage.not_later(kind))
        } else if let Some(kind) = of(OLD) {
            (kind, storage.forget_old(kind))
        } else {
            return Pressed::No;
        };
        self.wrong = done.err().map(|why| (kind, why));
        Pressed::Done
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Event, Settings};

    static TRIAL: Program = Program { name: "trial", settings: &["settings.toml", "keys"], data: &["index"], secret: &["keys"], large: &[], models: &[], old: &[] };

    fn page(page: &StoragePage, storage: &Storage) -> Vec<(String, String)> {
        let mut all = Settings::new("hu");
        page.list(all.common("storage"), 2, storage, ["Kulcsok", "Index"]);
        all.lines().iter().map(|line| (line.key.clone(), line.what.clone())).collect()
    }

    #[test]
    fn in_a_window_with_ok() {
        let folder = std::env::temp_dir().join(format!("exo-storage-ok-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let mut storage = Storage::in_one(&TRIAL, &folder);
        let (mut it, mut all) = (StoragePage::default(), Settings::with_ok("en"));
        it.list(all.common("storage"), 0, &storage, ["", ""]);
        let line = all.line("storage:data").unwrap();
        let (id, now) = (line.id, line.value.clone());
        let events = all.changed(id, Value::At(0));
        let [Event::Changed { key, value }] = &events[..] else { panic!("{events:?}") };
        assert!(it.changed(key, value, &storage));
        all.again(|all| { it.list(all.common("storage"), 0, &storage, ["", ""]); });
        assert!(all.get("storage:data") == Some(&Value::At(0)) && all.line("storage-take:data").is_some(), "it is asked");
        // "Cancel" in the question: the line shows what is, and the window has nothing to keep or to take back.
        assert_eq!(it.pressed("storage-take:data", 2, &mut storage), Pressed::Done);
        all.again(|all| { it.list(all.common("storage"), 0, &storage, ["", ""]); });
        assert_eq!(all.get("storage:data"), Some(&now));
        assert_eq!(all.cancel(), [Event::Dropped, Event::Close]);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn choosing_another_place() {
        let folder = std::env::temp_dir().join(format!("exo-storage-page-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("index"), "i").unwrap();
        let mut storage = Storage::in_one(&TRIAL, &folder);
        let mut it = StoragePage::default();
        let has = |it: &StoragePage, storage: &Storage, key: &str| page(it, storage).iter().any(|(one, _)| one == key);
        assert!(has(&it, &storage, "storage:settings") && has(&it, &storage, "storage-folder:data"), "a folder of its own: the field is there");
        assert!(!it.changed("other", &Value::At(0), &storage) && it.pressed("other", 0, &mut storage) == Pressed::No);
        // The folder of the user is named, and it is asked what shall come along.
        let other = folder.join("disk");
        assert!(it.changed("storage-folder:data", &Value::Text(other.display().to_string()), &storage) && has(&it, &storage, "storage-take:data"));
        assert_eq!(it.pressed("storage-take:data", 0, &mut storage), Pressed::Done);
        assert_eq!(storage.waiting(Kind::Data), Some((other.to_str().unwrap(), true)));
        assert!(page(&it, &storage).iter().any(|(key, what)| key == "storage-wait:data" && what.ends_with("a meglévőkkel együtt")));
        assert_eq!(it.pressed("storage-wait:data", 0, &mut storage), Pressed::Restart);
        assert_eq!((it.pressed("storage-wait:data", 1, &mut storage), storage.waiting(Kind::Data)), (Pressed::Done, None));
        // What cannot be is said on the page.
        it.named(Kind::Data, "relative", &storage);
        it.pressed("storage-take:data", 0, &mut storage);
        assert!(page(&it, &storage).iter().any(|(_, what)| what.contains("relative")), "{:?}", page(&it, &storage));
        assert!(told(&Told::Brought(Kind::Data, other), 0).starts_with("Data: at the new place"));
        std::fs::remove_dir_all(folder).unwrap();
    }
}
