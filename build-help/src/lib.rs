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

#[cfg(test)]
mod tests {
    #[test]
    fn it_is_there() {
        assert!(super::library()["exo"].join("settings.slint").is_file());
    }
}
