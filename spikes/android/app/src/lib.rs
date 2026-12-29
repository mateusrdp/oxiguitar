// SPDX-License-Identifier: GPL-3.0-or-later

//! The Android spike (M10, docs/design/android.md): the smallest program that
//! opens a Guitar Pro file through its plugin, draws it with OxiGuitar's own
//! renderer, scrolls and zooms by touch, and plays it.
//!
//! Everything but `android` and `backend` also builds for a Linux desktop.

#[cfg(target_os = "android")]
mod android;
pub mod app;
#[cfg(all(target_os = "android", feature = "femtovg"))]
mod backend;
// The desktop app's own window-free modules, as they are.
#[path = "../../../../crates/oxiguitar-app/src/canvas.rs"]
mod canvas;
#[path = "../../../../crates/oxiguitar-app/src/cursor.rs"]
#[allow(dead_code)]
mod cursor;
mod measure;
mod sound;
mod worker;
