#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors
#
# Puts the plugin files of the latest release of the named plugin
# repositories (guitarpro, midi, export, nam, ...) in one folder, for the tests
# that need real plugins (#165: the plugins live in repositories of their
# own, mateusrdp/oxiguitar-NAME). Each release's zip for this system is
# checked against the release's SHA256SUMS before it is unpacked. Prints the
# folder and, on stderr, the versions used. The tests download our own
# releases; OxiGuitar itself never downloads anything.
#
# Usage: scripts/released-plugins.sh OUT-DIR NAME...
#   OUT-DIR  where the .oxp files go (replaced)
#   NAME     guitarpro, midi, export, nam, alsa, pipewire, ...
# Environment:
#   GH_TOKEN or GITHUB_TOKEN   used for the GitHub API when set (the rate
#                              limit without one is 60 requests an hour)
#   OXIGUITAR_RELEASES_ARCH    x86_64 or aarch64: the architecture of the
#                              plugins to take (default: this machine's)
#   OXIGUITAR_RELEASES_FRESH   seconds an earlier download of the same names
#                              counts as current (default 600; 0 always asks)
# Needs curl and python.
set -euo pipefail
trap 'echo "released-plugins.sh line $LINENO: $BASH_COMMAND" >&2' ERR

out="${1:?usage: released-plugins.sh OUT-DIR NAME...}"
shift
[[ $# -gt 0 ]] || { echo "released-plugins.sh: no plugin named" >&2; exit 2; }
fresh="${OXIGUITAR_RELEASES_FRESH:-600}"
token="${GH_TOKEN:-${GITHUB_TOKEN:-}}"

# Python is python3 on Linux and macOS, and often only python on Windows.
if command -v python3 >/dev/null 2>&1; then py=python3; else py=python; fi

mkdir -p "$out"
stamp="$out/.stamp"
want="$*"
if [[ "$fresh" -gt 0 && -f "$stamp" && "$(head -n 1 "$stamp")" == "$want" ]]; then
    age=$(($(date +%s) - $("$py" -c 'import os,sys; print(int(os.path.getmtime(sys.argv[1])))' "$stamp")))
    if [[ $age -lt $fresh ]]; then
        tail -n +2 "$stamp" >&2
        echo "$out/files"
        exit 0
    fi
fi

case "$(uname -s)" in
    Linux) system=linux ;;
    Darwin) system=macos ;;
    *) system=windows ;;
esac
# OXIGUITAR_RELEASES_ARCH (x86_64 or aarch64) is set by the tests: Git for
# Windows' bash runs emulated on ARM64 and reports x86_64 there, while the
# tests, and so the plugins they load, are native.
case "${OXIGUITAR_RELEASES_ARCH:-$(uname -m)}" in
    x86_64 | AMD64) arch=x86_64 ;;
    aarch64 | arm64) arch=aarch64 ;;
    *) arch="$(uname -m)" ;;
esac
case "$system" in
    macos) target=macos-universal ;;
    windows) target="windows-$([[ "$arch" == aarch64 ]] && echo arm64 || echo x86_64)" ;;
    *) target="linux-$arch" ;;
esac

api() {
    local headers=(-H "Accept: application/vnd.github+json")
    [[ -n "$token" ]] && headers+=(-H "Authorization: Bearer $token")
    curl -fsSL --retry 5 "${headers[@]}" "$1"
}
sha256() {
    "$py" -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$1"
}

# The interface major version this core loads, from the interface crate.
here="$(cd "$(dirname "$0")" && pwd)"
major="$(sed -n 's/^pub const INTERFACE: (u32, u32) = (\([0-9]*\), [0-9]*);$/\1/p' \
    "$here/../crates/oxiguitar-plugin-api/src/lib.rs")"
[[ -n "$major" ]] || { echo "released-plugins.sh: the interface version wasn't found" >&2; exit 1; }
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
rm -rf "$out/files"
mkdir -p "$out/files"
versions=()
for name in "$@"; do
    repo="mateusrdp/oxiguitar-$name"
    # The latest release that is not a draft (a pre-release counts while the
    # plugins are 0.x) whose plugin files are built for this core's
    # interface major version: after a new major version (interface 2.0,
    # OxiGuitar 0.24) the releases before it can't be loaded, and a
    # pre-release built for the new one serves until the plugin's release.
    found=""
    # One line, newest first: Python on Windows ends each line it prints
    # with a carriage return, which would stay in all but the last tag.
    tags="$(api "https://api.github.com/repos/$repo/releases?per_page=10" \
        | "$py" -c 'import json,sys
print(" ".join(r["tag_name"] for r in json.load(sys.stdin) if not r["draft"]))' | tr -d '\r')"
    for tag in $tags; do
        version="${tag#v}"
        zip="oxiguitar-$name-$version-$target.zip"
        base="https://github.com/$repo/releases/download/$tag"
        curl -fsSL --retry 5 -o "$work/$zip" "$base/$zip" || continue
        curl -fsSL --retry 5 -o "$work/SHA256SUMS" "$base/SHA256SUMS"
        wanted="$(awk -v n="$zip" '$2 == n || $2 == "*" n { print $1 }' "$work/SHA256SUMS")"
        [[ -n "$wanted" && "$wanted" == "$(sha256 "$work/$zip")" ]] \
            || { echo "released-plugins.sh: $zip does not match SHA256SUMS" >&2; exit 1; }
        if "$py" - "$work/$zip" "$out/files" "$major" <<'PY'
import io, json, sys, tarfile, zipfile
zip_path, out, major = sys.argv[1], sys.argv[2], sys.argv[3]
files = {}
with zipfile.ZipFile(zip_path) as z:
    for n in z.namelist():
        if n.endswith(".oxp") and "/" not in n:
            files[n] = z.read(n)
def interface_major(data):
    # A plugin file is a tar archive whose first member is manifest.json.
    try:
        with tarfile.open(fileobj=io.BytesIO(data)) as t:
            m = t.extractfile(t.getmember("manifest.json")).read()
        return json.loads(m)["interface"].split(".")[0]
    except Exception:
        return None
if not files or any(interface_major(d) != major for d in files.values()):
    sys.exit(1)
for n, d in files.items():
    open(f"{out}/{n}", "wb").write(d)
PY
        then
            found="$version"
            break
        fi
    done
    [[ -n "$found" ]] || {
        echo "released-plugins.sh: no release of $repo among its last ten is built for plugin interface $major" >&2
        exit 1
    }
    version="$found"
    versions+=("oxiguitar-$name $version")
done

{
    echo "$want"
    printf 'plugins from releases: %s\n' "${versions[*]}"
} > "$stamp"
tail -n +2 "$stamp" >&2
echo "$out/files"
