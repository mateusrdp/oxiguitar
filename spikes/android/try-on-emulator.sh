#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Drives the spike on a running emulator and prints what it measures: cold
# starts, scrolling, playing with and without NAM, the document picker, a
# pinch, rotation, going to the background, and closing and starting again.
# Screenshots and the log go in OUT-DIR.
#
# Usage: try-on-emulator.sh APK skia|femtovg SOUNDFONT OUT-DIR
# No `-e`: a step that fails says so, and the rest is still worth measuring.
set -uo pipefail
apk="$1" sounds="$3" out="$4"
class=io.github.mateusrdp.oxiguitar.spike.MainActivity
app="io.github.mateusrdp.oxiguitar.spike.$2"
mkdir -p "$out"

# Old systems' tools sometimes never answer.
adb() { timeout 60 adb "$@"; }

shot() { adb exec-out screencap -p > "$out/$1.png"; }
logged() { adb logcat -d -s RustStdoutStderr:V | sed -n "s/.*SPIKE $1=//p" | tail -n 1; }
tap() { adb shell input tap $(logged "button.$1"); }
section() { echo; echo "== $1"; }
start() { adb shell am start -W -n "$app/$class" | tr -d '\r' | sed -n 's/^TotalTime: //p'; }
alive() { adb shell pidof "$app" > /dev/null && echo "still running" || echo "NOT RUNNING"; }

section "Device"
adb shell getprop ro.build.version.sdk
echo "page size $(adb shell getconf PAGE_SIZE 2> /dev/null || echo unknown), $(adb shell wm size), $(adb shell wm density)"

section "Install"
adb install -r "$apk" || exit 1
adb shell dumpsys package "$app" | grep -A3 -i 'requested permissions' || echo "asks for no permission"
adb logcat -G 16M

section "Cold starts (Android's own time to the first frame, then ours to the first whole page)"
for i in 1 2 3 4 5; do
    adb shell am force-stop "$app"
    adb logcat -c
    total="$(start)"
    sleep 4
    echo "start $i: $total ms, our code from $(logged entered_ms) ms, page $(logged first_page_ms) ms"
done
shot 1-first
adb logcat -d -s RustStdoutStderr:V | sed -n 's/.*SPIKE \(found\|output_plugin\)=/\1: /p'
adb logcat -d | grep -i -m5 'panicked\|FATAL\|not initialized' || true

section "A sound set put there by hand"
adb push "$sounds" /data/local/tmp/s.sf2 > /dev/null 2>&1
adb shell "run-as $app sh -c 'mkdir -p files/soundfonts && cp /data/local/tmp/s.sf2 files/soundfonts/ && ls -l files/soundfonts'"

section "Scrolling the song 50 times over"
tap longer
sleep 3
read -r w h < <(adb shell wm size | tail -n 1 | sed 's/.*: //; s/x/ /')
for _ in 1 2 3 4 5 6; do adb shell input swipe $((w / 2)) $((h * 6 / 10)) $((w / 2)) $((h / 10)) 250; sleep 0.6; done
for _ in 1 2 3; do adb shell input swipe $((w / 2)) $((h / 10)) $((w / 2)) $((h * 6 / 10)) 1000; done
sleep 1
shot 3-scrolled
tap report
sleep 1
logged report.1
echo "tiles: $(logged report.2)"
tap report

section "A pinch"
# The emulator has a touch screen for each display it could have: the first's.
device="$(adb shell getevent -pl 2> /dev/null | tr -d '\r' | awk '/add device/ { d = $4 } /name:.*multi_touch_1"/ { print d; exit }')"
if adb root > /dev/null 2>&1 && sleep 3 && adb wait-for-device && [[ -n "$device" ]]; then
    python3 "$(dirname "$0")/pinch.py" "$device" "$out"
    sleep 2
    echo "zoom after the pinch: $(logged zoom)"
    shot 4-pinched
else
    echo "no root or touch screen on this image: not tried"
fi

section "Playing for 20 s"
tap play
sleep 20
shot 5-playing
tap play
sleep 2
logged audio
section "Playing for 20 s with NAM on the guitars"
tap nam
tap play
sleep 20
tap play
sleep 2
logged audio
tap nam

section "Rotation while playing"
tap play
sleep 2
adb shell settings put system accelerometer_rotation 0
adb shell settings put system user_rotation 1
sleep 4
shot 6-rotated
alive
adb shell settings put system user_rotation 0
sleep 3

section "To the background for 5 s while playing, and back"
adb shell input keyevent HOME
sleep 5
start > /dev/null
sleep 3
shot 7-back
alive

section "A sound set through the document picker"
adb push "$sounds" /sdcard/Download/spike-sounds.sf2 > /dev/null 2>&1
tap open
sleep 6
shot 8-picker
# What the screen shows, as text; then where the first thing matching $1 is.
look() { adb shell uiautomator dump /sdcard/ui.xml > /dev/null 2>&1; adb shell cat /sdcard/ui.xml > "$out/ui.xml"; }
find_text() {
    python3 - "$1" "$out/ui.xml" << 'PY'
import re, sys
for node in re.findall(r"<node [^>]*>", open(sys.argv[2], encoding="utf-8").read()):
    if re.search(sys.argv[1], node):
        a, b, c, d = map(int, re.search(r'bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', node).groups())
        print((a + c) // 2, (b + d) // 2)
        break
PY
}
press() {
    local at
    look
    at="$(find_text "$1")"
    echo "  $1 at ${at:-(not there)}"
    # shellcheck disable=SC2086 # two numbers
    [[ -n "$at" ]] && adb shell input tap $at && sleep 4
}
if ! press 'text="spike-sounds'; then
    # Not among the recent files: through the picker's menu to Downloads.
    press 'content-desc="Show roots"'
    press 'text="Downloads"'
    press 'text="spike-sounds'
fi
sleep 3
echo "picked: $(logged picked)"
shot 9-picked

section "Closed with Back, then started again"
adb shell input keyevent BACK
sleep 2
echo "after Back: $(alive); $(logged ended)"
start
sleep 4
shot 10-again
echo "started again: $(alive); $(logged ended)"

adb logcat -d > "$out/logcat.txt"
section "Errors in the log"
grep -E 'panicked|FATAL EXCEPTION|Fatal signal|SPIKE (plugin|sound_failed|silent)' "$out/logcat.txt" | cut -c1-300 | sort | uniq -c | head -n 20 || echo none
