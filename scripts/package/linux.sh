#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors
#
# Builds OxiGuitar's Linux packages from release binaries already built for
# this machine's architecture: a .deb and an .rpm of each build of the core,
# and one AppImage that holds both builds. None carries a plugin: the plugins
# live in repositories of their own (#165) with packages of their own. The
# .deb and the .rpm recommend the Guitar Pro and MIDI plugins and suggest the
# NAM and equalizer ones, so that apt and dnf install them with the core; the AppImage is
# the core alone (plugins from their zips, by hand). Used by
# .github/workflows/release.yml; runs on Ubuntu 24.04 (dpkg-deb and
# dpkg-shlibdeps are there; rpmbuild comes from the "rpm" package, the
# AppImage needs squashfs-tools, zsync and the AppImage runtime, see below).
#
# Usage: scripts/package/linux.sh deb|rpm|all|appimage VERSION [wayland|x11]
#   all      the .deb and the .rpm of one build
#   VERSION  the package version, from scripts/package/version.sh
#   wayland  the Wayland build (the default): packages `oxiguitar`
#   x11      the X11 build, deprecated: packages `oxiguitar-x11`, which
#            Provide, Conflict with and Replace `oxiguitar`
#            (docs/design/plugins.md, the two Linux builds)
#   appimage takes no build: it holds both (see build_appimage), from
#            programs built on Ubuntu 22.04
#            (scripts/package/build-linux.sh)
# Reads:  target/release/oxiguitar (the Wayland build) and
#         target/x11/release/oxiguitar (the X11 build, built with
#         `--no-default-features --features x11 --target-dir target/x11`),
#         target/release/oxiguitar-cli,
#         dist/THIRD-PARTY-LICENSES.html (scripts/package/licenses.sh)
#         and, for the AppImage, $APPIMAGE_RUNTIME (the type 2 runtime for
#         this architecture, from github.com/AppImage/type2-runtime).
# Writes: dist/oxiguitar_VERSION_ARCH.deb, dist/oxiguitar-VERSION-1.ARCH.rpm;
#         for the X11 build dist/oxiguitar-x11_…deb and
#         dist/oxiguitar-x11-…rpm; for `appimage`
#         dist/OxiGuitar-VERSION-ARCH.AppImage and its .zsync file
#
# Only the .deb and the .rpm register the Guitar Pro file types (UI-4); the
# AppImage registers nothing (the manual shows how to do it by hand).

set -euo pipefail

what="${1:?usage: linux.sh deb|rpm|appimage|all VERSION [wayland|x11]}"
version="${2:?usage: linux.sh deb|rpm|appimage|all VERSION [wayland|x11]}"
build="${3:-wayland}"
root="$(cd "$(dirname "$0")/../.." && pwd)"
id="io.github.mateusrdp.OxiGuitar"
bin="$root/target/release"
case "$build" in
    wayland) app="$root/target/release/oxiguitar"; package=oxiguitar ;;
    x11) app="$root/target/x11/release/oxiguitar"; package=oxiguitar-x11 ;;
    *) echo "unknown build $build: wayland or x11" >&2; exit 1 ;;
esac
dist="$root/dist"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
mkdir -p "$dist"

arch="$(uname -m)" # x86_64 or aarch64
case "$arch" in
    x86_64) deb_arch=amd64 ;;
    aarch64) deb_arch=arm64 ;;
    *) echo "unsupported architecture $arch" >&2; exit 1 ;;
esac

summary="Guitar tablature and score viewer"
description="OxiGuitar opens Guitar Pro files (.gp, .gpx, .gp5, .gp4, .gp3) and
shows them as standard notation and tablature in four layouts, with any
set of tracks together. It edits and saves them, exports them to PDF, and
plays them with the system's sound set or better ones the user adds
(SoundFont and SFZ). It opens and plays files through plugins, which are
packages of their own: oxiguitar-guitarpro, oxiguitar-midi, oxiguitar-alsa
and oxiguitar-pipewire (installed with it by default), oxiguitar-picking
for how strings are picked, oxiguitar-vibrato for vibrato,
oxiguitar-volume for fades and swells, oxiguitar-nam for amplifier models,
oxiguitar-eq for an equalizer and oxiguitar-wah for a wah-wah pedal. No
telemetry: it never uploads anything."
if [[ "$build" == x11 ]]; then
    summary="$summary (X11 build, deprecated)"
    description="$description

