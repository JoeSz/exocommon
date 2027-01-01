# New in 0.7.0: on Windows a menu may hang out of the window

- **Windows:** a menu is a small window of its own now, as in other programs: only the screen ends it. At the lower edge of the screen it opens upwards, at the right edge before the mouse, and a menu
  inside a menu on the other side. Its shadow lies over whatever is behind it. If it is higher than the screen, it is scrolled as since 0.6.3.
- It closes when another window becomes active, when the program is moved, and when its title bar is clicked.
- On Linux with Qt nothing changes: there it was like this already. With "winit" on Linux a menu stays in the window and is scrolled.

## What every program does, with its next build

1. One line more in the `Cargo.toml` of its workspace, then once `cargo update -p i-slint-backend-winit --offline`:

   ```toml
   [patch.crates-io]
   i-slint-compiler = { path = "../exocommon/slint-compiler" }
   i-slint-backend-winit = { path = "../exocommon/slint-winit" }
   ```

2. Nothing in the program itself. Without the line everything works as in 0.6.3.

## 0.7.1

Two faults of 0.7.0, found by ExoMotion: the menus were too narrow (long names and the keys were cut off), and without any usual font in the system the program ended when a menu was opened. Now they are as wide
as their longest entry again, and without a font the menu lies inside the window as in 0.6.3.

## 0.7.2

An entry whose inner menu is open keeps its colour (on Linux with Qt it was lost sometimes, seen by the owner in ExoMotion); the arrow keys go on from it. On all systems.
