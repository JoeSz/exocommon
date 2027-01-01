# A közös beállítás-ablak használata

Nyelvek: magyar · [English](use.en.md)

A program csak felsorolja a beállításait. Minden mást a csomag ad: az ablak keretét, a bal oldali listát a keresővel, a kezelőket, a Megjelenés oldalt, a skineket, a kézzel átírható
színeket, és a saját szövegeit három nyelven. Egérrel, Tabbal, nyilakkal és szóközzel is kezelhető, és minden Slint-stílusban egyformán néz ki (Qt, Fluent).

## 1. Bekötés

```toml
[dependencies]
exocommon = { path = "../exocommon" }

[build-dependencies]
exocommon-build = { path = "../exocommon/build-help" }
```

`build.rs`: egy sor a meglévő beállítások mellé.

```rust
.with_library_paths(exocommon_build::library())
```

A program `.slint` fájlja. Az `export { Exo }` ott álljon, ahol a főfájl a többit is exportálja.

```slint
import { SettingsFrame, Exo } from "@exo/settings.slint";
export { Exo }

export component SettingsWindow inherits Window {
    SettingsFrame {
        // Csak ami különleges: a program maga rajzolja, a lap sorai alatt vagy között.
        if Exo.own == "toolbar": ToolbarPage { }
    }
}
```

A Rust-kódban, közvetlenül az `include_modules!` után:

```rust
slint::include_modules!();
exocommon::settings_window!(SettingsWindow);
```

## 2. A beállítások felsorolása

```rust
fn list(all: &mut Settings, own: &Own) {
    all.common("general")
        .head(tr("Program"))
        .switch("tray", tr("Icon in the tray"), tr("Beside the clock."), own.tray)
        .list("start", tr("At the start"), "", &[tr("Empty window"), tr("The last folder")], own.start)
        .pair("preview", tr("Size of the preview"), "", 16..=4096, own.preview).unit("px");
    all.common("plugins").group();
    all.page("ocr", tr("Text in pictures"), "words").below();   // a Pluginok alatt, a fa vonalaival
}
```

A szövegeket a program már lefordítva adja át. Az első szó mindig a **kulcs**: ezzel jön vissza a változás, ezért érdemes a beállításfájlban használt nevet venni.

Egy lapon több saját dolog is lehet, sorokkal köztük: `.own("ai").within(1).switch(…)`, a `.slint` fájlban pedig
`if Exo.own == "ai": VerticalLayout { OllamaPart { } Lines { part: 1; } PlacesPart { } }`. Saját rész a skinek fölött: `all.appearance(…).before("skins").own("layouts")`.

Ami több programban is megvan, az `all.common(kulcs)`: a neve és az ikonja mindenhol ugyanaz. Hogy milyen lapok vannak és milyen sorrendben, azt minden program maga dönti el; a szokásos sorrend: `general`, `appearance` (lásd 4.), `view`, `favourites`, `programs`, `system`, utána a program saját lapjai, aztán a `plugins` az aloldalaival, végül a `status`.

| Sor | Mire való |
|---|---|
| `switch` | be vagy ki |
| `list`, `pills` | egy a sok közül: lenyíló lista, vagy néhány rövid szó egymás mellett |
| `pictures` | egy a néhány színes kép közül: a program ikonja |
| `number`, `pair` | egy szám, vagy kettő egy sorban (szélesség × magasság) |
| `text`, `long_text` | egysoros, többsoros szöveg |
| `folder` | mappa vagy fájl, tallózó gombbal |
| `folders` | több mappa, mindegyik kivehető, és hozzáadható még egy |
| `keys` | billentyűkombináció („Ctrl+Print”), a „Módosítás” után kell lenyomni; a nevek az `exocommon::keys`-ben |
| `button` | csak gomb, vagy több a `.buttons()` útján |
| `picture` | csak nézni való kép, például QR-kód |
| `item` | ikon, név, magyarázat, ha kell, kapcsolóval, gombokkal és hárompontos menüvel: plugin, modell, szerver |
| `ways` | egy a sok közül, egymás alatt, mindegyik magyarázattal |
| `slider` | szám, húzással |
| `color` | egy szín, színválasztóval |
| `order` | húzással rendezhető sorok ikonnal és kapcsolóval: eszköztár. `.separators()`: vonalak közöttük; `Entry { own: true, .. }`: kivehető |
| `table` | sorok, minden oszlopban egy szöveggel |
| `banner` | amit látni kell, ha kell, gombbal: 0 tájékoztat, 1 jó, 2 baj, 3 figyelmeztet |
| `fold` … `fold_end` | sorok, amelyek csak kattintásra látszanak |
| `go` | másik lapra visz |
| `head`, `note` | cím (ha kell, `.buttons()` gombokkal), magyarázat |

