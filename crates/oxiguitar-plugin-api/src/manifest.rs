// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The manifest: what a plugin is and adds, read without loading its code.
//!
//! A manifest is a JSON object, written by the plugin's author as
//! `manifest.json` beside its `Cargo.toml`. The SDK's `export_plugin!`
//! puts the file's bytes in the plugin's manifest section
//! ([`crate::MANIFEST_SECTION`]), where the host reads them with the
//! `object` crate. The SDK's checks reject keys they don't know at build
//! time, so typing mistakes don't go unnoticed.
//!
//! ```json
//! {
//!   "interface": "3.0",
//!   "id": "oxiguitar.gp5",
//!   "name": "Guitar Pro 5",
//!   "version": "0.2.0",
//!   "description": "Reads Guitar Pro 5 files (.gp5).",
//!   "authors": ["The OxiGuitar contributors"],
//!   "license": "GPL-3.0-or-later",
//!   "formats": [{
//!     "id": "gp5", "name": "Guitar Pro 5", "extensions": ["gp5"],
//!     "read": true,
//!     "signatures": [{ "at": 1, "text": "FICHIER GUITAR PRO v5" }]
//!   }]
//! }
//! ```
//!
//! A minor version of the interface may add keys; a key's meaning changes
//! only with a major version (docs/design/plugins.md, "What plugins
//! contribute").

use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::class::InstrumentClass;
use crate::event::EventKind;
use crate::message::is_https;
use crate::signature::{Signature, Sniff};

/// A plugin's manifest.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    /// The interface version the plugin was built for.
    pub interface: InterfaceVersion,
    /// A unique id: lowercase letters and digits in parts joined by `.`
    /// or `-`, such as `oxiguitar.gp5`. Our plugins start with
    /// `oxiguitar.`; others should start with their author's own name.
    pub id: String,
    /// The name shown to the user.
    pub name: String,
    /// The plugin's version, `MAJOR.MINOR.PATCH` with an optional
    /// `-PRERELEASE`.
    pub version: Version,
    /// One or two sentences for the plugin manager.
    #[serde(default)]
    pub description: String,
    /// Who wrote it.
    #[serde(default)]
    pub authors: Vec<String>,
    /// Its licence, as an SPDX expression.
    #[serde(default)]
    pub license: String,
    /// Where it comes from.
    #[serde(default)]
    pub homepage: String,
    /// Where its manual is read on the web, an `https:` address (3.3):
    /// its home page, where an assistant such as the AI plugin reads how
    /// to use it. Empty when it has none.
    #[serde(default)]
    pub manual: String,
    /// Where the plugin can run; it is never loaded elsewhere.
    #[serde(default)]
    pub conditions: Conditions,
    /// The service interfaces it calls through the host.
    #[serde(default)]
    pub requires: Vec<String>,
    /// The file formats it reads or writes.
    #[serde(default)]
    pub formats: Vec<FormatSpec>,
    /// The instruments it offers the player.
    #[serde(default)]
    pub instruments: Vec<InstrumentSpec>,
    /// The services it implements.
    #[serde(default)]
    pub services: Vec<ServiceSpec>,
    /// The kinds of event it wants pushed to it.
    #[serde(default)]
    pub events: Vec<EventKind>,
    /// The tools it adds to the Tools menu.
    #[serde(default)]
    pub tools: Vec<ToolSpec>,
    /// Whether it draws on the page at the bars and beats that carry its
    /// data or marks (`Request::Draw`), each time the score is engraved.
    ///
    #[serde(default)]
    pub draws: bool,
    /// Whether it plays the notes its own way (`Request::Perform`): it is
    /// given each track's notes as played and gives them back as they
    /// should sound. Performing plugins take turns in plugin order.
    #[serde(default)]
    pub performs: bool,
    /// For a plugin that performs and reads the rhythm (3.1, #364):
    /// `Request::Perform`'s `beats` are every beat of the track, marked or
    /// not, so it knows where each note falls in its bar.
    #[serde(default)]
    pub performs_every_beat: bool,
    /// The folders it shares with the user and other plugins, by name
    /// ([`is_folder_name`]): each sits beside `plugins` in the user's
    /// OxiGuitar folder, where the host creates it at start, and may also
    /// sit beside a system plugin folder or the program. The plugin asks
    /// where one is by its name (`HostRequest::Folder`): the core knows no
    /// folder's name (ADR 0012).
    #[serde(default)]
    pub folders: Vec<String>,
    /// The effects it offers a track's sound, after its instrument.
    #[serde(default)]
    pub effects: Vec<InstrumentSpec>,
    /// The exports it adds to File → Export.
    #[serde(default)]
    pub exporters: Vec<ExporterSpec>,
    /// The plugins it can't work without, each at a lowest version. When
    /// one is missing, the host doesn't use this plugin and the footer says
    /// why.
    #[serde(default)]
    pub needs: Vec<Need>,
    /// Its own UI: components of its `.slint` file and where the core
    /// shows them (#346). A section of the Track tab is a view whose place
    /// is `track`.
    #[serde(default)]
    pub views: Vec<crate::view::ViewSpec>,
    /// The `.slint` file its views' components are in, a path inside its
    /// `.oxp` file (`ui/main.slint`): compiled from where the file is
    /// unpacked, so it can import the plugin's other `.slint` files and use
    /// its pictures (#347). Needed when the plugin has views.
    #[serde(default)]
    pub ui: Option<String>,
}

/// A plugin another plugin can't work without (`needs`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Need {
    /// The plugin's id.
    pub id: String,
    /// The lowest version that will do.
    pub version: Version,
}

/// An export, as the manifest declares it: an entry of File → Export that
/// writes the open score to a file of another kind.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExporterSpec {
    /// The id requests name it by, unique in the plugin.
    pub id: String,
    /// What it makes, for the menu ("WAV Audio") and the file dialog.
    pub name: String,
    /// The file's extension, lowercase and without the dot: `wav`.
    pub extension: String,
    /// What it is handed to write.
    pub kind: ExportKind,
    /// The id of one of the plugin's views whose place is `export`,
    /// holding this export's own choices: the export dialog shows it under
    /// the list of formats while this export is picked. OK on the export
    /// dialog tells the plugin before the export starts
    /// (`Request::ViewClosed` with `accepted`), so the plugin has saved the
    /// choices when it is asked to start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<String>,
}

/// What an exporter is handed to write.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ExportKind {
    /// The score as the player plays it: the core renders it through the
    /// instruments, effects and mixer, faster than real time, at the rate
    /// the exporter asks for, and hands it over as stereo samples in
    /// pieces (`Request::ExportStart`, `ExportSamples`, `ExportFinish`).
    Audio,
}

/// The most characters a shared folder's name may have.
pub const FOLDER_NAME_MAX: usize = 24;

/// The names OxiGuitar's own folders have beside `plugins`, which no
/// plugin's folder may take.
pub const FOLDER_NAMES_TAKEN: [&str; 3] = ["plugins", "data", "cache"];

/// Whether `s` can name a plugin's shared folder: 1 to 24 characters,
/// lowercase ASCII letters and digits in parts joined by single `-`, and
/// none of OxiGuitar's own folders' names.
pub fn is_folder_name(s: &str) -> bool {
    s.len() <= FOLDER_NAME_MAX && !s.contains('.') && is_id(s) && !FOLDER_NAMES_TAKEN.contains(&s)
}

