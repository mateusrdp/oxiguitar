// SPDX-License-Identifier: GPL-3.0-or-later

//! The same plugins in one library, to weigh linking them into the app
//! against shipping a library for each. Only its size is of interest: the
//! SDK keeps one started plugin per copy of itself, so a program that links
//! several needs a change there first (docs/design/android.md).

use oxiguitar_plugin::api::abi::PluginTable;
use oxiguitar_plugin::glue::{Table, table};

static GP: Table = table::<oxiguitar_gp_plugin::Gp>(oxiguitar_gp_plugin::MANIFEST_JSON.as_bytes());
static MIDI: Table =
    table::<oxiguitar_midi_plugin::MidiPlugin>(oxiguitar_midi_plugin::MANIFEST_JSON.as_bytes());
#[cfg(feature = "nam")]
static NAM: Table =
    table::<oxiguitar_nam_plugin::NamPlugin>(oxiguitar_nam_plugin::MANIFEST_JSON.as_bytes());
#[cfg(target_os = "android")]
static AAUDIO: Table = table::<spike_plugin_aaudio::Audio>(b"{}");

/// The plugins' tables, by number; null past the last.
#[unsafe(no_mangle)]
pub extern "C" fn spike_plugin(n: u32) -> *const PluginTable {
    match n {
        0 => GP.get(),
        1 => MIDI.get(),
        #[cfg(target_os = "android")]
        2 => AAUDIO.get(),
        #[cfg(feature = "nam")]
        3 => NAM.get(),
        _ => std::ptr::null(),
    }
}
