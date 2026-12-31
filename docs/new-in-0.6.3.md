# New in 0.6.3: a menu that is higher than its window

- **Windows:** the menus are drawn inside the window there, and what did not fit into a low window could be neither seen nor chosen. Now a menu is never higher than the window; what does not fit is
  scrolled: with the wheel, with the arrow keys (the chosen entry stays in sight), or with the mouse on the small arrow at its upper or lower edge. The same for the menu of the right mouse button and for a
  menu inside a menu. A menu of the menu bar stays below the bar.
- The two lines on the page "General" had one name for two things. The second one is called "Colour of that icon" now.
- `exocommon-place` is a package of its own, for a part of a program that has no window. `exocommon::place` stays.

## What every program does, with its next build

1. Nothing for Windows. `Cargo.lock` gets one package more (`exocommon-place`): `cargo update -p exocommon --offline`.
2. Only a program that itself chooses "winit" on Linux (instead of Qt): `exocommon::menus::inside();` at the same place. Slint does not tell which of the two it has taken, and with Qt a menu is a
   window of its own that may be higher.
