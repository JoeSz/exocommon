//! exocommon-sample [--ok] [--lang hu] [--skins FOLDER] [--dark | --light] [--pictures FOLDER] [--page KEY] [--shot FILE] [--system] [--cards] [--size 900x700] [--tray] [--look FOLDER]
//!
//! With --pictures it plays through its pages without a screen and takes a picture of each. With --look: of what the other windows have in common.

mod everything;
mod pictures;

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use exocommon::looks::{Heard, Plain};
use exocommon::skin::{Colors, Rgb};
use exocommon::storage::{Pressed, Program, Storage, StoragePage};
use exocommon::{CardSize, Event, Looks, Run, Sample, Settings, Value};
use slint::ComponentHandle;

slint::include_modules!();
exocommon::settings_window!(SettingsWindow);
exocommon::tray_icon!();
exocommon::common_look!(LookWindow, PartsWindow);

const ICONS: [(&str, &str); 3] = [
    ("red", r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect width="24" height="24" rx="6" fill="#d9453d"/><circle cx="12" cy="12" r="5" fill="#fff"/></svg>"##),
    ("green", r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect width="24" height="24" rx="6" fill="#3a9d5d"/><circle cx="12" cy="12" r="5" fill="#fff"/></svg>"##),
    ("blue", r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect width="24" height="24" rx="6" fill="#3f73c4"/><circle cx="12" cy="12" r="5" fill="#fff"/></svg>"##),
];

/// A program that shows itself in the colours and with the icons of a skin: a folder list, and six pictures.
fn card(sample: &Sample) -> String {
    let [window, text, field, _, accent, ..] = sample.colors.all().map(|color| color.unwrap_or(Rgb([128; 3])).text());
    let icons: String = ["folder", "edit-find", "settings-configure"].iter().enumerate().map(|(at, name)| sample.icon(&[name], ICONS[at].1, 14, 10 + at as i32 * 18, 15)).collect();
    let pictures: String = (0..6).map(|at| format!(r#"<rect x="{}" y="{}" width="21" height="21" rx="3" fill="{}"/>"#, 43 + at % 3 * 25, 6 + at / 3 * 31, if at == 1 { &accent } else { &text })).collect();
    format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 72"><rect width="120" height="72" fill="{window}"/><rect x="5" y="5" width="32" height="62" rx="3" fill="{field}"/>{icons}{pictures}</svg>"#)
}

/// What this program keeps, and where it was before. (`Storage::in_one` is for trials: nothing of a user is touched here.)
static KEEPS: Program = Program { name: "sample", settings: &["settings.toml", "keys.json"], data: &["index.db", "cache"], secret: &["keys.json"], large: &["index.db"], models: &[], old: &[] };

fn trial() -> Storage {
    let folder = std::env::temp_dir().join("exocommon-sample");
    let _ = std::fs::create_dir_all(&folder);
    Storage::in_one(&KEEPS, &folder)
}

fn stored(page: &StoragePage, all: &mut Settings, storage: &Storage) {
    let l = all.language;
    let contents = [["How the window looks, keys. Small: worth a backup.", "Aussehen des Fensters, Schlüssel. Klein: eine Sicherung wert.", "Az ablak kinézete, kulcsok. Kicsi: érdemes menteni."][l], ["The index and the small pictures.", "Der Index und die kleinen Bilder.", "Az index és a kis képek."][l]];
    page.list(all.common("storage").group(), l, storage, contents);
}

/// What can be set. The texts come out of the program's own translations; here they simply stand beside each other.
fn list(all: &mut Settings, looks: &Looks, page: &StoragePage, storage: &Storage) {
    let l = all.language;
    let t = |texts: [&'static str; 3]| texts[l];
    all.common("general")
        .head(t(["Program", "Programm", "Program"]))
        .switch("tray", t(["Icon in the tray", "Symbol neben der Uhr", "Ikon a tálcán"]), t(["The program stays there when its window is closed.", "Das Programm bleibt dort, wenn sein Fenster geschlossen wird.", "A program ott marad, ha bezárod az ablakát."]), true)
        .list("start", t(["At the start", "Beim Start", "Indításkor"]), "", &[t(["Empty window", "Leeres Fenster", "Üres ablak"]), t(["The last folder", "Der letzte Ordner", "Az utolsó mappa"])], 1)
        .pictures("icon", t(["Icon of the program", "Symbol des Programms", "A program ikonja"]), "", &ICONS, 34, 1)
        .list("with", t(["Open with", "Öffnen mit", "Megnyitás ezzel"]), "", &["ExoImageViewer", "GIMP", "Krita"], usize::MAX).hint(t(["Choose", "Auswählen", "Válassz"]))
        .number("rest", t(["Pause between two pictures", "Pause zwischen zwei Bildern", "Szünet két kép között"]), "", 1..=60, 5).unit("s")
        .pair("size", t(["Size of the preview", "Größe der Vorschau", "Az előnézet mérete"]), "", 16..=4096, (800, 600)).unit("px")
        .head(t(["Files", "Dateien", "Fájlok"]))
        .folder("folder", t(["Folder for pictures", "Ordner für Bilder", "Képek mappája"]), t(["Empty: beside the original.", "Leer: neben dem Original.", "Üresen: az eredeti mellé."]), "~/Pictures", "")
        .text("name", t(["Name of the copies", "Name der Kopien", "A másolatok neve"]), "", "{name}-copy", "")
        .button("forget", t(["Last opened", "Zuletzt geöffnet", "Legutóbb megnyitott"]), "", t(["Forget all", "Alle vergessen", "Mind törlése"]))
        // (Below, because the pictures know the places of the lines above.)
        .tray_look(l, "auto", true).windows(l, true, true).letters(l, 14);
    looks.fill_page(all).before("skins").switch("clear", t(["Slightly transparent menus", "Leicht durchscheinende Menüs", "Kissé áttetsző menük"]), "", true);
    all.page("toolbar", t(["Toolbar", "Werkzeugleiste", "Eszköztár"]), "toolbar").own("toolbar").within(1).switch("names", t(["With names", "Mit Namen", "Nevekkel"]), t(["Between two things that the program draws itself.", "Zwischen zwei Dingen, die das Programm selbst zeichnet.", "Két saját rajzú dolog között."]), true).also(&[t(["Order of the buttons", "Reihenfolge der Knöpfe", "A gombok sorrendje"])]);
    all.page("keys", t(["Keys", "Tasten", "Billentyűk"]), "keys").switch("tray", t(["Icon in the tray", "Symbol neben der Uhr", "Ikon a tálcán"]), "", true).keys("shot", t(["Screenshot", "Bildschirmfoto", "Képernyőkép"]), "", "Ctrl+Print").keys("none", t(["Next picture", "Nächstes Bild", "Következő kép"]), "", "").own("keys").button("usual", t(["All keys as usual", "Alle Tasten wie üblich", "Minden billentyű a szokásos"]), "", t(["Reset", "Zurücksetzen", "Visszaállítás"]));
    all.page("index", "Index", "engines").folders("watched", t(["Folders", "Ordner", "Mappák"]), t(["Collected in the background.", "Werden im Hintergrund erfasst.", "A háttérben összegyűjti őket."]), &["/home/anna/Pictures", "/media/anna/Archive"])
        .button("state", t(["State", "Stand", "Állapot"]), "38 214 / 61 854", t(["Pause", "Pause", "Szünet"])).progress(62)
        .button("paused", t(["State", "Stand", "Állapot"]), "38 214 / 61 854", t(["Go on", "Fortsetzen", "Folytatás"])).progress(62).run(Run::Paused)
        .button("done", t(["State", "Stand", "Állapot"]), "61 854", t(["Pause", "Pause", "Szünet"])).progress(100).done_buttons(&[t(["Once more", "Noch einmal", "Újra"])])
        .button("stuck", t(["State", "Stand", "Állapot"]), t(["The folder cannot be reached.", "Der Ordner ist nicht erreichbar.", "A mappa nem érhető el."]), t(["Once more", "Noch einmal", "Újra"])).progress(62).run(Run::Stuck)
        .folder("file", t(["Folder of the index", "Ordner des Index", "Az index mappája"]), "", "", "/home/anna/.local/share/index").full().text("command", "", "", "", "sudo pacman -S yt-dlp deno").full().read_only()
        .picture("qr", ICONS[2].1, (90, 90));
    all.page("texts", t(["Instructions", "Anweisungen", "Utasítások"]), "texts").group()
        .long_text("prompt", t(["For every work", "Für jede Arbeit", "Minden munkához"]), t(["Said to every model.", "Wird jedem Modell gesagt.", "Minden modell megkapja."]), 6, "").hint("…");
    all.common("plugins").group()
        .item("ocr", "words", t(["Text in pictures", "Text in Bildern", "Szöveg a képeken"]), t(["Finds words in photographs.", "Findet Wörter in Fotos.", "Szavakat talál a fényképeken."]), Some(true)).badge("1.2.0", 0).buttons(&[t(["Settings", "Einstellungen", "Beállítások"])])
        .item("cloud", "cloud", "Cloud", t(["The folder cannot be reached.", "Der Ordner ist nicht erreichbar.", "A mappa nem érhető el."]), Some(false)).bad(true).menu(&[t(["Remove", "Entfernen", "Eltávolítás"])]);
    all.page("ocr", t(["Text in pictures", "Text in Bildern", "Szöveg a képeken"]), "words").below()
        .list("words", t(["Language of the texts", "Sprache der Texte", "A szövegek nyelve"]), "", &["Magyar", "Deutsch", "English", "Français", "Español", "Italiano", "Polski", "Čeština", "Slovenčina", "Română", "Hrvatski", "Svenska"], 0);
    all.page("cloud", "Cloud", "cloud").below().text("server", "Server", "", "https://", "").enabled(false).note(t(["Switch the plugin on first.", "Schalten Sie zuerst das Plugin ein.", "Előbb kapcsold be a plugint."]));
    everything::list(all, l);
    stored(page, all, storage);
    all.common("status").item("mpv", "video", "mpv", "0.41", None).badge(t(["there", "vorhanden", "megvan"]), 1).item("ffmpeg", "video", "ffmpeg", "", None).badge(t(["missing", "fehlt", "hiányzik"]), 2);
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let has = |name: &str| arguments.iter().any(|one| one == name);
    let value = |name: &str| arguments.iter().position(|one| one == name).and_then(|at| arguments.get(at + 1)).cloned();
    exocommon::own_menus();
    if value("--pictures").is_some() || value("--look").is_some() {
        pictures::without_a_screen();
        exocommon::menus::inside();
    }
    let language = value("--lang").unwrap_or_default();
    let window = (value("--look").is_none() && !has("--menus")).then(|| SettingsWindow::new().expect("no window possible"));
    // (Not before the first window: Slint does not know the translations then.)
    if language == "hu" && window.is_some() {
        slint::select_bundled_translation("hu").expect("it is in the program");
    }
    // Without a skin: colours of its own as ExoAgent has them, or with --system those of the system, as the programs with Qt.
    let color = |value| Some(Rgb::from_u32(value));
    let own = [[0xf2f3f5, 0x1e2229, 0xffffff, 0xe3e6ea, 0x456da7, 0xd0d4da], [0x1e2128, 0xe6e8ec, 0x14161b, 0x2a2e37, 0x6aa6ff, 0x343945]]
        .map(|all| Colors { window: color(all[0]), text: color(all[1]), field: color(all[2]), button: color(all[3]), accent: color(all[4]), border: color(all[5]), canvas: None });
    let mut looks = Looks::new(&[PathBuf::from(value("--skins").unwrap_or_default())], vec![Plain::new("", "Papirus", Some(own)), Plain::new("*system", ["System", "System", "Rendszer"][exocommon::words::language(&language)], None)]);
    looks.scheme = if has("--dark") { 2 } else { usize::from(has("--light")) };
    looks.skin = value("--skin").unwrap_or(if has("--system") { "*system" } else { "" }.to_owned());
    looks.own_icons = ICONS.iter().map(|(_, svg)| (*svg).to_owned()).collect();
    looks.folder = Some(PathBuf::from("/home/anna/.config/exo/skins"));
    looks.canvas = Some(["Around the picture", "Rund um das Bild", "A kép körül"][exocommon::words::language(&language)].to_owned());
    if has("--cards") {
        looks.picture = Some((CardSize { width: 120, height: 72, around: true }, card));
    }
    // A real window with menus, for trying them with the mouse: a menu bar, and the menu of the right mouse button. Says what was chosen.
    if has("--menus") {
        let window = LookWindow::new().expect("no window possible");
        looks.chosen();
        window.exo_dress(&looks.colors(!has("--light")), 14);
        window.set_right_button(true);
        window.on_pressed(|what| println!("chosen: {what}"));
        window.run().expect("no window possible");
        return;
    }
    if let Some(folder) = value("--look") {
        let window = LookWindow::new().expect("no window possible");
        if language == "hu" {
            slint::select_bundled_translation("hu").expect("it is in the program");
        }
        pictures::look(&window, &looks, &PathBuf::from(&folder));
        let _ = window.hide();
        return pictures::parts(&PartsWindow::new().expect("no window possible"), &looks, &PathBuf::from(folder));
    }
    let looks = Rc::new(RefCell::new(looks));
    let mut all = if has("--ok") { Settings::with_ok(&language) } else { Settings::new(&language) };
    // (The folder is asked for first: so the picture shows what the page looks like then.)
    let (mut page, storage) = (StoragePage::default(), trial());
    page.changed("storage:data", &Value::At(0), &storage);
    list(&mut all, &looks.borrow(), &page, &storage);
    let kept = Rc::new(RefCell::new((page, storage)));
    let window = window.expect("only --look goes without it");
    // (A real program would ask the system.)
    let system_dark = true;
    let paint = {
        let (looks, language) = (looks.clone(), language.clone());
        move |settings: &ExoSettings| {
            settings.edit(|all| looks.borrow().fill(all, &language, system_dark));
            settings.dress(&looks.borrow().colors(system_dark));
        }
    };
    let hear = {
        let (looks, paint, asks) = (looks.clone(), paint.clone(), has("--ok"));
        move |settings: &ExoSettings, event: Event| {
            println!("{event:?}");
            if looks.borrow_mut().hear(&event, asks, system_dark) != Heard::Nothing {
                paint(settings);
            }
            match event {
                Event::Pressed { key, .. } if key == "ocr" => drop(settings.open("ocr")),
                Event::Changed { ref key, ref value } if key.starts_with("storage") => {
                    let (page, storage) = &mut *kept.borrow_mut();
                    page.changed(key, value, storage);
                    settings.edit(|all| all.again(|all| list(all, &looks.borrow(), page, storage)));
                    paint(settings);
                }
                Event::Pressed { ref key, button } if key.starts_with("storage") => {
                    let (page, storage) = &mut *kept.borrow_mut();
                    if page.pressed(key, button, storage) == Pressed::Restart {
                        println!("(a real program would start again now)");
                    }
                    settings.edit(|all| all.again(|all| list(all, &looks.borrow(), page, storage)));
                    paint(settings);
                }
                Event::Changed { key, value } if key == "address" => settings.edit(|all| all.wrong(&key, if value.text().starts_with("http") { "" } else { "http://…" })),
                Event::Changed { key, value } if key == "cloud" => settings.edit(|all| all.enable("server", value.is_on())),
                Event::Browse { key } if key == "watched" => settings.add(&key, "/home/anna/Music"),
                Event::Browse { key } => settings.enter(&key, "/home/anna/Pictures"),
                Event::Changed { value: Value::Text(text), .. } if text == "quit" => drop(slint::quit_event_loop()),
                _ => (),
            }
        }
    };
    let settings = ExoSettings::new(&window, all, hear);
    paint(&settings);
    match value("--pictures") {
        Some(folder) => pictures::take(&window, &settings, &PathBuf::from(folder)),
        None => {
            let size = value("--size").and_then(|size| size.split_once('x').and_then(|(a, b)| Some((a.parse::<f32>().ok()?, b.parse::<f32>().ok()?))));
            if let Some((width, height)) = size {
                window.window().set_size(slint::LogicalSize::new(width, height));
            }
            settings.open(&value("--page").unwrap_or("general".to_owned())).expect("no window possible");
            let mut icon = ExoTrayIcon::new("ExoCommon", &language, {
                let settings = settings.clone();
                move |what| {
                    println!("{what:?}");
                    match what {
                        exocommon::Tray::Window => settings.show().expect("no window possible"),
                        exocommon::Tray::Chosen(key) => drop(settings.open(&key)),
                        exocommon::Tray::Quit => drop(slint::quit_event_loop()),
                    }
                }
            });
            if has("--tray") {
                println!("a place for it: {}", exocommon::tray::place());
                let picture = exocommon::tray::dotted(ICONS[1].1, Some(Rgb([240, 160, 32])));
                icon.show(true, slint::Image::load_from_svg_data(picture.as_bytes()).expect("a picture of ours")).expect("the icon beside the clock");
                icon.now("3 / 7");
                icon.entries(vec![exocommon::tray::Entry::new("", "3 / 7"), exocommon::tray::Entry::new("appearance", "Appearance")]);
                icon.menus(vec![exocommon::tray::Submenu { name: "More".to_owned(), entries: vec![exocommon::tray::Entry::new("keys", "Keys"), exocommon::tray::Entry::new("plugins", "Plugins")] }]);
            }
            // (A picture of the real window, with the real way of drawing; then it ends.)
            let end = slint::Timer::default();
            if let Some(file) = value("--shot") {
                let window = window.as_weak();
                end.start(slint::TimerMode::SingleShot, std::time::Duration::from_secs(2), move || {
                    pictures::write(&window.unwrap(), &PathBuf::from(&file));
                    let _ = slint::quit_event_loop();
                });
            }
            slint::run_event_loop().expect("the window has ended badly");
        }
    }
}
