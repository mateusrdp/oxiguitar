#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Builds the spike's APK for one processor, without Gradle: cargo for the
# library and the plugins, javac and d8 for the one Java class, aapt2 for the
# manifest, zipalign for 16 KB pages and apksigner with a debug key made here.
#
# Usage: build-apk.sh arm64-v8a|x86_64 skia|femtovg OUT.apk PLUGIN...
#   PLUGIN  gp gp5 midi nam aaudio, packed as they are for the desktop
# Environment:
#   ANDROID_HOME      the SDK, with a platform and build tools 35 or later
#   ANDROID_NDK_HOME  the NDK, r27 or later
#   SPIKE_ASSETS      a folder whose files go in the APK's assets as they are
set -euo pipefail
cd "$(dirname "$0")"
abi="$1" renderer="$2" out="$(realpath -m "$3")"
shift 3
case "$abi" in
    arm64-v8a) target=aarch64-linux-android ;;
    x86_64) target=x86_64-linux-android ;;
    *) echo "build-apk.sh: no such processor: $abi" >&2; exit 2 ;;
esac
newest() { find "$1" -mindepth 1 -maxdepth 1 -name "$2" | sort -V | tail -n 1; }
tools="$(newest "$ANDROID_HOME/build-tools" '*')"
# The newest released one: runners also have betas and extension levels.
platform="$(find "$ANDROID_HOME/platforms" -mindepth 1 -maxdepth 1 -name 'android-*' | grep -v -e beta -e ext | sort -V | tail -n 1)"
clang="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin"
var="${target//-/_}"
export "CARGO_TARGET_${var^^}_LINKER=$clang/${target}26-clang"
export "CC_$var=$clang/${target}26-clang" "CXX_$var=$clang/${target}26-clang++" "AR_$var=$clang/llvm-ar"
export ANDROID_NDK="$ANDROID_NDK_HOME" ANDROID_PLATFORM="${platform##*/}"

stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
mkdir -p "$stage/assets/nam" "$stage/lib/$abi" "$stage/classes" "$(dirname "$out")"
./pack-plugins.sh "$target" "$stage/assets/plugins" "$@"
cp ../../fixtures/gp/oxiguitar-test-song.gp "$stage/assets/song.gp"
[[ -z "${SPIKE_ASSETS:-}" ]] || cp -R "$SPIKE_ASSETS/." "$stage/assets/"

cargo build --release --locked --lib --target "$target" -p spike-android --features "$renderer"
cp "target/$target/release/liboxiguitar_spike.so" "$stage/lib/$abi/"

javac --release 11 -encoding UTF-8 -cp "$platform/android.jar" -d "$stage/classes" \
    java/io/github/mateusrdp/oxiguitar/spike/MainActivity.java
"$tools/d8" --release --min-api 26 --lib "$platform/android.jar" --output "$stage" \
    $(find "$stage/classes" -name '*.class')

# Each renderer's app has a name of its own, so both can be on one phone.
sed "s/OxiGuitar spike/OxiGuitar $renderer/" AndroidManifest.xml > "$stage/AndroidManifest.xml"
"$tools/aapt2" link -o "$stage/app.apk" -I "$platform/android.jar" --manifest "$stage/AndroidManifest.xml" \
    --rename-manifest-package "io.github.mateusrdp.oxiguitar.spike.$renderer" -A "$stage/assets"
(cd "$stage" && zip -q app.apk classes.dex && zip -q -0 -r app.apk lib)
"$tools/zipalign" -f -P 16 4 "$stage/app.apk" "$out"
key="$PWD/target/debug.keystore"
[[ -f "$key" ]] || keytool -genkeypair -keystore "$key" -storepass android -alias debug -keyalg RSA \
    -keysize 2048 -validity 365 -dname "CN=OxiGuitar spike debug" 2>/dev/null
"$tools/apksigner" sign --ks "$key" --ks-pass pass:android "$out"

"$tools/zipalign" -c -P 16 4 "$out"
"$tools/aapt2" dump permissions "$out"
echo "$out: $(stat -c %s "$out") bytes"
unzip -v "$out" | awk '$1 ~ /^[0-9]+$/ && NF == 8 { printf "  %9d %9d %s\n", $1, $3, $8 }'
