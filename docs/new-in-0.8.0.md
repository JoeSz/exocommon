# New in 0.8.0: where a program keeps what is its own

Decided by the user on 2027-01-01, for all Exo programs: **one folder with folders in it, and only two places that can be chosen**, one for the settings and one for the
data. ExoAgent 0.12.0 has it already; now it is here for all of them.

| | Usual on Linux | Usual on Windows | Beside the program |
|---|---|---|---|
| Settings: small, worth a backup | `~/.config/exo/motion` | `%APPDATA%\exo\motion` | `exo-data/motion/settings` |
| Data: can be large | `~/.local/share/exo/motion` | `%LOCALAPPDATA%\exo\motion` | `exo-data/motion/data` |

![The page in the sample](pictures/storage.hu.png)

- The user chooses each of the two on the page **Storage**: beside the program, his folder for programs, or any other one. What he has chosen stands in `places.toml`.
- Nobody has chosen anything: settings as since 0.6.2 (those beside the program; otherwise those of the user; otherwise beside it), the data in the folder of the user.
- **What is there today comes along by itself** at the first start: copied, compared, and only then used. The old files stay until the user deletes them on that page. Large
  things that can be fetched again (models, tools, an index) are moved instead.
- A change is made **at the next start**, before the program has opened anything: a data base that is being used cannot be copied.
- Nothing is ever written over, and if something fails the program goes on with the old place and says so.
- `-wal` and `-shm` of a SQLite data base go along by themselves.

`exocommon::place::choose` stays as it is: a program goes on without any change until it takes this over.

## What every program does

1. It says once what it has. (The names are the files and folders inside the two places; "/" is not needed.)

   ```rust
   use exocommon::storage::{Base, Kind::*, Old, Program, Storage};

   pub static KEEPS: Program = Program {
       name: "motion",
       settings: &["settings.toml", "plugins", "skins"],
       data: &["recent.txt", "memory.db", "mpv", "ffmpeg", "tools"],
       secret: &[],                          // files with keys: never beside the program unless the user chooses that himself
       large: &["mpv", "ffmpeg", "tools"],   // moved, not copied, when they come from their old place
       old: &[
           Old { base: Base::Program, folder: "exomotion-data", what: WHAT },
           Old { base: Base::Config, folder: "exomotion", what: WHAT },
       ],
   };
   const WHAT: &[(exocommon::storage::Kind, &str, &str)] = &[ // what it belongs to, how it was called, how it is called now
       (Settings, "settings.toml", "settings.toml"), (Settings, "plugins", "plugins"), (Settings, "skins", "skins"),
       (Data, "recent.txt", "recent.txt"), (Data, "memory.db", "memory.db"), (Data, "mpv", "mpv"), (Data, "ffmpeg", "ffmpeg"), (Data, "tools", "tools"),
   ];
   ```

2. At its start, before anything is opened: `let storage = Storage::open(&KEEPS);`, once, and kept. With only one running instance: after it is sure that it is the only one.
   `Storage::open_with(&KEEPS, &mut |done, all| …)` tells how far a copy is, for who wants to show it.
3. Every path comes from `storage.file(Kind::Data, "memory.db")`, never put together by hand.
4. `storage.told` is what has happened at this start: each one as a short message, `exocommon::storage::told(&one, language)`. `Told::Away` (a chosen disk is not plugged in)
   has to be said before anything is begun in the usual place.
5. The page: `StoragePage::list` on `all.common("storage")`, and `changed`, `browses` / `named`, `pressed`, as at the top of `src/storage.rs`; `sample/` shows all of it.
   `Pressed::Restart`: the program ends and starts itself again (`exocommon::place::program_file()`).
6. For trials: a variable of its own as before, then `Storage::in_one(&KEEPS, &folder)`.

## What each one has today, and where it would go

Read from the sources on 2027-01-01. Each program decides about its own names; this is a proposal, and the last word about what is missing in it has whoever knows the program.

| | Settings | Data | Comes from |
|---|---|---|---|
| ExoMotion | `settings.toml`, `plugins`, `skins` | `recent.txt`, `memory.db`, `mpv`, `ffmpeg`, `tools` | `exomotion-data` beside it, `~/.config/exomotion`; `tools` also in `~/.local/share/exomotion` |
| ExoImageBrowser | `settings.json`, `plugins`, `skins` | `index.db`, `thumbnails.db` (large), `undo.json`, `rejected.json`, `marked.json`, `best.json`, `descriptions`, `map`, `matrix`, `ollama` (large) | `exoimagebrowser-data` beside it, `~/.config/exoimagebrowser` |
| ExoImageViewer | `settings.toml`, `toolbar-icons`, `plugins`, `skins` | `models`, `mpv` (large) | `exoimageviewer-settings-SYSTEM.toml`, `toolbar-icons`, `models`, `mpv` beside it (folder `""`), `~/.config/exoimageviewer`, `~/.local/share/exoimageviewer` |

What is easily forgotten:

- **Viewer, beside the program:** `plugins` and `skins` there are those of the package. They are still looked for there, and are not brought.
- **Viewer, wallpaper:** the desktop shows the file in `~/.local/share/exoimageviewer/wallpaper` itself. It stays where it is, or the picture of the desktop is gone.
- **Viewer, models:** the setting can be a name relative to the folder of the settings. From now on it has to be relative to that of the data.
- **Browser, index:** a path in `index_file` that lies in the old folder has to be emptied, otherwise it points to a file that has moved.
- **One folder for two systems:** if Linux and Windows use the same folder, the settings beside the program would be shared. Who does not want that (the viewer had the name of
  the system in its file) calls the file `settings-windows.toml` and `settings-linux.toml` in its list.
- A program that reads the settings of another one (the browser looks for those of the viewer) has to look at both places for a while: `exo/viewer` first.
- Sockets, locks and `instance.txt` belong to none of the two: they live only while the program runs.
