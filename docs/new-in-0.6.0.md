# New in 0.6.0: one look for all four programs

Agreed on 2026-12-31, from drawings. Nothing changes by itself: each program takes it over with its own next build. All functions of the programs stay.
How each part is used: [use.en.md](use.en.md), "The look of the other windows" and "The icon beside the clock".

## What every program does

1. `build.rs`: `.with_include_paths(exocommon_build::menus())`. A menu folder of its own (`ui/linux-menu`) is not needed any more.
2. `main`, first line: `exocommon::own_menus();` (Windows: otherwise the system draws the menus.)
3. `.slint`: `export { Exo, ExoMenu }`, and `MenuDress { }` once in every window that has menus.
4. `exocommon::common_look!(MainWindow, …);` and `window.exo_dress(&colors, letters)` at the start and after every change of the skin, of the letters, or of light and dark.
5. Settings, General: `.letters(language, own.letters)`: 14 is usual, 10 to 24, for each program by itself. Its own sizes follow: `ExoLook.size`, `.small`, `.large`. (What has a reason for its own size keeps it: the name below a picture is `small`, the time of the player is large.)
6. Menus: an icon from `ExoMenuIcons` where one fits; what takes something away is the last one, with `ExoMenuIcons.delete`, then it is red. "Copy (Ctrl+C)" is shown with its keys at the right, no text has to be changed.
7. Buttons: blue only for the one that matters, `bad: true` for what takes something away. Short messages: `Toast`, with "Undo" where that is possible.
8. The icon beside the clock: `.tray_look(…)` in the settings, and `exocommon::tray::dressed(look, dark, exocommon::tray::VIEWER | BROWSER | MOTION, coloured)` for its picture.

Coloured icons of the skins stay as they are, in toolbars and in menus.

## What is missing in each one

| | Icon on / off | Stays when the window is closed | Look of the icon | Several windows |
|---|---|---|---|---|
| ExoImageViewer 0.48.1 | new, **off** at first: `tray_usually(…, false)` | new | new | new: `windows(…)` |
| ExoImageBrowser 0.30.0 | has it | has it | new | - |
| ExoMotion 0.24.1 | has it | new | new | - |

ExoImageViewer: with the icon there is always one window. A new picture opens in it, and it comes up from beside the clock. Without the icon there may be several; "Several windows at once" decides (it is the other way round of today's `single_instance`, so the saved choice has to be carried over). The icon of the screenshots by keyboard shortcut stays as it is, whatever is chosen here.