This is the X11 build, for desktops that still run an X server. It is
deprecated and will be dropped; desktops with Wayland should install the
package oxiguitar instead."
fi

# Libraries the program loads at run time rather than links, so the
# packaging tools cannot find them (checked with grep -ao 'lib.*\.so' on
# each binary; the optimiser can split a name, as with libEGL.so.1). The
# Wayland build needs Wayland, keyboard maps and EGL, and no X11 library
# (the clipboard's XWayland fallback is pure Rust); the X11 build needs
# Xlib and its extensions, keyboard maps and EGL, and GLX where EGL falls
# short. D-Bus serves some desktop services; the file dialogs go through
# the XDG desktop portal.
if [[ "$build" == wayland ]]; then
    deb_runtime="libwayland-client0, libwayland-egl1, libxkbcommon0, libegl1"
    deb_recommends="libdbus-1-3, xdg-desktop-portal"
    rpm_runtime=(
        "libwayland-client.so.0()(64bit)" "libwayland-egl.so.1()(64bit)"
        "libxkbcommon.so.0()(64bit)" "libEGL.so.1()(64bit)"
    )
    rpm_recommends=("libdbus-1.so.3()(64bit)" "xdg-desktop-portal")
else
    deb_runtime="libxkbcommon0, libxkbcommon-x11-0, libx11-6, libx11-xcb1, libxcursor1, libxi6, libxrender1, libegl1"
    deb_recommends="libgl1, libdbus-1-3, xdg-desktop-portal"
    rpm_runtime=(
        "libxkbcommon.so.0()(64bit)" "libxkbcommon-x11.so.0()(64bit)"
        "libX11.so.6()(64bit)" "libX11-xcb.so.1()(64bit)" "libXcursor.so.1()(64bit)"
        "libXi.so.6()(64bit)" "libXrender.so.1()(64bit)" "libEGL.so.1()(64bit)"
    )
    rpm_recommends=("libGL.so.1()(64bit)" "libdbus-1.so.3()(64bit)" "xdg-desktop-portal")
fi

x11_app="$root/target/x11/release/oxiguitar"
need=()
case "$what" in
    appimage) need=("$root/target/release/oxiguitar" "$x11_app" "$bin/oxiguitar-cli") ;;
    *) need=("$app" "$bin/oxiguitar-cli") ;;
esac
for f in "${need[@]}"; do
    [[ -x "$f" ]] || { echo "missing $f: build it first" >&2; exit 1; }
done
[[ -f "$dist/THIRD-PARTY-LICENSES.html" ]] || {
    echo "missing dist/THIRD-PARTY-LICENSES.html: run scripts/package/licenses.sh" >&2
    exit 1
}

# The files every package installs, under a /usr prefix.
stage() {
    local to="$1"
    install -Dm755 "$app" "$to/usr/bin/oxiguitar"
    install -Dm755 "$bin/oxiguitar-cli" "$to/usr/bin/oxiguitar-cli"
    install -Dm644 "$root/assets/linux/$id.desktop" "$to/usr/share/applications/$id.desktop"
    install -Dm644 "$root/assets/linux/$id.xml" "$to/usr/share/mime/packages/$id.xml"
    install -Dm644 "$root/assets/linux/$id.metainfo.xml" "$to/usr/share/metainfo/$id.metainfo.xml"
    for s in 16 24 32 48 64 128 256 512; do
        install -Dm644 "$root/assets/icon/png/oxiguitar-$s.png" \
            "$to/usr/share/icons/hicolor/${s}x${s}/apps/$id.png"
    done
    install -Dm644 "$root/assets/icon/oxiguitar-placeholder.svg" \
        "$to/usr/share/icons/hicolor/scalable/apps/$id.svg"
    install -d "$to/usr/share/man/man1"
    for page in oxiguitar oxiguitar-cli; do
        gzip -9n -c "$root/assets/linux/man/$page.1" > "$to/usr/share/man/man1/$page.1.gz"
    done
    local doc="$to/usr/share/doc/$package"
    install -Dm644 "$root/README.md" "$doc/README.md"
    install -Dm644 "$root/CHANGELOG.md" "$doc/CHANGELOG.md"
    install -Dm644 "$root/CREDITS.md" "$doc/CREDITS.md"
    install -Dm644 "$dist/THIRD-PARTY-LICENSES.html" "$doc/THIRD-PARTY-LICENSES.html"
    install -Dm644 "$root/assets/fonts/bravura/OFL.txt" "$doc/fonts/Bravura-OFL.txt"
    install -Dm644 "$root/assets/fonts/noto-sans/OFL.txt" "$doc/fonts/NotoSans-OFL.txt"
}

