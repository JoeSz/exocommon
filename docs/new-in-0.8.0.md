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
- **Models do not belong to it where there is the common folder of all AI programs** (`~/.ai`, or what `AI_ROOT` or `AI_MODELS` says; decided by the user on 2027-01-01). Nothing in
  `~/.ai` is ever touched, and the models that a program has of its own are not brought, moved or deleted either. Without that folder they are data like the rest. A program says
  in `models` which of its names these are, with the programs that run them (`ollama`), and keeps its own rule for the common folder: that comes first, `storage.file` after it.
- **If the program is open another time, nothing is moved at that start** (0.8.1): the other one would go on writing at the old place. Everything is used where it is, and it is
  done at the next start at which it is the only one. An older version, which knows nothing of this, is noticed by the files that it has open to write (its data base).

`exocommon::place::choose` stays as it is: a program goes on without any change until it takes this over.

## What every program does

1. It says once what it has. (The names are the files and folders inside the two places. "models/one" means only this one in `models`, and what else is there stays where it is.)

   ```rust
   use exocommon::storage::{Base, Kind::*, Old, Program, Storage};

   pub static KEEPS: Program = Program {
       name: "motion",
       settings: &["settings.toml", "plugins", "skins"],
       data: &["recent.txt", "memory.db", "mpv", "ffmpeg", "tools"],
       secret: &[],                          // files with keys: never beside the program unless the user chooses that himself
       large: &["mpv", "ffmpeg", "tools"],   // moved, not copied, when they come from their old place
       models: &[],                          // the viewer: &["models", "ollama"]; left alone where there is ~/.ai
       old: &[
           Old { base: Base::Program, folder: "exomotion-data", what: WHAT },
           Old { base: Base::Config, folder: "exomotion", what: WHAT },
           Old { base: Base::Data, folder: "exomotion", what: &[(Data, "tools", "tools")] }, // what is large goes to where the rest goes
       ],
   };
   const WHAT: &[(exocommon::storage::Kind, &str, &str)] = &[ // what it belongs to, how it was called, how it is called now
       (Settings, "settings.toml", "settings.toml"), (Settings, "plugins", "plugins"), (Settings, "skins", "skins"),
       (Data, "recent.txt", "recent.txt"), (Data, "memory.db", "memory.db"), (Data, "mpv", "mpv"), (Data, "ffmpeg", "ffmpeg"), (Data, "tools", "tools"),
   ];
   ```

2. At its start, before anything is opened: `let storage = Storage::open(&KEEPS);`, once, and kept. It can be the very first thing, also if a setting says whether the program may
   run several times: a second start moves nothing. It has to be kept until the end, because it holds the lock by which another start sees that this one is running.
   `Storage::open_with(&KEEPS, &mut |done, all| …)` tells how far a copy is, for who wants to show it.
   A start looks only once whether it is the only one. Who starts itself again before the old one is gone (and says so to the new one, for example with an argument) takes
   `Storage::open_again(&KEEPS, …)`, which waits up to 5 seconds for that (0.8.2). `Storage::open_only(&KEEPS)` moves nothing: for a call on the command line.
3. Every path comes from `storage.file(Kind::Data, "memory.db")`, never put together by hand.
4. `storage.told` is what has happened at this start: each one as a short message, `exocommon::storage::told(&one, language)`. `Told::Away` (a chosen disk is not plugged in)
   has to be said before anything is begun in the usual place. `Told::Busy`: it is open another time, and nothing was moved.
5. The page: `StoragePage::list` on `all.common("storage")`, and `changed`, `browses` / `named`, `pressed`, as at the top of `src/storage.rs`; `sample/` shows all of it.
   It works in a window with "OK", too (0.8.2): its lines count at once, and are not kept or taken back with the others.
   `Pressed::Restart`: the program ends and starts itself again (`exocommon::place::program_file()`).
6. For trials: a variable of its own as before, then `Storage::in_one(&KEEPS, &folder)`.
   Who has variables of its own for more than one folder takes `Bases::of_system()`, changes what is different, and gives it to `Storage::open_at` (0.8.4). A part of a program that
   only looks where things are (the way to a server, for example) calls `let_go()`: then it is not in the way of a move. ExoAgent uses this storage since 0.15, and moves at once
   with `Storage::change`, because its core knows when nothing is being written.

## What each one has today, and where it would go

Read from the sources on 2027-01-01. Each program decides about its own names; this is a proposal, and the last word about what is missing in it has whoever knows the program.

| | Settings | Data | Comes from |
|---|---|---|---|
| ExoMotion | `settings.toml`, `plugins`, `skins` | `recent.txt`, `memory.db`, `mpv`, `ffmpeg`, `tools` | `exomotion-data` beside it, `~/.config/exomotion`; `tools` also in `~/.local/share/exomotion` |
| ExoImageBrowser | `settings.json`, `plugins`, `skins` | `index.db`, `thumbnails.db` (large), `undo.json`, `rejected.json`, `marked.json`, `best.json`, `descriptions`, `map`, `matrix`, `geo` (large), `ollama` (large, in `models`, too) | `exoimagebrowser-data` beside it, `~/.config/exoimagebrowser` |
| ExoImageViewer | `settings.toml`, `toolbar-icons`, `plugins`, `skins` | `mpv` (large), `models` and `ollama` (large, both in `models`, too) | `exoimageviewer-settings-SYSTEM.toml`, `toolbar-icons`, `models`, `mpv`, `ollama` beside it (folder `""`), `~/.config/exoimageviewer`, `~/.local/share/exoimageviewer` |

What is easily forgotten:

- **Viewer, beside the program:** `plugins` and `skins` there are those of the package. They are still looked for there, and are not brought.
- **Viewer, wallpaper:** the desktop shows the file in `~/.local/share/exoimageviewer/wallpaper` itself. It stays where it is, or the picture of the desktop is gone.
- **Viewer, models:** the setting can be a name relative to the folder of the settings. From now on it has to be relative to that of the data.
- **Browser, index:** a path in `index_file` (and in the settings for `ollama` and the descriptions) that lies in the old folder has to be emptied, otherwise it points to a file
  that has moved.
- **Python environments** (ComfyUI in the models of the viewer) have whole paths in them and do not run any more after a move: they are not named, and stay where they are.
- **One folder for two systems:** if Linux and Windows use the same folder, the settings beside the program would be shared. Who does not want that (the viewer had the name of
  the system in its file) calls the file `settings-windows.toml` and `settings-linux.toml` in its list.
- A program that reads the settings of another one (the browser looks for those of the viewer) has to look at both places for a while: `exo/viewer` first.
- Sockets, locks and `instance.txt` belong to none of the two: they live only while the program runs.