Az utolsó sorhoz még hozzátehető: `.unit("ms")`, `.step(10)`, `.hint("…")`, `.wide(300)`, `.full()` (a mező a név alatt, teljes szélességben), `.read_only()` (csak másolható), `.progress(40)` (folyamatjelző; 100-nál kiírja, hogy kész, a `.run(Run::Paused)` és a `.run(Run::Stuck)` azt, hogy szünetel vagy megakadt, a `.done_buttons(&[…])` az akkori gombok; a `.level(40)` csak azt mutatja, mennyire van tele valami), `.usual(15)` (ha át van írva, nyíl visz vissza), `.secret()` (jelszó, csak kattintásra látszik), `.api_key()` (ugyanaz, de az utolsó négy betűje látszik), `.stored("4f2a")` (a kulcstárban van: az ablak csak ezt a négy betűt kapja meg, a kulcsot soha), `.wrong("…")` (miért nem használható), `.buttons(&[…])`, `.menu(&[…])`, `.badge("1.2", 0)`, `.bad(true)`, `.shown(false)`, `.enabled(false)`, `.at_once()` (az OK előtt is érvényes).
Ha egy `list` értéke `Value::NOT_CHOSEN`, a `.hint()` szövege látszik benne. Ami később érkezik (a gép programjai), az a `line_mut("kulcs")` útján kerül be: `names`, `buttons`, `menu`; a `folder` sornak is lehet `.menu()`-je.
A beírt szövegről a program akkor értesül, ha a felhasználó elhagyja a mezőt, Entert nyom, vagy bármi mást csinál (másik lap, gomb, az ablak bezárása), mindig a másik esemény előtt. Mielőtt maga a program kilép, hívd a `settings.finish()`-t.
Ugyanaz a kulcs két lapon is szerepelhet: mindkettő ugyanazt mutatja. A keresőnek mindegy az ékezet és a kis- vagy nagybetű; a Ctrl+F az ablakban bárhonnan odavisz (ha a program saját része maga dolgozza fel a Ctrl+F-et, akkor ott az marad), az Esc bezárja az ablakot.
A lapokhoz: `.group()` (vonal fölötte a listában), `.below()` (behúzva az előző alá), `.own("név")` (itt áll a program saját része, az utána írt sorok alá kerülnek; laponként egy), `.also(&[…])` (a kereső ezt is megtalálja a saját részben).

Amelyik rész maga görget (hosszú lista, húzható sorok), a maradék helyet kapja meg: `frame := SettingsFrame { if Exo.own == "keys": KeysPage { height: frame.rest; } }`.

Az ikonok nevei a [src/icons.rs](../src/icons.rs) fájlban vannak; saját ikonhoz a teljes SVG szövege adható meg.

## 3. Az ablak, és ami történik