# The contact in the packages' Maintainer field and changelog: always the
# GitHub issue tracker, never a personal email (Mateus, 18 Oct 2026).
# Debian Policy 5.6.2 asks for an email address, so lintian reports
# malformed-contact and bogus-mail-host-in-debian-changelog (release.yml
# suppresses those two tags, and only those); dpkg and apt
# accept it. A package in Debian's own archive carries its Debian
# maintainer's address instead (debian/).
maintainer="Mateus Rocha de Paula <https://github.com/mateusrdp/oxiguitar/issues>"

# What every .deb needs beside its files: doc/PACKAGE/changelog.gz in
# Debian's format (one entry for this version, pointing to the full
# changelog), dated by the last commit so a rebuild gives the same bytes,
# and DEBIAN/md5sums.
deb_extras() {
    local tree="$1" name="$2" full="$3"
    local when
    when="$(date -u -R -d "@${SOURCE_DATE_EPOCH:-$(git -C "$root" log -1 --format=%ct)}")"
    {
        echo "$name ($version) unstable; urgency=medium"
        echo
        echo "  * OxiGuitar $version. Every change is listed in"
        echo "    $full."
        echo
        echo " -- $maintainer  $when"
    } | gzip -9n > "$tree/usr/share/doc/$name/changelog.gz"
    mkdir -p "$tree/DEBIAN"
    (cd "$tree" && find . -path ./DEBIAN -prune -o -type f -printf '%P\0' \
        | LC_ALL=C sort -z | xargs -0 md5sum) > "$tree/DEBIAN/md5sums"
}

build_deb() {
    local tree="$work/deb"
    stage "$tree"
    # Debian keeps the licence as doc/<package>/copyright.
    {
        echo "Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/"
        echo "Upstream-Name: OxiGuitar"
        echo "Source: https://github.com/mateusrdp/oxiguitar"
        echo
        echo "Files: *"
        echo "Copyright: 2026 Mateus Rocha de Paula and the OxiGuitar contributors"
        echo "License: GPL-3.0-or-later"
        echo " The distributed program is under GPL-3.0 (Slint is GPL-3.0-only)."
        echo " On Debian systems the full licence is in /usr/share/common-licenses/GPL-3."
        echo " Third-party licences: /usr/share/doc/$package/THIRD-PARTY-LICENSES.html"
    } > "$tree/usr/share/doc/$package/copyright"
    deb_extras "$tree" "$package" "CHANGELOG.md, beside this file"

    # Linked libraries, as dpkg-shlibdeps finds them (it wants a debian/
    # folder to stand in).
    mkdir -p "$work/shlibs/debian"
    touch "$work/shlibs/debian/control"
    local linked
    linked="$(cd "$work/shlibs" && dpkg-shlibdeps -O -e"$tree/usr/bin/oxiguitar" -e"$tree/usr/bin/oxiguitar-cli" 2> /dev/null \
        | sed -n 's/^shlibs:Depends=//p')"
    local size
    size="$(du -sk --exclude=DEBIAN "$tree" | cut -f1)"
    mkdir -p "$tree/DEBIAN"
    {
        echo "Package: $package"
        echo "Version: $version"
        echo "Architecture: $deb_arch"
        echo "Maintainer: $maintainer"
        echo "Installed-Size: $size"
        echo "Depends: ${linked:+$linked, }$deb_runtime"
        # The core opens and plays nothing without plugins: the essential
        # ones are recommended (apt installs them, and keeps them updated
        # from the same repository); picking (#364), vibrato (#379) and
        # volume (#388), whose tools left the core's palette, the NAM
        # (#165), equalizer (#152), wah, MusicXML, MIDI file, TuxGuitar
        # (#223), Power Tab (#384), TabIt, alphaTex and ABC ones suggested.
        echo "Recommends: oxiguitar-guitarpro, oxiguitar-midi, oxiguitar-alsa, oxiguitar-pipewire, $deb_recommends"
        echo "Suggests: oxiguitar-picking, oxiguitar-vibrato, oxiguitar-volume, oxiguitar-nam, oxiguitar-eq, oxiguitar-wah, oxiguitar-musicxml, oxiguitar-midi-file, oxiguitar-tuxguitar, oxiguitar-powertab, oxiguitar-tabit, oxiguitar-alphatex, oxiguitar-abc"
        if [[ "$build" == x11 ]]; then
            # The same program for another display system: one or the other.
            echo "Provides: oxiguitar"
            echo "Conflicts: oxiguitar"
            echo "Replaces: oxiguitar"
        fi
        echo "Section: sound"
        echo "Priority: optional"
        echo "Homepage: https://github.com/mateusrdp/oxiguitar"
        echo "Description: $summary"
        # Continuation lines start with a space; empty lines are " .".
        sed 's/^/ /; s/^ $/ ./' <<< "$description"
    } > "$tree/DEBIAN/control"
    # The mime, desktop and icon databases are rebuilt by the triggers of
    # shared-mime-info, desktop-file-utils and the icon themes: no scripts.
    local out="$dist/${package}_${version}_${deb_arch}.deb"
    dpkg-deb --root-owner-group -Zxz --build "$tree" "$out"
    dpkg-deb --info "$out"
    echo "Built $out"
}

