#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Drives the spike on a running emulator and prints what it measures: cold
# starts, scrolling, playing with and without NAM, the document picker, a
# pinch, rotation, going to the background, and closing and starting again.
# Screenshots and the log go in OUT-DIR.
#
# Usage: try-on-emulator.sh APK SOUNDFONT OUT-DIR
set -euo pipefail
apk="$1" sounds="$2" out="$3"
app=io.github.mateusrdp.oxiguitar.spike
mkdir -p "$out"

shot() { adb exec-out screencap -p > "$out/$1.png"; }
logged() { adb logcat -d -s RustStdoutStderr:V | sed -n "s/.*SPIKE $1=//p" | tail -n 1; }
# Waits for a new line of the log to name $1 (the log itself wakes it).
await() { timeout "$2" adb logcat -s RustStdoutStderr:V -T 1 | grep -m1 "SPIKE $1=" > /dev/null || echo "  (no $1 in $2 s)"; }
tap() { adb shell input tap $(logged "button.$1"); }
section() { echo; echo "== $1"; }
start() { adb shell am start -W -n "$app/.MainActivity" | tr -d '\r' | sed -n 's/^TotalTime: //p'; }
alive() { adb shell pidof "$app" > /dev/null && echo "still running" || echo "NOT RUNNING"; }

section "Device"
adb shell getprop ro.build.version.sdk
echo "page size $(adb shell getconf PAGE_SIZE), $(adb shell nproc) cores, $(adb shell wm size), $(adb shell wm density)"

section "Install"
adb install -r "$apk"
adb shell dumpsys package "$app" | grep -A3 -i 'requested permissions' || echo "asks for no permission"
adb logcat -G 16M

section "Cold starts (Android's own time to the first frame, then ours to the first whole page)"
for i in 1 2 3 4 5; do
    adb shell am force-stop "$app"
    adb logcat -c
    total="$(start)"
    sleep 4
    echo "start $i: $total ms, page $(logged first_page_ms) ms"
done
shot 1-first
adb logcat -d -s RustStdoutStderr:V | sed -n 's/.*SPIKE \(found\|output_plugin\)=/\1: /p'
adb logcat -d | grep -i -m5 'panicked\|FATAL\|not initialized' || true

section "A sound set through the document picker"
adb push "$sounds" /sdcard/Download/spike-sounds.sf2 > /dev/null
adb shell am broadcast -a android.intent.action.MEDIA_SCANNER_SCAN_FILE -d file:///sdcard/Download/spike-sounds.sf2 > /dev/null || true
tap open
sleep 5
shot 2-picker
find_text() {
    adb shell uiautomator dump /sdcard/ui.xml > /dev/null 2>&1 || true
    adb shell cat /sdcard/ui.xml | tr '>' '\n' | grep -m1 "$1" |
        sed -E 's/.*bounds="\[([0-9]+),([0-9]+)\]\[([0-9]+),([0-9]+)\]".*/\1 \2 \3 \4/' |
        awk '{ print int(($1 + $3) / 2), int(($2 + $4) / 2) }'
}
at="$(find_text 'spike-sounds')"
if [[ -z "$at" ]]; then
    # Not among the recent files: through the picker's menu to Downloads.
    adb shell input tap $(find_text 'Show roots')
    sleep 2
    adb shell input tap $(find_text 'text="Downloads"')
    sleep 3
    at="$(find_text 'spike-sounds')"
fi
[[ -z "$at" ]] || adb shell input tap $at
sleep 4
echo "picked: $(logged picked)"
if [[ "$(logged picked)" != "Plays with"* ]]; then
    echo "  (the picker didn't give it: putting it there by hand)"
    adb shell input keyevent BACK
    adb push "$sounds" /data/local/tmp/s.sf2 > /dev/null
    adb shell "run-as $app sh -c 'mkdir -p files/soundfonts && cp /data/local/tmp/s.sf2 files/soundfonts/'"
fi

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
device="$(adb shell getevent -pl 2> /dev/null | tr -d '\r' | awk '/add device/ { d = $4 } /ABS_MT_POSITION_X/ { print d; exit }')"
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

section "Closed with Back, then started again"
adb shell input keyevent BACK
sleep 2
echo "after Back: $(alive); $(logged ended)"
start
sleep 4
shot 8-again
echo "started again: $(alive); $(logged ended)"

adb logcat -d > "$out/logcat.txt"
section "Errors in the log"
grep -E 'panicked|FATAL EXCEPTION|Fatal signal|SPIKE (plugin|sound_failed|silent)' "$out/logcat.txt" | cut -c1-300 | sort | uniq -c | head -n 20 || echo none