```rust
let settings = ExoSettings::new(&window, all, move |settings, event| match event {
    Event::Changed { key, value } => own.change(&key, &value),       // azonnal érvényes
    Event::Kept(changed) => own.keep(&changed),                      // az OK után, minden változás egyszerre
    Event::Browse { key } => ask_for_a_folder(&key),                 // utána: settings.enter(&key, path), a `folders` sornál settings.add(&key, path)
    Event::Pressed { key, button } => …,
    _ => (),
});
settings.open("plugins");                                            // megnyitás egy adott lapon
settings.edit(|all| all.show("server", false));                      // egy sor eltüntetése, tiltása, átírása
settings.edit(|all| all.wrong("server", "…"));                        // kiírja, mi a baj vele; üresen: semmi
settings.edit(|all| all.set("tray", true));                           // máshol, például menüben változott: az ablaknak is meg kell mondani
settings.edit(|all| all.again(|all| list(all, &own)));               // másik nyelv: minden sor újra
```

**Két mód van**, a program választ:

| | |
|---|---|
| `Settings::new("hu")` | minden azonnal érvényes, nincs OK gomb |
| `Settings::with_ok("hu")` | Mégse és OK; a kinézet azonnal látszik, a Mégse azt is visszaállítja |

Amíg valami hibás, az OK nem zár be, hanem ahhoz a sorhoz visz. Ha már az OK előtt ellenőriznéd, a sorhoz `.checked()` kell: minden változás `Event::Draft` eseményként megérkezik.

## 4. Skinek és színek

```rust
// Egy vagy több kinézet skin nélkül; az első szó az, ami a fájlban a „skin” helyén áll. None: skin nélkül a rendszer színei
let mut looks = Looks::new(&skin_folders, vec![Plain::new("", "Papirus", Some(own_colors)), Plain::new("*system", tr("System"), None)]);
(looks.scheme, looks.skin, looks.own) = (own.scheme, own.skin.clone(), own.own_colors.clone());
looks.folder = Some(own_skins);                                      // „További skinek” a gombjaival; nélküle nincs ilyen sor
looks.canvas = Some(tr("Around the video"));                         // a hetedik szín, csak ha a programnak van ilyen

all.appearance(looks.scheme, &["English", "Deutsch", "Magyar"], language, looks.place())
    .before("skins").switch("clear", tr("Slightly transparent menus"), "", own.clear);   // a program saját sorai, a skinek fölött
settings.edit(|all| looks.fill(all, "hu", system_is_dark));
settings.dress(&looks.colors(system_is_dark));
```

**Ikonok.** A felhasználó egy másik skin ikonjait is választhatja, a színek maradnak: `(looks.icons, looks.own_icons) = (own.icons.clone(), negy_svg)`, és ahol a program ikont vesz ki a skinből, ott a `looks.icons_from()` kell, nem a `looks.chosen()`. A `looks.icons` ugyanúgy mentendő, mint a `looks.skin`. A program négy ikonja (mappa, keresés, mentés, beállítások) csak a kártyához kell; nélkülük a saját készlete nem választható.

Minden eseménynél: `looks.hear(&event, asks, system_is_dark)`. Ha a válasz `Seen`, a program fesse újra magát; ha `Keep`, mentse is el. A fájlban a színek helye marad a megszokott:
`[own-colors."paper".dark]`.

A skinek kártyája egy kis kép a skin színeiben. A program a sajátját is megadhatja: a `looks.picture = Some((CardSize { width: 120, height: 72, around: false }, |sample| …))` minden skinhez egy SVG-t ad
(`sample.colors`, `sample.dark`, `sample.icon(&["folder"], SAJÁT_SVG, x, y, méret)`); a keret, a név, az egér és a billentyűk az ablak dolga maradnak. `around`: a keret a nevet is körbeveszi.

Ha skin nélkül nincs saját szín (fent a `None`), az ablak a rendszer színeit veszi át: a világos vagy sötét választást ilyenkor a programnak kell átadnia a rendszer felé (Qt-paletta, `Palette.color-scheme`).

Az oldal magától kiírja, melyik skin nem használható és miért, és azt is, ha egy skin csak világos vagy csak sötét. A program dolga csak a `Pressed`, `"skins-folder"`, 0. gomb: a mappa megnyitása.

