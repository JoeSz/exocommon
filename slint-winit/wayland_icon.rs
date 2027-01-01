// Exo: the icon of a window under Wayland (see README-exo.md). winit has none there, so a taskbar only knew it from an entry in the menu of the desktop. The protocol xdg-toplevel-icon
// gives it with the window itself: KDE Plasma from 6.3 on and some others have it; where there is none, everything is as it was before.

use std::io::Write;
use std::os::fd::{AsFd, FromRawFd};

use raw_window_handle::{HasDisplayHandle, RawDisplayHandle};
use wayland_client::backend::{Backend, ObjectId};
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_buffer, wl_registry, wl_shm, wl_shm_pool};
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, delegate_noop};
use wayland_protocols::xdg::shell::client::xdg_toplevel::XdgToplevel;
use wayland_protocols::xdg::toplevel_icon::v1::client::{
    xdg_toplevel_icon_manager_v1::XdgToplevelIconManagerV1, xdg_toplevel_icon_v1::XdgToplevelIconV1,
};
use winit::platform::wayland::WindowExtWayland;

struct Nobody;

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Nobody {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
delegate_noop!(Nobody: ignore wl_shm::WlShm);
delegate_noop!(Nobody: ignore wl_buffer::WlBuffer);
delegate_noop!(Nobody: ignore XdgToplevelIconManagerV1);
delegate_noop!(Nobody: wl_shm_pool::WlShmPool);
delegate_noop!(Nobody: XdgToplevelIconV1);

/// Counts from the next time that the window is drawn. What does not work is no reason to trouble anybody: then there is no icon, as before.
pub fn put(window: &winit::window::Window, pixels: &[u8], width: u32, height: u32) {
    if let Err(error) = try_put(window, pixels, width, height) {
        i_slint_core::debug_log!("no icon for the window under Wayland: {error}");
    }
}

fn try_put(
    window: &winit::window::Window,
    pixels: &[u8],
    width: u32,
    height: u32,
) -> Result<(), Box<dyn std::error::Error>> {
    let Some(toplevel) = window.xdg_toplevel() else { return Ok(()) };
    let RawDisplayHandle::Wayland(display) = window.display_handle()?.as_raw() else {
        return Ok(());
    };
    // SAFETY: the connection belongs to winit and lives longer than this function; both pointers come from the window that is borrowed here.
    let (connection, toplevel) = unsafe {
        let connection =
            Connection::from_backend(Backend::from_foreign_display(display.display.as_ptr().cast()));
        let id = ObjectId::from_ptr(XdgToplevel::interface(), toplevel.as_ptr().cast())?;
        let toplevel = XdgToplevel::from_id(&connection, id)?;
        (connection, toplevel)
    };
    let (globals, queue) = registry_queue_init::<Nobody>(&connection)?;
    let queue = queue.handle();
    // (Not every desktop has it.)
    let Ok(manager) = globals.bind::<XdgToplevelIconManagerV1, _, _>(&queue, 1..=1, ()) else {
        return Ok(());
    };
    let shm = globals.bind::<wl_shm::WlShm, _, _>(&queue, 1..=1, ())?;
    let (bytes, side) = square(pixels, width as usize, height as usize);
    if side == 0 {
        return Ok(());
    }
    // SAFETY: a name that ends with 0; the number belongs to us alone.
    let mut file = unsafe {
        let number = libc::memfd_create(c"exo-icon".as_ptr(), libc::MFD_CLOEXEC);
        if number < 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        std::fs::File::from_raw_fd(number)
    };
    file.write_all(&bytes)?;
    let pool = shm.create_pool(file.as_fd(), bytes.len() as i32, &queue, ());
    let side = side as i32;
    let buffer = pool.create_buffer(0, side, side, side * 4, wl_shm::Format::Argb8888, &queue, ());
    let icon = manager.create_icon(&queue, ());
    icon.add_buffer(&buffer, 1);
    manager.set_icon(&toplevel, Some(&icon));
    // (It stays with the window without these. The picture has to outlive the icon.)
    icon.destroy();
    buffer.destroy();
    pool.destroy();
    manager.destroy();
    connection.flush()?;
    Ok(())
}

/// As the protocol wants it: as wide as high, and the colours multiplied with how dense they are. Red, green, blue, density become blue, green, red, density.
fn square(pixels: &[u8], width: usize, height: usize) -> (Vec<u8>, usize) {
    let side = width.max(height);
    let (left, top) = ((side - width) / 2, (side - height) / 2);
    let mut all = vec![0; side * side * 4];
    for (at, pixel) in pixels.chunks_exact(4).take(width * height).enumerate() {
        let to = ((top + at / width) * side + left + at % width) * 4;
        let dense = |colour: u8| ((u32::from(colour) * u32::from(pixel[3]) + 127) / 255) as u8;
        all[to..to + 4]
            .copy_from_slice(&[dense(pixel[2]), dense(pixel[1]), dense(pixel[0]), pixel[3]]);
    }
    (all, side)
}

#[test]
fn test_square() {
    let (all, side) = square(&[255, 0, 100, 255, 200, 100, 0, 128], 1, 2);
    assert_eq!(side, 2);
    assert_eq!(all, [100, 0, 255, 255, 0, 0, 0, 0, 0, 50, 100, 128, 0, 0, 0, 0]);
    assert_eq!(square(&[], 0, 0), (vec![], 0));
}
