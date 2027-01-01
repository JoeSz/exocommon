//! Where a program keeps what is its own: in two places, one for the settings and one for the data, each of them a folder with files and folders in it. All Exo
//! programs have theirs inside "exo" (~/.config/exo/motion and ~/.local/share/exo/motion, %APPDATA%\exo\motion and %LOCALAPPDATA%\exo\motion), and the user can
//! choose another place for each of the two: beside the program (exo-data/motion/settings and exo-data/motion/data), or any folder. (Decided on 2027-01-01.)
//!
//! What he has chosen stands in places.toml, beside the program or in the folder of the user. That file has no setting itself: all the others follow from it.
//!
//! - Nothing is written over, and nothing is deleted but by [`Storage::forget_old`]. What goes to a new place is copied into a folder beside it and compared first, and
//!   only when all of it is right it gets its name there.
//! - A change is only noted down ([`Storage::later`]), and done when the program starts the next time ([`Storage::open`]), before it has opened anything: a data base
//!   that is being used cannot be copied. A program that knows that nothing of it is open can also do it at once ([`Storage::change`]).
//! - Models do not belong to it where the computer has the common folder of all AI programs (~/.ai): then those of the program are left alone, too, wherever they
//!   are ([`Program::models`]), and nothing in ~/.ai is ever touched.
//! - If the program is open another time, also in an older version that knows nothing of this, nothing is moved at that start ([`Told::Busy`]).
//! - What lay somewhere else up to now ([`Program::old`]) comes along at the first start.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const FAMILY: &str = "exo";
/// The one folder beside a program, for all Exo programs in it.
pub const BESIDE: &str = "exo-data";
const FILE: &str = "places.toml";
const PART: &str = ".exo-part";
/// So long [`Storage::open_again`] waits for the one before it, if there is something to be moved.
const PATIENCE: Duration = Duration::from_millis(if cfg!(test) { 300 } else { 5000 });

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Settings,
    Data,
}

pub const KINDS: [Kind; 2] = [Kind::Settings, Kind::Data];

impl Kind {
    pub fn word(self) -> &'static str {
        if self == Kind::Settings { "settings" } else { "data" }
    }

    pub fn read(word: &str) -> Option<Kind> {
        KINDS.into_iter().find(|kind| kind.word() == word)
    }
}

/// What a program says about itself, once.
pub struct Program {
    /// Its folder inside "exo": "motion".
    pub name: &'static str,
    /// The files and folders that belong to each of the two. By name ("models/one" is allowed, and only that one of them is meant), because the user may choose a folder in which something else lies, too: that is never touched.
    pub settings: &'static [&'static str],
    pub data: &'static [&'static str],
    /// Of the settings: what must not lie beside the program unless the user wants it himself (keys, passwords). Who copies the folder of a program would copy it, too.
    pub secret: &'static [&'static str],
    /// What is large, and can be made or fetched again: when it comes from its old place it is moved, and not copied.
    pub large: &'static [&'static str],
    /// Of the data: the models, and the programs that run them. With the common folder of all AI programs they are neither brought nor moved nor deleted.
    pub models: &'static [&'static str],
    /// Where things lay up to now. For each kind the first one that is there counts; from the others only what is large comes along.
    pub old: &'static [Old],
}

pub struct Old {
    pub base: Base,
    /// Empty: in the base itself.
    pub folder: &'static str,
    /// To which kind it belongs, how it was called ("../other" is a folder beside this one), and how it is called now.
    pub what: &'static [(Kind, &'static str, &'static str)],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Base {
    /// ~/.config, %APPDATA%
    Config,
    /// ~/.local/share, %LOCALAPPDATA%
    Data,
    /// The folder in which the program is. What lay there goes into the new folder beside the program.
    Program,
}

/// What can go wrong. (The texts for the user are in `exocommon::storage`.)
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trouble {
    /// There is something already at the new place: it is not written over.
    Exists(PathBuf),
    /// Nothing can be written there.
    ReadOnly(PathBuf),
    /// It has to be a whole path.
    NotWhole(String),
    /// Something of the old place is missing at the new one: nothing was deleted.
    Missing(PathBuf),
    NothingOld,
    Failed(PathBuf, String),
}

impl fmt::Display for Trouble {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Trouble::Exists(path) => write!(f, "there is one already, it is not written over: {}", path.display()),
            Trouble::ReadOnly(path) => write!(f, "nothing can be written here: {}", path.display()),
            Trouble::NotWhole(path) => write!(f, "a whole path is needed: {path}"),
            Trouble::Missing(path) => write!(f, "not at the new place, so nothing was deleted: {}", path.display()),
            Trouble::NothingOld => write!(f, "there is no old place"),
            Trouble::Failed(path, why) => write!(f, "{}: {why}", path.display()),
        }
    }
}

impl std::error::Error for Trouble {}

/// What has happened at the start; for a short message to the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Told {
    /// It lies at a new place now; where it was.
    Brought(Kind, PathBuf),
    /// It did not work, and everything is as it was.
    Failed(Kind, Trouble),
    /// The program is open another time: everything is used where it is, and it is done at the next start at which it is the only one.
    Busy(Kind),
    /// A folder that the user has chosen is not there (a disk that is not plugged in). The usual place is used as long as that is so: the program should say it
    /// before it begins anything there.
    Away(Kind, PathBuf),
}

/// How far a copy is, in bytes: done, and all of it.
pub type Progress<'a> = &'a mut dyn FnMut(u64, u64);

/// (For messages about mistakes: only the two places.)
impl fmt::Debug for Storage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Storage({}, {})", self.settings.display(), self.data.display())
    }
}

pub struct Storage {
    program: &'static Program,
    bases: Bases,
    beside: Option<PathBuf>,
    file: PathBuf,
    chosen: BTreeMap<String, String>,
    settings: PathBuf,
    data: PathBuf,
    secret: PathBuf,
    /// What could not be brought: it is used where it is, by its old names.
    stays: Vec<(Kind, PathBuf, &'static Old)>,
    /// Locked as long as the program runs, so that another one sees it. (So a `Storage` has to be kept.)
    _open: Option<fs::File>,
    /// What has happened at this start.
    pub told: Vec<Told>,
}

/// The folders of this computer from which everything follows.
#[derive(Debug, Clone)]
pub struct Bases {
    pub home: PathBuf,
    /// ~/.config, %APPDATA%
    pub config: PathBuf,
    /// ~/.local/share, %LOCALAPPDATA%
    pub data: PathBuf,
    /// The folder in which the program is. None: nothing is kept beside it.
    pub program: Option<PathBuf>,
    /// For what is there only while a program runs.
    pub running: PathBuf,
    /// The common folder of all AI programs, if the computer has one.
    pub ai: Option<PathBuf>,
}

/// What scripts have set (AI_ROOT, AI_MODELS), or the usual place, in which the models, Ollama, LM Studio and others have a folder each. Only if it is there.
fn ai_folder(root: Option<PathBuf>, models: Option<PathBuf>, home: &Path) -> Option<PathBuf> {
    [root, Some(home.join(".ai")), models].into_iter().flatten().find(|folder| folder.is_absolute() && folder.is_dir())
}

impl Bases {
    pub fn of_system() -> Bases {
        let home = std::env::home_dir().unwrap_or_default();
        let config = crate::user_folder("").components().collect();
        let set = |name: &str| std::env::var_os(name).map(PathBuf::from).filter(|path| path.is_absolute());
        let data = if cfg!(windows) {
            set("LOCALAPPDATA").unwrap_or_else(|| home.join("AppData").join("Local"))
        } else if cfg!(target_os = "macos") {
            home.join("Library/Application Support")
        } else {
            set("XDG_DATA_HOME").unwrap_or_else(|| home.join(".local/share"))
        };
        let program = crate::program_file().parent().map(Path::to_owned).filter(|folder| folder.is_absolute());
        // (/tmp belongs to all users of a computer.)
        let running = set("XDG_RUNTIME_DIR").filter(|folder| cfg!(unix) && folder.is_dir()).unwrap_or_else(std::env::temp_dir);
        let ai = ai_folder(set("AI_ROOT"), set("AI_MODELS"), &home);
        Bases { home, config, data, program, running, ai }
    }
}

impl Storage {
    /// At the start of a program, before it opens anything. A change that was noted down is done now, and what lay at an old place comes along.
    pub fn open(program: &'static Program) -> Storage {
        Storage::open_with(program, &mut |_, _| ())
    }