## Az ikonok neve

Ha az egér egy szöveg nélküli ikonon áll, mellette megjelenik a neve. A csomag kezelői ezt maguktól tudják; a `.pictures(…)` a program által adott neveket mutatja, ezért azokat le kell fordítani. Saját részben: `Button { tip: … }`, `Cross { name: … }` vagy `Press { tip: … }`.

## A skinek

Minden skin ennek a csomagnak a `skins/` mappájában van, az összes programé együtt; egyik program sem tart belőle másolatot. Új skin vagy új ikon ide kerül. A kész programhoz: `bash ../exocommon/tools/pack-skins.sh MAPPA` (az a mappa, amelyben a program van).

## A kinézet méretei

Az elemek (gombok, mezők, menük, a beállítások oldalai és a bal oldali listájuk, az ikonok neve, az üzenetek) betűje, mérete, magassága, sarka, árnyéka és erőssége a `skins/look.toml` fájlban áll, minden értékhez megjegyzéssel, nem a programokban. A programnak csak a `Looks` kell hozzá: a skinek mappáiban lévő fájlt használja, és egy érték átírásához semmit sem kell fordítani. A felhasználó is tehet egy ugyanilyen nevű, akár csak néhány soros fájlt a saját skinjei mappájába, ott utána az „Újraolvasás” gomb kell. Egy skin mappájában is lehet `look.toml`, a `skin.toml` mellett: így a színekkel együtt a betű, a magasság, a sarkok és az árnyék is változik; amit a felhasználó maga írt be, az erősebb. A használhatatlan értéket az oldal kiírja, és helyette a szokásos számít.

Saját részben a program ugyanezeket veszi: `ExoLook.font`, `.button-size`, `.high`, `.round`, `.field-size`, `.field-high`, `.field-round`, `.box-round`, `.sheet`, `.edge`, vagy `Sheet { }` ahhoz, ami az ablak fölött nyílik meg. (A színek a skinből jönnek.)

## A többi ablak kinézete

A betűk, a menük, a gombok és a rövid üzenetek minden programban egyformák.

```rust
// build.rs: a saját mappák elé
.with_include_paths(exocommon_build::menus())

// main.rs
exocommon::common_look!(MainWindow, AboutWindow);
fn main() {
    exocommon::own_menus();                                              // Windows: különben a rendszer rajzolja a menüket
    // (Csak ha a program Linuxon maga választja a "winit"-et: exocommon::menus::inside();)
    …
    window.exo_dress(&looks.colors(system_dark), own.letters);           // induláskor és minden változás után
    settings.letters(own.letters);                                       // a beállítások ablaka
}

all.common("general").letters(language, own.letters);                    // "letters": 10 és 24 között, alapból 14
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

- **Betűk:** három méret: `ExoLook.size`, a mellékes szöveghez `ExoLook.small`, egy rész címéhez `ExoLook.large`. Mind a beállítást követi.
- **Menük:** a `MenuBar` és a `ContextMenuArea` marad, ahogy meg van írva, csak a kinézete más. A billentyűknek saját oszlopa van: a felső menüsorban a `shortcut`-ból (a menüpont onnantól figyeli is, ezért amelyik program maga is figyeli, ne tegye kétszer), minden más menüben a címből, tabulátor után (`"\u{9}F3"`) vagy a végén zárójelben („Másolás (Ctrl+C)”). A skinek ikonjai megtartják a színüket.
- **Gombok:** kék (`primary`) csak a fontos gomb, `bad` az, amelyik elvesz valamit.
- **`Toast`:** rövid üzenet az alsó szélen, akár „Visszavonás” gombbal. A helyét a program adja meg, és néhány másodperc múlva ő veszi el.

## Az ikon az óra mellett

Minden programban ugyanaz, és az asztal rajzolja, mint a többi menüjét: fent, ami az adott programhoz illik, alatta egy vonal után „Ablak megnyitása” és „Kilépés”.

```toml
slint = { version = "1.19", features = [ …, "system-tray"] }
```

```rust
// A .slint fájlban: import { ExoTray } from "@exo/tray.slint"; export { ExoTray }
exocommon::tray_icon!();

