//! Where a program keeps its settings: beside itself, so that a folder with a program in it is all of it. The same rule for all Exo programs (2026-12-31):
//!
//! 1. There are settings beside the program: those.
//! 2. None there, but some in the folder of the user (~/.config/…, %APPDATA%\…): those, so nobody loses what he has set.
//! 3. Neither: beside the program. Where nothing can be written there (/usr/bin, C:\Program Files): the folder of the user.
//!
//! ```ignore
//! let place = exocommon::place::choose("exomotion-settings.toml", &user_folder("exomotion").join("settings.toml"), "");
//! let folder = exocommon::place::choose("exoimagebrowser-data", &user_folder("exoimagebrowser"), "settings.json");
//! ```

pub mod storage;

use std::path::{Path, PathBuf};

/// The file that starts this program: normally itself. An AppImage unpacks the program into a folder that is gone when it ends: there it is the file of the AppImage.
pub fn program_file() -> PathBuf {
    let set = |name: &str| std::env::var_os(name).map(PathBuf::from).filter(|path| path.is_absolute());
    of_image(renewed(std::env::current_exe().unwrap_or_default()), set("APPIMAGE"), set("APPDIR"))
}

fn of_image(running: PathBuf, image: Option<PathBuf>, folder: Option<PathBuf>) -> PathBuf {
    match (image, folder) {
        // (Both are also there in a program that was started by another AppImage.)
        (Some(image), Some(folder)) if running.starts_with(&folder) => image,
        _ => running,
    }
}

/// Linux: after an update of the running program the system calls its file "… (deleted)"; the new one has the name.
fn renewed(running: PathBuf) -> PathBuf {
    let new = running.to_str().and_then(|name| name.strip_suffix(" (deleted)")).map(PathBuf::from);
    new.filter(|new| !running.exists() && new.is_file()).unwrap_or(running)
}

/// The folder of the user for this program: ~/.config/NAME, %APPDATA%\NAME, ~/Library/Application Support/NAME. (Without a home folder: a path that is not absolute.)
pub fn user_folder(name: &str) -> PathBuf {
    let home = std::env::home_dir().unwrap_or_default();
    let set = |name: &str| std::env::var_os(name).map(PathBuf::from).filter(|path| path.is_absolute());
    let base = if cfg!(windows) {
        set("APPDATA").unwrap_or_else(|| home.join("AppData").join("Roaming"))
    } else if cfg!(target_os = "macos") {
        home.join("Library/Application Support")
    } else {
        set("XDG_CONFIG_HOME").unwrap_or_else(|| home.join(".config"))
    };
    base.join(name)
}

/// The place of the settings, by the rule above. `beside`: the name of the file or folder beside the program. `user`: the whole path of that of the user.
/// `mark`: if both are folders, the file in them that shows that there are settings (an empty folder, or one with only skins in it, is none); empty: they are files.
/// Nothing is made here, and nothing is copied. A program asks once, at its start: the answer changes when something is written.
pub fn choose(beside: &str, user: &Path, mark: &str) -> PathBuf {
    match program_file().parent().filter(|folder| folder.is_absolute()) {
        Some(folder) => decide(folder, beside, user, mark, can_write(folder)),
        None => user.to_path_buf(),
    }
}

fn decide(folder: &Path, beside: &str, user: &Path, mark: &str, writable: bool) -> PathBuf {
    let there = |place: &Path| if mark.is_empty() { place.is_file() } else { place.join(mark).is_file() };
    let own = folder.join(beside);
    // (Settings beside a program that can only be read count, too: somebody has put them there. The program says it if it cannot save.)
    if there(&own) || (writable && !there(user)) { own } else { user.to_path_buf() }
}

/// Whether a program may keep something beside itself, if this is its folder. (For a folder that the user has chosen: [`takes_files`].)
pub fn can_write(folder: &Path) -> bool {
    may_be_beside(folder, cfg!(target_os = "macos")) && takes_files(folder)
}

/// Not where the system has its programs, even if somebody works as root. And a bundle of the Mac stays as it was signed.
fn may_be_beside(folder: &Path, mac: bool) -> bool {
    let of_the_system = ["/usr", "/bin", "/sbin", "/app", "/nix"].iter().any(|place| folder.starts_with(place));
    !(mac || (cfg!(unix) && of_the_system))
}

/// Whether files can be written into this folder: it is tried, and nothing is left of that.
pub fn takes_files(folder: &Path) -> bool {
    let probe = folder.join(format!(".exo-{}.probe", std::process::id()));
    std::fs::write(&probe, b"").is_ok() && std::fs::remove_file(&probe).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("exo-place-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(folder.join("program")).unwrap();
        folder
    }

    #[test]
    fn a_file_beside_the_program() {
        let all = folder("file");
        let (program, user) = (all.join("program"), all.join("config/exomotion/settings.toml"));
        let own = program.join("exomotion-settings.toml");
        let place = |writable| decide(&program, "exomotion-settings.toml", &user, "", writable);
        assert_eq!((place(true), place(false)), (own.clone(), user.clone()), "new: beside it, if that can be written to");
        std::fs::create_dir_all(user.parent().unwrap()).unwrap();
        std::fs::write(&user, "a").unwrap();
        assert_eq!(place(true), user, "nobody loses what he has set");
        std::fs::write(&own, "b").unwrap();
        assert_eq!((place(true), place(false)), (own.clone(), own), "what stands beside it counts first");
        std::fs::remove_dir_all(all).unwrap();
    }

    #[test]
    fn a_folder_beside_the_program() {
        let all = folder("folder");
        let (program, user) = (all.join("program"), all.join("config/exoimagebrowser"));
        let place = || decide(&program, "exoimagebrowser-data", &user, "settings.json", true);
        // Only skins in the folder of the user: no settings.
        std::fs::create_dir_all(user.join("skins")).unwrap();
        assert_eq!(place(), program.join("exoimagebrowser-data"));
        std::fs::write(user.join("settings.json"), "{}").unwrap();
        assert_eq!(place(), user);
        std::fs::create_dir_all(program.join("exoimagebrowser-data")).unwrap();
        assert_eq!(place(), user, "an empty folder beside it is none");
        std::fs::write(program.join("exoimagebrowser-data/settings.json"), "{}").unwrap();
        assert_eq!(place(), program.join("exoimagebrowser-data"));
        std::fs::remove_dir_all(all).unwrap();
    }

    #[test]
    fn where_the_program_is() {
        let path = PathBuf::from;
        let image = || Some(path("/home/anna/ExoMotion.AppImage"));
        assert_eq!(of_image(path("/tmp/.mount_1/usr/bin/exomotion"), image(), Some(path("/tmp/.mount_1"))), image().unwrap());
        assert_eq!(of_image(path("/opt/exo/exomotion"), image(), Some(path("/tmp/.mount_1"))), path("/opt/exo/exomotion"), "that of another program");
        assert!(program_file().is_file());
        let all = folder("write");
        assert!(takes_files(&all) && !takes_files(&all.join("not there")) && !can_write(&all.join("not there")));
        assert_eq!(can_write(&all), !cfg!(target_os = "macos"));
        assert!(may_be_beside(&all, false) && !may_be_beside(&all, true), "the bundle of a Mac stays as it was signed");
        assert_eq!(std::fs::read_dir(&all).unwrap().count(), 1, "nothing is left of the trial");
        std::fs::remove_dir_all(all).unwrap();
    }
}
