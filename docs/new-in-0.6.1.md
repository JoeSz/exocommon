# New in 0.6.1: menus with a shadow, the measures in a file, an icon that fits to the taskbar

## What every program does, with its next build

1. `Cargo.toml` of the workspace, so that a menu inside a menu lies over the other one (then `cargo update -p i-slint-compiler --offline` once):

   ```toml
   [patch.crates-io]
   i-slint-compiler = { path = "../exocommon/slint-compiler" }
   ```

   There is a `[patch.crates-io]` already? Then only the second line. Without it everything works, but that menu stands beside the other one.
2. The icon beside the clock: `exocommon::tray::dressed(&look, exocommon::tray::on_dark(system_dark), …)` instead of `system_dark` alone, and while "auto" is chosen the program asks `on_dark` again
   every few seconds: the user can change the taskbar at any time. What a program had of its own for this goes away.
3. `skins/look.toml` has to come along beside the skins in all packages. `tools/pack-skins.sh` does it; who copies the skins in another way takes it along.
4. Look at the menus once: they are a little smaller now (13 instead of 14, entries 24 px high instead of 28), decided by the user on 2026-12-31.

Later, and not needed for this version: what a program draws itself (tabs, toolbars, rows, cards) only follows the file once it uses `ToolBar`, `ToolButton`, `TabButton`, `ListRow`, `Panel`,
`Card`, or the values of `ExoLook`, instead of numbers of its own. ExoAgent does that first; what is missing for it comes into the package then.

## What is new

- **Menus** have a soft shadow at the right and below, and they are a little lighter than the window. The lists that open below a field look the same. The corner of a menu stays where the mouse is; a menu inside a menu lies a little over the one it belongs to (`overlap`).
- **The icon beside the clock** fits to the taskbar, not to the windows. Windows and KDE have a setting of their own for it. The setting (`tray_look`) has clearer names; its values in the settings file stay.
- **The letters of a menu** are one pixel smaller than the others, and its entries 24 px high instead of 28 (`letters`, `row` in `[menu]`).
- **The measures of the look** (how round, how high, how strong the shadow, how large the letters of a menu, how strong the quiet texts, buttons and lines) stand in `skins/look.toml` and are read when the program starts. To change one, only this file is replaced beside the programs. A program that copies the skins by itself has to take `look.toml` along; `tools/pack-skins.sh` does it.
- **A skin can change the measures, too**, with a `look.toml` beside its `skin.toml`. What the user has written himself counts more. (Asked for with `Looks::chosen()`, `is_dark()` or `colors()`, as before; after another skin was chosen, `exo_dress` has to be called as always.)
- **Settings, Appearance** names a value in that file that cannot be used. "Look again" reads the file anew.
- **Parts for the windows of the programs**: `ToolBar`, `ToolButton`, `TabButton`, `ListRow`, `Panel`, `Card` (`ui/parts.slint`). A program that uses them instead of its own ones follows the file and the skins there, too.
- `tools/try-look.sh`: a changed .slint file is seen in the sample without compiling.