build_rpm() {
    local tree="$work/rpm-root"
    stage "$tree"
    install -Dm644 "$root/LICENSE" "$tree/usr/share/licenses/$package/LICENSE"
    local spec="$work/$package.spec"
    {
        echo "Name: $package"
        # rpm versions may not contain '-'; '~' sorts before the release.
        echo "Version: ${version//-/.}"
        echo "Release: 1"
        echo "Summary: $summary"
        echo "License: GPL-3.0-or-later AND GPL-3.0-only"
        echo "URL: https://github.com/mateusrdp/oxiguitar"
        for r in "${rpm_runtime[@]}"; do echo "Requires: $r"; done
        echo "Recommends: oxiguitar-guitarpro"
        echo "Recommends: oxiguitar-midi"
        echo "Recommends: oxiguitar-alsa"
        echo "Recommends: oxiguitar-pipewire"
        echo "Suggests: oxiguitar-picking"
        echo "Suggests: oxiguitar-vibrato"
        echo "Suggests: oxiguitar-volume"
        echo "Suggests: oxiguitar-nam"
        echo "Suggests: oxiguitar-eq"
        echo "Suggests: oxiguitar-wah"
        echo "Suggests: oxiguitar-musicxml"
        echo "Suggests: oxiguitar-midi-file"
        echo "Suggests: oxiguitar-tuxguitar"
        echo "Suggests: oxiguitar-powertab"
        echo "Suggests: oxiguitar-tabit"
        echo "Suggests: oxiguitar-alphatex"
        echo "Suggests: oxiguitar-abc"
        for r in "${rpm_recommends[@]}"; do echo "Recommends: $r"; done
        if [[ "$build" == x11 ]]; then
            echo "Provides: oxiguitar = ${version//-/.}"
            echo "Conflicts: oxiguitar"
        fi
        # The binaries are built and stripped by Cargo.
        echo "%global debug_package %{nil}"
        echo "%global __os_install_post %{nil}"
        echo "%global _build_id_links none"
        echo
        echo "%description"
        echo "$description"
        echo
        echo "%install"
        echo "cp -a '$tree/.' %{buildroot}/"
        echo
        echo "%files"
        echo "%license /usr/share/licenses/$package/LICENSE"
        echo "/usr/bin/oxiguitar"
        echo "/usr/bin/oxiguitar-cli"
        echo "/usr/share/applications/$id.desktop"
        echo "/usr/share/mime/packages/$id.xml"
        echo "/usr/share/metainfo/$id.metainfo.xml"
        echo "/usr/share/icons/hicolor/*/apps/$id.*"
        echo "/usr/share/man/man1/oxiguitar.1.gz"
        echo "/usr/share/man/man1/oxiguitar-cli.1.gz"
        echo "%doc /usr/share/doc/$package"
    } > "$spec"
    # Fedora's shared-mime-info and desktop-file-utils rebuild their
    # databases with file triggers, so the package needs no scriptlets.
    rpmbuild -bb --target "$arch" \
        --define "_topdir $work/rpmbuild" \
        --define "_rpmdir $work/rpms" \
        "$spec"
    local built
    built="$(find "$work/rpms" -name '*.rpm' | head -n1)"
    local out
    out="$dist/$(basename "$built")"
    mv "$built" "$out"
    rpm -qip "$out"
    echo "Requires:"
    rpm -qp --requires "$out"
    echo "Built $out"
}

