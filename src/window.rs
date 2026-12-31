//! Ties the settings to the window. The types of Slint are made anew in every program, so this has to be a macro; it only carries things over, everything
//! that has to be thought about is in settings.rs.

/// One callback of the window: the settings change, the window shows it, the program hears of it.
#[doc(hidden)]
#[macro_export]
macro_rules! __exo_on {
    ($this:ident, $exo:ident, $name:ident, |$all:ident $(, $argument:ident)*| $body:expr) => {{
        let own = $this.clone();
        $exo.$name(move |$($argument),*| {
            let events: Vec<$crate::Event> = {
                let mut state = own.state.borrow_mut();
                let $all = &mut *state;
                $body
            };
            own.after(events);
        });
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __exo_keep {
    ($old:ident, $new:ident, $($list:ident),*) => { $(if $old.$list.iter().eq($new.$list.iter()) { $new.$list = $old.$list.clone(); })* };
}

/// The common look for the other windows of a program: `exocommon::common_look!(MainWindow, AboutWindow);` stands beside `slint::include_modules!()`.
/// Its .slint file exports `Exo` and `ExoMenu`, and each window with menus has a `MenuDress { }` in it. After that each of them has `exo_dress(&colors, letters)`; to call at the start and whenever the user has changed something. Its menus, and everything
/// from `controls.slint`, follow it.
#[macro_export]
macro_rules! common_look {
    ($($window:ident),+ $(,)?) => {
        pub trait ExoDress {
            /// `colors`: those of [`Looks::colors`]($crate::Looks::colors). `letters`: the setting of this name.
            fn exo_dress(&self, colors: &$crate::skin::Colors, letters: i32);
        }
        $(impl ExoDress for $window {
            fn exo_dress(&self, colors: &$crate::skin::Colors, letters: i32) {
                use ::slint::ComponentHandle;
                let color = |value: Option<$crate::skin::Rgb>| value.map_or(::slint::Color::from_argb_u8(0, 0, 0, 0), |one| ::slint::Color::from_rgb_u8(one.0[0], one.0[1], one.0[2]));
                let exo = self.global::<Exo>();
                exo.set_colors(ExoColors { window: color(colors.window), text: color(colors.text), side: color(colors.alternate()), accent: color(colors.accent) });
                exo.set_size(letters as f32);
                exo.set_measures($crate::__exo_measures!());
                let menu = self.global::<ExoMenu>();
                menu.set_measures($crate::__exo_measures!());
                // (Asked whenever a menu opens: the window may have another size by then.)
                let window = self.as_weak();
                menu.on_room(move || match window.upgrade() {
                    Some(window) if $crate::menus::are_inside() => window.window().size().to_logical(window.window().scale_factor()).height,
                    _ => 100_000.0,
                });
                menu.on_name(|title| $crate::menus::entry(&title).0.into());
                menu.on_keys(|title| $crate::menus::entry(&title).1.into());
            }
        })+
    };
}

/// Makes `ExoSettings` for a window that has a `SettingsFrame` in it. It stands where `slint::include_modules!()` stands, and the .slint file of the program has
/// to say `export { Exo }`.
///
/// ```ignore
/// slint::include_modules!();
/// exocommon::settings_window!(SettingsWindow);
///
/// let settings = ExoSettings::new(&window, list_of_settings(), |_, event| println!("{event:?}"));
/// settings.show();
/// ```
#[macro_export]
macro_rules! settings_window {
    ($window:ident) => {
        #[derive(Clone)]
        pub struct ExoSettings {
            window: ::slint::Weak<$window>,
            state: ::std::rc::Rc<::std::cell::RefCell<$crate::Settings>>,
            /// Above the program's own part, and below it.
            lines: [::std::rc::Rc<::slint::VecModel<ExoLine>>; 2],
            pages: ::std::rc::Rc<::slint::VecModel<ExoPage>>,
            tell: ::std::rc::Rc<dyn Fn(&ExoSettings, $crate::Event)>,
        }

        #[allow(dead_code)]
        impl ExoSettings {
            /// `tell` hears what the user does, and may call everything here.
            pub fn new(window: &$window, settings: $crate::Settings, tell: impl Fn(&ExoSettings, $crate::Event) + 'static) -> ExoSettings {
                use ::slint::ComponentHandle;
                let this = ExoSettings { window: window.as_weak(), state: ::std::rc::Rc::new(::std::cell::RefCell::new(settings)), lines: Default::default(), pages: Default::default(), tell: ::std::rc::Rc::new(tell) };
                let exo = window.global::<Exo>();
                exo.set_measures($crate::__exo_measures!());
                exo.set_lines(this.lines[0].clone().into());
                exo.set_more(this.lines[1].clone().into());
                exo.set_pages(this.pages.clone().into());
                $crate::__exo_on!(this, exo, on_page_chosen, |all, at| all.page_chosen(at.max(0) as usize));
                $crate::__exo_on!(this, exo, on_moved, |all, by| all.moved(by));
                $crate::__exo_on!(this, exo, on_fold, |all, at| all.fold(at.max(0) as usize));
                $crate::__exo_on!(this, exo, on_look_for, |all, text| {
                    all.look_for(&text);
                    vec![]
                });
                $crate::__exo_on!(this, exo, on_found_chosen, |all, at| all.found_chosen(at.max(0) as usize));
                $crate::__exo_on!(this, exo, on_turned, |all, id, on| all.changed(id, $crate::Value::On(on)));
                $crate::__exo_on!(this, exo, on_chosen, |all, id, at| all.changed(id, $crate::Value::At(at.max(0) as usize)));
                $crate::__exo_on!(this, exo, on_counted, |all, id, which, number| all.counted(id, which == 1, number));
                $crate::__exo_on!(this, exo, on_written, |all, id, text, done| all.written(id, &text, done));
                $crate::__exo_on!(this, exo, on_browse, |all, id| all.browse(id));
                $crate::__exo_on!(this, exo, on_pressed, |all, id, at| all.pressed(id, at.max(0) as usize));
                $crate::__exo_on!(this, exo, on_menu_chosen, |all, id, at| all.menu(id, at.max(0) as usize));
                $crate::__exo_on!(this, exo, on_skin_chosen, |all, at| all.skin_chosen(at.max(0) as usize));
                $crate::__exo_on!(this, exo, on_coloured, |all, place, value, done| all.coloured(place.max(0) as usize, Some($crate::skin::Rgb([value.red(), value.green(), value.blue()])), done));
                $crate::__exo_on!(this, exo, on_colour_typed, |all, place, text, done| all.colour_typed(place.max(0) as usize, &text, done));
                $crate::__exo_on!(this, exo, on_colour_back, |all, place| if place < 0 { vec![$crate::Event::Colour { part: None, value: None, done: true }] } else { all.coloured(place as usize, None, true) });
                $crate::__exo_on!(this, exo, on_finish, |all| all.finish());
                $crate::__exo_on!(this, exo, on_usual_again, |all, id| all.usual_again(id));
                $crate::__exo_on!(this, exo, on_unfold, |all, id| all.unfold(id));
                $crate::__exo_on!(this, exo, on_placed, |all, id, from, to| all.placed(id, from.max(0) as usize, to.max(0) as usize));
                $crate::__exo_on!(this, exo, on_entry_turned, |all, id, at, on| all.entry_on(id, at.max(0) as usize, on));
                $crate::__exo_on!(this, exo, on_entry_out, |all, id, at| all.entry_out(id, at.max(0) as usize));
                $crate::__exo_on!(this, exo, on_separated, |all, id, at| all.separated(id, at.max(0) as usize));
                $crate::__exo_on!(this, exo, on_cell, |all, id, row, column, text, done| all.cell(id, row.max(0) as usize, column.max(0) as usize, &text, done));
                $crate::__exo_on!(this, exo, on_row_added, |all, id| all.row_added(id));
                $crate::__exo_on!(this, exo, on_row_out, |all, id, at| all.row_out(id, at.max(0) as usize));
                $crate::__exo_on!(this, exo, on_color_typed, |all, id, text, done| all.color_typed(id, &text, done));
                $crate::__exo_on!(this, exo, on_color_picked, |all, id, color| all.changed(id, $crate::Value::Text($crate::skin::Rgb([color.red(), color.green(), color.blue()]).text())));
                $crate::__exo_on!(this, exo, on_taken_out, |all, id, at| all.taken_out(id, at.max(0) as usize));
                let own = this.clone();
                exo.on_caught(move |id, text, control, alt, shift, meta| {
                    let events = own.state.borrow_mut().caught(id, &text, [control, alt, shift, meta]);
                    events.map(|events| own.after(events)).is_some()
                });
                $crate::__exo_on!(this, exo, on_ok, |all| all.ok());
                $crate::__exo_on!(this, exo, on_cancel, |all| all.cancel());
                let own = this.clone();
                window.window().on_close_requested(move || {
                    let events = own.state.borrow_mut().cancel();
                    own.after(events);
                    ::slint::CloseRequestResponse::HideWindow
                });
                this.refresh();
                this
            }

            /// Looks at the settings. (Not while they are being changed.)
            pub fn read<T>(&self, read: impl FnOnce(&$crate::Settings) -> T) -> T {
                read(&self.state.borrow())
            }

            /// Changes something in them, and shows it.
            pub fn edit<T>(&self, change: impl FnOnce(&mut $crate::Settings) -> T) -> T {
                let done = change(&mut self.state.borrow_mut());
                self.refresh();
                done
            }

            /// As if the user had typed it: what was chosen in a dialog after `Browse`. The program hears of it as of everything else.
            pub fn enter(&self, key: &str, value: impl Into<$crate::Value>) {
                let events = self.state.borrow_mut().enter(key, value);
                self.after(events);
            }

            /// One more folder for a line that has several.
            pub fn add(&self, key: &str, folder: &str) {
                let events = self.state.borrow_mut().add(key, folder);
                self.after(events);
            }

            /// Shows the window; the program hears which page is open.
            pub fn show(&self) -> Result<(), ::slint::PlatformError> {
                use ::slint::ComponentHandle;
                let Some(window) = self.window.upgrade() else { return Ok(()) };
                self.edit(|all| all.shown += 1);
                window.show()?;
                (self.tell)(self, $crate::Event::Opened { page: self.read(|all| all.page_key().to_owned()) });
                Ok(())
            }

            /// Takes over what stands in a field that was not left yet. For the end of the program; everything that the user does in the window does it by itself.
            pub fn finish(&self) {
                let events = self.state.borrow_mut().finish();
                self.after(events);
            }

            pub fn open(&self, page: &str) -> Result<(), ::slint::PlatformError> {
                self.finish();
                self.edit(|all| all.open(page));
                self.show()
            }

            /// The colours of the window. None: those of the system.
            pub fn dress(&self, colors: &$crate::skin::Colors) {
                use ::slint::ComponentHandle;
                let Some(window) = self.window.upgrade() else { return };
                let color = |value: Option<$crate::skin::Rgb>| value.map_or(::slint::Color::from_argb_u8(0, 0, 0, 0), |one| ::slint::Color::from_rgb_u8(one.0[0], one.0[1], one.0[2]));
                window.global::<Exo>().set_measures($crate::__exo_measures!());
                window.global::<Exo>().set_colors(ExoColors { window: color(colors.window), text: color(colors.text), side: color(colors.alternate()), accent: color(colors.accent) });
            }

            /// How large the letters of the window are.
            pub fn letters(&self, size: i32) {
                use ::slint::ComponentHandle;
                if let Some(window) = self.window.upgrade() {
                    window.global::<Exo>().set_size(size as f32);
                }
            }

            fn after(&self, events: Vec<$crate::Event>) {
                use ::slint::ComponentHandle;
                self.refresh();
                for event in events {
                    if event == $crate::Event::Close {
                        if let Some(window) = self.window.upgrade() {
                            let _ = window.hide();
                        }
                    }
                    (self.tell)(self, event);
                }
            }

            /// Only what is different is touched: a field in which somebody writes keeps its cursor.
            fn refresh(&self) {
                use ::slint::{ComponentHandle, Model};
                let Some(window) = self.window.upgrade() else { return };
                let all = self.state.borrow();
                let exo = window.global::<Exo>();
                let names = |all: &[String]| ::slint::ModelRc::new(::slint::VecModel::from(all.iter().map(|name| name.as_str().into()).collect::<Vec<::slint::SharedString>>()));
                let line = |first_line: bool, one: &$crate::Line| {
                    let (first, second) = match &one.value {
                        $crate::Value::At(at) => (*at as i32, 0),
                        $crate::Value::Number(number) => (*number, 0),
                        $crate::Value::Pair(first, second) => (*first, *second),
                        _ => (0, 0),
                    };
                    let entry = |(id, on): &(String, bool)| {
                        let own = one.entries.iter().find(|entry| entry.id == *id);
                        let line = id == $crate::Entry::LINE;
                        ExoEntry { name: own.map_or("", |own| own.name.as_str()).into(), icon: ExoSettings::icon(own.map_or("", |own| own.icon.as_str())), coloured: own.is_some_and(|own| own.coloured), on: *on, line, out: (line && one.separators) || own.is_some_and(|own| own.own) }
                    };
                    let color = $crate::skin::Rgb::typed(one.value.text()).filter(|_| one.kind == $crate::Kind::Color).unwrap_or($crate::skin::Rgb([0; 3]));
                    let colours = one.kind == $crate::Kind::Colours && all.colours.iter().any(|colour| colour.own);
                    ExoLine {
                        id: one.id, kind: one.kind as i32, name: one.name.as_str().into(), what: one.what.as_str().into(), bad: one.bad, enabled: one.enabled, first: first_line, on: one.value.is_on() || colours || one.kind == $crate::Kind::Fold && all.is_unfolded(&one.key),
                        has_switch: matches!(one.value, $crate::Value::On(_)), text: if one.kind == $crate::Kind::Keys { $crate::keys::shown(one.value.text(), all.language).into() } else { one.value.text().into() }, many: names(one.value.many()), hint: one.hint.as_str().into(), at: first, second, names: names(&one.names),
                        icons: ::slint::ModelRc::new(::slint::VecModel::from(one.icons.iter().map(|name| ExoSettings::icon(name)).collect::<Vec<_>>())),
                        picture: one.picture, least: one.least, most: one.most, step: one.step, unit: one.unit.as_str().into(), buttons: names(one.buttons_now()), menu: names(&one.menu), icon: ExoSettings::icon(&one.icon),
                        badge: one.badge.as_str().into(), tone: one.tone, wide: one.wide, full: one.full, read_only: one.read_only, percent: one.percent, state: one.state() as i32, state_name: $crate::words::state(one.state(), all.language).into(), part: one.part, inside: !one.inside.is_empty(),
                        other: one.usual.as_ref().is_some_and(|usual| *usual != one.value), wrong: one.wrong.as_str().into(), secret: one.secret, veiled: one.veiled().is_some(), tail: one.veiled().unwrap_or_default().into(), whats: names(&one.whats), separators: one.separators, color: ::slint::Color::from_rgb_u8(color.0[0], color.0[1], color.0[2]),
                        entries: ::slint::ModelRc::new(::slint::VecModel::from(one.value.order().iter().map(entry).collect::<Vec<_>>())),
                        rows: ::slint::ModelRc::new(::slint::VecModel::from(one.value.rows().iter().map(|row| ExoRow { cells: names(row) }).collect::<Vec<_>>())), turn: one.turn,
                    }
                };
                for (part, (shown, new)) in self.lines.iter().zip(all.lines_around()).enumerate() {
                    let new: Vec<ExoLine> = new.into_iter().enumerate().map(|(at, one)| line(part == 0 && at == 0, one)).collect();
                    let same_lines = shown.row_count() == new.len() && shown.iter().zip(&new).all(|(old, new)| old.id == new.id && old.kind == new.kind);
                    if same_lines {
                        for (at, mut new) in new.into_iter().enumerate() {
                            // (A list that is the same stays the same: otherwise everything in it would be made anew, and a field would lose its cursor.)
                            if let Some(old) = shown.row_data(at) {
                                $crate::__exo_keep!(old, new, names, icons, buttons, menu, many, whats, entries);
                                if old.turn == new.turn && old.rows.row_count() == new.rows.row_count() {
                                    new.rows = old.rows;
                                }
                            }
                            shown.set_row_data(at, new);
                        }
                    } else {
                        shown.set_vec(new);
                    }
                }
                let pages: Vec<ExoPage> = all.listed().into_iter().map(|(at, page, last)| ExoPage {
                    id: at as i32, title: page.title.as_str().into(), icon: ExoSettings::icon(&page.icon), coloured: page.coloured, first: page.first, below: page.below, last, parent: all.has_below(at), open: all.is_open(at),
                }).collect();
                let plain = |page: &ExoPage| (page.icon.clone(), page.id, page.title.clone(), page.coloured, page.first, page.below, page.last, page.parent, page.open);
                if self.pages.iter().map(|page| plain(&page)).collect::<Vec<_>>() != pages.iter().map(plain).collect::<Vec<_>>() {
                    self.pages.set_vec(pages);
                }
                exo.set_page(all.page_at() as i32);
                exo.set_own(all.current().map_or("", |page| page.own.as_str()).into());
                exo.set_shown(all.shown);
                exo.set_asks(all.asks);
                let found: Vec<ExoFound> = all.found().into_iter().map(|one| ExoFound { page: if one.name == all.page_title(one.page) { "" } else { all.page_title(one.page) }.into(), name: one.name.into() }).collect();
                exo.set_found(::slint::ModelRc::new(::slint::VecModel::from(found)));
                exo.set_card_width(all.card.width as f32);
                exo.set_card_height(all.card.height as f32);
                exo.set_card_around(all.card.around);
                let l = all.language;
                let color = |one: $crate::skin::Rgb| ::slint::Color::from_rgb_u8(one.0[0], one.0[1], one.0[2]);
                let skins = all.skins.iter().map(|skin| ExoSkin {
                    name: skin.name.as_str().into(), window: color(skin.colors[0]), text: color(skin.colors[1]), field: color(skin.colors[2]), button: color(skin.colors[3]), accent: color(skin.colors[4]), picture: ExoSettings::icon(&skin.picture),
                }).collect::<Vec<_>>();
                if !exo.get_skins().iter().eq(skins.iter().cloned()) {
                    exo.set_skins(::slint::ModelRc::new(::slint::VecModel::from(skins)));
                }
                let sets = all.icon_sets.iter().map(|(name, svg)| ExoIcons { name: name.as_str().into(), picture: ExoSettings::icon(svg) }).collect::<Vec<_>>();
                if !exo.get_icon_sets().iter().eq(sets.iter().cloned()) {
                    exo.set_icon_sets(::slint::ModelRc::new(::slint::VecModel::from(sets)));
                }
                let colours: Vec<ExoColour> = all.colours.iter().map(|one| ExoColour { name: one.name.as_str().into(), value: color(one.value), text: one.value.text().into(), own: one.own }).collect();
                // (Row by row: the mouse may be on one of them just now.)
                let old = exo.get_colours();
                if old.row_count() == colours.len() && !colours.is_empty() {
                    colours.into_iter().enumerate().for_each(|(at, one)| old.set_row_data(at, one));
                } else {
                    exo.set_colours(::slint::ModelRc::new(::slint::VecModel::from(colours)));
                }
                let w = &$crate::words::WORDS;
                exo.set_words(ExoWords {
                    search: w.search[l].into(), nothing: w.nothing[l].into(), cancel: w.cancel[l].into(), ok: w.ok[l].into(), browse: w.browse[l].into(), cut: w.cut[l].into(), copy: w.copy[l].into(), paste: w.paste[l].into(),
                    select_all: w.select_all[l].into(), all_back: w.all_back[l].into(), back: w.back[l].into(), change: w.change[l].into(), press: w.press[l].into(), no_key: w.no_key[l].into(), take_away: w.take_away[l].into(), take_away_window: w.close[l].into(), more: w.more[l].into(), drag: w.drag[l].into(), below: w.below[l].into(),
                    add_folder: w.add_folder[l].into(), remove: w.remove[l].into(), usual: w.usual[l].into(), reveal: w.reveal[l].into(), add_line: w.add_line[l].into(), add_row: w.add_row[l].into(),
                });
            }

            /// One of the icons of exocommon by its name, or a whole SVG.
            fn icon(name: &str) -> ::slint::Image {
                ::std::thread_local! {
                    static KNOWN: ::std::cell::RefCell<::std::collections::HashMap<String, ::slint::Image>> = Default::default();
                }
                KNOWN.with(|known| {
                    known.borrow_mut().entry(name.to_owned()).or_insert_with(|| {
                        let svg = if name.starts_with('<') { Some(name.as_bytes()) } else { $crate::icons::icon(name) };
                        svg.and_then(|svg| ::slint::Image::load_from_svg_data(svg).ok()).unwrap_or_default()
                    }).clone()
                })
            }
        }
    };
}
