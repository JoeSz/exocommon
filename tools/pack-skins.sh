#!/usr/bin/env bash
# Puts the skins of all Exo programs into the folder of a finished one: ../exocommon/tools/pack-skins.sh FOLDER
# The first four are folders, as examples for those who want to make one; the others are one zip file each.
set -euo pipefail

readonly FOLDERS=" high-contrast line-icons midnight paper "

main() {
    local target source name part
    target="$(cd "$1" && pwd)/skins"
    cd "$(dirname "$0")/../skins"
    mkdir -p "$target"
    # (The measures of the look; those of the user stand in his own folder.)
    cp look.toml "$target/.look.toml.new"
    mv -f "$target/.look.toml.new" "$target/look.toml"
    for source in */; do
        name="${source%/}"
        if [[ "$FOLDERS" == *" $name "* ]]; then
            cp -r "$name" "$target/"
            continue
        fi
        local files=(skin.toml LICENSE.txt icons)
        [[ -f "$name/look.toml" ]] && files+=(look.toml)
        # (Under another name first: the program may be running.)
        part="$target/.$name.new"
        rm -f "$part"
        if command -v zip > /dev/null; then
            (cd "$name" && zip -q -9 -X -r - "${files[@]}") > "$part"
        else
            # (Not through a pipe: it would fill the last block with zeros.)
            (cd "$name" && bsdtar -c -f "$part" --format zip --options zip:compression-level=9 "${files[@]}")
        fi
        mv -f "$part" "$target/$name.zip"
    done
}

main "$@"