    /// The same, for a program that shows how far it is. (Mostly nothing is to be done, and it is not called at all.)
    pub fn open_with(program: &'static Program, progress: Progress) -> Storage {
        Storage::begin(program, Bases::of_system(), Some(progress), Duration::ZERO)
    }

    /// The same, for a program that was started again by itself and may come before the one that started it is gone: it waits a moment for that one. (All others look only
    /// once: who opens one picture after the other beside an open window must not wait each time.)
    pub fn open_again(program: &'static Program, progress: Progress) -> Storage {
        Storage::begin(program, Bases::of_system(), Some(progress), PATIENCE)
    }

    /// Without moving anything: for a call on the command line beside an open window. Everything is used where it is.
    pub fn open_only(program: &'static Program) -> Storage {
        Storage::begin(program, Bases::of_system(), None, Duration::ZERO)
    }

    /// With folders that the program names itself: for one that has variables of its own for trials. `progress`: none, and nothing is moved, as with `open_only`.
    pub fn open_at(program: &'static Program, bases: Bases, progress: Option<Progress>) -> Storage {
        Storage::begin(program, bases, progress, Duration::ZERO)
    }

    /// It does not count as open any more: for a part of a program that only looks where things are, and never writes there.
    pub fn let_go(&mut self) {
        self._open = None;
    }

    /// Both in one folder, and nothing is chosen or brought: for trials.
    pub fn in_one(program: &'static Program, folder: &Path) -> Storage {
        let folder = folder.to_owned();
        let bases = Bases { home: folder.clone(), config: folder.clone(), data: folder.clone(), program: None, running: folder.clone(), ai: None };
        Storage { program, bases, beside: None, file: folder.join(FILE), chosen: BTreeMap::new(), settings: folder.clone(), secret: folder.clone(), data: folder, stays: vec![], _open: None, told: vec![] }
    }

    /// places.toml, in which stands what the user has chosen.
    pub fn kept_in(&self) -> &Path {
        &self.file
    }

    pub fn settings(&self) -> &Path {
        &self.settings
    }

    pub fn data(&self) -> &Path {
        &self.data
    }

    /// Where keys lie: with the settings, but beside the program only if the user has chosen that himself.
    pub fn secret(&self) -> &Path {
        &self.secret
    }

    /// Where one of the names of [`Program`] lies: always to be asked like this, and not put together by hand. (A key may lie elsewhere than the settings, and what could
    /// not be brought to its new place is still called as before.)
    pub fn file(&self, kind: Kind, name: &str) -> PathBuf {
        if let Some((_, folder, old)) = self.stays.iter().find(|(of, ..)| *of == kind) {
            let was = old.what.iter().find(|(of, _, now)| *of == kind && *now == name).map_or(name, |(_, was, _)| was);
            let here = beside(folder, was);
            // (What is large may lie in a place of its own.)
            let apart = self.program.old.iter().filter(|_| self.program.large.contains(&name) && !here.exists()).find_map(|old| {
                let (_, was, _) = old.what.iter().find(|(of, _, now)| *of == kind && *now == name)?;
                Some(beside(&self.base(old)?, was)).filter(|path| path.exists())
            });
            return apart.unwrap_or(here);
        }
        if kind == Kind::Data && self.program.models.contains(&name) {
            return self.model(name);
        }
        if self.is_secret(kind, name) { self.secret.join(name) } else { self.folder(kind).join(name) }
    }

    /// A model may have been left where it was: it is found there, and never has to be fetched a second time because of this.
    fn model(&self, name: &str) -> PathBuf {
        let here = self.data.join(name);
        let left = self.chosen.get(&left(name)).map(PathBuf::from);
        let old = self.program.old.iter().filter_map(|old| {
            let (_, was, _) = old.what.iter().find(|(of, _, now)| *of == Kind::Data && *now == name)?;
            Some(beside(&self.base(old)?, was))
        });
        if here.exists() { here } else { left.into_iter().chain(old).find(|path| path.exists()).unwrap_or(here) }
    }

    /// The common folder of all AI programs (~/.ai, or what AI_ROOT or AI_MODELS says), if the computer has one: then no model belongs to the two places.
    pub fn ai_folder(&self) -> Option<&Path> {
        self.bases.ai.as_deref()
    }

    /// Whether this has models that are left alone.
    pub fn leaves_models(&self) -> bool {
        self.bases.ai.is_some() && !self.program.models.is_empty()
    }

    fn is_left(&self, kind: Kind, name: &str) -> bool {
        kind == Kind::Data && self.bases.ai.is_some() && self.program.models.contains(&name)
    }

    pub fn folder(&self, kind: Kind) -> &Path {
        if kind == Kind::Settings { &self.settings } else { &self.data }
    }

    /// "user", "beside", or "other".
    pub fn choice(&self, kind: Kind) -> &'static str {
        if self.away(kind).is_some() {
            return "other";
        }
        let now = self.folder(kind);
        ["beside", "user"].into_iter().find(|choice| self.place_of(kind, choice).is_ok_and(|place| place == now)).unwrap_or("other")
    }

    /// Whether the program has keys that lie with the settings if the user wants these beside the program.
    pub fn has_secrets(&self) -> bool {
        !self.program.secret.is_empty()
    }

    /// Whether something can be kept beside the program at all.
    pub fn can_beside(&self) -> bool {
        self.beside.is_some()
    }

    /// What is to be done at the next start: the choice, and whether what is there comes along.
    pub fn waiting(&self, kind: Kind) -> Option<(&str, bool)> {
        Some((self.chosen.get(&next(kind))?.as_str(), self.chosen.contains_key(&take(kind))))
    }

    /// The old place, as long as something of ours may still lie there.
    pub fn old(&self, kind: Kind) -> Option<&Path> {
        self.chosen.get(&old(kind)).map(Path::new)
    }

    /// The folder that the user has chosen, if it is not there now.
    pub fn away(&self, kind: Kind) -> Option<&Path> {
        self.told.iter().find_map(|told| match told {
            Told::Away(of, folder) if *of == kind => Some(folder.as_path()),
            _ => None,
        })
    }

    /// How much it is, in bytes. (Of many small files that takes a while: not in the thread of the window.)
    pub fn size(&self, kind: Kind) -> u64 {
        self.names(kind).iter().map(|name| self.file(kind, name)).map(|file| bytes(&file) + companions(&file).map(|(_, one)| bytes(&one)).sum::<u64>()).sum()
    }

