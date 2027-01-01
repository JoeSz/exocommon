//! Exo (README-exo.md): a menu in a window of its own on Windows, as in other programs: it may be higher than the window of the program and hang out of it. Slint itself does this only with Qt.
//!
//! - The window never becomes the active one: the program keeps the keyboard, and its keys are handed to the menu (`keys_go_to`).
//! - It is a layered window with its own transparency for each pixel, drawn with the processor: so the shadow lies over whatever is behind it, whichever renderer the program has.
//! - It closes when the program is no longer the active one, or is moved. (A click into the program beside the menu is seen by Slint itself.)
//! - Where it goes on the screen: menu_spot.rs.

use super::*;
use crate::menu_spot::spot;
use corelib::window::{PopupWindowLocation, WindowKind};
use i_slint_renderer_software::{PremultipliedRgbaColor, RepaintBufferType, SoftwareRenderer, TargetPixel};
use windows::Win32::Foundation::{COLORREF, HWND, POINT, RECT, SIZE};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION, CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetMonitorInfoW, HBITMAP,
    HDC, HGDIOBJ, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint, SelectObject,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GWL_STYLE, GetCursorPos, GetWindowRect, HWND_TOPMOST, SW_HIDE, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SetWindowLongPtrW, SetWindowPos, ShowWindow, ULW_ALPHA,
    UpdateLayeredWindow, WS_CLIPSIBLINGS, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP,
};

/// What the window of a menu knows in addition.
pub(crate) struct MenuOf {
    /// The window of the program, or the menu that this one belongs to.
    parent: Weak<WinitWindowAdapter>,
    /// Its corner, seen from there.
    at: Cell<corelib::api::LogicalPosition>,
    wanted: Cell<corelib::api::LogicalSize>,
    /// The mouse was pressed elsewhere and is held: that window gets its messages, and hands them on.
    handed: Cell<bool>,
}

fn hwnd_of(window: &winit::window::Window) -> Option<HWND> {
    use raw_window_handle::{HasWindowHandle as _, RawWindowHandle};
    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(handle) => Some(HWND(handle.hwnd.get() as *mut _)),
        _ => None,
    }
}

pub(crate) const STYLE: u32 = WS_POPUP.0 | WS_CLIPSIBLINGS.0;
pub(crate) const STYLE_EX: u32 = WS_EX_LAYERED.0 | WS_EX_NOACTIVATE.0 | WS_EX_TOOLWINDOW.0;

/// None: then the menu is drawn inside the window, as Slint does it.
pub(crate) fn create(parent: &WinitWindowAdapter, kind: WindowKind) -> Option<Rc<WinitWindowAdapter>> {
    use winit::platform::windows::WindowAttributesExtWindows;
    if !matches!(kind, WindowKind::Menu) || parent.shown.get() == WindowVisibility::Hidden {
        return None;
    }
    // Its renderer ends the whole program if the system has no usual font at all (a bare Wine, for example): then better a menu inside the window.
    let fonts = WindowInner::from_pub(parent.window()).try_context()?.font_context();
    fonts.borrow_mut().query_font(&FontRequest::default())?;
    let owner = parent.winit_window()?;
    // (Already near its place, so that it gets the scale of the right screen.)
    let attributes = WindowAttributes::default()
        .with_position(owner.inner_position().ok()?)
        .with_visible(false)
        .with_decorations(false)
        .with_resizable(false)
        .with_active(false)
        .with_transparent(false)
        .with_owner_window(hwnd_of(&owner)?.0 as isize)
        .with_drag_and_drop(false)
        .with_undecorated_shadow(false);
    let menu = WinitWindowAdapter::new(
        parent.shared_backend_data.clone(),
        Box::new(LayeredRenderer::default()),
        attributes,
        #[cfg(any(enable_accesskit, muda))]
        parent.event_loop_proxy.clone(),
    );
    let of = MenuOf { parent: parent.self_weak.clone(), at: Default::default(), wanted: Default::default(), handed: Cell::new(false) };
    menu.menu_of.set(of).ok()?;
    // Its texts are measured before there is a window.
    let _ = menu.window().dispatch_event_with_result(WindowEvent::ScaleFactorChanged { scale_factor: parent.window().scale_factor() });
    // (And the renderer has to know for whom it measures, or every text is 0 wide. Slint tells it only after the menu has got its size.)
    let whole: Rc<dyn WindowAdapter> = menu.clone();
    whole.renderer().set_window_adapter(&whole);
    exocommon_own_menus::have_windows();
    Some(menu)
}

