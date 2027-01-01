//! Pictures of all pages without a screen, and a few clicks: what the user would see and do.

use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

use exocommon::Value;
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Key, Platform, PointerEventButton, WindowAdapter, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, PhysicalSize, PlatformError};

use crate::{ExoDress, ExoSettings, LookWindow, PartsWindow, SettingsWindow};

struct Unseen(Rc<MinimalSoftwareWindow>);

impl Platform for Unseen {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(self.0.clone())
    }
}

pub fn without_a_screen() {
    slint::platform::set_platform(Box::new(Unseen(MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer)))).expect("nothing was drawn before");
}

fn wait(milliseconds: u64) {
    for _ in 0..milliseconds / 10 {
        std::thread::sleep(Duration::from_millis(10));
        slint::platform::update_timers_and_animations();
    }
}

pub fn write<T: ComponentHandle>(window: &T, file: &Path) {
    let shot = window.window().take_snapshot().expect("a picture of the window");
    let mut encoder = png::Encoder::new(std::fs::File::create(file).expect("the file"), shot.width(), shot.height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().and_then(|mut writer| writer.write_image_data(shot.as_bytes())).expect("the picture");
}

/// The letters, a menu, the buttons and a message, in the usual size and a large one; an entry of the menu is chosen with the mouse.
pub fn look(window: &LookWindow, looks: &exocommon::Looks, folder: &Path) {
    std::fs::create_dir_all(folder).expect("the folder for the pictures");
    window.window().set_size(PhysicalSize::new(860, 560));
    window.show().expect("no window possible");
    let send = |event: WindowEvent| window.window().dispatch_event(event);
    looks.chosen();
    let measures = exocommon::measures::now();
    for (dark, letters) in [(true, 14), (false, 14), (true, 18)] {
        window.exo_dress(&looks.colors(dark), letters);
        window.invoke_open_menu(380.0, 60.0);
        wait(100);
        // (The first entry: below the menu bar, the edge of the frame, and half a row.)
        let size = letters as f32 + measures.menu_letters;
        let position = LogicalPosition::new(450.0, 60.0 + size * 1.21 + 10.0 + measures.menu_padding + size * measures.menu_row / 2.0);
        send(WindowEvent::PointerMoved { position });
        wait(400);
        write(window, &folder.join(format!("look-{}-{letters}.png", if dark { "dark" } else { "light" })));
        window.set_chosen("".into());
        // The menu inside the menu: its entry is the fourth one, below a line.
        let inside = LogicalPosition::new(450.0, position.y + size * measures.menu_row * 3.0 + 9.0);
        send(WindowEvent::PointerMoved { position: inside });
        send(WindowEvent::PointerPressed { position: inside, button: PointerEventButton::Left });
        send(WindowEvent::PointerReleased { position: inside, button: PointerEventButton::Left });
        wait(200);
        write(window, &folder.join(format!("inside-{}-{letters}.png", if dark { "dark" } else { "light" })));
        // The mouse goes into the inner menu: the entry that it belongs to stays chosen.
        send(WindowEvent::PointerMoved { position: LogicalPosition::new(inside.x + 190.0, inside.y) });
        wait(100);
        write(window, &folder.join(format!("over-{}-{letters}.png", if dark { "dark" } else { "light" })));
        send(WindowEvent::PointerMoved { position });
        send(WindowEvent::PointerPressed { position, button: PointerEventButton::Left });
        send(WindowEvent::PointerReleased { position, button: PointerEventButton::Left });
        wait(100);
        println!("chosen in the menu: {}", window.get_chosen());
        assert_eq!(window.get_chosen(), "open");
    }
    low(window, &measures, folder);
}

/// A window that is lower than its menu: everything in it can be reached, with the keys, with the wheel, and with the arrow at its edge; and the menu of the menu bar stays below the bar.
fn low(window: &LookWindow, measures: &exocommon::measures::Measures, folder: &Path) {
    window.window().set_size(PhysicalSize::new(860, 170));
    let send = |event: WindowEvent| window.window().dispatch_event(event);
    let click = |position: LogicalPosition| {
        for event in [WindowEvent::PointerMoved { position }, WindowEvent::PointerPressed { position, button: PointerEventButton::Left }, WindowEvent::PointerReleased { position, button: PointerEventButton::Left }] {
            send(event);
        }
        wait(100);
    };
    let key = |key: slint::platform::Key| {
        send(WindowEvent::KeyPressed { text: key.into() });
        send(WindowEvent::KeyReleased { text: key.into() });
        wait(60);
    };
    let row = (18.0 + measures.menu_letters) * measures.menu_row;
    let last = LogicalPosition::new(450.0, 170.0 - measures.menu_shadow_blur - measures.menu_shadow_down - measures.menu_padding - row / 2.0);
    let open = || {
        window.set_chosen("".into());
        window.invoke_open_menu(380.0, 60.0);
        wait(450);
    };
    open();
    write(window, &folder.join("low-1-opened.png"));
    // Up from the first one is the last one.
    key(slint::platform::Key::UpArrow);
    write(window, &folder.join("low-2-keys.png"));
    key(slint::platform::Key::Return);
    assert_eq!(window.get_chosen(), "bin", "the last entry with the keys");
    open();
    for _ in 0..12 {
        send(WindowEvent::PointerScrolled { position: LogicalPosition::new(450.0, 80.0), delta_x: 0.0, delta_y: -60.0 });
    }
    wait(300);
    write(window, &folder.join("low-3-wheel.png"));
    click(last);
    assert_eq!(window.get_chosen(), "bin", "the last entry after the wheel");
    open();
    send(WindowEvent::PointerMoved { position: LogicalPosition::new(450.0, 170.0 - measures.menu_shadow_blur - measures.menu_shadow_down - 8.0) });
    wait(2500);
    write(window, &folder.join("low-4-arrow.png"));
    click(last);
    assert_eq!(window.get_chosen(), "bin", "the last entry after the arrow at the edge");
    // The menu bar: the one of "File" is short, so the window is made lower still.
    window.window().set_size(PhysicalSize::new(860, 95));
    window.set_chosen("".into());
    click(LogicalPosition::new(20.0, 12.0));
    wait(400);
    write(window, &folder.join("low-5-bar.png"));
    key(slint::platform::Key::Escape);
    window.window().set_size(PhysicalSize::new(860, 560));
}

/// The parts of a window, light and dark; a tab and a row are chosen, and a cross and a card pressed with the mouse.
pub fn parts(window: &PartsWindow, looks: &exocommon::Looks, folder: &Path) {
    window.window().set_size(PhysicalSize::new(860, 420));
    window.show().expect("no window possible");
    let click = |x: f32, y: f32| {
        let position = LogicalPosition::new(x, y);
        for event in [WindowEvent::PointerMoved { position }, WindowEvent::PointerPressed { position, button: PointerEventButton::Left }, WindowEvent::PointerReleased { position, button: PointerEventButton::Left }] {
            window.window().dispatch_event(event);
        }
        wait(50);
    };
    let measures = exocommon::measures::now();
    let size = 14.0;
    let (bar, tab, row) = (size * measures.bar_row, (size + measures.tab_letters) * measures.tab_row, (size + measures.row_letters) * measures.row_row);
    let rows = 14.0 + bar + 10.0 + tab + 1.0 + 10.0 + measures.panel_padding;
    for dark in [true, false] {
        window.exo_dress(&looks.colors(dark), size as i32);
        wait(100);
        window.set_chosen_row(1);
        click(100.0, rows + row * 2.5);
        assert_eq!(window.get_chosen_row(), 2, "a row");
        // (The mouse stays on a row: it is shown, too.)
        window.window().dispatch_event(WindowEvent::PointerMoved { position: LogicalPosition::new(100.0, rows + row * 0.5) });
        wait(450);
        write(window, &folder.join(format!("parts-{}.png", if dark { "dark" } else { "light" })));
    }
    click(14.0 + bar * 1.5 + measures.bar_gap, 14.0 + bar / 2.0);
    assert_eq!(window.get_pressed(), "open", "a button of the toolbar");
    click(700.0, rows + 12.0);
    assert_eq!(window.get_pressed(), "qwen3.5:9b", "a card");
}

pub fn take(window: &SettingsWindow, settings: &ExoSettings, folder: &Path) {
    std::fs::create_dir_all(folder).expect("the folder for the pictures");
    window.window().set_size(PhysicalSize::new(1040, 760));
    settings.show().expect("no window possible");
    let shoot = |name: &str| {
        wait(150);
        write(window, &folder.join(name).with_extension("png"));
    };
    let send = |event: WindowEvent| window.window().dispatch_event(event);
    let click = |x: f32, y: f32| {
        let position = LogicalPosition::new(x, y);
        send(WindowEvent::PointerMoved { position });
        send(WindowEvent::PointerPressed { position, button: PointerEventButton::Left });
        send(WindowEvent::PointerReleased { position, button: PointerEventButton::Left });
        wait(50);
    };
    let keys = |text: &str| {
        for one in text.chars() {
            send(WindowEvent::KeyPressed { text: one.into() });
            send(WindowEvent::KeyReleased { text: one.into() });
        }
    };
    let pages: Vec<String> = settings.read(|all| all.listed().iter().map(|(_, page, _)| page.key.clone()).collect());
    for (at, page) in pages.iter().enumerate() {
        settings.open(page).expect("no window possible");
        shoot(&format!("{}-{page}", at + 1));
    }
    // A colour is opened: the middle one of those that there are.
    settings.open("general").expect("no window possible");
    // Something is looked for.
    click(110.0, 28.0);
    keys("ocr");
    shoot("20-nothing-found");
    keys(&String::from(char::from(Key::Backspace)).repeat(3));
    keys("t");
    shoot("21-found");
    keys(&String::from(char::from(Key::Backspace)));
    // One of the colours is clicked on: its picker lies over the page. (There they are with the 17 skins and the two looks of this sample.)
    settings.open("appearance").expect("no window possible");
    wait(100);
    click(820.0, 606.0);
    shoot("24-picker");
    // In the square of the picker, just above: the colour of the page changes with it.
    click(780.0, 440.0);
    shoot("25-picked");
    send(WindowEvent::KeyPressed { text: slint::SharedString::from(char::from(Key::Escape)) });
    send(WindowEvent::KeyReleased { text: slint::SharedString::from(char::from(Key::Escape)) });
    // The mouse stands on one of the icons of the program: its name comes after a moment, and goes when the mouse goes.
    settings.open("general").expect("no window possible");
    wait(50);
    send(WindowEvent::PointerMoved { position: LogicalPosition::new(984.0, 171.0) });
    wait(450);
    shoot("26-name-of-an-icon");
    send(WindowEvent::PointerMoved { position: LogicalPosition::new(600.0, 640.0) });
    // Something is written, and at once another page is chosen: it is kept, and stands there again.
    settings.open("general").expect("no window possible");
    let name = || settings.read(|all| all.get("name").map(|value| value.text().to_owned())).unwrap_or_default();
    let mut y = 380.0;
    while name().is_empty() && y < 640.0 {
        click(940.0, y);
        keys("xy");
        settings.read(|all| assert!(all.asks || all.get("name").is_some_and(|value| value.text().is_empty()), "not told while somebody types"));
        click(110.0, 101.0);
        settings.open("general").expect("no window possible");
        y += 16.0;
    }
    println!("written before the other page: {:?}", name());
    assert!(name().contains("xy"), "lost");
    shoot("23-kept");
    // The switch in the first line, by a click on its name; then it has to be off.
    let before = settings.read(|all| all.get("tray").cloned());
    click(340.0, 78.0);
    let after = settings.read(|all| all.get("tray").cloned());
    println!("the switch: {before:?} -> {after:?}");
    assert_ne!(before, after, "a click turns it");
    settings.edit(|all| all.set("tray", true));
    shoot("22-set-by-the-program");
    assert_eq!(settings.read(|all| all.get("tray").cloned()), Some(Value::On(true)));
    with_the_mouse(window, settings, &shoot, &click, &keys, &send);
}

/// The page with everything: an entry is dragged to another place, a field of the table is written in, the slider is moved.
fn with_the_mouse(window: &SettingsWindow, settings: &ExoSettings, shoot: &dyn Fn(&str), click: &dyn Fn(f32, f32), keys: &dyn Fn(&str), send: &dyn Fn(WindowEvent)) {
    window.window().set_size(PhysicalSize::new(860, 2100));
    settings.open("everything").expect("no window possible");
    shoot("30-everything");
    let order = || settings.read(|all| all.get("e-order").map(|value| value.order().iter().map(|(id, _)| id.clone()).collect::<Vec<_>>())).unwrap_or_default();
    // (Where they are depends on the texts above them: so the first row is looked for, from below the heading on.)
    let before = order();
    let mut found = None;
    for y in (1350..1650).step_by(8) {
        let at = |y: f32| LogicalPosition::new(450.0, y);
        send(WindowEvent::PointerMoved { position: at(y as f32) });
        send(WindowEvent::PointerPressed { position: at(y as f32), button: PointerEventButton::Left });
        for step in 1..=10 {
            send(WindowEvent::PointerMoved { position: at(y as f32 + step as f32 * 7.0) });
            wait(10);
        }
        if found.is_none() {
            shoot("31-dragged");
        }
        send(WindowEvent::PointerReleased { position: at(y as f32 + 70.0), button: PointerEventButton::Left });
        wait(50);
        if order() != before {
            found = Some(y);
            break;
        }
    }
    println!("dragged from {found:?}: {before:?} -> {:?}", order());
    assert_eq!((order()[0].as_str(), order()[2].as_str()), ("save", "open"), "two rows down");
    // Two letters one after the other: the field has to keep the keyboard.
    let cell = || settings.read(|all| all.get("e-table").map(|value| value.rows()[0].join(" "))).unwrap_or_default();
    let mut y = 1660.0;
    while !cell().contains("ab") && y < 1900.0 {
        click(540.0, y);
        keys("ab");
        // (Only what is left counts at once.)
        keys("\n");
        y += 12.0;
    }
    println!("the table: {}", cell());
    assert!(cell().contains("ab"), "{}", cell());
    // Ctrl+F out of that field: what is written then goes into the search, and not into the table.
    let find = |what: &str| {
        let control = || slint::SharedString::from(char::from(Key::Control));
        send(WindowEvent::KeyPressed { text: control() });
        keys("f");
        send(WindowEvent::KeyReleased { text: control() });
        keys(what);
        wait(50);
        settings.read(|all| all.found().len())
    };
    let written = cell();
    let (many, none) = (find("t"), find("qqq"));
    println!("Ctrl+F: {many} found, then {none}");
    assert!(many > 0 && none == 0, "the second time it replaces the first text");
    assert_eq!(cell(), written);
    find(&String::from(char::from(Key::Backspace)));
    let strength = || settings.read(|all| all.get("e-slider").map(Value::number));
    let was = strength();
    for y in (590..660).step_by(8) {
        click(560.0, y as f32);
    }
    println!("the slider: {was:?} -> {:?}", strength());
    assert!(strength() < was);
    shoot("32-afterwards");
    // The field with the cursor goes away with its page: the keyboard still works.
    click(540.0, y - 12.0);
    settings.open("general").expect("no window possible");
    wait(50);
    assert!(find("t") > 0, "Ctrl+F after another page was opened");
    shoot("33-ctrl-f");
}