/// A tool, as the manifest declares it: an entry of the Tools menu that
/// the core runs by asking the plugin (`Request::Tool`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolSpec {
    /// The id requests name it by, unique in the plugin.
    pub id: String,
    /// The menu entry, in title case: "Transpose by Octave".
    pub name: String,
    /// What it does, in a sentence: shown with the tool where there is
    /// room (`oxiguitar-cli tools`).
    #[serde(default)]
    pub description: String,
    /// Where the tool is in the editing palette, when it is a palette
    /// button.
    #[serde(default)]
    pub palette: Option<PaletteSpec>,
    /// The menu the tool is an entry of (letter case aside): one of the
    /// menu bar's own (`File`, `Edit`, `View`, `Tools`, `Help`), where it
    /// comes after the core's entries; `Page` or `Track`, the right-click
    /// menus of the page and of a track's row; or any other name, which
    /// makes a menu of that name in the menu bar, before Help. Absent, a
    /// tool that is no palette or toolbar button is in the Plugins menu,
    /// the menu the plugins share, and a button is in no menu.
    #[serde(default)]
    pub menu: Option<String>,
    /// The tool's button in the toolbar's Plugins section, the one
    /// section every plugin's toolbar buttons share, after the core's.
    ///
    #[serde(default)]
    pub toolbar: Option<ButtonFace>,
    /// The keys that run the tool, as `Ctrl+Shift+W` ([`Shortcut`]): with
    /// Ctrl or Alt, so it never takes a key that enters notes. OxiGuitar's
    /// own keys come first, then the plugins' in plugin order.
    #[serde(default)]
    pub shortcut: Option<String>,
    /// Whether the tool edits the open score (the default). A tool that
    /// doesn't, `"edits": false`, such as one opening the plugin's
    /// settings in its dialog, can be used with no score open and while
    /// the song plays.
    #[serde(default = "yes")]
    pub edits: bool,
    /// The JSON Schema of the tool's options, an object, for a tool that
    /// other plugins can run as told, without asking the user
    /// (`HostRequest::RunTool` with options, answered by
    /// `Request::Tool2`); absent for one that runs only as from its menu.
    ///
    #[serde(default)]
    pub options: Option<serde_json::Value>,
    /// An automation tool (3.2, oxiguitar-ai#26): run only by other plugins
    /// and the command line, with its options, so it is in no menu, palette
    /// or toolbar and has no keys. It needs an options schema. For what a
    /// plugin lets others do without a window of its own, such as setting
    /// a track's amp.
    #[serde(default)]
    pub hidden: bool,
}

/// A tool's keys ([`ToolSpec::shortcut`]): Ctrl, Shift and Alt as held, and
/// one character key, a letter, a digit or a punctuation mark.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Shortcut {
    /// Ctrl (Command on macOS) is held.
    pub ctrl: bool,
    /// Shift is held.
    pub shift: bool,
    /// Alt (Option on macOS) is held.
    pub alt: bool,
    /// The key, lowercase for a letter.
    pub key: char,
}

impl Shortcut {
    /// Reads `Ctrl+Shift+W`: modifiers in any order (`Ctrl`, `Shift`,
    /// `Alt`, case aside), then one key, joined by `+`. `None` for anything
    /// else, or without Ctrl or Alt.
    pub fn parse(text: &str) -> Option<Shortcut> {
        let parts: Vec<&str> = text.split('+').map(str::trim).collect();
        let (key, mods) = parts.split_last()?;
        let mut keys = key.chars();
        let (Some(key), None) = (keys.next(), keys.next()) else {
            return None;
        };
        if !(key.is_ascii_alphanumeric() || key.is_ascii_punctuation()) {
            return None;
        }
        let mut s = Shortcut {
            ctrl: false,
            shift: false,
            alt: false,
            key: key.to_ascii_lowercase(),
        };
        for m in mods {
            let held = match m.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => &mut s.ctrl,
                "shift" => &mut s.shift,
                "alt" => &mut s.alt,
                _ => return None,
            };
            if *held {
                return None;
            }
            *held = true;
        }
        (s.ctrl || s.alt).then_some(s)
    }

    /// Whether the key `text` the window names, with these modifiers held,
    /// is this shortcut.
    pub fn is(&self, text: &str, shift: bool, ctrl: bool, alt: bool) -> bool {
        let mut chars = text.chars();
        matches!((chars.next(), chars.next()), (Some(c), None) if c.to_ascii_lowercase() == self.key)
            && (shift, ctrl, alt) == (self.shift, self.ctrl, self.alt)
    }

    /// As people read it: `Ctrl + Shift + W`.
    pub fn label(&self) -> String {
        let mut parts = Vec::new();
        if self.ctrl {
            parts.push("Ctrl".to_owned());
        }
        if self.alt {
            parts.push("Alt".to_owned());
        }
        if self.shift {
            parts.push("Shift".to_owned());
        }
        parts.push(self.key.to_ascii_uppercase().to_string());
        parts.join(" + ")
    }
}

/// What a plugin's toolbar button shows: a symbol of the
/// music font or a short text, one of the two. Its tooltip is the tool's
/// name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ButtonFace {
    /// A SMuFL code point of the music font, as `U+E5E7`.
    #[serde(default)]
    pub symbol: Option<String>,
    /// At most [`PALETTE_TEXT_MAX`] characters.
    #[serde(default)]
    pub text: Option<String>,
}

impl ButtonFace {
    /// The symbol's character, when the face is a valid one.
    pub fn symbol_char(&self) -> Option<char> {
        symbol_char(self.symbol.as_deref()?)
    }

    /// What is wrong with the face, if anything.
    pub fn problem(&self) -> Option<String> {
        face_problem("toolbar", self.symbol.as_deref(), self.text.as_deref())
    }
}

/// The character of a music-font code point written as `U+E5E7`.
fn symbol_char(symbol: &str) -> Option<char> {
    let hex = symbol.strip_prefix("U+")?;
    let c = char::from_u32(u32::from_str_radix(hex, 16).ok()?)?;
    ('\u{E000}'..='\u{F8FF}').contains(&c).then_some(c)
}

/// What is wrong with a button's symbol or text, `place` being "palette"
/// or "toolbar".
fn face_problem(place: &str, symbol: Option<&str>, text: Option<&str>) -> Option<String> {
    match (symbol, text) {
        (Some(s), None) => symbol_char(s).is_none().then(|| {
            format!("the {place} symbol must be a code point of the music font, as U+E5E7")
        }),
        (None, Some(t)) => {
            let n = t.trim().chars().count();
            (n == 0 || n > PALETTE_TEXT_MAX)
                .then(|| format!("the {place} text must be 1 to {PALETTE_TEXT_MAX} characters"))
        }
        _ => Some(format!("a {place} tool shows either a symbol or a text")),
    }
}

/// Where what a plugin adds goes when its manifest names no place: the
/// Plugins menu and the palette's Plugins section, which all plugins
/// share and the core puts nothing of its own in (Mateus, 16 Nov 2026).
/// A plugin may instead name a place of the core's, or one of its own.
pub const PLUGINS_PLACE: &str = "Plugins";

/// The most characters a menu's name may have.
pub const MENU_NAME_MAX: usize = 24;

