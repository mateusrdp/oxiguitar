#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""A two-finger pinch out, written to an emulator's touch screen as root:
`adb shell input` has one finger only.

Usage: pinch.py /dev/input/eventN OUT-DIR
"""

import struct
import subprocess
import sys
import time

SYN, ABS, KEY = 0, 3, 1
SLOT, TRACKING, X, Y, PRESSURE = 0x2F, 0x39, 0x35, 0x36, 0x3A
TOUCH = 0x14A
FULL = 32767  # The emulator's touch screens go from 0 to this both ways.


def events(*items):
    return b"".join(struct.pack("<qqHHi", 0, 0, *i) for i in [*items, (SYN, 0, 0)])


def frame(apart, first=False):
    out = []
    for slot, y in enumerate((0.35 - apart, 0.35 + apart)):
        out.append((ABS, SLOT, slot))
        if first:
            out.append((ABS, TRACKING, slot + 1))
        out += [(ABS, X, FULL // 2), (ABS, Y, int(FULL * y)), (ABS, PRESSURE, 0x400)]
    if first:
        out.append((KEY, TOUCH, 1))
    return events(*out)


device, folder = sys.argv[1], sys.argv[2]
steps = [frame(0.05, True)] + [frame(0.05 + 0.005 * i) for i in range(1, 16)]
steps.append(events((ABS, SLOT, 0), (ABS, TRACKING, -1), (ABS, SLOT, 1), (ABS, TRACKING, -1), (KEY, TOUCH, 0)))
for i, step in enumerate(steps):
    with open(f"{folder}/pinch-{i:02}.bin", "wb") as f:
        f.write(step)
subprocess.run(["adb", "shell", "mkdir -p /data/local/tmp/pinch"], check=True)
for i in range(len(steps)):
    subprocess.run(["adb", "push", f"{folder}/pinch-{i:02}.bin", "/data/local/tmp/pinch/"], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
time.sleep(1)
subprocess.run(["adb", "shell", f"for f in /data/local/tmp/pinch/*.bin; do cat $f > {device}; sleep 0.03; done"], check=True)
