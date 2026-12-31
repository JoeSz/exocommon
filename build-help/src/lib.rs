//! For `build.rs`:
//!
//! ```ignore
//! let config = slint_build::CompilerConfiguration::new().with_library_paths(exocommon_build::library());
//! ```
//!
//! After that a .slint file can say `import { SettingsFrame, Exo } from "@exo/settings.slint";`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// The folder with the .slint files, under the name "exo". A program that has libraries of its own adds this one to them.
pub fn library() -> HashMap<String, PathBuf> {
    HashMap::from([("exo".to_owned(), folder())])
}

/// (Also right when cargo has fetched this package from git: the whole repository is there then.)
pub fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("the package lies in a folder of the repository").join("ui")
}

/// The menus of all Exo programs instead of those of Slint's style: in the colours of the skin, everywhere the same. For `with_include_paths`; a program that
/// has folders of its own there puts this one first.
///
/// ```ignore
/// let config = config.with_include_paths(exocommon_build::menus());
/// ```
///
/// On Windows the menus are drawn by the system unless `exocommon::own_menus()` is called at the very start of the program.
pub fn menus() -> Vec<PathBuf> {
    // (A menu is made of types that Slint keeps for itself.)
    // SAFETY: a build script calls it before it starts anything else.
    #[allow(unused_unsafe)]
    unsafe {
        std::env::set_var("SLINT_ENABLE_EXPERIMENTAL_FEATURES", "internal-types");
    }
    println!("cargo:rerun-if-changed={}", folder().join("menu").display());
    vec![folder().join("menu")]
}

#[cfg(test)]
mod tests {
    #[test]
    fn it_is_there() {
        assert!(super::library()["exo"].join("settings.slint").is_file() && super::menus()[0].join("menu.slint").is_file());
    }
}
