# A copy of i-slint-compiler 1.19.1, with three changes

Slint puts a menu inside a menu exactly beside the one it belongs to, and that cannot be set from outside. In Windows and in most programs it lies a little over it,
so that one sees that both belong together. This copy lets the frame of the menu say how far (`sub-menu-over`, `sub-menu-above`):

- `widgets/common/menus.slint`: the place of the inner menu
- `widgets/common/menu-base.slint`: the two properties, 0 for the menus of Slint itself

Second (0.6.3): on Windows a menu is drawn inside the window, and what did not fit into a low window could not be reached. Now the frame of the menu is told where the menu bar ends
(`opens`), and which entry was chosen with the keys (`show-entry`); so it can stay below the bar and scroll. In the same two files. Without this copy a menu is scrolled with the wheel and the
arrows at its edges, too, but it can cover the menu bar, and the keys do not scroll it.

Third (0.7.2): when the inner menu opened as a window of its own, the mouse left the outer one for a moment, and the entry it belongs to lost its colour until the mouse was moved again. Now it stays
chosen as long as its menu is open. In `menus.slint`.

Left out: `tests`, `benches`, and what `Cargo.toml` says about them. Everything else is as it was published by SixtyFPS GmbH; its licences are in `LICENSES`. The Exo programs
use it under the GPL 3.

It is only used while a program is compiled, and nothing of it is larger in the finished one. A program takes it with these lines in the `Cargo.toml` of its workspace:

```toml
[patch.crates-io]
i-slint-compiler = { path = "../exocommon/slint-compiler" }
```

**Another version of Slint:** then cargo does not use this copy any more and says so ("patch was not used in the crate graph"). Copy the new one here in the same way and make the two
changes again (`git log` of this folder shows them), or leave the lines out: everything works without them, but the inner menu stands beside the other one.
