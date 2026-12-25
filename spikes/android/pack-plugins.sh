#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Builds the spike's plugins for one target and packs each as OxiGuitar's
# plugin files are (ADR 0014): a tar with the manifest first, the library
# second, then the plugin's ui folder. The manifests and ui folders come from
# the released sources cargo fetched.
#
# Usage: pack-plugins.sh TARGET OUT-DIR NAME...   (gp midi nam aaudio)
set -euo pipefail
cd "$(dirname "$0")"
target="$1" out="$2"
shift 2
mkdir -p "$out"
for name in "$@"; do
    cargo build --release --locked --target "$target" -p "spike-plugin-$name"
    case "$name" in
        aaudio) package=spike-plugin-aaudio ;;
        *) package="oxiguitar-$name-plugin" ;;
    esac
    source="$(dirname "$(cargo metadata --format-version 1 --locked |
        python3 -c 'import json,sys; print(next(p["manifest_path"] for p in json.load(sys.stdin)["packages"] if p["name"] == sys.argv[1]))' "$package")")"
    stage="$(mktemp -d)"
    cp "$source/manifest.json" "$stage/"
    cp "target/$target/release/libspike_plugin_$name.so" "$stage/plugin.so"
    files=(manifest.json plugin.so)
    if [[ -d "$source/ui" ]]; then
        cp -R "$source/ui" "$stage/"
        files+=(ui)
    fi
    tar --format=ustar -C "$stage" -cf "$out/$name.oxp" "${files[@]}"
    rm -rf "$stage"
done