pub(crate) fn parent_of(menu: &WinitWindowAdapter) -> Option<Rc<dyn WindowAdapter>> {
    menu.menu_of.get()?.parent.upgrade().map(|parent| parent as _)
}

pub(crate) fn set_position(menu: &WinitWindowAdapter, of: &MenuOf, position: corelib::api::WindowPosition) {
    of.at.set(match position {
        corelib::api::WindowPosition::Logical(one) => one,
        corelib::api::WindowPosition::Physical(one) => one.to_logical(menu.window().scale_factor()),
    });
    if menu.shown.get() != WindowVisibility::Hidden {
        place(menu, of);
    }
}

pub(crate) fn set_size(menu: &WinitWindowAdapter, of: &MenuOf, size: corelib::api::WindowSize) {
    let scale = menu.window().scale_factor();
    of.wanted.set(match size {
        corelib::api::WindowSize::Logical(one) => one,
        corelib::api::WindowSize::Physical(one) => one.to_logical(scale),
    });
    let wanted = of.wanted.get();
    is_large(menu, (wanted.width * scale).ceil() as i32, (wanted.height * scale).ceil() as i32);
    if menu.shown.get() != WindowVisibility::Hidden {
        place(menu, of);
    }
}

fn is_large(menu: &WinitWindowAdapter, width: i32, height: i32) {
    let size = PhysicalSize::new(width.max(1) as u32, height.max(1) as u32);
    menu.has_explicit_size.set(true);
    if menu.size.replace(size) != size {
        let _ = menu.window().dispatch_event_with_result(WindowEvent::Resized { size: size.to_logical(menu.window().scale_factor()) });
        menu.pending_redraw.set(true);
    }
}

/// To its place on the screen, if it has a window already.
fn place(menu: &WinitWindowAdapter, of: &MenuOf) {
    let Some(hwnd) = menu.winit_window().and_then(|window| hwnd_of(&window)) else { return };
    let Some(parent) = of.parent.upgrade() else { return };
    let Some(theirs) = parent.winit_window() else { return };
    let Ok(corner) = theirs.inner_position() else { return };
    let (scale, scale_there) = (menu.window().scale_factor(), parent.window().scale_factor());
    let (at, wanted) = (of.at.get(), of.wanted.get());
    let at = (corner.x + (at.x * scale_there).round() as i32, corner.y + (at.y * scale_there).round() as i32);
    let size = ((wanted.width * scale).ceil() as i32, (wanted.height * scale).ceil() as i32);
    let (mut cursor, mut screen) = (POINT::default(), MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() });
    // SAFETY: both only write into what they are given.
    let known = unsafe {
        let _ = GetCursorPos(&mut cursor);
        GetMonitorInfoW(MonitorFromPoint(POINT { x: at.0, y: at.1 }, MONITOR_DEFAULTTONEAREST), &mut screen).as_bool()
    };
    let work = screen.rcWork;
    let area = if known { (work.left, work.top, work.right, work.bottom) } else { (i32::MIN / 4, i32::MIN / 4, i32::MAX / 4, i32::MAX / 4) };
    let inside_of = parent.menu_of.get().map(|_| (corner.x, theirs.inner_size().width as i32));
    let (x, y, width, height) = spot(at, size, area, inside_of, (cursor.x, cursor.y));
    is_large(menu, width, height);
    // SAFETY: the window belongs to this thread and exists.
    unsafe {
        let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), x, y, width, height, SWP_NOACTIVATE);
    }
}

