// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The OxiGuitar plugin interface (docs/design/plugins.md, ADR 0008).
//!
//! A plugin is one native library file, `NAME.oxp`. This crate defines
//! everything that crosses between it and the OxiGuitar core:
//!
//! - [`abi`]: the two C tables, one the plugin exports through the symbol
//!   [`ENTRY_SYMBOL`] and one the host hands it at start. Every call passes
//!   a message as bytes and gets an answer as bytes.
//! - [`message`]: the messages, encoded with postcard ([`encode`],
//!   [`decode`]).
//! - [`manifest`]: what a plugin declares, as JSON in its
//!   [`MANIFEST_SECTION`], so the host learns it without loading any code.
//! - [`score`]: the score as plugins see it. It mirrors the core's model
//!   but belongs to the interface, so the model can keep changing without
//!   breaking plugins.
//! - [`signature`] and [`class`]: how the host picks a format plugin for a
//!   file and an instrument plugin for a track, from the manifest alone.
//! - [`view`]: the plugin's own UI, components of its `.slint` file that
//!   the core runs (#346), and [`display`]: what a plugin draws on the
//!   page.
//! - [`event`]: what the core pushes to plugins as it happens: the score
//!   opened or changed, the selection, the playback position.
//! - [`realtime`]: the audio thread's plain C calls to instruments and
//!   effects, with the notes as they cross.
//!
//! Plugin authors don't use this crate directly: the SDK, `oxiguitar-plugin`,
//! wraps it in safe Rust. This crate holds no `unsafe` code; the tables'
//! raw pointers are used only by the SDK's export glue and the host's
//! loader.
//!
//! # Versions
//!
//! The interface has a major and a minor version ([`INTERFACE`]). There is
//! one interface: no layer keeps an older one working.
//!
//! - The major version is in the entry symbol's name
//!   (`oxiguitar_plugin_v3`) and in the manifest. A host loads only plugins
//!   built for its own major version; anything that changes what exists (a
//!   message's fields, the score's, a table's layout, a manifest key's
//!   meaning) is a new major version, and every plugin is built again.
//! - A minor version adds messages at the end of their enums and manifest
//!   keys. A message keeps its number ([`message`]); a side that gets one
//!   it doesn't know refuses it, saying so. A host loads a plugin built for
//!   its minor version or an earlier one, and refuses one built for a
//!   later one ("update OxiGuitar").
//! - Interface 3.0 (OxiGuitar 0.25) made everything one version: one score
//!   with every notation in its fields, one message for each thing (a tool
//!   run from its menu or by another plugin, a footer message with or
//!   without a link, an effect with or without the score's marks), track
//!   sections declared as views, and none of what interfaces 1 and 2 kept
//!   for plugins built for older versions. Interface 2.0 (OxiGuitar 0.24)
//!   took the plugin UI the core drew; interface 1 grew from 1.0 to 1.16
//!   (OxiGuitar 0.6 to 0.23).
//!
//! # Licence
//!
//! MIT OR Apache-2.0, unlike the GPL-3.0 core, so plugins may use any
//! GPL-compatible licence (Mateus, 18 Oct 2026).

pub mod abi;
pub mod audio_device;
pub mod class;
pub mod display;
pub mod event;
pub mod manifest;
pub mod message;
pub mod realtime;
pub mod score;
pub mod signature;
pub mod view;

mod blob;

pub use blob::Blob;
pub use message::{DecodeError, decode, encode};

/// The interface version this crate describes: (major, minor).
pub const INTERFACE: (u32, u32) = (3, 3);

/// The symbol a plugin exports. It returns a pointer to the plugin's
/// [`abi::PluginTable`].
pub const ENTRY_SYMBOL: &str = "oxiguitar_plugin_v3";

/// The name of the section holding the manifest, on ELF (Linux, Android)
/// and Mach-O (macOS; in the `__DATA` segment).
pub const MANIFEST_SECTION: &str = "oxg_manifest";

/// The segment holding [`MANIFEST_SECTION`] in a Mach-O file.
pub const MACHO_MANIFEST_SEGMENT: &str = "__DATA";

/// The name of the section holding the manifest in a PE file (Windows).
/// Section names in Windows executables and libraries hold at most eight
/// characters (the PE format has no string table for longer ones), so the
/// name is shortened there.
pub const PE_MANIFEST_SECTION: &str = "oxgmanif";

/// A plugin file's extension, without the dot.
pub const PLUGIN_EXTENSION: &str = "oxp";

/// What a plugin file holds (since OxiGuitar 0.23; #347). An `.oxp` file
/// is an uncompressed tar archive (ustar or GNU format):
///
/// 1. [`oxp::MANIFEST`], always the first member, so a host reads a
///    plugin's id and version from the first few kilobytes of the file;
/// 2. [`oxp::library`], the plugin's code for the system the file is
///    built for;
/// 3. anything else the plugin ships (its `.slint` files, pictures, data),
///    under any path, as plain files and folders.
///
/// The host unpacks the copy it uses into the user's OxiGuitar folder once
/// and keeps it there, loading the library from there and giving the
/// plugin that folder ([`message::HostRequest::OwnFiles`]); it unpacks
/// again only when the file it uses changes. Links, absolute paths and
/// paths with `..` are refused.
pub mod oxp {
    /// The manifest's name in a plugin file: the archive's first member.
    pub const MANIFEST: &str = "manifest.json";

    /// The library's name in a plugin file for each system: Linux, Windows,
    /// macOS (one universal file for both processors).
    pub const LIBRARIES: [&str; 3] = ["plugin.so", "plugin.dll", "plugin.dylib"];

    /// The folders beside a plugin crate's `Cargo.toml` that go into its
    /// plugin file under their own names, when they exist: its `.slint`
    /// files and what else it ships.
    pub const FOLDERS: [&str; 2] = ["ui", "assets"];

    /// The library's name in a plugin file for the system this is built
    /// for.
    pub const fn library() -> &'static str {
        if cfg!(target_os = "windows") {
            LIBRARIES[1]
        } else if cfg!(target_vendor = "apple") {
            LIBRARIES[2]
        } else {
            LIBRARIES[0]
        }
    }
}

/// The largest manifest a host reads, in bytes. Real manifests are a few
/// kilobytes; the limit stops a damaged file from costing time at start.
pub const MAX_MANIFEST_LEN: usize = 1 << 20;
