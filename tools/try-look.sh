#!/usr/bin/env bash
# Tries a look without compiling: the sample is built once so that it reads the .slint files and skins/look.toml while it runs.
#   tools/try-look.sh build            once, and again when something in Rust was changed, or there are new names (a value in look.toml, a property)
#   tools/try-look.sh pictures FOLDER [--skin NAME]  after every change in ui/ or skins/look.toml: letters, menus, buttons and a message, light and dark, in seconds
#   tools/try-look.sh window           the settings window; it follows every change of a .slint file at once
# The files are read where they were when it was built. CARGO_TARGET_DIR: as always. The finished programs have nothing of this in them.
set -euo pipefail

old() {
    echo "It has stopped. If it says \"wrong type\" above, it is older than the names in ui/: tools/try-look.sh build" >&2
    exit 1
}

main() {
    local root program
    root="$(cd "$(dirname "$0")/.." && pwd)"
    program="${CARGO_TARGET_DIR:-$root/target}/live/release/exocommon-sample"
    # (The menus are made of types that Slint keeps for itself; it also asks for this when it reads them later.)
    export SLINT_LIVE_PREVIEW=1 SLINT_ENABLE_EXPERIMENTAL_FEATURES=internal-types
    case "${1:-}" in
        # (The time of the file: cargo does not see every change here by itself, and an old program does not know the new names.)
        build) touch "$root/sample/build.rs"; (cd "$root" && cargo build --release -p exocommon-sample --features live --target-dir "${CARGO_TARGET_DIR:-$root/target}/live") ;;
        pictures) "$program" --skins "$root/skins" --look "${2:?the folder for the pictures}" "${@:3}" || old ;;
        window) "$program" --skins "$root/skins" || old ;;
        *) sed -n '2,7p' "$0"; exit 2 ;;
    esac
}

main "$@"