pub(crate) fn set_visibility(menu: &WinitWindowAdapter, of: &MenuOf, visibility: WindowVisibility) -> Result<(), PlatformError> {
    menu.shown.set(visibility);
    let window = menu.winit_window();
    if visibility == WindowVisibility::Hidden {
        // (The menus inside it are in windows of their own, too.)
        WindowInner::from_pub(menu.window()).close_all_popups();
        match window.and_then(|window| hwnd_of(&window)) {
            // SAFETY: the window exists as long as `window`.
            Some(hwnd) => unsafe {
                let _ = ShowWindow(hwnd, SW_HIDE);
            },
            None => menu.winit_window_or_none.borrow().set_visible(false),
        }
        return Ok(());
    }
    let Some(hwnd) = window.and_then(|window| hwnd_of(&window)) else {
        // The window can only be made inside the event loop, in a moment (`ensure_window`, which comes back here).
        menu.winit_window_or_none.borrow().set_visible(true);
        menu.shared_backend_data.register_inactive_window(menu.self_weak.upgrade().ok_or("the menu is gone")?);
        return Ok(());
    };
    place(menu, of);
    menu.draw()?;
    // SAFETY: as above.
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
    Ok(())
}

/// All menus that are to be seen.
fn open_ones(shared: &SharedBackendData) -> Vec<Rc<WinitWindowAdapter>> {
    let all = shared.active_windows.borrow();
    all.values().filter_map(|one| one.upgrade()).filter(|one| one.menu_of.get().is_some() && one.shown.get() != WindowVisibility::Hidden).collect()
}

/// A layered window is not asked to paint by the system: it is drawn here, after everything that has happened. Returns whether something in a menu is still moving.
pub(crate) fn draw_pending(shared: &SharedBackendData) -> Result<bool, PlatformError> {
    let mut moving = false;
    for menu in open_ones(shared) {
        if menu.pending_redraw.get() {
            menu.draw()?;
        }
        moving |= menu.window().has_active_animations();
    }
    Ok(moving)
}

/// How many menus lie between it and the window of the program, and that window.
fn root_of(one: &WinitWindowAdapter) -> (usize, Weak<WinitWindowAdapter>) {
    let (mut deep, mut now) = (0, one.self_weak.clone());
    while let Some(parent) = now.upgrade().and_then(|now| now.menu_of.get().map(|of| of.parent.clone())) {
        (deep, now) = (deep + 1, parent);
    }
    (deep, now)
}

/// The menu below the mouse, if it is not `from` itself, and where in it the mouse is; only one that belongs to the same window of the program.
fn below_the_mouse(from: &WinitWindowAdapter, all: &[Rc<WinitWindowAdapter>]) -> Option<(Rc<WinitWindowAdapter>, LogicalPoint)> {
    let mut mouse = POINT::default();
    // SAFETY: only writes into `mouse`.
    unsafe { GetCursorPos(&mut mouse) }.ok()?;
    let root = root_of(from).1;
    let mut found: Option<(usize, Rc<WinitWindowAdapter>, LogicalPoint)> = None;
    for menu in all {
        let (deep, its_root) = root_of(menu);
        let Some(hwnd) = menu.winit_window().and_then(|window| hwnd_of(&window)) else { continue };
        let mut place = RECT::default();
        // SAFETY: only writes into `place`.
        if !its_root.ptr_eq(&root) || unsafe { GetWindowRect(hwnd, &mut place) }.is_err() {
            continue;
        }
        let inside = (place.left..place.right).contains(&mouse.x) && (place.top..place.bottom).contains(&mouse.y);
        if inside && found.as_ref().is_none_or(|one| one.0 < deep) {
            let scale = menu.window().scale_factor();
            found = Some((deep, menu.clone(), euclid::point2((mouse.x - place.left) as f32 / scale, (mouse.y - place.top) as f32 / scale)));
        }
    }
    found.filter(|one| !std::ptr::eq(Rc::as_ptr(&one.1), from)).map(|one| (one.1, one.2))
}

/// Closes the menus of a window of the program, not its other lists.
pub(crate) fn close_menus(window: &WinitWindowAdapter) {
    let inner = WindowInner::from_pub(window.window());
    let first = inner.active_popups().iter().find(|one| matches!(one.window_kind, WindowKind::Menu) && matches!(one.location, PopupWindowLocation::TopLevel(_))).map(|one| one.popup_id);
    if let Some(first) = first {
        inner.close_popup(first);
    }
}

/// The program has the keyboard; while a menu is open, its keys belong to the innermost one.
pub(crate) fn keys_go_to(window: &WinitWindowAdapter) -> Option<Rc<WinitWindowAdapter>> {
    let mut all = open_ones(&window.shared_backend_data);
    let root = root_of(window).1;
    all.retain(|menu| root_of(menu).1.ptr_eq(&root));
    all.into_iter().max_by_key(|menu| root_of(menu).0)
}

