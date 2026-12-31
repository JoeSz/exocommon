# New in 0.6.2: the settings beside the program

Decided by the user on 2026-12-31, the same for all Exo programs (`src/place.rs`):

1. There are settings beside the program: those.
2. None there, but some in the folder of the user (~/.config/…, %APPDATA%\…): those. Nothing is copied or moved.
3. Neither: beside the program. Where nothing can be written there (/usr/bin, C:\Program Files, a bundle of the Mac): the folder of the user.

```rust
use exocommon::place::{choose, user_folder};
let file = choose("exomotion-settings.toml", &user_folder("exomotion").join("settings.toml"), "");      // one file
let folder = choose("exoimagebrowser-data", &user_folder("exoimagebrowser"), "settings.json");          // a folder; the last one shows that there are settings in it
```

Asked once at the start of the program. A variable for trials (EXOIMAGEVIEWER_SETTINGS and the like) still comes first, in the program itself. The names that a program has beside itself today stay
as they are, so that every file is found again.

| | Today | To do |
|---|---|---|
| ExoImageViewer | a file beside it, otherwise that of the user | `choose` instead of its own rule; look whether both do the same |
| ExoImageBrowser | `exoimagebrowser-data` beside it, also if the user has settings in ~/.config | `choose`: the second step is new |
| ExoMotion | only the folder of the user | `choose`, a file beside it is new |
| ExoAgent | only the folder of the user | open: its keys |