impl ToolSpec {
    /// The menu the tool is an entry of, in lower case: [`PLUGINS_PLACE`]'s
    /// when the manifest names none and the tool is no palette or toolbar
    /// button; `None` for such a button without a menu.
    pub fn menu_key(&self) -> Option<String> {
        if self.hidden {
            return None;
        }
        match &self.menu {
            Some(menu) => Some(menu.trim().to_lowercase()),
            None => (self.palette.is_none() && self.toolbar.is_none())
                .then(|| PLUGINS_PLACE.to_lowercase()),
        }
    }
}

/// A tool's place and face in the editing palette. The
/// button's tooltip is the tool's name; clicking it runs the tool, as the
/// Tools menu would.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaletteSpec {
    /// The palette group it joins, by its heading ("Effects", "Notation";
    /// letter case aside). A heading the palette doesn't have makes a
    /// group of that name after the core's. Absent, the Plugins group
    /// ([`PLUGINS_PLACE`]), which all plugins share.
    #[serde(default = "plugins_place")]
    pub section: String,
    /// What the button shows: one symbol of the music font (SMuFL), by
    /// its code point as `U+E5E7`. Exactly one of `symbol` and `text`.
    #[serde(default)]
    pub symbol: Option<String>,
    /// What the button shows: a few letters ("P.M."), at most
    /// [`PALETTE_TEXT_MAX`].
    #[serde(default)]
    pub text: Option<String>,
}

fn yes() -> bool {
    true
}

fn plugins_place() -> String {
    PLUGINS_PLACE.to_owned()
}

/// The most characters a palette button's text may have.
pub const PALETTE_TEXT_MAX: usize = 5;
/// The most characters a palette section's heading may have.
pub const PALETTE_SECTION_MAX: usize = 24;

impl PaletteSpec {
    /// The symbol's character, when `symbol` is a code point of the
    /// music font's own range (SMuFL's, U+E000 to U+F8FF).
    pub fn symbol_char(&self) -> Option<char> {
        symbol_char(self.symbol.as_deref()?)
    }

    /// What is wrong with it, as a sentence for the plugin's author.
    pub fn problem(&self) -> Option<String> {
        let section = self.section.trim();
        if section.is_empty() || section.chars().count() > PALETTE_SECTION_MAX {
            return Some(format!(
                "the palette section must be 1 to {PALETTE_SECTION_MAX} characters"
            ));
        }
        face_problem("palette", self.symbol.as_deref(), self.text.as_deref())
    }
}

impl Manifest {
    /// Reads a manifest from a manifest section's bytes: JSON text,
    /// followed by any number of zero bytes (padding some linkers add).
    /// Checks it too ([`Manifest::problems`]); the first problem is the
    /// error.
    pub fn parse(bytes: &[u8]) -> Result<Manifest, String> {
        if bytes.len() > crate::MAX_MANIFEST_LEN {
            return Err(format!(
                "the manifest is {} bytes, more than the {} a manifest may have",
                bytes.len(),
                crate::MAX_MANIFEST_LEN
            ));
        }
        let end = bytes.iter().rposition(|&b| b != 0).map_or(0, |i| i + 1);
        let text = std::str::from_utf8(&bytes[..end])
            .map_err(|e| format!("the manifest is not UTF-8 text ({e})"))?;
        if text.trim().is_empty() {
            return Err("the manifest is empty".into());
        }
        let manifest: Manifest =
            serde_json::from_str(text).map_err(|e| format!("the manifest is not valid ({e})"))?;
        match manifest.problems().into_iter().next() {
            Some(p) => Err(p),
            None => Ok(manifest),
        }
    }