    fn names(&self, kind: Kind) -> Vec<&'static str> {
        let all = if kind == Kind::Settings { self.program.settings } else { self.program.data };
        all.iter().copied().filter(|name| !self.is_left(kind, name)).collect()
    }

    fn is_secret(&self, kind: Kind, name: &str) -> bool {
        kind == Kind::Settings && self.program.secret.contains(&name)
    }

    /// Whether there is something of this kind. (A key alone is no setting.)
    fn has(&self, kind: Kind, folder: &Path) -> bool {
        self.names(kind).iter().any(|name| !self.is_secret(kind, name) && folder.join(name).exists())
    }

    fn usual(&self, kind: Kind) -> PathBuf {
        let of = |base: &Path| base.join(FAMILY).join(self.program.name);
        match kind {
            Kind::Settings => of(&self.bases.config),
            // (On a Mac both have the same base.)
            Kind::Data if self.bases.data == self.bases.config => of(&self.bases.data).join("data"),
            Kind::Data => of(&self.bases.data),
        }
    }

    fn place_of(&self, kind: Kind, choice: &str) -> Result<PathBuf, Trouble> {
        match choice {
            "user" => Ok(self.usual(kind)),
            "beside" => self.beside.as_ref().map(|beside| beside.join(kind.word())).ok_or_else(|| Trouble::ReadOnly(self.bases.program.clone().unwrap_or_default())),
            folder => {
                let whole = folder.strip_prefix("~/").map_or_else(|| PathBuf::from(folder), |rest| self.bases.home.join(rest));
                if whole.is_absolute() { Ok(whole) } else { Err(Trouble::NotWhole(folder.to_owned())) }
            }
        }
    }

    fn begin(program: &'static Program, bases: Bases, progress: Option<Progress>, patience: Duration) -> Storage {
        // (Two of a program may start at the same time, and only one of them moves something.)
        // (To read, too: otherwise a shared lock is refused on Windows.)
        let lock = |what: &str| fs::File::options().read(true).write(true).create(true).truncate(false).open(bases.running.join(format!("exo-{what}-{}.lock", program.name))).ok();
        let door = lock("places").filter(|door| door.lock().is_ok());
        let open = lock("open");
        let mut this = Storage::look(program, bases);
        this.bring(open.as_ref(), progress, patience);
        // (As long as the door is closed, nobody else can want it for himself.)
        this._open = open.filter(|open| open.unlock().and_then(|()| open.lock_shared()).is_ok());
        drop(door);
        this
    }

    fn look(program: &'static Program, bases: Bases) -> Storage {
        let own = bases.program.as_ref().map(|folder| folder.join(BESIDE).join(program.name));
        let writable = bases.program.as_deref().is_some_and(crate::can_write);
        let mut this = Storage { program, bases, beside: None, file: PathBuf::new(), chosen: BTreeMap::new(), settings: PathBuf::new(), data: PathBuf::new(), secret: PathBuf::new(), stays: vec![], _open: None, told: vec![] };
        let has_own = own.as_ref().is_some_and(|own| this.has(Kind::Settings, &own.join("settings")) || this.has(Kind::Data, &own.join("data")) || own.join(FILE).is_file());
        // (Beside a program that can only be read, what is there counts, but nothing else can be put there.)
        this.beside = own.filter(|_| writable || has_own);
        let user = this.usual(Kind::Settings).join(FILE);
        let beside = this.beside.as_ref().map(|beside| beside.join(FILE));
        this.file = match beside {
            Some(beside) if beside.is_file() => beside,
            _ if user.is_file() => user,
            Some(beside) if writable => beside,
            _ => user,
        };
        this.chosen = fs::read_to_string(&this.file).map(|text| read(&text)).unwrap_or_default();
        this.settle();
        this
    }

    /// The two places, as they follow from what is chosen and from what is there.
    fn settle(&mut self) {
        self.told.retain(|told| !matches!(told, Told::Away(..)));
        (self.settings, self.data) = (self.usual(Kind::Settings), self.usual(Kind::Data));
        self.secret = self.settings.clone();
        // The rule of all Exo programs: settings beside the program; otherwise those of the user, if he has some; otherwise beside it.
        if let Ok(beside) = self.place_of(Kind::Settings, "beside") {
            let writable = self.bases.program.as_deref().is_some_and(crate::can_write);
            if self.has(Kind::Settings, &beside) || (writable && !self.has(Kind::Settings, &self.settings)) {
                self.settings = beside;
            }
        }
        for kind in KINDS {
            let Some(choice) = self.chosen.get(kind.word()).cloned() else { continue };
            let Ok(folder) = self.place_of(kind, &choice) else { continue };
            // (What the user has named himself has to be there: on another computer, or without the disk, it is not.)
            if !["user", "beside"].contains(&choice.as_str()) && !folder.is_dir() {
                self.told.push(Told::Away(kind, folder));
            } else if kind == Kind::Settings {
                (self.secret, self.settings) = (folder.clone(), folder);
            } else {
                self.data = folder;
            }
        }
        for (kind, folder, _) in &self.stays {
            if *kind == Kind::Settings {
                (self.secret, self.settings) = (folder.clone(), folder.clone());
            } else {
                self.data.clone_from(folder);
            }
        }
    }

    fn base(&self, old: &Old) -> Option<PathBuf> {
        let base = match old.base {
            Base::Config => self.bases.config.clone(),
            Base::Data => self.bases.data.clone(),
            Base::Program => self.bases.program.clone()?,
        };
        Some(if old.folder.is_empty() { base } else { base.join(old.folder) })
    }

    /// What lay somewhere else up to now, and where it goes. Only where there is nothing of this kind yet: so it happens once.
    fn plan(&self, kind: Kind) -> Plan {
        let mut plan = Plan::default();
        if self.chosen.contains_key(kind.word()) || self.chosen.contains_key(&old(kind)) {
            return plan;
        }
        let secret = self.usual(Kind::Settings);
        for from in self.program.old {
            let Some(folder) = self.base(from) else { continue };
            let mut what: Vec<(PathBuf, &str)> = from.what.iter().filter(|(of, ..)| *of == kind).map(|(_, was, now)| (beside(&folder, was), *now)).filter(|(was, now)| was.exists() && !self.is_left(kind, now)).collect();
            // (Keys alone come along, too, but are no reason to do it again.)
            if what.iter().all(|(_, now)| self.is_secret(kind, now) && secret.join(now).exists()) {
                continue;
            }
            let choice = if from.base == Base::Program { "beside" } else { "user" };
            let to = if let Some(first) = plan.steps.first() {
                // (What is large may lie in a place of its own. It goes to where the rest goes: only there it is looked for.)
                what.retain(|(_, now)| self.program.large.contains(now));
                first.to.clone()
            } else {
                let Ok(to) = self.place_of(kind, choice) else {
                    // Beside a program that can only be read: it counts where it is.
                    plan.stays = Some((folder, from));
                    return plan;
                };
                if self.has(kind, &to) {
                    continue;
                }
                to
            };
            let pairs = what.into_iter().map(|(was, now)| Pair { to: if self.is_secret(kind, now) { secret.join(now) } else { to.join(now) }, moves: self.program.large.contains(&now), from: was });
            let pairs: Vec<Pair> = pairs.filter(|pair| !pair.to.exists() && !plan.steps.iter().flat_map(|step| &step.pairs).any(|one| one.to == pair.to)).collect();
            if !pairs.is_empty() {
                plan.steps.push(Step { folder, from, choice, to, pairs });
            }
        }
        plan
    }

    /// What lay at an old place comes along, and a change that was noted down is done: but only if nobody else has the program open, because he would go on writing at the
    /// old place. Otherwise everything stays where it is until a start at which it is the only one.
    fn bring(&mut self, open: Option<&fs::File>, progress: Option<Progress>, patience: Duration) {
        let plans: Vec<(Kind, Plan)> = KINDS.into_iter().map(|kind| (kind, self.plan(kind))).collect();
        let mut files: Vec<PathBuf> = plans.iter().flat_map(|(_, plan)| &plan.steps).flat_map(|step| &step.pairs).map(|pair| pair.from.clone()).collect();
        for kind in KINDS {
            if self.waiting(kind).is_some() {
                files.extend(self.names(kind).iter().map(|name| self.file(kind, name)).filter(|file| file.exists()));
            }
        }
        let something = plans.iter().any(|(_, plan)| !plan.steps.is_empty()) || KINDS.into_iter().any(|kind| self.waiting(kind).is_some());
        let (may, progress): (bool, Progress) = match progress {
            Some(progress) => (true, progress),
            None => (false, &mut |_, _| ()),
        };
        let alone = may && (!something || is_alone(open, &files, patience));
        for (kind, plan) in plans {
            if let Some((folder, from)) = plan.stays {
                self.stays.push((kind, folder, from));
            } else if alone {
                self.bring_old(kind, plan.steps, progress);
            } else if let Some(first) = plan.steps.into_iter().next() {
                self.stays.push((kind, first.folder, first.from));
                if may {
                    self.told.push(Told::Busy(kind));
                }
            }
        }
        self.settle();
        if alone {
            self.do_waiting(progress);
        } else if may {
            for kind in KINDS {
                if self.waiting(kind).is_some() && !self.told.contains(&Told::Busy(kind)) {
                    self.told.push(Told::Busy(kind));
                }
            }
        }
    }

    fn bring_old(&mut self, kind: Kind, steps: Vec<Step>, progress: Progress) {
        for (at, step) in steps.into_iter().enumerate() {
            match carry(&step.pairs, &step.to, progress) {
                // (What is large is moved, and nothing is left of it; but on another disk it was copied.)
                Ok(()) if at > 0 => {
                    if step.pairs.iter().any(|pair| pair.from.exists()) {
                        self.told.push(Told::Brought(kind, step.folder));
                    }
                }
                Ok(()) => {
                    // (The settings beside the program count by themselves; the data only if it is said.)
                    if kind == Kind::Data && step.choice == "beside" {
                        self.chosen.insert(kind.word().to_owned(), step.choice.to_owned());
                    }
                    self.chosen.insert(old(kind), step.folder.to_string_lossy().into_owned());
                    self.told.push(Told::Brought(kind, step.folder));
                    if let Err(error) = self.keep() {
                        self.told.push(Told::Failed(kind, error));
                    }
                }
                Err(error) if at > 0 => self.told.push(Told::Failed(kind, error)),
                Err(error) => {
                    // The old place is used as it is, and it is tried again at the next start.
                    self.stays.push((kind, step.folder, step.from));
                    self.told.push(Told::Failed(kind, error));
                    break;
                }
            }
        }
    }

    fn do_waiting(&mut self, progress: Progress) {
        for kind in KINDS {
            let Some((choice, along)) = self.waiting(kind).map(|(choice, along)| (choice.to_owned(), along)) else { continue };
            self.chosen.remove(&next(kind));
            self.chosen.remove(&take(kind));
            let from = self.folder(kind).to_owned();
            match self.change(kind, &choice, along, progress) {
                Ok(()) if along => self.told.push(Told::Brought(kind, from)),
                Ok(()) => (),
                Err(error) => {
                    // (Noted down only once: otherwise the same would fail at every start.)
                    let _ = self.keep();
                    self.told.push(Told::Failed(kind, error));
                }
            }
        }
    }

    fn check(&self, kind: Kind, choice: &str, along: bool) -> Result<(PathBuf, Vec<Pair>), Trouble> {
        let to = self.place_of(kind, choice)?;
        // (What holds for the folder of the program does not hold for one that the user names: on a Mac nothing is kept beside the program, but anywhere else.)
        if choice == "beside" && !self.bases.program.as_deref().is_some_and(crate::can_write) {
            return Err(Trouble::ReadOnly(to));
        }
        fs::create_dir_all(&to).map_err(|error| Trouble::Failed(to.clone(), error.to_string()))?;
        if !crate::takes_files(&to) {
            return Err(Trouble::ReadOnly(to));
        }
        if !along {
            return Ok((to, vec![]));
        }
        let pairs: Vec<Pair> = self.names(kind).iter().map(|name| Pair { from: self.file(kind, name), to: to.join(name), moves: false }).filter(|pair| pair.from != pair.to && pair.from.exists()).collect();
        // Nothing is written over: what lies there may be newer, or belong to somebody else.
        match pairs.iter().find(|pair| pair.to.exists() && !is_empty(&pair.to)) {
            Some(pair) => Err(Trouble::Exists(pair.to.clone())),
            None => Ok((to, pairs)),
        }
    }

    /// Another place for a kind, from the next start on. `choice`: "user", "beside", or a folder. `along`: what is there is copied to it; the old one stays as it is.
    /// What can be seen to go wrong is said at once.
    pub fn later(&mut self, kind: Kind, choice: &str, along: bool) -> Result<(), Trouble> {
        self.check(kind, choice, along)?;
        self.chosen.insert(next(kind), choice.to_owned());
        if along { self.chosen.insert(take(kind), "yes".to_owned()) } else { self.chosen.remove(&take(kind)) };
        self.keep()
    }

    /// It stays as it is after all.
    pub fn not_later(&mut self, kind: Kind) -> Result<(), Trouble> {
        self.chosen.remove(&next(kind));
        self.chosen.remove(&take(kind));
        self.keep()
    }

    /// The same at once: only if nothing of this kind is open, and nobody writes there.
    pub fn change(&mut self, kind: Kind, choice: &str, along: bool, progress: Progress) -> Result<(), Trouble> {
        let (to, pairs) = self.check(kind, choice, along)?;
        carry(&pairs, &to, progress)?;
        let (before, was) = (self.chosen.clone(), self.folder(kind).to_owned());
        let stay: Vec<(String, PathBuf)> = self.program.models.iter().filter(|name| self.is_left(kind, name)).map(|name| (left(name), self.file(kind, name))).filter(|(_, path)| path.exists()).collect();
        self.chosen.extend(stay.into_iter().map(|(key, path)| (key, path.to_string_lossy().into_owned())));
        self.chosen.insert(kind.word().to_owned(), choice.to_owned());
        if !pairs.is_empty() {
            self.chosen.insert(old(kind), was.to_string_lossy().into_owned());
        }
        if let Err(error) = self.keep() {
            self.chosen = before;
            return Err(error);
        }
        self.settle();
        Ok(())
    }

    /// What was left at the old place is deleted: only if all of it is at the new one, too. (It may have changed there since.)
    pub fn forget_old(&mut self, kind: Kind) -> Result<(), Trouble> {
        let folder = self.old(kind).map(Path::to_owned).ok_or(Trouble::NothingOld)?;
        if folder == self.folder(kind) || self.away(kind).is_some() {
            return Err(Trouble::NothingOld);
        }
        // (As it was called there.)
        let known = self.program.old.iter().find(|old| self.base(old).as_ref() == Some(&folder));
        let pairs: Vec<(PathBuf, PathBuf)> = match known {
            Some(old) => old.what.iter().filter(|(of, _, now)| *of == kind && !self.is_left(kind, now)).map(|(_, was, now)| (beside(&folder, was), self.file(kind, now))).collect(),
            None => self.names(kind).iter().map(|name| (folder.join(name), self.file(kind, name))).collect(),
        };
        let pairs: Vec<(PathBuf, PathBuf)> = pairs.into_iter().filter(|(was, now)| was.exists() && was != now).collect();
        for (was, now) in &pairs {
            whole(was, now)?;
        }
        for (was, _) in &pairs {
            // (The new data base may have been closed since, and has none of these any more.)
            for (_, one) in companions(was) {
                fs::remove_file(&one).map_err(|error| Trouble::Failed(one.clone(), error.to_string()))?;
            }
            if was.is_dir() { fs::remove_dir_all(was) } else { fs::remove_file(was) }.map_err(|error| Trouble::Failed(was.clone(), error.to_string()))?;
        }
        // (Only if nothing else is left in them, and never the folder of the program.)
        for folder in pairs.iter().filter_map(|(was, _)| was.parent()).chain([folder.as_path()]) {
            if Some(folder) != self.bases.program.as_deref() && folder != self.bases.config && folder != self.bases.data {
                let _ = fs::remove_dir(folder);
            }
        }
        self.chosen.remove(&old(kind));
        self.keep()
    }

    fn keep(&self) -> Result<(), Trouble> {
        let failed = |error: io::Error| Trouble::Failed(self.file.clone(), error.to_string());
        fs::create_dir_all(self.file.parent().unwrap_or(Path::new(""))).map_err(failed)?;
        let part = self.file.with_extension("part");
        fs::write(&part, toml::to_string(&self.chosen).map_err(|error| failed(io::Error::other(error)))?).and_then(|()| fs::rename(&part, &self.file)).map_err(failed)
    }
}

