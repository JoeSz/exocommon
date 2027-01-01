# ExoCommon

What ExoAgent, ExoImageViewer, ExoImageBrowser and ExoMotion have in common: **one settings window**, written once, the skins, and the icon beside the clock.

A program lists its settings. The window, the search, light and dark, the skins, the colours that can be changed by hand and the texts around all of it (English, German, Hungarian)
come from here.

![The page about the looks](docs/pictures/appearance.hu.png)

Every kind of line on one page (`--page everything`):

![All kinds of lines](docs/pictures/everything.hu.png)

The same in other skins; every colour comes from the skin:

![Four skins](docs/pictures/looks.hu.png)

```rust
all.page("general", "General", "general")
    .switch("tray", "Icon in the tray", "Beside the clock.", own.tray)
    .number("rest", "Pause", "", 1..=60, own.rest).unit("s")
    .folder("folder", "Folder for pictures", "", "~/Pictures", &own.folder);
```

- How to use it: [docs/use.en.md](docs/use.en.md), [magyarul](docs/use.hu.md)
- A small program that shows everything: `cargo run --release -p exocommon-sample -- --skins FOLDER`

| Folder | What is in it |
|---|---|
| `ui/` | the window and its controls, in Slint, and the icons of the pages |
| `src/settings.rs` | what can be set, and what the user does with it; tested without a window |
| `src/looks.rs`, `src/skin.rs` | light and dark, the skins, the user's own colours |
| `src/window.rs` | ties both together, as a macro: Slint makes its types anew in every program |
| `place/`, `src/storage.rs` | where a program keeps its settings and its data, how they get to another place, and the page for it |
| `build-help/` | one function for the `build.rs` of a program |
| `skins/look.toml`, `src/measures.rs` | the measures of the look: how round, how high, what shadow. No program has to be compiled to change one |
| `skins/` | the skins that all programs bring along: only here, no program has a copy. `tools/pack-skins.sh FOLDER` puts them beside a finished program |
| `sample/` | the small program |

License: GPL-3.0-or-later.
