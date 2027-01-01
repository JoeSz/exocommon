# How to use the settings window

Languages: English · [magyar](use.hu.md)

A program only lists its settings. Everything else comes from here: the frame, the list at the left with its search, the controls, the page Appearance, the skins, the colours that can be
changed by hand, and its own texts in three languages. It works with the mouse, and with Tab, the arrows and the space bar, and looks the same in every style of Slint (Qt, Fluent).

## 1. Putting it in

```toml
[dependencies]
exocommon = { path = "../exocommon" }

[build-dependencies]
exocommon-build = { path = "../exocommon/build-help" }
```

`build.rs`: one line beside those that are there.

```rust
.with_library_paths(exocommon_build::library())
```

The `.slint` file of the program. `export { Exo }` stands where the main file exports the rest, too.

```slint
import { SettingsFrame, Exo } from "@exo/settings.slint";
export { Exo }

export component SettingsWindow inherits Window {
    SettingsFrame {
        // Only what is special: the program draws it itself, below the lines of the page or between them.
        if Exo.own == "toolbar": ToolbarPage { }
    }
}
```

In Rust, right after `include_modules!`:

```rust
slint::include_modules!();
exocommon::settings_window!(SettingsWindow);
```

## 2. Listing the settings

```rust
fn list(all: &mut Settings, own: &Own) {
    all.common("general")
        .head(tr("Program"))
        .switch("tray", tr("Icon in the tray"), tr("Beside the clock."), own.tray)
        .list("start", tr("At the start"), "", &[tr("Empty window"), tr("The last folder")], own.start)
        .pair("preview", tr("Size of the preview"), "", 16..=4096, own.preview).unit("px");
    all.common("plugins").group();
    all.page("ocr", tr("Text in pictures"), "words").below();   // below Plugins, with the lines of a tree
}
```

The texts come from the program, translated already. The first word is always the **key**: a change comes back under it, so take the name that stands in the settings file.

A page can have several things of the program's own, with lines between them: `.own("ai").within(1).switch(…)`, and in the `.slint` file
`if Exo.own == "ai": VerticalLayout { OllamaPart { } Lines { part: 1; } PlacesPart { } }`. A part above the skins: `all.appearance(…).before("skins").own("layouts")`.

Pages that several programs have are made with `all.common(key)`: their name and icon are the same everywhere. Which pages there are, and in which order, each program decides; the usual one is `general`, `appearance` (see 4), `view`, `favourites`, `programs`, `system`, then the program's own, then `plugins` with their pages, last `status`.

| Line | What it is for |
|---|---|
| `switch` | on or off |
| `list`, `pills` | one of several: a list that opens, or a few short words next to each other |
| `pictures` | one of a few pictures in their own colours: the icon of the program |
| `number`, `pair` | a number, or two in one line (width × height) |
| `text`, `long_text` | a text of one line, or of several |
| `folder` | a folder or a file, with a button to look for it |
| `folders` | several folders, each can be taken out, one more can be added |
| `keys` | a combination of keys ("Ctrl+Print"), pressed after a click on "Change"; `exocommon::keys` has the names |
| `button` | only a button, or several with `.buttons()` |
| `picture` | only to look at: a QR code |
| `item` | icon, name, explanation, if needed with a switch, buttons and a menu behind three dots: a plugin, a model, a server |
| `ways` | one of several below each other, each with its explanation |
| `slider` | a number, by dragging |
| `color` | one colour, with a picker |
| `order` | entries that are sorted by dragging, each with its icon and a switch: a toolbar. `.separators()`: lines between them; `Entry { own: true, .. }`: can be taken out |
| `table` | rows with a text in each column |
| `banner` | something that has to be seen, with a button if needed: 0 said, 1 good, 2 bad, 3 a warning |
| `fold` … `fold_end` | lines that are only shown after a click |
| `go` | leads to another page |
| `head`, `note` | a heading (with `.buttons()` if needed), an explanation |

