#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Builds the spike's plugins for one target and packs each as OxiGuitar's
# plugin files are (ADR 0014): a tar with the manifest first, the library
# second, then the plugin's ui folder. The manifests and ui folders come from
# the released sources cargo fetched.
#
# On ARM phones the NAM plugin plays through its fast engine, as on every other
# ARM system: the engine builds for Android as released, and only the plugin's
# own conditions leave Android out (nam-android.patch adds it).
#
# Usage: pack-plugins.sh TARGET OUT-DIR NAME...   (gp midi nam aaudio)
set -euo pipefail
cd "$(dirname "$0")"
target="$1" out="$2"
shift 2
mkdir -p "$out"

# pack NAME SOURCE LIBRARY: the plugin file, from its source folder and library.
pack() {
    local stage files=(manifest.json plugin.so)
    stage="$(mktemp -d)"
    cp "$2/manifest.json" "$stage/"
    cp "$3" "$stage/plugin.so"
    if [[ -d "$2/ui" ]]; then
        cp -R "$2/ui" "$stage/"
        files+=(ui)
    fi
    tar --format=ustar -C "$stage" -cf "$out/$1.oxp" "${files[@]}"
    rm -rf "$stage"
}

for name in "$@"; do
    if [[ "$name-$target" == nam-aarch64-linux-android ]]; then
        # Outside this folder: it is no member of this workspace.
        source="$(mktemp -d)/oxiguitar-nam"
        git clone -q --depth 1 --branch v1.0.0 https://github.com/mateusrdp/oxiguitar-nam "$source" 2> /dev/null
        git -C "$source" apply "$PWD/nam-android.patch"
        cargo rustc --release --locked --target "$target" --manifest-path "$source/Cargo.toml" \
            --target-dir target --features oxp --crate-type cdylib
        library="target/$target/release/liboxiguitar_nam_plugin.so"
        pack "$name" "$source" "$library"
        continue
    fi
    cargo build --release --locked --target "$target" -p "spike-plugin-$name"
    case "$name" in
        aaudio) package=spike-plugin-aaudio ;;
        *) package="oxiguitar-$name-plugin" ;;
    esac
    source="$(dirname "$(cargo metadata --format-version 1 --locked |
        python3 -c 'import json,sys; print(next(p["manifest_path"] for p in json.load(sys.stdin)["packages"] if p["name"] == sys.argv[1]))' "$package")")"
    pack "$name" "$source" "target/$target/release/libspike_plugin_$name.so"
done
