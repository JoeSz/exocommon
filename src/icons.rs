//! The line icons of the pages, 24 x 24, drawn for the Exo programs. The window shows them in the colour of the text.

macro_rules! icons {
    ($($name:literal),* $(,)?) => {
        /// The names of all icons.
        pub const NAMES: &[&str] = &[$($name),*];

        /// The SVG of an icon. None: there is none of this name.
        pub fn icon(name: &str) -> Option<&'static [u8]> {
            match name {
                $($name => Some(include_bytes!(concat!("../ui/icons/page-", $name, ".svg"))),)*
                "scheme-system" => Some(include_bytes!("../ui/icons/scheme-system.svg")),
                "scheme-light" => Some(include_bytes!("../ui/icons/scheme-light.svg")),
                "scheme-dark" => Some(include_bytes!("../ui/icons/scheme-dark.svg")),
                _ => None,
            }
        }
    };
}

icons!(
    "general", "look", "notify", "models", "helps", "texts", "rules", "lock", "timed", "plugins", "places", "engines", "view", "toolbar", "saving", "screenshot", "video",
    "programs", "types", "favourites", "words", "status", "system", "cloud", "layers", "brush", "spark", "folder", "keys",
);

#[cfg(test)]
mod tests {
    #[test]
    fn all_of_them_are_pictures_in_one_colour() {
        for name in super::NAMES {
            let text = std::str::from_utf8(super::icon(name).unwrap()).unwrap();
            assert!(text.contains("<svg") && text.contains("viewBox=\"0 0 24 24\"") && !text.contains("gradient"), "{name}");
        }
        assert!(super::icon("nothing").is_none());
    }
}