More about the last line: `.unit("ms")`, `.step(10)`, `.hint("…")`, `.wide(300)`, `.full()` (the field below the name, as wide as the page), `.read_only()` (only to copy), `.progress(40)` (a bar; at 100 it says that it is done, `.run(Run::Paused)` and `.run(Run::Stuck)` that it is paused or stuck, `.done_buttons(&[…])` are the buttons for then; `.level(40)` only shows how full something is), `.usual(15)` (an arrow leads back when it was changed), `.secret()` (a password, shown after a click), `.api_key()` (the same, but with its last four letters), `.stored("4f2a")` (it lies in the keyring: the window only gets these letters, never the key), `.wrong("…")` (why it cannot be used), `.buttons(&[…])`, `.menu(&[…])`, `.badge("1.2", 0)`, `.bad(true)`, `.shown(false)`, `.enabled(false)`, `.at_once()` (counts before OK).
A `list` with `Value::NOT_CHOSEN` shows its `.hint()`. What comes later (programs of the computer) goes in with `line_mut("key")`: `names`, `buttons`, `menu`; a `folder` can have a `.menu()`, too.
A text is told when its field is left, with Enter, and always before the next thing that the user does (another page, a button, closing the window). Before the program itself ends, call `settings.finish()`.
The same key may stand on two pages: both show the same. The search does not mind accents or capital letters; Ctrl+F leads to it from everywhere in the window (a part of the program's own that accepts Ctrl+F itself keeps it), Esc closes the window.
For pages: `.group()` (a line above it in the list), `.below()` (moved in below the one before), `.own("name")` (a part of the program's own stands here, lines that are added after it stand below it; one for each page), `.also(&[…])` (the search finds this, too, in that part).

A part that scrolls itself (a long list, something to drag) takes the room that is left: `frame := SettingsFrame { if Exo.own == "keys": KeysPage { height: frame.rest; } }`.

The names of the icons are in [src/icons.rs](../src/icons.rs); for one of your own give the whole text of its SVG.

## 3. The window, and what happens

```rust
let settings = ExoSettings::new(&window, all, move |settings, event| match event {
    Event::Changed { key, value } => own.change(&key, &value),       // counts at once
    Event::Kept(changed) => own.keep(&changed),                      // after OK, everything that is different
    Event::Browse { key } => ask_for_a_folder(&key),                 // then: settings.enter(&key, path), or settings.add(&key, path) for `folders`
    Event::Pressed { key, button } => …,
    _ => (),
});
settings.open("plugins");                                            // opens it on this page
settings.edit(|all| all.show("server", false));                      // hides, blocks or changes a line
settings.edit(|all| all.wrong("server", "…"));                        // says what is wrong with it; empty: nothing
settings.edit(|all| all.set("tray", true));                           // changed elsewhere, in a menu: always tell the window, too
settings.edit(|all| all.again(|all| list(all, &own)));               // another language: all lines anew
```

**There are two ways**, the program chooses:

| | |
|---|---|
| `Settings::new("en")` | everything counts at once, there is no OK |
| `Settings::with_ok("en")` | Cancel and OK; the looks are seen at once, and Cancel brings them back, too |

As long as something is wrong, OK leads to that line instead of closing the window. To check before OK, add `.checked()` to the line: each change comes as `Event::Draft`.

## 4. Skins and colours

```rust
// One or more looks without a skin; the first word is what stands in the file for "skin". None: without a skin the colours of the system
let mut looks = Looks::new(&skin_folders, vec![Plain::new("", "Papirus", Some(own_colors)), Plain::new("*system", tr("System"), None)]);
(looks.scheme, looks.skin, looks.own) = (own.scheme, own.skin.clone(), own.own_colors.clone());
looks.folder = Some(own_skins);                                      // "More skins" with its buttons; without it the line is not there
looks.canvas = Some(tr("Around the video"));                         // the seventh colour, only if the program has one

all.appearance(looks.scheme, &["English", "Deutsch", "Magyar"], language, looks.place())
    .before("skins").switch("clear", tr("Slightly transparent menus"), "", own.clear);   // lines of the program's own, above the skins
settings.edit(|all| looks.fill(all, "en", system_is_dark));
settings.dress(&looks.colors(system_is_dark));
```

**Icons.** The user can take the icons of another skin and keep the colours: `(looks.icons, looks.own_icons) = (own.icons.clone(), four_svgs)`, and wherever the program takes an icon out of the skin it asks `looks.icons_from()` and not `looks.chosen()`. `looks.icons` is saved like `looks.skin`. The four icons of the program (folder, search, saving, settings) are only for the card; without them its own set cannot be chosen.

With every event: `looks.hear(&event, asks, system_is_dark)`. If it says `Seen`, the program paints itself anew; if it says `Keep`, it saves it, too. In the file the colours stay where they were:
`[own-colors."paper".dark]`.

The cards of the skins are a small picture in their colours. A program can draw its own: `looks.picture = Some((CardSize { width: 120, height: 72, around: false }, |sample| …))` gives an SVG for
each skin (`sample.colors`, `sample.dark`, `sample.icon(&["folder"], OUR_SVG, x, y, side)`); the frame, the names, mouse and keys stay with the window. `around`: the frame goes around the name, too.

Without a skin of its own (`None` above) the window has the colours of the system: a program that lets the user choose light or dark has to change those itself (the palette of Qt, `Palette.color-scheme`).

The page itself says which skins cannot be used and why, and when a skin is always light or dark. The program only hears `Pressed` with `"skins-folder"`, button 0: open the folder.

## Names of icons

While the mouse stands on an icon without a text, its name is shown beside it. The controls here do that by themselves; `.pictures(…)` shows the names that the program gives, so they have to be translated. In a part of its own a program uses `Button { tip: … }`, `Cross { name: … }` or `Press { tip: … }`.

## The skins

All skins are in `skins/` of this package, for all programs together; no program keeps a copy. A new skin or a new icon is put in here. For a finished program: `bash ../exocommon/tools/pack-skins.sh FOLDER` (the folder in which the program is).

## The measures of the look

Font, letters, height, corners, shadow and strength of each element (buttons, fields, menus, the pages of the settings and their list, names of icons, messages) stand in `skins/look.toml`, with a remark for each value, not in the programs. A program only needs its `Looks`; it then uses the file in the folders of the skins, and nothing has to be compiled to change a value. The user can put a file of the same name with only a few lines into the folder for the own skins, and press "Look again" there. A skin can have a `look.toml` beside its `skin.toml`, too, and so change letters, heights, corners and shadows with the colours; what the user has written counts more. A value that cannot be used is named on that page, and the usual one counts.

In a part of its own a program takes the same ones: `ExoLook.font`, `.button-size`, `.high`, `.round`, `.field-size`, `.field-high`, `.field-round`, `.box-round`, `.sheet`, `.edge`, or `Sheet { }` for something that opens above the window. (The colours are those of the skin.)

## The look of the other windows

Letters, menus, buttons and short messages are the same in all programs.

```rust
// build.rs: before folders of the program's own
.with_include_paths(exocommon_build::menus())

// main.rs
exocommon::common_look!(MainWindow, AboutWindow);
fn main() {
    exocommon::own_menus();                                              // Windows: otherwise the system draws the menus
    // (Only if the program chooses "winit" on Linux itself: exocommon::menus::inside();)
    …
    window.exo_dress(&looks.colors(system_dark), own.letters);           // at the start, and after every change
    settings.letters(own.letters);                                       // the settings window
}

all.common("general").letters(language, own.letters);                    // "letters": 10 to 24, usually 14
```

```slint
import { Exo, ExoLook, Button, MenuDress, Toast } from "@exo/settings.slint";
import { ExoMenuIcons } from "@exo/menu_icons.slint";
import { ExoMenu } from "@exo/menu_colors.slint";
export { Exo, ExoMenu }

export component MainWindow inherits Window {
    MenuDress { }
    …
}

MenuItem { title: @tr("Copy"); icon: ExoMenuIcons.copy; shortcut: @keys(Control + C); }        // in the MenuBar
MenuItem { title: @tr("Move to the bin") + "\u{9}Del"; icon: ExoMenuIcons.delete; }                // in a ContextMenuArea
```

- **Letters:** three sizes: `ExoLook.size`, `ExoLook.small` for what stands beside it, `ExoLook.large` for the name of a part. They all follow the setting.
- **Menus:** `MenuBar` and `ContextMenuArea` stay as they are written; they only look different. The keys have a column of their own: in the menu bar from `shortcut` (the entry then hears them, too, so a program that looks for them itself must not do it twice), in all other menus from the title, behind a tab (`"\u{9}F3"`) or in brackets at its end ("Copy (Ctrl+C)"). Icons of a skin keep their colours.
- **Buttons:** blue (`primary`) only for the one that matters, `bad` for what takes something away.
- **`Toast`:** a short message at the lower edge, perhaps with "Undo". The program places it, and takes it away after a few seconds.

## The icon beside the clock

The same in all programs, and drawn by the desktop as its other menus: first what fits the program, below a line "Open the window" and "Quit".

```toml
slint = { version = "1.19", features = [ …, "system-tray"] }
```

```rust
// In the .slint file: import { ExoTray } from "@exo/tray.slint"; export { ExoTray }
exocommon::tray_icon!();

all.common("general").tray(language, own.tray, Some(own.stays));       // both switches, "tray" and "tray-stays"; both on is the usual value (`tray_usually` for off)
    .tray_look(language, &own.tray_look, own.tray)                     // "tray-look": one of exocommon::tray::LOOKS
    .windows(language, own.windows, own.tray);                         // "windows": several at once; with the icon there is one, which comes up from there
let svg = exocommon::tray::dressed(&own.tray_look, exocommon::tray::on_dark(system_dark), exocommon::tray::VIEWER, COLOURED);   // lines in one colour, or the coloured icon
let mut icon = ExoTrayIcon::new("ExoAgent", &own.language, |what| match what { Tray::Window => …, Tray::Chosen(key) => …, Tray::Quit => … });
icon.show(own.tray, picture)?;                                         // again after every change; exocommon::tray::dotted(svg, Some(colour)) puts a dot on it
icon.entries(vec![Entry::new("", "2 at work"), Entry::new("new", "New chat")]);   // without a key: only a text
icon.menus(vec![Submenu { name: tr("Favourite folders"), entries }]);      // menus within the menu, if the program wants some
icon.now("2 at work");                                                 // when the mouse is over it
```

When the window is closed: only hide it if `exocommon::tray::place()` says that the desktop has a place for the icon. Otherwise nobody could find the program again; then call `slint::quit_event_loop()`.

## The parts of a window

```slint
import { ToolBar, ToolButton, TabButton, ListRow, Panel, Card } from "@exo/settings.slint";

ToolBar { ToolButton { name: @tr("Open"); icon: …; chosen: …; badge: "3"; clicked => { … } } }
TabButton { title: "cart.php"; icon: …; chosen: …; unsaved: …; close-name: @tr("Close"); clicked => { … } closed => { … } }
Panel { ListRow { title: "src"; icon: …; coloured: …; deep: 1; note: "4 KB"; chosen: …; clicked => { … } opened => { … } } }
Card { name: "…"; presses: true; chosen: …; clicked => { … } /* what the program wants */ }
```

What is in a panel or a card stays with the program. `coloured`: an icon of a skin, in its own colours. `opened`: a double click. For a menu of the right mouse button a `ContextMenuArea` is put around it.

## Where a program keeps what is its own

Two places, settings and data, that the user can choose on the page "Storage": `exocommon::storage`, see [new-in-0.8.0.md](new-in-0.8.0.md). A program says once what it has, asks for every
path with `storage.file(...)`, and puts the page into its settings. (A part without a window takes the package `exocommon-place` alone. Who has not taken it over yet goes on with
`exocommon::place::choose`, see [new-in-0.6.2.md](new-in-0.6.2.md).)

## Trying a look without compiling

```bash
tools/try-look.sh build              # once
tools/try-look.sh pictures FOLDER    # after every change of a .slint file or of look.toml
tools/try-look.sh window             # follows every change at once
```

The programs themselves still have to be compiled to take over a changed .slint file; for look.toml they do not.

## Trying it

```bash
cargo run --release -p exocommon-sample -- --skins ../ExoImageViewer/skins
cargo run --release -p exocommon-sample -- --ok --light
cargo run --release -p exocommon-sample --no-default-features --features qt
```