    /// Everything wrong with the manifest beyond its JSON shape.
    pub fn problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        if !is_id(&self.id) {
            out.push(format!(
                "the id {:?} is not lowercase letters and digits joined by . or -",
                self.id
            ));
        }
        if self.name.trim().is_empty() {
            out.push("the name is empty".into());
        }
        if !self.manual.is_empty() && !is_https(&self.manual) {
            out.push(format!(
                "the manual {:?} is not an https: address",
                self.manual
            ));
        }
        if self.performs_every_beat && !self.performs {
            out.push("performs_every_beat is for a plugin that performs".into());
        }
        let mut formats: Vec<&str> = Vec::new();
        for f in &self.formats {
            let at = format!("format {:?}", f.id);
            if !is_id(&f.id) {
                out.push(format!("{at}: the id is not a valid id"));
            }
            if formats.contains(&f.id.as_str()) {
                out.push(format!("{at}: declared twice"));
            }
            formats.push(&f.id);
            if f.name.trim().is_empty() {
                out.push(format!("{at}: the name is empty"));
            }
            if !f.read && !f.write {
                out.push(format!("{at}: neither reads nor writes"));
            }
            if f.read && f.signatures.is_empty() {
                out.push(format!(
                    "{at}: a format that reads needs a signature to recognise its files"
                ));
            }
            for s in &f.signatures {
                if let Some(p) = s.problem() {
                    out.push(format!("{at}: {p}"));
                }
            }
            for e in &f.extensions {
                if e.is_empty() || e.starts_with('.') || e.to_lowercase() != *e {
                    out.push(format!(
                        "{at}: the extension {e:?} must be lowercase and without a dot"
                    ));
                }
            }
        }
        let mut instruments: Vec<&str> = Vec::new();
        for i in &self.instruments {
            if !is_id(&i.id) || instruments.contains(&i.id.as_str()) {
                out.push(format!("instrument {:?}: not a valid or unique id", i.id));
            }
            instruments.push(&i.id);
            if InstrumentClass::ALL.iter().all(|&c| !i.plays(c)) {
                out.push(format!("instrument {:?}: plays nothing", i.id));
            }
        }
        let mut services: Vec<(&str, &str)> = Vec::new();
        for s in &self.services {
            let key = (s.interface.as_str(), s.id.as_str());
            if !is_id(&s.interface) || !is_id(&s.id) || services.contains(&key) {
                out.push(format!(
                    "service {:?} of {:?}: not a valid or unique interface and id",
                    s.id, s.interface
                ));
            }
            services.push(key);
        }
        for r in &self.requires {
            if !is_id(r) {
                out.push(format!("requires {r:?}: not a valid interface name"));
            }
        }
        let mut tools: Vec<&str> = Vec::new();
        for t in &self.tools {
            if !is_id(&t.id) || tools.contains(&t.id.as_str()) {
                out.push(format!("tool {:?}: not a valid or unique id", t.id));
            }
            tools.push(&t.id);
            if t.name.trim().is_empty() {
                out.push(format!("tool {:?}: the name is empty", t.id));
            }
            if let Some(problem) = t.palette.as_ref().and_then(PaletteSpec::problem) {
                out.push(format!("tool {:?}: {problem}", t.id));
            }
            if let Some(problem) = t.toolbar.as_ref().and_then(ButtonFace::problem) {
                out.push(format!("tool {:?}: {problem}", t.id));
            }
            if t.options.as_ref().is_some_and(|o| !o.is_object()) {
                out.push(format!(
                    "tool {:?}: its options must be a JSON Schema, an object",
                    t.id
                ));
            }
            if t.hidden && t.options.is_none() {
                out.push(format!(
                    "tool {:?}: a hidden tool runs only with options: it needs their schema",
                    t.id
                ));
            }
            if t.hidden
                && (t.palette.is_some()
                    || t.toolbar.is_some()
                    || t.menu.is_some()
                    || t.shortcut.is_some())
            {
                out.push(format!(
                    "tool {:?}: a hidden tool has no menu, palette, toolbar or keys",
                    t.id
                ));
            }
            if let Some(keys) = &t.shortcut
                && Shortcut::parse(keys).is_none()
            {
                out.push(format!(
                    "tool {:?}: the shortcut {keys:?} isn't one: Ctrl, Alt or both (and Shift if wanted), then a letter, a digit or a punctuation mark, joined by +",
                    t.id
                ));
            }
            if let Some(menu) = &t.menu {
                let n = menu.trim().chars().count();
                if n == 0 || n > MENU_NAME_MAX {
                    out.push(format!(
                        "tool {:?}: the menu's name must be 1 to {MENU_NAME_MAX} characters",
                        t.id
                    ));
                }
            }
        }
        let mut effects: Vec<&str> = Vec::new();
        for e in &self.effects {
            if !is_id(&e.id) || effects.contains(&e.id.as_str()) {
                out.push(format!("effect {:?}: not a valid or unique id", e.id));
            }
            effects.push(&e.id);
            if InstrumentClass::ALL.iter().all(|&c| !e.plays(c)) {
                out.push(format!("effect {:?}: plays nothing", e.id));
            }
        }
        for (i, f) in self.folders.iter().enumerate() {
            if self.folders[..i].contains(f) {
                out.push(format!("folder {f:?}: listed twice"));
            }
            if !is_folder_name(f) {
                out.push(format!(
                    "folder {f:?}: a folder's name is 1 to {FOLDER_NAME_MAX} lowercase letters, digits and single hyphens, and not one of OxiGuitar's own"
                ));
            }
        }
        let mut exporters: Vec<&str> = Vec::new();
        for e in &self.exporters {
            let at = format!("exporter {:?}", e.id);
            if !is_id(&e.id) || exporters.contains(&e.id.as_str()) {
                out.push(format!("{at}: not a valid or unique id"));
            }
            exporters.push(&e.id);
            if e.name.trim().is_empty() {
                out.push(format!("{at}: the name is empty"));
            }
            let x = &e.extension;
            if x.is_empty()
                || !x
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
            {
                out.push(format!(
                    "{at}: the extension {x:?} must be lowercase letters and digits, without a dot"
                ));
            }
            if let Some(options) = &e.options {
                let view = self
                    .views
                    .iter()
                    .any(|v| v.id == *options && v.place == crate::view::Place::Export);
                if !view {
                    out.push(format!(
                        "{at}: its options {options:?} must be one of the plugin's views whose place is \"export\""
                    ));
                }
            }
        }
        let mut views: Vec<&str> = Vec::new();
        for v in &self.views {
            let at = format!("view {:?}", v.id);
            if !is_id(&v.id) || views.contains(&v.id.as_str()) {
                out.push(format!("{at}: not a valid or unique id"));
            }
            views.push(&v.id);
            if !crate::view::is_component_name(&v.component) {
                out.push(format!(
                    "{at}: the component {:?} is not a Slint component's name",
                    v.component
                ));
            }
            let named = v.place.is_area() || v.place == crate::view::Place::Track;
            if named && v.title.trim().is_empty() {
                out.push(format!("{at}: a panel or a track section needs a title"));
            }
            if v.place == crate::view::Place::Track {
                if InstrumentClass::ALL.iter().all(|&c| !v.shows_for(c)) {
                    out.push(format!("{at}: a track section that shows for no track"));
                }
            } else if v.plays.is_some() || !v.does_not_play.is_empty() {
                out.push(format!(
                    "{at}: only a track section (place \"track\") names the tracks it shows for"
                ));
            }
        }
        if !self.views.is_empty() && self.ui.is_none() {
            out.push("views need the .slint file they are in: the manifest's ui".into());
        }
        if let Some(ui) = &self.ui
            && (!is_packed_path(ui) || !ui.ends_with(".slint"))
        {
            out.push(format!(
                "ui {ui:?}: a .slint file's path inside the plugin file, such as \"ui/main.slint\""
            ));
        }
        let mut needs: Vec<&str> = Vec::new();
        for n in &self.needs {
            if !is_id(&n.id) || needs.contains(&n.id.as_str()) {
                out.push(format!("needs {:?}: not a valid or unique plugin id", n.id));
            } else if n.id == self.id {
                out.push(format!("needs {:?}: a plugin can't need itself", n.id));
            }
            needs.push(&n.id);
        }
        if self.instruments.iter().any(|i| i.follows_score) {
            out.push("only an effect can follow the score (follows_score)".into());
        }
        out
    }

    /// Whether the plugin wants events of `kind`.
    pub fn wants(&self, kind: EventKind) -> bool {
        self.events.contains(&kind)
    }

    /// The first format this plugin reads whose signatures match `file`.
    pub fn format_for(&self, file: &Sniff<'_>) -> Option<&FormatSpec> {
        self.formats
            .iter()
            .filter(|f| f.read)
            .find(|f| f.signatures.iter().any(|s| s.matches(file)))
    }
}

/// Whether `path` can name a file inside a plugin file: relative, with `/`
/// between its parts, none of them empty, `.` or `..`.
pub fn is_packed_path(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.contains('\\')
        && !path.contains(':')
        && path
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

/// Whether `s` is a valid id: 1–64 characters, lowercase ASCII letters and
/// digits in parts joined by single `.` or `-`.
pub fn is_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.split(['.', '-']).all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

/// A file format a plugin reads or writes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormatSpec {
    /// The id requests name it by, unique in the plugin, such as `gp5`.
    pub id: String,
    /// The name shown in dialogs and messages, such as "Guitar Pro 5".
    pub name: String,
    /// File extensions for open and save dialogs, lowercase, without the
    /// dot, the usual one first.
    #[serde(default)]
    pub extensions: Vec<String>,
    /// Media types, such as `application/x-gtp`.
    #[serde(default)]
    pub media_types: Vec<String>,
    /// Whether the plugin reads this format.
    #[serde(default)]
    pub read: bool,
    /// Whether the plugin writes this format.
    #[serde(default)]
    pub write: bool,
    /// How to recognise a file of this format; a file is of this format
    /// when any signature matches.
    #[serde(default)]
    pub signatures: Vec<Signature>,
}

/// An instrument a plugin offers the player.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstrumentSpec {
    /// The id, unique in the plugin.
    pub id: String,
    /// The name shown in the Output menu and the track's instrument choice.
    pub name: String,
    /// The classes it plays; absent means every class.
    #[serde(default)]
    pub plays: Option<Vec<InstrumentClass>>,
    /// Classes taken out of `plays`.
    #[serde(default)]
    pub does_not_play: Vec<InstrumentClass>,
    /// For an effect: it follows the score, so it is prepared with its
    /// track's marked beats as they will be played
    /// ([`crate::message::PrepareEffect::beats`]) and prepared again when they
    /// change.
    #[serde(default)]
    pub follows_score: bool,
    /// For an effect: where it runs on a track whose effects the user
    /// hasn't ordered, lower first (a pedal before the amp: 100; an amp:
    /// 200; what shapes the amp's sound, such as an equalizer: 300).
    /// Effects without one run after those with one, as found.
    #[serde(default)]
    pub order: Option<i32>,
    /// For an effect: whether it also runs on its track's chord voice (the
    /// track's chord diagrams played, a copy of the track's effects). An
    /// effect that adds sound of its own says `false`, or the sound would
    /// be heard twice.
    #[serde(default = "yes", skip_serializing_if = "is_yes")]
    pub chord_voice: bool,
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_yes(v: &bool) -> bool {
    *v
}