all.common("general").tray(language, own.tray, Some(own.stays));       // mindkét kapcsoló: "tray" és "tray-stays"; alapból mindkettő be van kapcsolva (`tray_usually`: alapból ki)
    .tray_look(language, &own.tray_look, own.tray)                     // "tray-look": az exocommon::tray::LOOKS egyike
    .windows(language, own.windows, own.tray);                         // "windows": több ablak egyszerre; az ikonnal egy van, az jön elő onnan
let svg = exocommon::tray::dressed(&own.tray_look, exocommon::tray::on_dark(system_dark), exocommon::tray::VIEWER, COLOURED);   // egyszínű vonalak vagy a színes ikon
let mut icon = ExoTrayIcon::new("ExoAgent", &own.language, |what| match what { Tray::Window => …, Tray::Chosen(key) => …, Tray::Quit => … });
icon.show(own.tray, picture)?;                                         // minden változás után újra; az exocommon::tray::dotted(svg, Some(szín)) pöttyöt tesz rá
icon.entries(vec![Entry::new("", "2 dolgozik"), Entry::new("new", "Új beszélgetés")]);   // kulcs nélkül csak szöveg
icon.menus(vec![Submenu { name: tr("Kedvenc mappák"), entries }]);          // almenük, ha a program szeretne
icon.now("2 dolgozik");                                                // ha az egér fölötte van
```

Az ablak bezárásakor csak akkor rejtsd el, ha az `exocommon::tray::place()` szerint van hely az ikonnak. Különben senki sem találná meg újra a programot; ilyenkor hívd a `slint::quit_event_loop()`-ot.

## Az ablak részei

```slint
import { ToolBar, ToolButton, TabButton, ListRow, Panel, Card } from "@exo/settings.slint";

ToolBar { ToolButton { name: @tr("Open"); icon: …; chosen: …; badge: "3"; clicked => { … } } }
TabButton { title: "cart.php"; icon: …; chosen: …; unsaved: …; close-name: @tr("Close"); clicked => { … } closed => { … } }
Panel { ListRow { title: "src"; icon: …; coloured: …; deep: 1; note: "4 KB"; chosen: …; clicked => { … } opened => { … } } }
Card { name: "…"; presses: true; chosen: …; clicked => { … } /* amit a program szeretne */ }
```

A panel és a kártya tartalma a program dolga. `coloured`: egy skin ikonja, a saját színeiben. `opened`: dupla kattintás. A jobb gomb menüjéhez egy `ContextMenuArea` kerül köré.

## Hol tartja a program a sajátjait

Két hely van, a beállításoké és az adatoké, mindkettőt a felhasználó választja a „Tárolás” lapon: `exocommon::storage`, leírás: [new-in-0.8.0.md](new-in-0.8.0.md). A program egyszer
felsorolja, mije van, minden útvonalat a `storage.file(...)` hívással kér el, és felveszi a lapot a beállításai közé. (Ablak nélküli résznek elég az `exocommon-place` csomag. Aki még nem állt át,
annak marad az `exocommon::place::choose`: [new-in-0.6.2.md](new-in-0.6.2.md).)

## Kinézet próbája fordítás nélkül

```bash
tools/try-look.sh build              # egyszer
tools/try-look.sh pictures MAPPA     # egy .slint fájl vagy a look.toml minden változása után
tools/try-look.sh window             # minden változást azonnal követ
```

A programokat egy megváltozott .slint fájlhoz továbbra is újra kell fordítani, a look.toml-hoz nem.

## Kipróbálás

```bash
cargo run --release -p exocommon-sample -- --lang hu --skins ../ExoImageViewer/skins
cargo run --release -p exocommon-sample -- --ok --light
cargo run --release -p exocommon-sample --no-default-features --features qt
```
