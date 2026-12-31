fn main() {
    let qt = std::env::var_os("CARGO_FEATURE_QT").is_some();
    let config = slint_build::CompilerConfiguration::new().with_style(if qt { "qt" } else { "fluent" }.into()).with_library_paths(exocommon_build::library()).with_include_paths(exocommon_build::menus()).with_bundled_translations("lang").with_default_translation_context(slint_build::DefaultTranslationContext::None);
    slint_build::compile_with_config("ui/main.slint", config).expect("Slint UI build failed");
}