/// Before Slint sees an event of the system. True: it is dealt with.
pub(crate) fn before(window: &WinitWindowAdapter, event_loop: &ActiveEventLoop, event: &WinitWindowEvent) -> Result<bool, PlatformError> {
    if window.menu_of.get().is_some() {
        match event {
            // (Its size and place come from here, and it is never the active window.)
            WinitWindowEvent::Focused(_)
            | WinitWindowEvent::Resized(_)
            | WinitWindowEvent::Moved(_)
            | WinitWindowEvent::Occluded(_)
            | WinitWindowEvent::ThemeChanged(_)
            | WinitWindowEvent::CloseRequested => return Ok(true),
            // Its larger part lies on another screen: it stays as it was drawn, in the scale of the program.
            WinitWindowEvent::ScaleFactorChanged { inner_size_writer, .. } => {
                let _ = inner_size_writer.clone().request_inner_size(physical_size_to_winit(window.size.get()));
                return Ok(true);
            }
            _ => {}
        }
    }
    let all = open_ones(&window.shared_backend_data);
    if all.is_empty() {
        return Ok(false);
    }
    match event {
        WinitWindowEvent::Focused(false) | WinitWindowEvent::Moved(_) | WinitWindowEvent::CloseRequested | WinitWindowEvent::ScaleFactorChanged { .. } => {
            window.shared_backend_data.flush_pending_mouse_move();
            close_menus(window);
            Ok(false)
        }
        WinitWindowEvent::Resized(size) => {
            if physical_size_to_slint(size) != window.size.get() {
                close_menus(window);
            }
            Ok(false)
        }
        WinitWindowEvent::CursorMoved { .. } => {
            let over = below_the_mouse(window, &all);
            for menu in &all {
                let of = menu.menu_of.get().filter(|of| of.handed.get());
                if let Some(of) = of.filter(|_| over.as_ref().is_none_or(|(one, _)| !Rc::ptr_eq(one, menu))) {
                    of.handed.set(false);
                    window.shared_backend_data.flush_pending_mouse_move();
                    menu.dispatch_internal_event(BackendMouseEvent::Exit);
                }
            }
            let Some((menu, place)) = over else { return Ok(false) };
            if let Some(of) = menu.menu_of.get() {
                of.handed.set(true);
            }
            menu.cursor_pos.set(place);
            window.shared_backend_data.buffer_mouse_move(&menu.self_weak, place);
            Ok(true)
        }
        // The button was pressed in the menu bar, and is let go over an entry: both hear it, the one where it was pressed first.
        WinitWindowEvent::MouseInput { state: winit::event::ElementState::Released, .. } | WinitWindowEvent::MouseWheel { .. } => {
            let Some((menu, place)) = below_the_mouse(window, &all) else { return Ok(false) };
            let Some(theirs) = menu.winit_window() else { return Ok(false) };
            window.shared_backend_data.flush_pending_mouse_move();
            menu.cursor_pos.set(place);
            menu.dispatch_winit_window_event(event_loop, &theirs, event)?;
            if let Some(of) = menu.menu_of.get() {
                of.handed.set(false);
            }
            Ok(matches!(event, WinitWindowEvent::MouseWheel { .. }))
        }
        _ => Ok(false),
    }
}

#[repr(transparent)]
#[derive(Copy, Clone)]
struct Pixel(u32);

impl TargetPixel for Pixel {
    fn blend(&mut self, color: PremultipliedRgbaColor) {
        let mut all = PremultipliedRgbaColor { red: (self.0 >> 16) as u8, green: (self.0 >> 8) as u8, blue: self.0 as u8, alpha: (self.0 >> 24) as u8 };
        all.blend(color);
        self.0 = u32::from(all.alpha) << 24 | u32::from(all.red) << 16 | u32::from(all.green) << 8 | u32::from(all.blue);
    }

    fn from_rgb(red: u8, green: u8, blue: u8) -> Self {
        Pixel(0xff00_0000 | u32::from(red) << 16 | u32::from(green) << 8 | u32::from(blue))
    }