# One AppImage for every Linux desktop (Mateus, 27 Oct 2026): both builds,
# each as pure as in its own package (ADR 0009), and scripts/package/AppRun
# starting the Wayland one in a Wayland session and the X11 one otherwise.
# It holds no plugin: they come from their own releases (zips with the
# plugin file alone) into the user's plugin folder (#165).
build_appimage() {
    local runtime="${APPIMAGE_RUNTIME:?set APPIMAGE_RUNTIME to the type 2 runtime for $arch}"
    local dir="$work/OxiGuitar.AppDir"
    stage "$dir"
    install -Dm755 "$x11_app" "$dir/usr/bin/oxiguitar-x11"
    # The libraries the programs load that not every system has
    # (scripts/package/build-linux.sh), found through the programs' RPATH,
    # and their copyright files.
    local libs="$root/target/appimage-libs"
    compgen -G "$libs/*.so*" > /dev/null || {
        echo "missing $libs: build with scripts/package/build-linux.sh" >&2
        exit 1
    }
    install -d "$dir/usr/lib/oxiguitar/libs" "$dir/usr/share/doc/$package/bundled"
    install -m644 "$libs"/*.so* "$dir/usr/lib/oxiguitar/libs/"
    install -m644 "$libs"/licenses/* "$dir/usr/share/doc/$package/bundled/"
    # The desktop entry and icon at the top, as the AppImage format wants,
    # and AppRun choosing the program. The mime file stays inside, unused.
    cp "$dir/usr/share/applications/$id.desktop" "$dir/$id.desktop"
    cp "$root/assets/icon/png/oxiguitar-256.png" "$dir/$id.png"
    cp "$root/assets/icon/png/oxiguitar-256.png" "$dir/.DirIcon"
    install -m755 "$root/scripts/package/AppRun" "$dir/AppRun"
    mksquashfs "$dir" "$work/image.squashfs" -root-owned -noappend -comp zstd -quiet
    local out="$dist/OxiGuitar-$version-$arch.AppImage"
    cat "$runtime" "$work/image.squashfs" > "$out"
    chmod 755 "$out"
    write_update_information "$out"
    zsyncmake -u "$(basename "$out")" -o "$out.zsync" "$out"
    echo "Built $out and $out.zsync"
}

# Update information, so AppImageUpdate and similar tools can update the
# AppImage by downloading only what changed (the AppImage catalog asks for
# it): written into the runtime's .upd_info section, as appimagetool -u
# does, and read back through the runtime. The .zsync file beside the
# AppImage is what those tools fetch. `latest` is the newest stable release.
# OxiGuitar itself never looks for updates.
write_update_information() {
    local out="$1"
    local info="gh-releases-zsync|mateusrdp|oxiguitar|latest|OxiGuitar-*-$arch.AppImage.zsync"
    local offset size
    read -r offset size < <(readelf -SW "$out" | sed -n \
        's/^ *\[ *[0-9]*\] *\.upd_info  *[A-Z]*  *[0-9a-f]*  *\([0-9a-f]*\)  *\([0-9a-f]*\) .*/\1 \2/p') || true
    if [ -z "$offset" ] || [ "${#info}" -ge "$((16#$size))" ]; then
        echo "the runtime has no .upd_info section that holds \"$info\"" >&2
        exit 1
    fi
    printf '%s' "$info" | dd of="$out" bs=1 seek="$((16#$offset))" conv=notrunc status=none
    local written
    written="$("$out" --appimage-updateinformation)"
    if [ "$written" != "$info" ]; then
        echo "the AppImage's update information reads \"$written\", not \"$info\"" >&2
        exit 1
    fi
}

case "$what" in
    deb) build_deb ;;
    rpm) build_rpm ;;
    appimage) build_appimage ;;
    all) build_deb; build_rpm ;;
    *) echo "unknown package type $what" >&2; exit 1 ;;
esac
