//! Whether the place beside the clock is dark. It has a setting of its own in Windows and in KDE: the windows of the programs can be light while the taskbar is dark.

#[cfg(any(target_os = "linux", test))]
use std::path::{Path, PathBuf};

/// None: this desktop does not tell it.
#[cfg(windows)]
pub fn dark() -> Option<bool> {
    #[link(name = "advapi32")]
    extern "system" {
        fn RegGetValueW(key: isize, folder: *const u16, name: *const u16, flags: u32, kind: *mut u32, value: *mut std::ffi::c_void, size: *mut u32) -> u32;
    }
    /// HKEY_CURRENT_USER; and RRF_RT_REG_DWORD: only a number.
    const USER: isize = 0x8000_0001_u32 as i32 as isize;
    const NUMBER: u32 = 0x10;
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (folder, name) = (wide("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"), wide("SystemUsesLightTheme"));
    let (mut value, mut size) = (0u32, 4u32);
    // SAFETY: both texts end with a zero and live until the call is over; the place for the answer is as large as `size` says, and only a number of that size is asked for.
    let failed = unsafe { RegGetValueW(USER, folder.as_ptr(), name.as_ptr(), NUMBER, std::ptr::null_mut(), (&raw mut value).cast(), &mut size) };
    // (Without that value Windows is as it comes: its taskbar is dark.)
    Some(failed != 0 || value == 0)
}

#[cfg(target_os = "linux")]
pub fn dark() -> Option<bool> {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default().to_uppercase();
    if !desktop.contains("KDE") {
        // (The bar of GNOME is black, whatever its windows are.)
        return desktop.contains("GNOME").then_some(true);
    }
    let home = std::env::home_dir();
    let folder = |name: &str, usual: &str| std::env::var_os(name).map(PathBuf::from).filter(|folder| folder.is_absolute()).or_else(|| Some(home.as_ref()?.join(usual)));
    let config = folder("XDG_CONFIG_HOME", ".config")?;
    let shared = std::env::var("XDG_DATA_DIRS").ok().filter(|all| !all.is_empty()).unwrap_or_else(|| "/usr/local/share:/usr/share".to_owned());
    let places: Vec<PathBuf> = folder("XDG_DATA_HOME", ".local/share").into_iter().chain(shared.split(':').map(PathBuf::from)).collect();
    Some(of_kde(&config, &places))
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn dark() -> Option<bool> {
    None
}

/// The panel of KDE is drawn by the style of Plasma. One with colours of its own ("Breeze Dark") has them always; all others take those that are chosen for the programs.
/// (With what ExoImageBrowser had found out about it: kdedefaults, and a scheme of which only the name stands there.)
#[cfg(any(target_os = "linux", test))]
fn of_kde(config: &Path, places: &[PathBuf]) -> bool {
    // A settings file of the user, and the same of the chosen global theme, which only counts for what is not in the first.
    let files = |name: &str| [config.join(name), config.join("kdedefaults").join(name)].map(|file| std::fs::read_to_string(file).unwrap_or_default());
    let find = |file: &Path| places.iter().find_map(|place| background(&std::fs::read_to_string(place.join(file)).ok()?));
    let styles = files("plasmarc");
    let style = styles.iter().find_map(|text| value(text, "Theme", "name")).filter(|name| *name != "default" && !name.contains('/'));
    let own = style.and_then(|name| {
        let own = find(&Path::new("plasma/desktoptheme").join(name).join("colors"));
        // (Its folder was not found: these two tell it by their names.)
        own.or(match name {
            "breeze-dark" => Some(true),
            "breeze-light" => Some(false),
            _ => None,
        })
    });
    let programs = || {
        let named = |text: &str| find(Path::new(&format!("color-schemes/{}.colors", value(text, "General", "ColorScheme").filter(|name| !name.contains('/'))?)));
        files("kdeglobals").iter().find_map(|text| background(text).or_else(|| named(text)))
    };
    // (Nothing chosen: KDE is light then.)
    own.or_else(programs).unwrap_or(false)
}

#[cfg(any(target_os = "linux", test))]
fn background(text: &str) -> Option<bool> {
    let colour = value(text, "Colors:Window", "BackgroundNormal")?;
    let parts: Vec<f32> = match colour.strip_prefix('#') {
        Some(digits) => (0..3).map(|at| u8::from_str_radix(digits.get(at * 2..at * 2 + 2)?, 16).ok().map(f32::from)).collect::<Option<_>>()?,
        None => colour.split(',').take(3).map(|part| part.trim().parse().ok()).collect::<Option<_>>()?,
    };
    let [red, green, blue] = parts[..] else { return None };
    Some(red * 0.3 + green * 0.59 + blue * 0.11 < 128.0)
}

/// Out of a file with [sections].
#[cfg(any(target_os = "linux", test))]
fn value<'a>(text: &'a str, section: &str, name: &str) -> Option<&'a str> {
    let mut inside = false;
    text.lines().map(str::trim).find_map(|line| {
        if let Some(title) = line.strip_prefix('[') {
            inside = title.strip_suffix(']') == Some(section);
            return None;
        }
        let (key, value) = line.split_once('=').filter(|_| inside)?;
        (key.trim() == name && !value.trim().is_empty()).then(|| value.trim())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_of_kde() {
        let folder = std::env::temp_dir().join(format!("exo-panel-{}", std::process::id()));
        let write = |name: &str, text: &str| {
            let file = folder.join(name);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        };
        let (config, places) = (folder.join("config"), [folder.join("own"), folder.join("share")]);
        let dark = || of_kde(&config, &places);
        const LIGHT: &str = "[Colors:Window]\nBackgroundNormal=239,240,241\n";
        const NIGHT: &str = "[Colors:Button]\nBackgroundNormal=250,250,250\n[Colors:Window]\nBackgroundNormal=#202326\n";
        assert!(!dark(), "nothing is chosen");
        // Only the name of a scheme, as a global theme leaves it.
        write("share/color-schemes/BreezeDark.colors", NIGHT);
        write("config/kdedefaults/kdeglobals", "[General]\nColorScheme=BreezeDark\n");
        assert!(dark());
        // What the user has chosen himself counts more; the panel follows it until its style has colours of its own.
        write("config/kdeglobals", LIGHT);
        assert!(!dark());
        write("config/kdedefaults/plasmarc", "[Theme]\nname=breeze-dark\n");
        assert!(dark(), "by its name: the folder of the style is not there");
        write("config/plasmarc", "[Theme]\nname=Mine\n");
        assert!(!dark(), "a style without colours: as the programs");
        write("own/plasma/desktoptheme/Mine/colors", NIGHT);
        assert!(dark());
        write("config/plasmarc", "[Theme]\nname=default\n");
        assert!(!dark());
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn it_can_be_asked() {
        let _ = dark();
    }
}