impl InstrumentSpec {
    /// Whether this instrument plays tracks of class `class`.
    pub fn plays(&self, class: InstrumentClass) -> bool {
        self.plays.as_ref().is_none_or(|p| p.contains(&class))
            && !self.does_not_play.contains(&class)
    }
}

/// A service: one implementation of an interface, chosen per platform and
/// environment.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceSpec {
    /// The interface it implements, such as `audio-device`.
    pub interface: String,
    /// The id, unique for the interface in the plugin, such as `pipewire`.
    pub id: String,
    /// The name shown to the user.
    #[serde(default)]
    pub name: String,
    /// Higher wins when several services of one interface are available
    /// and settings.json pins none.
    #[serde(default)]
    pub priority: i32,
    /// Where this service can run, beyond the plugin's own conditions.
    #[serde(default)]
    pub conditions: Conditions,
}

/// Where something can run. Every list given must contain the running
/// system's value; an empty list allows any.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conditions {
    /// Operating systems: `linux`, `macos`, `windows`, `android`, `ios`.
    #[serde(default)]
    pub os: Vec<String>,
    /// Processors: `x86_64`, `aarch64`.
    #[serde(default)]
    pub arch: Vec<String>,
    /// Display systems: `wayland`, `x11`, `windows`, `macos` (the core's
    /// build decides which; docs/design/plugins.md has the two Linux
    /// builds).
    #[serde(default)]
    pub display: Vec<String>,
    /// Processor features the code needs, all of them, as Rust names them
    /// (`avx2`, `fma`, `avx512f`, `neon`…): a build for x86-64-v3 lists
    /// `avx2` and `fma`, so a processor without them never loads it and
    /// another file of the same plugin, built without them, is used. A
    /// name this OxiGuitar doesn't know counts as missing. When two usable
    /// files hold the same plugin at the same version, the one needing
    /// more features is used.
    #[serde(default)]
    pub cpu: Vec<String>,
}

impl Conditions {
    /// Why these conditions don't hold in `env`, or `None` if they do.
    pub fn unmet(&self, env: &Environment) -> Option<String> {
        let check = |what: &str, allowed: &[String], here: &str| {
            (!allowed.is_empty() && !allowed.iter().any(|a| a == here)).then(|| {
                format!(
                    "it runs only with {what} {}, and this is {here}",
                    allowed.join(" or ")
                )
            })
        };
        let missing: Vec<&str> = self
            .cpu
            .iter()
            .filter(|f| !env.cpu.contains(f))
            .map(String::as_str)
            .collect();
        check("the system", &self.os, &env.os)
            .or_else(|| check("the processor", &self.arch, &env.arch))
            .or_else(|| check("the display system", &self.display, &env.display))
            .or_else(|| {
                (!missing.is_empty()).then(|| {
                    format!(
                        "it needs the processor feature{} {}, which this processor doesn't have",
                        if missing.len() == 1 { "" } else { "s" },
                        missing.join(", ")
                    )
                })
            })
    }
}

/// The processor features this process can use, of those manifests may
/// name in [`Conditions::cpu`], as Rust names them.
pub fn cpu_features() -> Vec<String> {
    #[allow(unused_mut)]
    let mut out: Vec<&str> = Vec::new();
    macro_rules! detect {
        ($check:ident, $($f:tt),*) => {
            $( if std::arch::$check!($f) { out.push($f); } )*
        };
    }
    #[cfg(any(target_arch = "x86_64", target_arch = "x86"))]
    detect!(
        is_x86_feature_detected,
        "sse3",
        "ssse3",
        "sse4.1",
        "sse4.2",
        "popcnt",
        "avx",
        "avx2",
        "fma",
        "f16c",
        "bmi1",
        "bmi2",
        "lzcnt",
        "movbe",
        "avx512f",
        "avx512bw",
        "avx512cd",
        "avx512dq",
        "avx512vl"
    );
    #[cfg(target_arch = "aarch64")]
    detect!(
        is_aarch64_feature_detected,
        "neon",
        "aes",
        "sha2",
        "crc",
        "lse",
        "rdm",
        "dotprod",
        "fp16",
        "fhm",
        "sve",
        "sve2",
        "i8mm",
        "bf16"
    );
    out.into_iter().map(str::to_owned).collect()
}

/// The system the host runs on, as [`Conditions`] name it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Environment {
    /// The operating system.
    pub os: String,
    /// The processor.
    pub arch: String,
    /// The display system the core was built for.
    pub display: String,
    /// The processor's features ([`cpu_features`]).
    pub cpu: Vec<String>,
}

impl Environment {
    /// This process's system and processor, with the core's display system.
    pub fn current(display: &str) -> Environment {
        Environment {
            os: std::env::consts::OS.into(),
            arch: std::env::consts::ARCH.into(),
            display: display.into(),
            cpu: cpu_features(),
        }
    }
}

/// An interface version, written `"MAJOR.MINOR"` in manifests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InterfaceVersion {
    /// Incompatible versions.
    pub major: u32,
    /// Additions within a major version.
    pub minor: u32,
}

impl fmt::Display for InterfaceVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

impl FromStr for InterfaceVersion {
    type Err = String;

    fn from_str(s: &str) -> Result<InterfaceVersion, String> {
        let bad = || format!("{s:?} is not an interface version such as \"1.0\"");
        let (major, minor) = s.split_once('.').ok_or_else(bad)?;
        Ok(InterfaceVersion {
            major: number(major).ok_or_else(bad)?,
            minor: number(minor).ok_or_else(bad)?,
        })
    }
}

/// A plugin's version: `MAJOR.MINOR.PATCH`, optionally followed by
/// `-PRERELEASE`. A pre-release comes before its release; two
/// pre-releases compare by their text.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Version {
    /// Major version.
    pub major: u64,
    /// Minor version.
    pub minor: u64,
    /// Patch version.
    pub patch: u64,
    /// The pre-release part, empty for a release.
    pub pre: String,
}

impl Ord for Version {
    fn cmp(&self, other: &Version) -> Ordering {
        (self.major, self.minor, self.patch)
            .cmp(&(other.major, other.minor, other.patch))
            .then_with(|| match (self.pre.is_empty(), other.pre.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => self.pre.cmp(&other.pre),
            })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Version) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if !self.pre.is_empty() {
            write!(f, "-{}", self.pre)?;
        }
        Ok(())
    }
}

impl FromStr for Version {
    type Err = String;

    fn from_str(s: &str) -> Result<Version, String> {
        let bad = || format!("{s:?} is not a version such as \"1.2.3\"");
        let (numbers, pre) = s.split_once('-').unwrap_or((s, ""));
        let mut parts = numbers.split('.');
        let mut next = || parts.next().and_then(number).ok_or_else(bad);
        let version = Version {
            major: next()?,
            minor: next()?,
            patch: next()?,
            pre: pre.to_owned(),
        };
        if parts.next().is_some() || (s.contains('-') && pre.is_empty()) {
            return Err(bad());
        }
        Ok(version)
    }
}