    fn background() -> Self {
        Pixel(0)
    }
}

/// The picture of the menu in memory, in the form that Windows wants.
struct Sheet {
    dc: HDC,
    bitmap: HBITMAP,
    before: HGDIOBJ,
    pixels: *mut Pixel,
    width: i32,
    height: i32,
}

impl Sheet {
    fn new(width: i32, height: i32) -> Result<Sheet, PlatformError> {
        let header = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: width, biHeight: -height, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() };
        let info = BITMAPINFO { bmiHeader: header, ..Default::default() };
        let mut pixels = std::ptr::null_mut();
        // SAFETY: what is made here is given back in `drop`; `pixels` belongs to the bitmap and lives as long.
        unsafe {
            let dc = CreateCompatibleDC(None);
            if dc.is_invalid() {
                return Err("a menu: no memory for drawing".into());
            }
            match CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut pixels, None, 0) {
                Ok(bitmap) if !pixels.is_null() => Ok(Sheet { dc, bitmap, before: SelectObject(dc, bitmap.into()), pixels: pixels.cast(), width, height }),
                _ => {
                    let _ = DeleteDC(dc);
                    Err("a menu: no memory for its picture".into())
                }
            }
        }
    }
}

impl Drop for Sheet {
    fn drop(&mut self) {
        // SAFETY: made in `new`, and given back once.
        unsafe {
            SelectObject(self.dc, self.before);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

#[derive(Default)]
struct LayeredRenderer {
    renderer: SoftwareRenderer,
    sheet: RefCell<Option<Sheet>>,
    window: RefCell<Option<Arc<winit::window::Window>>>,
}

impl WinitCompatibleRenderer for LayeredRenderer {
    fn render(&self, window: &corelib::api::Window) -> Result<DrawOutcome, PlatformError> {
        let Some(hwnd) = self.window.borrow().as_deref().and_then(hwnd_of) else { return Ok(DrawOutcome::Success) };
        let size = window.size();
        let (width, height) = (size.width as i32, size.height as i32);
        if width <= 0 || height <= 0 {
            return Ok(DrawOutcome::Success);
        }
        let mut sheet = self.sheet.borrow_mut();
        let kept = sheet.as_ref().is_some_and(|sheet| (sheet.width, sheet.height) == (width, height));
        if !kept {
            *sheet = Some(Sheet::new(width, height)?);
        }
        let Some(sheet) = sheet.as_ref() else { return Ok(DrawOutcome::Success) };
        self.renderer.set_repaint_buffer_type(if kept { RepaintBufferType::ReusedBuffer } else { RepaintBufferType::NewBuffer });
        // SAFETY: the bitmap has exactly so many pixels of 32 bits, and nobody else writes there meanwhile.
        let pixels = unsafe { std::slice::from_raw_parts_mut(sheet.pixels, width as usize * height as usize) };
        self.renderer.render(pixels, width as usize);
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
        // SAFETY: all of them live longer than the call.
        unsafe { UpdateLayeredWindow(hwnd, None, None, Some(&SIZE { cx: width, cy: height }), Some(sheet.dc), Some(&POINT::default()), COLORREF(0), Some(&blend), ULW_ALPHA) }
            .map_err(|error| format!("a menu cannot be shown: {error}"))?;
        Ok(DrawOutcome::Success)
    }

    fn as_core_renderer(&self) -> &dyn corelib::renderer::Renderer {
        &self.renderer
    }

    fn resume(&self, event_loop: &ActiveEventLoop, attributes: WindowAttributes, _: Weak<WinitWindowAdapter>) -> Result<Arc<winit::window::Window>, PlatformError> {
        let window = Arc::new(event_loop.create_window(attributes).map_err(|error| format!("no window for a menu: {error}"))?);
        if let Some(hwnd) = hwnd_of(&window) {
            // SAFETY: the window was just made, in this thread.
            unsafe {
                SetWindowLongPtrW(hwnd, GWL_STYLE, STYLE as isize);
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, STYLE_EX as isize);
            }
        }
        *self.window.borrow_mut() = Some(window.clone());
        Ok(window)
    }

    fn suspend(&self) -> Result<(), PlatformError> {
        self.sheet.take();
        self.window.take();
        Ok(())
    }
}
