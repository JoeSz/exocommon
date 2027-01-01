# A copy of i-slint-backend-winit 1.19.1, with three changes

On Windows (without Qt) Slint draws a menu inside the window of the program: it cannot be larger than that window. In other programs a menu is a small window of its own that may hang out, and
only the screen ends it. This copy does it in the same way, for menus only; all other lists stay in the window. On Linux nothing changes.

- `own_menus.rs`: the window of a menu, how it is drawn (with its own transparency, with the processor, whichever renderer the program has), who gets the mouse and the keys, and when it closes
- `menu_spot.rs`: where it goes on the screen, with tests: at the lower edge upwards, at the right edge before the mouse, a menu inside a menu on the other side. Higher than the screen: it is
  scrolled (`ui/menu/menu.slint`)
- `winitwindowadapter.rs`, `event_loop.rs`, `lib.rs`, `Cargo.toml`: where the two are called; each place says "Exo" or `own_menus`

The window of the program stays the active one while a menu is open; its keys are handed to the menu. The menu closes when another window becomes active, or this one is moved or its title bar clicked.

Second (0.8.3): a window whose maximum is smaller than its minimum has no maximum. Something small that lies over the window (a message, a hint) can lead to that; then the window opened as small as
possible, and became so small again whenever its content changed, whatever the user had made of it. In `winitwindowadapter.rs`, two places that say "Exo".

Third (0.8.6): the icon of a window under Wayland. winit has none there, and the taskbar of KDE showed the sign of Wayland unless the program was in the menu of the desktop. `wayland_icon.rs`
gives it with the protocol xdg-toplevel-icon (KDE Plasma from 6.3 on); a desktop without it shows what it showed before. Called in two places of `winitwindowadapter.rs`.

Left out: `tests`, and what `Cargo.toml` says about them. Everything else is as it was published by SixtyFPS GmbH; its licences are in `LICENSES`. The Exo programs use it under the GPL 3.

A program takes it with this line in the `Cargo.toml` of its workspace, below the one for `i-slint-compiler`:

```toml
[patch.crates-io]
i-slint-backend-winit = { path = "../exocommon/slint-winit" }
```

**Another version of Slint:** then cargo says "patch was not used in the crate graph". Copy the new one here in the same way and make the changes again (`git log` of this folder shows them), or leave
the line out: then a menu lies in the window again and is scrolled when it does not fit.