/// A decimal number with no sign, no leading zeros (other than "0") and
/// no other characters.
fn number<T: FromStr>(s: &str) -> Option<T> {
    let digits = !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    (digits && (s == "0" || !s.starts_with('0')))
        .then(|| s.parse().ok())
        .flatten()
}

macro_rules! as_string {
    ($t:ty) => {
        impl Serialize for $t {
            fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                s.collect_str(self)
            }
        }

        impl<'de> Deserialize<'de> for $t {
            fn deserialize<D: Deserializer<'de>>(d: D) -> Result<$t, D::Error> {
                let s = String::deserialize(d)?;
                s.parse().map_err(serde::de::Error::custom)
            }
        }
    };
}

as_string!(InterfaceVersion);
as_string!(Version);

#[cfg(test)]
mod tests {
    use super::*;

    const GP5: &str = r#"{
        "interface": "3.0",
        "id": "oxiguitar.gp5",
        "name": "Guitar Pro 5",
        "version": "0.2.0",
        "formats": [{
            "id": "gp5", "name": "Guitar Pro 5", "extensions": ["gp5"],
            "read": true,
            "signatures": [{ "at": 1, "text": "FICHIER GUITAR PRO v5" }]
        }],
        "a_key_from_a_later_version": { "ignored": true }
    }"#;

    #[test]
    fn a_shortcut_needs_ctrl_or_alt_and_one_key() {
        let s = Shortcut::parse("Ctrl+Shift+W").unwrap();
        assert_eq!((s.ctrl, s.shift, s.alt, s.key), (true, true, false, 'w'));
        assert_eq!(s.label(), "Ctrl + Shift + W");
        assert!(s.is("W", true, true, false) && s.is("w", true, true, false));
        assert!(!s.is("w", false, true, false) && !s.is("q", true, true, false));
        assert_eq!(Shortcut::parse(" alt + 7 ").unwrap().label(), "Alt + 7");
        assert_eq!(Shortcut::parse("Control+Alt+.").unwrap().key, '.');
        for bad in [
            "W",
            "Shift+W",
            "Ctrl+",
            "Ctrl+Ctrl+W",
            "Hyper+W",
            "Ctrl+WW",
            "Ctrl+é",
            "",
        ] {
            assert_eq!(Shortcut::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_manifest_reads_with_padding_and_unknown_keys() {
        let mut bytes = GP5.as_bytes().to_vec();
        bytes.extend([0; 300]);
        let m = Manifest::parse(&bytes).unwrap();
        assert_eq!(m.id, "oxiguitar.gp5");
        assert_eq!(m.interface, InterfaceVersion { major: 3, minor: 0 });
        assert_eq!(m.version.to_string(), "0.2.0");
        let file = Sniff::new(b"\x18FICHIER GUITAR PRO v5.10 and so on");
        assert_eq!(m.format_for(&file).map(|f| f.id.as_str()), Some("gp5"));
        assert!(m.format_for(&Sniff::new(b"BCFZ")).is_none());
    }

    #[test]
    fn bad_manifests_say_why() {
        let err = |text: &str| Manifest::parse(text.as_bytes()).unwrap_err();
        assert!(err("").contains("empty"));
        assert!(err("[1]").contains("not valid"));
        assert!(
            Manifest::parse(&[0xff, 0xfe])
                .unwrap_err()
                .contains("UTF-8")
        );
        assert!(err(&GP5.replace("0.2.0", "0.2")).contains("not a version"));
        assert!(err(&GP5.replace("\"3.0\"", "\"3\"")).contains("interface version"));
        assert!(err(&GP5.replace("oxiguitar.gp5", "OxiGuitar GP5")).contains("id"));
        assert!(
            err(&GP5
                .replace("\"at\": 1, ", "")
                .replace("\"text\": \"FICHIER GUITAR PRO v5\"", ""))
            .contains("signature")
        );
        assert!(err(&GP5.replace("[\"gp5\"]", "[\".gp5\"]")).contains("extension"));
        assert!(err(&GP5.replace("\"read\": true,", "")).contains("neither"));
        let evented = GP5.replace("\"formats\"", "\"events\": [\"score\"], \"formats\"");
        let m = Manifest::parse(evented.as_bytes()).unwrap();
        assert!(m.wants(EventKind::Score) && !m.wants(EventKind::Playback));
        let tooled = GP5.replace(
            "\"formats\"",
            "\"tools\": [{\"id\": \"up\", \"name\": \"Up an Octave\"}], \"formats\"",
        );
        let m = Manifest::parse(tooled.as_bytes()).unwrap();
        assert_eq!(m.tools[0].name, "Up an Octave");
        assert!(err(&tooled.replace("\"Up an Octave\"", "\"\"")).contains("name is empty"));
        let big = vec![b' '; crate::MAX_MANIFEST_LEN + 1];
        assert!(Manifest::parse(&big).unwrap_err().contains("more than"));
    }

    #[test]
    fn ids() {
        for ok in ["gp5", "oxiguitar.gp5", "a-b.c-d", "x1"] {
            assert!(is_id(ok), "{ok}");
        }
        for bad in ["", "Gp5", "a..b", ".a", "a.", "a_b", "a b", &"a".repeat(65)] {
            assert!(!is_id(bad), "{bad}");
        }
    }

    #[test]
    fn versions_order_like_semver() {
        let v = |s: &str| s.parse::<Version>().unwrap();
        assert!(v("0.2.0") > v("0.1.9"));
        assert!(v("1.0.0") > v("1.0.0-rc.1"));
        assert!(v("1.0.0-rc.2") > v("1.0.0-rc.1"));
        assert_eq!(v("10.20.30-dev.1").to_string(), "10.20.30-dev.1");
        for bad in [
            "1.0", "1.0.0.0", "01.0.0", "1.0.0-", "a.b.c", "-1.0.0", "1.+0.0",
        ] {
            assert!(bad.parse::<Version>().is_err(), "{bad}");
        }
    }

    /// A tool edits the score unless it says otherwise.
    #[test]
    fn a_tool_edits_unless_it_says_otherwise() {
        let json = |tool: &str| {
            format!(
                r#"{{"interface": "3.0", "id": "me.sets", "name": "Sets",
                    "version": "0.1.0",
                    "tools": [{{"id": "sets", "name": "Sound Sets…" {tool}}}]}}"#
            )
        };
        let m: Manifest = serde_json::from_str(&json("")).unwrap();
        assert!(m.tools[0].edits);
        assert!(m.problems().is_empty(), "{:?}", m.problems());
        let m: Manifest = serde_json::from_str(&json(r#", "edits": false"#)).unwrap();
        assert!(!m.tools[0].edits);
        assert!(m.problems().is_empty(), "{:?}", m.problems());
    }

    /// A plugin that plays the notes its own way says so.
    #[test]
    fn performing_is_declared() {
        let m: Manifest = serde_json::from_str(
            r#"{"interface": "3.0", "id": "me.tunes", "name": "Tunes",
                "version": "0.1.0", "performs": true}"#,
        )
        .unwrap();
        assert!(m.performs && m.problems().is_empty(), "{:?}", m.problems());
        assert!(!m.performs_every_beat);
        // Every beat, for a performer that reads the rhythm (3.1), and only
        // for one that performs.
        let m: Manifest = serde_json::from_str(
            r#"{"interface": "3.1", "id": "me.picks", "name": "Picks",
                "version": "0.1.0", "performs": true, "performs_every_beat": true}"#,
        )
        .unwrap();
        assert!(
            m.performs_every_beat && m.problems().is_empty(),
            "{:?}",
            m.problems()
        );
        let m: Manifest = serde_json::from_str(
            r#"{"interface": "3.1", "id": "me.picks", "name": "Picks",
                "version": "0.1.0", "performs_every_beat": true}"#,
        )
        .unwrap();
        assert_eq!(
            m.problems(),
            ["performs_every_beat is for a plugin that performs"]
        );
    }

    /// Drawing on the page, and an effect off the chord voice.
    #[test]
    fn drawing_and_chord_voice_are_declared() {
        let m: Manifest = serde_json::from_str(
            r#"{"interface": "3.0", "id": "me.clips", "name": "Clips",
                "version": "0.1.0", "draws": true,
                "effects": [{"id": "play", "name": "Play", "chord_voice": false}]}"#,
        )
        .unwrap();
        assert!(m.problems().is_empty(), "{:?}", m.problems());
        assert!(m.draws && !m.effects[0].chord_voice);
        // Without the key, an effect runs on chord voices too.
        let e: InstrumentSpec = serde_json::from_str(r#"{"id": "e", "name": "E"}"#).unwrap();
        assert!(e.chord_voice);
    }

    /// A manual is an https: address, or nothing (3.3).
    #[test]
    fn a_manual_is_an_https_address() {
        let json = |manual: &str| {
            format!(
                r#"{{"interface": "3.3", "id": "me.amp", "name": "Amp",
                    "version": "0.1.0", "manual": {manual:?}}}"#
            )
        };
        for ok in ["", "https://example.org/amp/"] {
            let m: Manifest = serde_json::from_str(&json(ok)).unwrap();
            assert!(m.problems().is_empty(), "{ok:?}: {:?}", m.problems());
            assert_eq!(m.manual, ok);
        }
        for bad in [
            "http://example.org/",
            "example.org",
            "https://",
            "file:///amp",
        ] {
            let m: Manifest = serde_json::from_str(&json(bad)).unwrap();
            assert!(m.problems()[0].contains("manual"), "{bad:?}");
        }
    }

    /// A hidden tool has options and no place of its own (3.2).
    #[test]
    fn a_hidden_tool_runs_only_with_options() {
        let json = |tool: &str| {
            format!(
                r#"{{"interface": "3.2", "id": "me.amp", "name": "Amp",
                    "version": "0.1.0", "tools": [{tool}]}}"#
            )
        };
        let ok = r#"{"id": "amp", "name": "Amp", "hidden": true,
            "options": {"type": "object"}}"#;
        let m: Manifest = serde_json::from_str(&json(ok)).unwrap();
        assert!(m.problems().is_empty(), "{:?}", m.problems());
        assert!(m.tools[0].hidden && m.tools[0].menu_key().is_none());
        for bad in [
            r#"{"id": "amp", "name": "Amp", "hidden": true}"#,
            r#"{"id": "amp", "name": "Amp", "hidden": true, "menu": "Tools",
                "options": {"type": "object"}}"#,
        ] {
            let m: Manifest = serde_json::from_str(&json(bad)).unwrap();
            assert_eq!(m.problems().len(), 1, "{bad}");
        }
        let plain: Manifest = serde_json::from_str(&json(r#"{"id": "a", "name": "A"}"#)).unwrap();
        assert!(!plain.tools[0].hidden);
    }

    /// A tool's options schema is an object.
    #[test]
    fn a_tools_options_are_a_schema() {
        let json = |options: &str| {
            format!(
                r#"{{"interface": "3.0", "id": "me.tools", "name": "Tools",
                    "version": "0.1.0",
                    "tools": [{{"id": "up", "name": "Up", "options": {options}}}]}}"#
            )
        };
        let schema = r#"{"type": "object", "properties": {"by": {"type": "integer"}}}"#;
        let m: Manifest = serde_json::from_str(&json(schema)).unwrap();
        assert!(m.problems().is_empty(), "{:?}", m.problems());
        assert!(m.tools[0].options.is_some());
        let m: Manifest = serde_json::from_str(&json("3")).unwrap();
        assert!(m.problems()[0].contains("JSON Schema"));
    }

    /// A drawing's run lasts a positive time, at most a day, and is at most
    /// a staff space wide.
    #[test]
    fn a_drawings_run_keeps_its_limits() {
        use crate::message::{Drawn, DrawnRun};
        let drawn = |seconds: f64, width: f32| Drawn {
            place: 0,
            width: 1.0,
            height: 1.0,
            items: Vec::new(),
            run: Some(DrawnRun {
                seconds,
                width,
                paint: crate::display::Paint::Warning,
                dashed: false,
                hook: true,
            }),
        };
        assert_eq!(drawn(10.0, 0.1).problem(), None);
        assert!(drawn(0.0, 0.1).problem().is_some());
        assert!(drawn(f64::NAN, 0.1).problem().is_some());
        assert!(drawn(100_000.0, 0.1).problem().is_some());
        assert!(drawn(10.0, 1.5).problem().is_some());
    }

    /// An export's options name one of the plugin's views whose place is
    /// the export dialog.
    #[test]
    fn an_exports_options_are_an_export_view() {
        let json = |place: &str, options: &str| {
            format!(
                r#"{{"interface": "3.0", "id": "me.export", "name": "Export",
                    "version": "0.1.0", "ui": "ui/export.slint",
                    "views": [{{"id": "flac-options", "component": "Flac", "place": "{place}",
                        "title": "FLAC"}}],
                    "exporters": [{{"id": "flac", "name": "FLAC Audio", "extension": "flac",
                        "kind": "audio" {options}}}]}}"#
            )
        };
        let m: Manifest = serde_json::from_str(&json("export", "")).unwrap();
        assert_eq!(m.exporters[0].options, None);
        assert!(m.problems().is_empty(), "{:?}", m.problems());
        let with = r#", "options": "flac-options""#;
        let m: Manifest = serde_json::from_str(&json("export", with)).unwrap();
        assert_eq!(m.exporters[0].options.as_deref(), Some("flac-options"));
        assert!(m.problems().is_empty(), "{:?}", m.problems());
        let m: Manifest = serde_json::from_str(&json("right", with)).unwrap();
        assert_eq!(
            m.problems(),
            [
                "exporter \"flac\": its options \"flac-options\" must be one of the plugin's views whose place is \"export\""
            ]
        );
    }

    #[test]
    fn views_are_checked() {
        let json = |interface: &str, views: &str| {
            format!(
                r#"{{"interface": "{interface}", "id": "a.b", "name": "A", "version": "1.0.0",
                    "description": "", "authors": [], "license": "MIT", "homepage": "",
                    "ui": "ui/main.slint",
                    "exporters": [{{"id": "ogg", "name": "Ogg", "extension": "ogg",
                        "kind": "audio", "options": "ogg-options"}}],
                    "views": [{views}]}}"#
            )
        };
        let good = r#"{"id": "m", "component": "ManagerWindow", "place": "window"},
            {"id": "chat", "component": "Chat", "place": "right", "title": "Chat"},
            {"id": "amp", "component": "AmpSection", "place": "track", "title": "Amp",
                "plays": ["fretted"]},
            {"id": "ogg-options", "component": "OggOptions", "place": "export"}"#;
        let m: Manifest = serde_json::from_str(&json("3.0", good)).unwrap();
        assert!(m.problems().is_empty(), "{:?}", m.problems());
        assert!(m.views[2].shows_for(InstrumentClass::Fretted));
        assert!(!m.views[2].shows_for(InstrumentClass::Drums));
        // Only a track section shows for tracks.
        assert!(!m.views[1].shows_for(InstrumentClass::Fretted));
        let bad = r#"{"id": "m", "component": "9 lives", "place": "window"},
            {"id": "m", "component": "Chat", "place": "left"},
            {"id": "tone", "component": "Tone", "place": "track", "title": "Tone", "plays": []},
            {"id": "ogg-options", "component": "OggOptions", "place": "export",
                "plays": ["fretted"]}"#;
        let m: Manifest = serde_json::from_str(&json("3.0", bad)).unwrap();
        assert_eq!(
            m.problems(),
            [
                "view \"m\": the component \"9 lives\" is not a Slint component's name",
                "view \"m\": not a valid or unique id",
                "view \"m\": a panel or a track section needs a title",
                "view \"tone\": a track section that shows for no track",
                "view \"ogg-options\": only a track section (place \"track\") names the tracks it shows for",
            ]
        );
        let mut m: Manifest = serde_json::from_str(&json("3.0", good)).unwrap();
        m.ui = None;
        assert_eq!(
            m.problems(),
            ["views need the .slint file they are in: the manifest's ui"]
        );
    }

    #[test]
    fn folders_and_cpu_are_checked() {
        let json = |interface: &str, extra: &str| {
            format!(
                r#"{{"interface": "{interface}", "id": "me.nam", "name": "NAM",
                    "version": "0.1.0" {extra}}}"#
            )
        };
        let keys = r#", "folders": ["nam", "soundfonts"],
            "conditions": {"arch": ["x86_64"], "cpu": ["avx2", "fma"]}"#;
        let m: Manifest = serde_json::from_str(&json("3.0", keys)).unwrap();
        assert!(m.problems().is_empty(), "{:?}", m.problems());
        assert_eq!(m.folders, ["nam", "soundfonts"]);
        // A folder of the plugin's own needs a name
        // that is no path and none of OxiGuitar's.
        let own = |interface: &str, name: &str| -> Vec<String> {
            let m: Manifest =
                serde_json::from_str(&json(interface, &format!(r#", "folders": ["{name}"]"#)))
                    .unwrap();
            m.problems()
        };
        assert!(own("3.0", "impulses").is_empty());
        assert!(own("3.0", "my-captures2").is_empty());
        for bad in [
            "plugins", "data", "cache", "a.b", "../x", "Up", "", "a/b", "a--b",
        ] {
            assert!(
                own("3.0", bad)
                    .iter()
                    .any(|p| p.contains("a folder's name")),
                "{bad}"
            );
        }
        assert!(!is_folder_name(&"a".repeat(FOLDER_NAME_MAX + 1)));
        assert_eq!(m.conditions.cpu, ["avx2", "fma"]);
        let bad = r#", "folders": ["nam", "nam"]"#;
        let m: Manifest = serde_json::from_str(&json("3.0", bad)).unwrap();
        assert_eq!(m.problems(), ["folder \"nam\": listed twice"]);
    }

    #[test]
    fn instruments_play_classes() {
        let spec =
            |plays: Option<Vec<InstrumentClass>>, not: Vec<InstrumentClass>| InstrumentSpec {
                follows_score: false,
                order: None,
                chord_voice: true,
                id: "i".into(),
                name: "I".into(),
                plays,
                does_not_play: not,
            };
        use InstrumentClass as C;
        assert!(spec(None, vec![]).plays(C::Drums));
        assert!(!spec(None, vec![C::Drums]).plays(C::Drums));
        let drums = spec(Some(vec![C::Drums]), vec![]);
        assert!(drums.plays(C::Drums) && !drums.plays(C::Fretted));
        let json = r#"{"id": "kit", "name": "Kit", "plays": ["drums"]}"#;
        assert_eq!(
            serde_json::from_str::<InstrumentSpec>(json).unwrap(),
            drums.clone().with_id("kit", "Kit")
        );
    }

    impl InstrumentSpec {
        fn with_id(mut self, id: &str, name: &str) -> InstrumentSpec {
            self.id = id.into();
            self.name = name.into();
            self
        }
    }

    #[test]
    fn conditions() {
        let env = Environment {
            os: "linux".into(),
            arch: "x86_64".into(),
            display: "wayland".into(),
            cpu: vec!["avx".into(), "avx2".into()],
        };
        assert_eq!(Conditions::default().unmet(&env), None);
        let v3 = |features: &[&str]| Conditions {
            cpu: features.iter().map(|f| (*f).to_owned()).collect(),
            ..Conditions::default()
        };
        assert_eq!(v3(&["avx2"]).unmet(&env), None);
        assert_eq!(
            v3(&["avx2", "fma"]).unmet(&env).as_deref(),
            Some("it needs the processor feature fma, which this processor doesn't have")
        );
        // A feature this host doesn't know is missing, never assumed.
        assert!(v3(&["avx1024"]).unmet(&env).is_some());
        let x11 = Conditions {
            display: vec!["x11".into()],
            ..Conditions::default()
        };
        assert_eq!(
            x11.unmet(&env).as_deref(),
            Some("it runs only with the display system x11, and this is wayland")
        );
        let either = Conditions {
            os: vec!["macos".into(), "linux".into()],
            ..Conditions::default()
        };
        assert_eq!(either.unmet(&env), None);
    }

    #[test]
    fn needs_are_checked() {
        let m = |interface: &str, rest: &str| -> Manifest {
            serde_json::from_str(&format!(
                r#"{{"interface": "{interface}", "id": "me.amp", "name": "Amp",
                "version": "1.0.0"{rest}}}"#
            ))
            .unwrap()
        };
        let good = r#", "needs": [{"id": "oxiguitar.midi", "version": "1.0.0"}]"#;
        assert!(m("3.0", good).problems().is_empty());
        assert_eq!(
            m(
                "2.0",
                r#", "needs": [{"id": "me.amp", "version": "1.0.0"},
                               {"id": "Bad Id", "version": "1.0.0"},
                               {"id": "oxiguitar.midi", "version": "1.0.0"}]"#
            )
            .problems(),
            [
                "needs \"me.amp\": a plugin can't need itself",
                "needs \"Bad Id\": not a valid or unique plugin id",
            ]
        );
        // A need's version is a version.
        assert!(
            serde_json::from_str::<Manifest>(
                r#"{"interface": "3.0", "id": "me.amp", "name": "Amp", "version": "1.0.0",
            "needs": [{"id": "oxiguitar.midi", "version": "one"}]}"#
            )
            .is_err()
        );
    }
}