fn next(kind: Kind) -> String {
    format!("next-{}", kind.word())
}

fn take(kind: Kind) -> String {
    format!("take-{}", kind.word())
}

fn old(kind: Kind) -> String {
    format!("old-{}", kind.word())
}

fn left(name: &str) -> String {
    format!("left-{name}")
}

/// Only what is a text in it: what somebody has written into it besides must not take the rest away.
fn read(text: &str) -> BTreeMap<String, String> {
    let all: toml::Table = text.parse().unwrap_or_default();
    all.into_iter().filter_map(|(key, value)| Some((key, value.as_str()?.to_owned()))).collect()
}

/// "../other": beside the folder, also if the folder itself is not there.
fn beside(folder: &Path, name: &str) -> PathBuf {
    match name.strip_prefix("../") {
        Some(name) => folder.with_file_name(name),
        None => folder.join(name),
    }
}

/// What SQLite has beside a data base that was not closed in the end: without it the newest entries are lost. It goes wherever its file goes, and no program has to name it.
fn companions(file: &Path) -> impl Iterator<Item = (&'static str, PathBuf)> + '_ {
    ["-wal", "-shm", "-journal"].into_iter().filter_map(|end| {
        let mut name = file.as_os_str().to_owned();
        name.push(end);
        let path = PathBuf::from(name);
        path.is_file().then_some((end, path))
    })
}

/// What comes from one old place.
struct Step {
    folder: PathBuf,
    from: &'static Old,
    choice: &'static str,
    to: PathBuf,
    pairs: Vec<Pair>,
}

#[derive(Default)]
struct Plan {
    /// The first one says where all of it goes.
    steps: Vec<Step>,
    /// It cannot be moved at all, and is used where it is.
    stays: Option<(PathBuf, &'static Old)>,
}

/// Whether nobody else has the program open: one of today has the lock, and one from before this existed has at least its data base open.
fn is_alone(open: Option<&fs::File>, files: &[PathBuf], patience: Duration) -> bool {
    let files: Vec<PathBuf> = files.iter().flat_map(|file| std::iter::once(file.clone()).chain(companions(file).map(|(_, one)| one))).map(|file| fs::canonicalize(&file).unwrap_or(file)).collect();
    let until = Instant::now() + patience;
    let mut locked = false;
    loop {
        // (Where there are no locks, only the second question counts.)
        locked = locked || open.is_none_or(|open| !matches!(open.try_lock(), Err(fs::TryLockError::WouldBlock)));
        if locked && !is_written(&files) {
            return true;
        }
        if Instant::now() >= until {
            return false;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Whether some program has one of them open to write into it, or something in it. (Of programs of other users nothing is seen.)
#[cfg(target_os = "linux")]
fn is_written(files: &[PathBuf]) -> bool {
    let inside = |folder: &Path| fs::read_dir(folder).into_iter().flatten().flatten();
    inside(Path::new("/proc")).filter(|entry| entry.file_name().to_string_lossy().parse::<u32>().is_ok()).any(|process| {
        inside(&process.path().join("fd")).any(|one| {
            fs::read_link(one.path()).is_ok_and(|path| files.iter().any(|file| path.starts_with(file)))
                && fs::read_to_string(process.path().join("fdinfo").join(one.file_name())).is_ok_and(|text| {
                    let flags = text.lines().find_map(|line| line.strip_prefix("flags:")).and_then(|flags| u32::from_str_radix(flags.trim(), 8).ok());
                    flags.is_some_and(|flags| flags & 3 != 0)
                })
        })
    })
}

#[cfg(windows)]
fn is_written(files: &[PathBuf]) -> bool {
    use std::os::windows::fs::OpenOptionsExt;
    // (Others may read it meanwhile, but not write: if somebody has it open for that, Windows says 32, ERROR_SHARING_VIOLATION.)
    files.iter().any(|file| {
        if file.is_dir() {
            let inside: Vec<PathBuf> = fs::read_dir(file).into_iter().flatten().flatten().map(|entry| entry.path()).collect();
            return is_written(&inside);
        }
        fs::File::options().read(true).share_mode(1).open(file).is_err_and(|error| error.raw_os_error() == Some(32))
    })
}

#[cfg(not(any(target_os = "linux", windows)))]
fn is_written(_files: &[PathBuf]) -> bool {
    false
}

struct Pair {
    from: PathBuf,
    to: PathBuf,
    moves: bool,
}

/// All of it, or nothing. First everything is copied into a folder at the new place and compared, then it gets its names.
fn carry(pairs: &[Pair], to: &Path, progress: Progress) -> Result<(), Trouble> {
    if pairs.is_empty() {
        return Ok(());
    }
    let with = |pair: &Pair| {
        let to = |end: &str| { let mut name = pair.to.as_os_str().to_owned(); name.push(end); PathBuf::from(name) };
        let more: Vec<Pair> = companions(&pair.from).map(|(end, from)| Pair { from, to: to(end), moves: pair.moves }).collect();
        std::iter::once(Pair { from: pair.from.clone(), to: pair.to.clone(), moves: pair.moves }).chain(more)
    };
    let pairs = &pairs.iter().flat_map(with).collect::<Vec<Pair>>();
    let part = to.join(PART);
    let done = (|| {
        if part.exists() {
            fs::remove_dir_all(&part).map_err(|error| Trouble::Failed(part.clone(), error.to_string()))?;
        }
        fs::create_dir_all(&part).map_err(|error| Trouble::Failed(part.clone(), error.to_string()))?;
        let all: u64 = pairs.iter().filter(|pair| !pair.moves).map(|pair| bytes(&pair.from)).sum();
        let mut so_far = 0;
        let mut ready = Vec::new();
        for (at, pair) in pairs.iter().enumerate() {
            // (A large one is moved at the end, if it lies on the same disk.)
            if pair.moves && same_disk(&pair.from, &part) {
                continue;
            }
            let copied = part.join(at.to_string());
            copy(&pair.from, &copied, &mut |more| {
                so_far += more;
                progress(so_far, all.max(so_far));
            })
            .and_then(|()| compare(&pair.from, &copied))
            .map_err(|error| Trouble::Failed(pair.from.clone(), error.to_string()))?;
            ready.push((copied, pair));
        }
        let mut placed: Vec<(&Path, &Path)> = Vec::new();
        let moves: Vec<&Pair> = pairs.iter().filter(|pair| !ready.iter().any(|(_, one)| std::ptr::eq(*one, *pair))).collect();
        for (from, pair) in ready.iter().map(|(copied, pair)| (copied.as_path(), *pair)).chain(moves.into_iter().map(|pair| (pair.from.as_path(), pair))) {
            let put = || {
                fs::create_dir_all(pair.to.parent().unwrap_or(to))?;
                if is_empty(&pair.to) {
                    fs::remove_dir(&pair.to)?;
                }
                fs::rename(from, &pair.to)
            };
            if let Err(error) = put() {
                // What was placed already goes back.
                for (from, to) in placed.iter().rev() {
                    let _ = fs::rename(to, from);
                }
                return Err(Trouble::Failed(pair.to.clone(), error.to_string()));
            }
            placed.push((from, &pair.to));
        }
        Ok(())
    })();
    let _ = fs::remove_dir_all(&part);
    done
}

/// Whether something can simply be renamed from one to the other: tried with an empty file, because nobody else knows it better.
fn same_disk(from: &Path, to: &Path) -> bool {
    let Some(beside) = from.parent() else { return false };
    let (one, two) = (beside.join(format!(".exo-{}.probe", std::process::id())), to.join("probe"));
    let same = fs::write(&one, b"").and_then(|()| fs::rename(&one, &two)).is_ok();
    let _ = (fs::remove_file(&one), fs::remove_file(&two));
    same
}

fn is_empty(path: &Path) -> bool {
    fs::read_dir(path).is_ok_and(|mut inside| inside.next().is_none())
}

fn bytes(path: &Path) -> u64 {
    let Ok(kind) = fs::symlink_metadata(path) else { return 0 };
    if !kind.is_dir() {
        return kind.len();
    }
    fs::read_dir(path).into_iter().flatten().flatten().map(|entry| bytes(&entry.path())).sum()
}

fn copy(from: &Path, to: &Path, more: &mut dyn FnMut(u64)) -> io::Result<()> {
    let kind = fs::symlink_metadata(from)?;
    if kind.is_dir() {
        fs::create_dir_all(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            copy(&entry.path(), &to.join(entry.file_name()), more)?;
        }
        // (A folder that only the user may open stays one.)
        return fs::set_permissions(to, kind.permissions());
    }
    if kind.is_file() {
        fs::copy(from, to)?;
        // (Not what the system says that it has copied: Windows counts otherwise.)
        more(kind.len());
        // (By its time a file is found again: the newest first.)
        let timed = fs::File::options().write(true).open(to).and_then(|file| file.set_modified(kind.modified()?));
        return timed.or_else(|error| if kind.permissions().readonly() { Ok(()) } else { Err(error) });
    }
    link(from, to)
}

#[cfg(unix)]
fn link(from: &Path, to: &Path) -> io::Result<()> {
    if fs::symlink_metadata(from)?.is_symlink() {
        return std::os::unix::fs::symlink(fs::read_link(from)?, to);
    }
    // (A socket of a program that runs: nothing to keep.)
    Ok(())
}

#[cfg(not(unix))]
fn link(_from: &Path, _to: &Path) -> io::Result<()> {
    Err(io::Error::other("a link cannot be taken along"))
}

/// Every file is there with the same content.
fn compare(from: &Path, to: &Path) -> io::Result<()> {
    let kind = fs::symlink_metadata(from)?;
    if kind.is_dir() {
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            compare(&entry.path(), &to.join(entry.file_name()))?;
        }
        return Ok(());
    }
    if !kind.is_file() {
        return Ok(());
    }
    let differs = || io::Error::other("the copy is not the same");
    if fs::metadata(to)?.len() != kind.len() {
        return Err(differs());
    }
    let (mut one, mut two) = (fs::File::open(from)?, fs::File::open(to)?);
    let (mut a, mut b) = (vec![0; 1 << 18], vec![0; 1 << 18]);
    let mut left = kind.len();
    while left > 0 {
        let now = left.min(a.len() as u64) as usize;
        one.read_exact(&mut a[..now])?;
        two.read_exact(&mut b[..now])?;
        if a[..now] != b[..now] {
            return Err(differs());
        }
        left -= now as u64;
    }
    Ok(())
}

/// Every file of the one is in the other, too.
fn whole(from: &Path, to: &Path) -> Result<(), Trouble> {
    if from.is_dir() {
        for entry in fs::read_dir(from).map_err(|error| Trouble::Failed(from.to_owned(), error.to_string()))?.flatten() {
            whole(&entry.path(), &to.join(entry.file_name()))?;
        }
        return Ok(());
    }
    if !from.is_file() || to.is_file() { Ok(()) } else { Err(Trouble::Missing(from.to_owned())) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As the picture browser is: all in one folder up to now, beside the program or in that of the user, and a key.
    static BROWSER: Program = Program {
        name: "browser",
        settings: &["settings.json", "plugins", "skins", "keys.json"],
        data: &["index.db", "undo.json", "map"],
        secret: &["keys.json"],
        large: &["index.db"],
        models: &[],
        old: &[
            Old { base: Base::Program, folder: "exoimagebrowser-data", what: WHAT },
            Old { base: Base::Config, folder: "exoimagebrowser", what: WHAT },
        ],
    };
    const WHAT: &[(Kind, &str, &str)] = &[
        (Kind::Settings, "settings.json", "settings.json"), (Kind::Settings, "plugins", "plugins"), (Kind::Settings, "keys.json", "keys.json"),
        (Kind::Data, "index.db", "index.db"), (Kind::Data, "undo.json", "undo.json"), (Kind::Data, "map", "map"),
    ];
    /// As the viewer is: a file beside the program with another name, and a folder beside the other one.
    static VIEWER: Program = Program {
        name: "viewer",
        settings: &["settings.toml", "window"],
        data: &["models", "marks.txt"],
        secret: &[],
        large: &["models"],
        models: &["models"],
        old: &[
            Old { base: Base::Program, folder: "", what: &[(Kind::Settings, "exoimageviewer-settings.toml", "settings.toml")] },
            Old { base: Base::Config, folder: "exoimageviewer", what: &[(Kind::Settings, "settings.toml", "settings.toml"), (Kind::Settings, "../exoimageviewer-window", "window"), (Kind::Data, "marks.txt", "marks.txt")] },
            Old { base: Base::Data, folder: "exoimageviewer", what: &[(Kind::Data, "models", "models")] },
        ],
    };

    /// As the player is: what is large lies in a third place, also if the rest is beside the program.
    static MOTION: Program = Program {
        name: "motion",
        settings: &["settings.toml"],
        data: &["memory.db", "tools", "models/one"],
        secret: &[],
        large: &["tools", "models/one"],
        models: &[],
        old: &[
            Old { base: Base::Program, folder: "exomotion-data", what: &[(Kind::Settings, "settings.toml", "settings.toml"), (Kind::Data, "memory.db", "memory.db"), (Kind::Data, "tools", "tools")] },
            Old { base: Base::Data, folder: "exomotion", what: &[(Kind::Data, "tools", "tools"), (Kind::Data, "models/one", "models/one")] },
        ],
    };

    struct Trial(PathBuf);

    impl Trial {
        fn new(name: &str) -> Trial {
            let folder = std::env::temp_dir().join(format!("exo-storage-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&folder);
            fs::create_dir_all(folder.join("program")).unwrap();
            Trial(folder)
        }

        fn at(&self, name: &str) -> PathBuf {
            name.split('/').fold(self.0.clone(), |path, part| path.join(part))
        }

        fn write(&self, name: &str, text: &str) {
            fs::create_dir_all(self.at(name).parent().unwrap()).unwrap();
            fs::write(self.at(name), text).unwrap();
        }

        fn read(&self, name: &str) -> String {
            fs::read_to_string(self.at(name)).unwrap_or_default()
        }

        fn open(&self, program: &'static Program) -> Storage {
            Storage::begin(program, Bases { home: self.at("home"), config: self.at("config"), data: self.at("share"), program: Some(self.at("program")), running: self.0.clone(), ai: ai_folder(None, None, &self.at("home")) }, Some(&mut |_, _| ()), Duration::ZERO)
        }

        fn open_again(&self, program: &'static Program, before: Storage) -> Storage {
            let bases = before.bases.clone();
            let ends = std::thread::spawn(move || { std::thread::sleep(Duration::from_millis(100)); drop(before) });
            let again = Storage::begin(program, bases, Some(&mut |_, _| ()), PATIENCE);
            ends.join().unwrap();
            again
        }
    }

    impl Drop for Trial {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_new_program_has_its_settings_beside_it_and_its_data_with_the_user() {
        let trial = Trial::new("new");
        let all = trial.open(&BROWSER);
        assert_eq!((all.settings(), all.data(), all.secret()), (trial.at("program/exo-data/browser/settings").as_path(), trial.at("share/exo/browser").as_path(), trial.at("config/exo/browser").as_path()));
        assert!(all.told.is_empty() && fs::read_dir(trial.at("program")).unwrap().next().is_none(), "nothing is made before something is written");
        assert_eq!((all.choice(Kind::Settings), all.choice(Kind::Data)), ("beside", "user"));
        trial.write("config/exo/browser/settings.json", "{}");
        assert_eq!(trial.open(&BROWSER).settings(), trial.at("config/exo/browser"), "nobody loses what he has set");
        trial.write("program/exo-data/browser/settings/settings.json", "{}");
        assert_eq!(trial.open(&BROWSER).settings(), trial.at("program/exo-data/browser/settings"), "what lies beside it counts first");
    }

    #[test]
    fn what_lay_in_the_folder_of_the_user_comes_along_once() {
        let trial = Trial::new("user");
        for (name, text) in [("settings.json", "a"), ("plugins/one/plugin.toml", "p"), ("keys.json", "k"), ("index.db", "large"), ("index.db-wal", "newest"), ("undo.json", "u"), ("foreign.txt", "f")] {
            trial.write(&format!("config/exoimagebrowser/{name}"), text);
        }
        let mut all = trial.open(&BROWSER);
        assert_eq!((all.settings(), all.data()), (trial.at("config/exo/browser").as_path(), trial.at("share/exo/browser").as_path()));
        assert_eq!(all.told, [Told::Brought(Kind::Settings, trial.at("config/exoimagebrowser")), Told::Brought(Kind::Data, trial.at("config/exoimagebrowser"))]);
        assert_eq!([trial.read("config/exo/browser/settings.json"), trial.read("config/exo/browser/plugins/one/plugin.toml"), trial.read("config/exo/browser/keys.json"), trial.read("share/exo/browser/index.db"), trial.read("share/exo/browser/undo.json")], ["a", "p", "k", "large", "u"]);
        assert!(trial.read("share/exo/browser/index.db-wal") == "newest" && !trial.at("config/exoimagebrowser/index.db-wal").exists(), "a data base is never torn apart");
        assert!(!trial.at("config/exoimagebrowser/index.db").exists() && trial.at("config/exoimagebrowser/undo.json").is_file(), "only the large one is moved");
        assert!(!trial.at("share/exo/browser").join(PART).exists() && !trial.at("config/exo/browser").join(PART).exists());
        // Only once: what has changed is not written over, and what was deleted does not come back.
        trial.write("config/exo/browser/settings.json", "new");
        fs::remove_file(trial.at("share/exo/browser/undo.json")).unwrap();
        let again = trial.open(&BROWSER);
        assert!(again.told.is_empty() && trial.read("config/exo/browser/settings.json") == "new" && !trial.at("share/exo/browser/undo.json").exists());
        // The old ones go when the user says so, and only if nothing is missing; what is not ours stays.
        assert_eq!(all.forget_old(Kind::Data), Err(Trouble::Missing(trial.at("config/exoimagebrowser/undo.json"))));
        all.forget_old(Kind::Settings).unwrap();
        assert!(!trial.at("config/exoimagebrowser/settings.json").exists() && !trial.at("config/exoimagebrowser/plugins").exists() && trial.at("config/exoimagebrowser/foreign.txt").is_file());
        assert!(all.old(Kind::Settings).is_none() && all.forget_old(Kind::Settings) == Err(Trouble::NothingOld));
    }

    #[test]
    fn what_lay_beside_the_program_stays_beside_it() {
        let trial = Trial::new("beside");
        trial.write("program/exoimagebrowser-data/settings.json", "a");
        trial.write("program/exoimagebrowser-data/index.db", "large");
        trial.write("program/exoimagebrowser-data/keys.json", "k");
        let all = trial.open(&BROWSER);
        assert_eq!((all.settings(), all.data()), (trial.at("program/exo-data/browser/settings").as_path(), trial.at("program/exo-data/browser/data").as_path()));
        assert!(trial.read("program/exo-data/browser/data/index.db") == "large" && trial.read("config/exo/browser/keys.json") == "k", "a key does not stay beside it by itself");
        let again = trial.open(&BROWSER);
        assert_eq!((again.settings(), again.data(), again.told.len()), (all.settings(), all.data(), 0));
        // Another name, and a folder beside the other one.
        let trial = Trial::new("names");
        trial.write("program/exoimageviewer-settings.toml", "a = 1");
        trial.write("share/exoimageviewer/models/one/x.onnx", "m");
        let mut all = trial.open(&VIEWER);
        assert!(trial.read("program/exo-data/viewer/settings/settings.toml") == "a = 1" && trial.read("share/exo/viewer/models/one/x.onnx") == "m");
        all.forget_old(Kind::Settings).unwrap();
        assert!(!trial.at("program/exoimageviewer-settings.toml").exists() && trial.at("program").is_dir());
        let trial = Trial::new("other");
        trial.write("config/exoimageviewer-window/window.toml", "w");
        let mut all = trial.open(&VIEWER);
        assert_eq!(trial.read("config/exo/viewer/window/window.toml"), "w");
        all.forget_old(Kind::Settings).unwrap();
        assert!(!trial.at("config/exoimageviewer-window").exists() && trial.at("config").is_dir());
        // The data in one place, and what is large in another one.
        let trial = Trial::new("third");
        trial.write("config/exoimageviewer/marks.txt", "m");
        trial.write("share/exoimageviewer/models/x.onnx", "large");
        let all = trial.open(&VIEWER);
        assert!(trial.read("share/exo/viewer/marks.txt") == "m" && trial.read("share/exo/viewer/models/x.onnx") == "large" && all.told.len() == 1);
    }

    #[test]
    fn what_is_large_goes_to_where_the_rest_goes() {
        let trial = Trial::new("tools");
        trial.write("program/exomotion-data/memory.db", "m");
        trial.write("share/exomotion/tools/yt", "t");
        trial.write("share/exomotion/models/one/x", "x");
        trial.write("share/exomotion/models/not-ours/y", "y");
        let all = trial.open(&MOTION);
        assert_eq!((all.choice(Kind::Data), trial.read("program/exo-data/motion/data/memory.db"), trial.read("program/exo-data/motion/data/tools/yt")), ("beside", "m".to_owned(), "t".to_owned()));
        assert!(all.told.len() == 1 && !trial.at("share/exomotion/tools").exists(), "moved, so there is nothing to be said about it");
        assert!(trial.read("program/exo-data/motion/data/models/one/x") == "x" && !trial.at("share/exomotion/models/one").exists() && trial.read("share/exomotion/models/not-ours/y") == "y", "only what is named");
    }

    #[test]
    fn models_are_left_alone_where_there_is_a_common_folder_for_them() {
        let trial = Trial::new("ai");
        trial.write("home/.ai/models/maker/common.gguf", "common");
        trial.write("config/exoimageviewer/marks.txt", "m");
        trial.write("share/exoimageviewer/models/own.onnx", "own");
        let mut all = trial.open(&VIEWER);
        let own = trial.at("share/exoimageviewer/models");
        assert_eq!((trial.read("share/exo/viewer/marks.txt"), all.file(Kind::Data, "models"), all.size(Kind::Data)), ("m".to_owned(), own.clone(), 1), "the rest comes along; those of its own stay, and are found");
        assert!(all.leaves_models() && all.ai_folder() == Some(trial.at("home/.ai").as_path()) && !trial.at("share/exo/viewer/models").exists());
        // Also with a change, and when the old ones are deleted.
        trial.write("share/exo/viewer/models/new.onnx", "new");
        all.later(Kind::Data, "beside", true).unwrap();
        drop(all);
        let mut all = trial.open(&VIEWER);
        assert_eq!((trial.read("program/exo-data/viewer/data/marks.txt"), all.file(Kind::Data, "models")), ("m".to_owned(), trial.at("share/exo/viewer/models")));
        all.forget_old(Kind::Data).unwrap();
        assert!(!trial.at("share/exo/viewer/marks.txt").exists() && !trial.at("program/exo-data/viewer/data/models").exists());
        assert_eq!([trial.read("share/exo/viewer/models/new.onnx"), trial.read("share/exoimageviewer/models/own.onnx"), trial.read("home/.ai/models/maker/common.gguf")], ["new", "own", "common"], "no model was touched");
        assert_eq!(trial.open(&VIEWER).file(Kind::Data, "models"), trial.at("share/exo/viewer/models"));
    }

    /// The old places of the AI programs are links into the common folder: a link is taken along or deleted as a link, and what it leads to stays.
    #[cfg(unix)]
    #[test]
    fn nothing_is_touched_through_a_link() {
        let trial = Trial::new("link");
        trial.write("home/.ai/ollama/blobs/one", "common");
        trial.write("config/exoimagebrowser/undo.json", "u");
        std::os::unix::fs::symlink(trial.at("home/.ai/ollama"), trial.at("config/exoimagebrowser/map")).unwrap();
        let mut all = trial.open(&BROWSER);
        assert!(fs::symlink_metadata(trial.at("share/exo/browser/map")).unwrap().is_symlink() && trial.read("share/exo/browser/map/blobs/one") == "common");
        all.forget_old(Kind::Data).unwrap();
        assert!(fs::symlink_metadata(trial.at("config/exoimagebrowser/map")).is_err() && trial.read("home/.ai/ollama/blobs/one") == "common");
    }

    #[test]
    fn nothing_is_moved_while_the_program_is_open_another_time() {
        // An older version, which has no lock: its data base is open. The settings wait, too.
        let trial = Trial::new("older");
        trial.write("program/exomotion-data/settings.toml", "s");
        trial.write("program/exomotion-data/memory.db", "one");
        trial.write("share/exomotion/tools/yt", "t");
        let window = fs::File::options().append(true).open(trial.at("program/exomotion-data/memory.db")).unwrap();
        let all = trial.open(&MOTION);
        assert_eq!(all.told, [Told::Busy(Kind::Settings), Told::Busy(Kind::Data)]);
        assert_eq!([all.file(Kind::Settings, "settings.toml"), all.file(Kind::Data, "memory.db"), all.file(Kind::Data, "tools")], [trial.at("program/exomotion-data/settings.toml"), trial.at("program/exomotion-data/memory.db"), trial.at("share/exomotion/tools")], "all of it is used where it is");
        drop(window);
        // A call on the command line never moves anything, and says nothing about it.
        let call = Storage::begin(&MOTION, all.bases.clone(), None, Duration::ZERO);
        assert!(call.told.is_empty() && call.file(Kind::Data, "memory.db") == trial.at("program/exomotion-data/memory.db"));
        drop(call);
        // One of today, which has nothing open.
        assert_eq!(trial.open(&MOTION).told.len(), 2);
        assert!(!trial.at("program/exo-data").exists());
        drop(all);
        let mut all = trial.open(&MOTION);
        assert!(trial.read("program/exo-data/motion/data/memory.db") == "one" && trial.read("program/exo-data/motion/data/tools/yt") == "t" && all.told.len() == 2);
        // The same with a change that was noted down: it is not forgotten.
        all.later(Kind::Data, "user", true).unwrap();
        let second = trial.open(&MOTION);
        assert_eq!((second.data(), &second.told[..], second.waiting(Kind::Data)), (all.data(), &[Told::Busy(Kind::Data)][..], Some(("user", true))));
        drop(second);
        // The program has started itself again, and is still there for a moment.
        let all = trial.open_again(&MOTION, all);
        assert_eq!((all.choice(Kind::Data), trial.read("share/exo/motion/memory.db")), ("user", "one".to_owned()));
        // Who only reads does not disturb.
        let trial = Trial::new("reads");
        trial.write("program/exomotion-data/memory.db", "one");
        let reads = fs::File::open(trial.at("program/exomotion-data/memory.db")).unwrap();
        assert_eq!(trial.open(&MOTION).told, [Told::Brought(Kind::Data, trial.at("program/exomotion-data"))]);
        drop(reads);
    }

    #[test]
    fn a_change_waits_for_the_next_start() {
        let trial = Trial::new("later");
        trial.write("config/exo/browser/settings.json", "a");
        trial.write("config/exo/browser/keys.json", "k");
        trial.write("share/exo/browser/index.db", "one");
        let mut all = trial.open(&BROWSER);
        let disk = trial.at("disk/mine");
        all.later(Kind::Data, disk.to_str().unwrap(), true).unwrap();
        all.later(Kind::Settings, "beside", true).unwrap();
        assert_eq!((all.data(), all.waiting(Kind::Data)), (trial.at("share/exo/browser").as_path(), Some((disk.to_str().unwrap(), true))), "not yet");
        // (It is still written there.)
        trial.write("share/exo/browser/index.db", "two");
        trial.write("share/exo/browser/index.db-wal", "three");
        let mut seen = Vec::new();
        let bases = all.bases.clone();
        drop(all);
        let mut all = Storage::begin(&BROWSER, bases, Some(&mut |done, all| seen.push((done, all))), Duration::ZERO);
        assert!(all.data() == disk && trial.read("disk/mine/index.db") == "two" && trial.read("share/exo/browser/index.db") == "two");
        assert_eq!(seen.last().map(|(done, all)| done == all), Some(true));
        assert!(all.waiting(Kind::Data).is_none() && all.told.len() == 2 && trial.read("disk/mine/index.db-wal") == "three");
        fs::remove_file(trial.at("disk/mine/index.db-wal")).unwrap();
        // Now the user wants it himself: the key goes along.
        assert_eq!((all.secret(), trial.read("program/exo-data/browser/settings/keys.json")), (trial.at("program/exo-data/browser/settings").as_path(), "k".to_owned()));
        all.forget_old(Kind::Data).unwrap();
        assert!(!trial.at("share/exo/browser").exists() && trial.at("share").is_dir());
        let again = trial.open(&BROWSER);
        assert_eq!((again.data(), again.settings(), again.told.len()), (all.data(), all.settings(), 0));
        // Back to where it was, without taking anything along; and thought better of it.
        let mut all = again;
        all.later(Kind::Data, "user", false).unwrap();
        all.not_later(Kind::Data).unwrap();
        assert_eq!(trial.open(&BROWSER).data(), disk);
    }

    /// Without a folder beside the program, as it is on a Mac: so this one says the same on every system.
    #[test]
    fn another_folder_can_be_chosen_on_every_system() {
        let trial = Trial::new("named");
        trial.write("config/exo/browser/settings.json", "a");
        trial.write("share/exo/browser/index.db", "one");
        let mut bases = trial.open(&BROWSER).bases.clone();
        bases.program = None;
        let mut all = Storage::begin(&BROWSER, bases.clone(), Some(&mut |_, _| ()), Duration::ZERO);
        let disk = trial.at("disk/mine");
        assert!(matches!(all.later(Kind::Data, "beside", true), Err(Trouble::ReadOnly(_))));
        all.later(Kind::Data, disk.to_str().unwrap(), true).unwrap();
        drop(all);
        let mut all = Storage::begin(&BROWSER, bases, Some(&mut |_, _| ()), Duration::ZERO);
        assert_eq!((all.data(), trial.read("disk/mine/index.db")), (disk.as_path(), "one".to_owned()));
        all.change(Kind::Data, "user", false, &mut |_, _| ()).unwrap();
        assert_eq!(all.data(), trial.at("share/exo/browser"));
    }

    #[test]
    fn nothing_is_written_over_and_nothing_begins_elsewhere_without_a_word() {
        let trial = Trial::new("over");
        trial.write("share/exo/browser/index.db", "mine");
        trial.write("disk/index.db", "of somebody else");
        let disk = trial.at("disk");
        let mut all = trial.open(&BROWSER);
        assert_eq!(all.later(Kind::Data, disk.to_str().unwrap(), true), Err(Trouble::Exists(disk.join("index.db"))));
        assert_eq!(all.later(Kind::Data, "relative", false), Err(Trouble::NotWhole("relative".to_owned())));
        // It was free when it was noted down, and is not any more.
        let free = trial.at("free");
        all.later(Kind::Data, free.to_str().unwrap(), true).unwrap();
        trial.write("free/index.db", "came in between");
        drop(all);
        let all = trial.open(&BROWSER);
        assert_eq!((all.data(), &all.told[..]), (trial.at("share/exo/browser").as_path(), &[Told::Failed(Kind::Data, Trouble::Exists(free.join("index.db")))][..]));
        assert!(trial.open(&BROWSER).told.is_empty() && trial.read("free/index.db") == "came in between", "tried once");
        // A disk that is not there.
        let mut all = all;
        all.change(Kind::Data, disk.to_str().unwrap(), false, &mut |_, _| ()).unwrap();
        assert_eq!(all.data(), disk);
        fs::rename(&disk, trial.at("away")).unwrap();
        let all = trial.open(&BROWSER);
        assert_eq!((all.away(Kind::Data), all.choice(Kind::Data), disk.exists()), (Some(disk.as_path()), "other", false));
        fs::rename(trial.at("away"), &disk).unwrap();
        assert_eq!(trial.open(&BROWSER).data(), disk);
    }

    #[test]
    fn a_copy_that_fails_leaves_everything_as_it_was() {
        let trial = Trial::new("fails");
        trial.write("config/exoimagebrowser/settings.json", "a");
        // (A file where a folder would have to be.)
        trial.write("config/exo", "in the way");
        let all = trial.open(&BROWSER);
        assert!(matches!(&all.told[..], [Told::Failed(Kind::Settings, _)]), "{:?}", all.told);
        assert!(trial.read("config/exoimagebrowser/settings.json") == "a" && all.old(Kind::Settings).is_none());
        assert_eq!((all.settings(), all.file(Kind::Settings, "settings.json")), (trial.at("config/exoimagebrowser").as_path(), trial.at("config/exoimagebrowser/settings.json")), "nobody begins without his settings");
        fs::remove_file(trial.at("config/exo")).unwrap();
        drop(all);
        assert_eq!(trial.open(&BROWSER).told, [Told::Brought(Kind::Settings, trial.at("config/exoimagebrowser"))], "tried again");
        assert_eq!(read("a = 1\nold-data = 'C:\\x'\ndata = \"beside\""), BTreeMap::from([("data".to_owned(), "beside".to_owned()), ("old-data".to_owned(), "C:\\x".to_owned())]));
    }
}
