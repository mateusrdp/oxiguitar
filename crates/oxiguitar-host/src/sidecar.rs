// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! What plugins keep per track (their sections of the track dialog), saved
//! beside the score: `FILE.oxg`, the score's whole file name plus `.oxg`
//! (`song.gp3.oxg`), since no score format holds it (Mateus, 25 Oct 2026).
//!
//! The file is JSON:
//!
//! ```json
//! {
//!   "oxiguitar": 1,
//!   "tracks": [
//!     { "name": "Lead Guitar", "plugins": { "oxiguitar.nam": { "model": "5150.nam" } },
//!       "effects": ["oxiguitar.eq", "oxiguitar.nam"], "chords": true }
//!   ]
//! }
//! ```
//!
//! one entry per track in the score's order, each with the track's name,
//! the settings of every plugin that keeps some, by plugin id, and, when
//! the user ordered them in the track dialog, the order its effects run in
//! by plugin id (#152; absent for the default order, and ignored by an
//! older OxiGuitar), and `"chords": true` when its chord diagrams are
//! played (#151). `"chords_from": N` when chords from another track are
//! shown above this track (#268; absent for none). `"instrument":
//! { "plugin": "me.plugin", "id": "guitar" }` when the user chose the
//! instrument that plays the track (#424; absent for the first installed
//! one for its class). `"kept"` lists what
//! plugins keep in the track, which no score format
//! holds either: `{ "at": [staff, bar, voice, beat], "plugins": {
//! "oxiguitar.wah": { … } }, "marks": { "me.plugin": "sim." } }`, counted
//! from 0, `plugins` their data and `marks` what they draw at a beat; `at`
//! is `[staff, bar]` for a staff's bar and `[staff, bar, voice, beat,
//! note]` for a note. At the top, `"plugins"` is what plugins keep on the
//! score and `"bars"` what they keep on bars of every track (`"at":
//! [bar]`). An entry whose place is no longer there is ignored. When the
//! score was changed elsewhere (tracks added, removed or moved in another
//! program), a track takes the entry at its own place if the names agree,
//! else the first unused entry of its name, else none.
//!
//! Bars' colours (#382), which no score format holds: `"bar_colors"` and
//! `"bar_fills"` give every track's colour of each bar's lines and tint,
//! one entry per bar, `{ "r": 255, "g": 0, "b": 0 }` or `null` for none;
//! `"track_bar_colors"` and `"track_bar_fills"` give a track's own, by
//! track name, in the same way. Each is left out when it holds none.
//!
//! `"score"` is the whole score, when the user chose to keep what the
//! file's format can't hold (Mateus, 16 Nov 2026): `{ "bytes": N, "mark":
//! "…", "is": { … } }`, the score as plugins get it (as JSON) and the length and a check sum of the score file it was saved
//! beside. While the file is still those bytes, OxiGuitar opens the score
//! from here and nothing is lost; once another program has changed the
//! file, the file is what counts and this is left unused.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub use oxiguitar_plugin_api::score::Color;
use serde_json::{Map, Value};

/// The extension added to the score's file name.
pub const EXTENSION: &str = "oxg";

/// The version this OxiGuitar writes and reads.
const VERSION: u64 = 1;

/// The sidecar of the score at `score`: its file name plus `.oxg`.
pub fn path_for(score: &Path) -> PathBuf {
    let mut name = score.file_name().unwrap_or_default().to_os_string();
    name.push(".");
    name.push(EXTENSION);
    score.with_file_name(name)
}

/// One track's entry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TrackEntry {
    /// The track's name when it was saved.
    pub name: String,
    /// Each plugin's settings for the track: a JSON object as text, by
    /// plugin id.
    pub plugins: BTreeMap<String, String>,
    /// The order of the track's effects, by plugin id: empty for the
    /// default order.
    pub effects: Vec<String>,
    /// Whether the track's chord diagrams are played.
    pub chords: bool,
    /// Index of another track whose chord diagrams to show above this
    /// track; `None` for none.
    pub chords_from: Option<usize>,
    /// The instrument chosen to play the track: its plugin's id and its id
    /// in that plugin's manifest; `None` for the first installed one.
    pub instrument: Option<(String, String)>,
    /// What plugins keep on the track's bars, beats and notes.
    pub kept: Vec<KeptEntry>,
}

/// What plugins keep at one place, as kept beside the score.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeptEntry {
    /// The place, counted from 0: `[bar]` for a bar of every track (in the
    /// sidecar's `bars`); in a track's `kept`, `[staff, bar]` for a staff's
    /// bar, `[staff, bar, voice, beat]` for a beat, `[staff, bar, voice,
    /// beat, note]` for a note.
    pub at: Vec<usize>,
    /// Each plugin's data, by its id: a JSON object as text.
    pub plugins: BTreeMap<String, String>,
    /// Each plugin's mark drawn at the beat, by its id.
    pub marks: BTreeMap<String, String>,
}

impl KeptEntry {
    /// The entry of a JSON value; `None` for anything else than one, or
    /// one that keeps nothing.
    fn parse(v: &Value) -> Option<KeptEntry> {
        let given = v.get("at")?.as_array()?;
        if given.is_empty() || given.len() > 5 {
            return None;
        }
        let at = given
            .iter()
            .map(|n| usize::try_from(n.as_u64()?).ok())
            .collect::<Option<Vec<usize>>>()?;
        let object = |key: &str| v.get(key).and_then(Value::as_object);
        let plugins: BTreeMap<String, String> = object("plugins")
            .into_iter()
            .flatten()
            .filter(|(_, data)| data.is_object())
            .map(|(id, data)| (id.clone(), data.to_string()))
            .collect();
        let marks: BTreeMap<String, String> = object("marks")
            .into_iter()
            .flatten()
            .filter_map(|(id, text)| Some((id.clone(), text.as_str()?.to_owned())))
            .collect();
        (!plugins.is_empty() || !marks.is_empty()).then_some(KeptEntry { at, plugins, marks })
    }

    /// The entry as JSON; `None` when no plugin's data is a JSON object.
    fn to_value(&self) -> Option<Value> {
        let plugins: Map<String, Value> = self
            .plugins
            .iter()
            .filter_map(|(id, json)| {
                serde_json::from_str::<Value>(json)
                    .ok()
                    .filter(Value::is_object)
                    .map(|v| (id.clone(), v))
            })
            .collect();
        if plugins.is_empty() && self.marks.is_empty() {
            return None;
        }
        let mut entry = serde_json::json!({ "at": self.at });
        if !plugins.is_empty() {
            entry["plugins"] = Value::Object(plugins);
        }
        if !self.marks.is_empty() {
            entry["marks"] = serde_json::json!(self.marks);
        }
        Some(entry)
    }
}

/// A list of kept places in the sidecar's JSON.
fn kept_list(v: Option<&Value>) -> Vec<KeptEntry> {
    match v {
        Some(Value::Array(list)) => list.iter().filter_map(KeptEntry::parse).collect(),
        _ => Vec::new(),
    }
}

/// Plugins' data by id, from a JSON object of objects.
fn plugin_map(v: Option<&Value>) -> BTreeMap<String, String> {
    match v {
        Some(Value::Object(p)) => p
            .iter()
            .filter(|(_, v)| v.is_object())
            .map(|(id, v)| (id.clone(), v.to_string()))
            .collect(),
        _ => BTreeMap::new(),
    }
}

/// Plugins' data by id, as a JSON object of objects (data that isn't a
/// JSON object is left out).
fn plugin_values(plugins: &BTreeMap<String, String>) -> Map<String, Value> {
    plugins
        .iter()
        .filter_map(|(id, json)| {
            serde_json::from_str::<Value>(json)
                .ok()
                .filter(Value::is_object)
                .map(|v| (id.clone(), v))
        })
        .collect()
}

/// What a sidecar holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sidecar {
    /// The tracks, in the score's order.
    pub tracks: Vec<TrackEntry>,
    /// The colours of the bars' lines and notes.
    pub lines: BarColours,
    /// The colours bars are tinted with.
    pub fills: BarColours,
    /// The whole score, kept because the file's format can't hold all of
    /// it.
    pub score: Option<KeptScore>,
    /// What plugins keep on the score itself, by plugin id.
    pub plugins: BTreeMap<String, String>,
    /// What plugins keep on bars, for every track: each entry's `at` is
    /// `[bar]`.
    pub bars: Vec<KeptEntry>,
}

/// One of the bars' colours (#382), on every track and on tracks of their
/// own.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BarColours {
    /// Every track's: one entry per bar, `None` for none.
    pub all: Vec<Option<Color>>,
    /// A track's own, by track name: one entry per bar.
    pub tracks: BTreeMap<String, Vec<Option<Color>>>,
}

impl BarColours {
    /// Whether no bar has one.
    pub fn is_empty(&self) -> bool {
        let none = |v: &Vec<Option<Color>>| v.iter().all(Option::is_none);
        none(&self.all) && self.tracks.values().all(none)
    }

    /// Read from the sidecar's keys `all` and `tracks`.
    fn parse(top: &Map<String, Value>, all: &str, tracks: &str) -> BarColours {
        let list = |v: &Value| -> Vec<Option<Color>> {
            v.as_array()
                .map(|a| a.iter().map(colour_of).collect())
                .unwrap_or_default()
        };
        BarColours {
            all: top.get(all).map(list).unwrap_or_default(),
            tracks: top
                .get(tracks)
                .and_then(Value::as_object)
                .map(|o| o.iter().map(|(name, v)| (name.clone(), list(v))).collect())
                .unwrap_or_default(),
        }
    }

    /// Written under the keys `all` and `tracks`, each left out when it
    /// holds none.
    fn write(&self, doc: &mut Value, all: &str, tracks: &str) {
        let none = |v: &Vec<Option<Color>>| v.iter().all(Option::is_none);
        let list = |v: &Vec<Option<Color>>| Value::Array(v.iter().map(colour_value).collect());
        if !none(&self.all) {
            doc[all] = list(&self.all);
        }
        let own: Map<String, Value> = self
            .tracks
            .iter()
            .filter(|(_, v)| !none(v))
            .map(|(name, v)| (name.clone(), list(v)))
            .collect();
        if !own.is_empty() {
            doc[tracks] = Value::Object(own);
        }
    }
}

/// A colour from `{ "r": …, "g": …, "b": … }`; `None` for anything else.
fn colour_of(v: &Value) -> Option<Color> {
    let part = |k: &str| v.get(k)?.as_u64().and_then(|n| u8::try_from(n).ok());
    Some(Color {
        r: part("r")?,
        g: part("g")?,
        b: part("b")?,
    })
}

fn colour_value(c: &Option<Color>) -> Value {
    c.map_or(
        Value::Null,
        |c| serde_json::json!({ "r": c.r, "g": c.g, "b": c.b }),
    )
}

/// The whole score in a sidecar, and the score file it belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptScore {
    /// The score file's length when this was saved.
    pub bytes: u64,
    /// The score file's check sum then ([`mark_of`]).
    pub mark: String,
    /// The score as plugins get it, as JSON.
    pub is: Value,
}

/// What a sidecar's whole score is to the score file as it is now.
#[derive(Debug)]
pub enum Kept {
    /// The sidecar keeps no score.
    None,
    /// The file is the one the score was saved beside: here it is.
    Score(Box<oxiguitar_plugin_api::score::Score>),
    /// The file was changed since: the sidecar's score is not for it.
    Stale,
    /// The file is the same, but this OxiGuitar can't read the score kept
    /// (another version wrote it): why.
    Unreadable(String),
}

/// A check sum of a score file's bytes: enough to tell whether the file
/// is the one a sidecar was saved beside (FNV-1a, 64 bits; no protection
/// against anyone, and none is needed).
pub fn mark_of(file: &[u8]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in file {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

impl KeptScore {
    /// `score`, to keep beside the score file whose bytes are `file`.
    pub fn of(file: &[u8], score: &oxiguitar_plugin_api::score::Score) -> Option<KeptScore> {
        Some(KeptScore {
            bytes: file.len() as u64,
            mark: mark_of(file),
            is: serde_json::to_value(score).ok()?,
        })
    }
}

impl Sidecar {
    /// Whether no track keeps anything and no bar has a custom colour.
    pub fn is_empty(&self) -> bool {
        self.tracks.iter().all(|t| {
            t.plugins.is_empty()
                && t.effects.is_empty()
                && !t.chords
                && t.chords_from.is_none()
                && t.instrument.is_none()
                && t.kept.is_empty()
        }) && self.score.is_none()
            && self.plugins.is_empty()
            && self.bars.is_empty()
            && self.lines.is_empty()
            && self.fills.is_empty()
    }

    /// Reads the sidecar of the score at `score`: `Ok(None)` when it has
    /// none. The error is a sentence for the footer.
    pub fn read_for(score: &Path) -> Result<Option<Sidecar>, String> {
        let path = path_for(score);
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(format!("Cannot read {name}: {e}.")),
        };
        Sidecar::parse(&text).map(Some).map_err(|why| {
            format!("{name} can't be used ({why}); the tracks' plugin settings start empty.")
        })
    }

    /// The whole score this sidecar keeps, for the score file whose bytes
    /// are `file` now.
    pub fn kept_score(&self, file: &[u8]) -> Kept {
        let Some(kept) = &self.score else {
            return Kept::None;
        };
        if kept.bytes != file.len() as u64 || kept.mark != mark_of(file) {
            return Kept::Stale;
        }
        match serde_json::from_value(kept.is.clone()) {
            Ok(score) => Kept::Score(Box::new(score)),
            Err(e) => Kept::Unreadable(e.to_string()),
        }
    }

    /// Reads a sidecar's text.
    pub fn parse(text: &str) -> Result<Sidecar, String> {
        let value: Value = serde_json::from_str(text).map_err(|e| format!("not JSON: {e}"))?;
        let Value::Object(top) = value else {
            return Err("not a JSON object".into());
        };
        match top.get("oxiguitar").and_then(Value::as_u64) {
            Some(VERSION) => {}
            Some(v) => return Err(format!("version {v}, written by a newer OxiGuitar")),
            None => return Err("no \"oxiguitar\" version".into()),
        }
        let score = top.get("score").and_then(|s| {
            Some(KeptScore {
                bytes: s.get("bytes")?.as_u64()?,
                mark: s.get("mark")?.as_str()?.to_owned(),
                is: s.get("is").filter(|v| v.is_object())?.clone(),
            })
        });
        let tracks = match top.get("tracks") {
            Some(Value::Array(tracks)) => tracks,
            None => {
                return Ok(Sidecar {
                    score,
                    ..Default::default()
                });
            }
            Some(_) => return Err("\"tracks\" is not a list".into()),
        };
        let tracks = tracks
            .iter()
            .map(|t| {
                let name = t.get("name").and_then(Value::as_str).unwrap_or_default();
                let plugins = match t.get("plugins") {
                    Some(Value::Object(p)) => p
                        .iter()
                        .filter(|(_, v)| v.is_object())
                        .map(|(id, v)| (id.clone(), v.to_string()))
                        .collect(),
                    _ => BTreeMap::new(),
                };
                let mut effects: Vec<String> = Vec::new();
                if let Some(Value::Array(ids)) = t.get("effects") {
                    for id in ids.iter().filter_map(Value::as_str) {
                        if !effects.iter().any(|e| e == id) {
                            effects.push(id.to_owned());
                        }
                    }
                }
                TrackEntry {
                    name: name.to_owned(),
                    plugins,
                    effects,
                    chords: t.get("chords").and_then(Value::as_bool) == Some(true),
                    chords_from: t
                        .get("chords_from")
                        .and_then(Value::as_u64)
                        .map(|v| v as usize),
                    instrument: t.get("instrument").and_then(|i| {
                        let id = |key| i.get(key).and_then(Value::as_str).map(str::to_owned);
                        Some((id("plugin")?, id("id")?))
                    }),
                    kept: kept_list(t.get("kept")),
                }
            })
            .collect();
        Ok(Sidecar {
            tracks,
            score,
            plugins: plugin_map(top.get("plugins")),
            bars: kept_list(top.get("bars")),
            lines: BarColours::parse(&top, "bar_colors", "track_bar_colors"),
            fills: BarColours::parse(&top, "bar_fills", "track_bar_fills"),
        })
    }

    /// The sidecar's text.
    pub fn to_text(&self) -> String {
        let tracks: Vec<Value> = self
            .tracks
            .iter()
            .map(|t| {
                let plugins: Map<String, Value> = t
                    .plugins
                    .iter()
                    .filter_map(|(id, json)| {
                        serde_json::from_str::<Value>(json)
                            .ok()
                            .filter(Value::is_object)
                            .map(|v| (id.clone(), v))
                    })
                    .collect();
                let mut entry = serde_json::json!({ "name": t.name, "plugins": plugins });
                if !t.effects.is_empty() {
                    entry["effects"] = serde_json::json!(t.effects);
                }
                if t.chords {
                    entry["chords"] = serde_json::json!(true);
                }
                if let Some(idx) = t.chords_from {
                    entry["chords_from"] = serde_json::json!(idx);
                }
                if let Some((plugin, id)) = &t.instrument {
                    entry["instrument"] = serde_json::json!({ "plugin": plugin, "id": id });
                }
                let kept: Vec<Value> = t.kept.iter().filter_map(KeptEntry::to_value).collect();
                if !kept.is_empty() {
                    entry["kept"] = Value::Array(kept);
                }
                entry
            })
            .collect();
        let mut doc = serde_json::json!({ "oxiguitar": VERSION, "tracks": tracks });
        let plugins = plugin_values(&self.plugins);
        if !plugins.is_empty() {
            doc["plugins"] = Value::Object(plugins);
        }
        let bars: Vec<Value> = self.bars.iter().filter_map(KeptEntry::to_value).collect();
        if !bars.is_empty() {
            doc["bars"] = Value::Array(bars);
        }
        self.lines.write(&mut doc, "bar_colors", "track_bar_colors");
        self.fills.write(&mut doc, "bar_fills", "track_bar_fills");
        let mut text = serde_json::to_string_pretty(&doc).unwrap_or_default();
        // The whole score goes last and on one line: it is long, and the
        // rest stays easy to read above it.
        if let Some(kept) = &self.score
            && let Some(end) = text.rfind('}')
        {
            let score = serde_json::json!({
                "bytes": kept.bytes, "mark": kept.mark, "is": kept.is
            });
            text.truncate(end);
            let text_end = text.trim_end().len();
            text.truncate(text_end);
            text.push_str(",\n  \"score\": ");
            text.push_str(&score.to_string());
            text.push_str("\n}");
        }
        text.push('\n');
        text
    }

    /// Writes the sidecar of the score at `score`, beside it first and
    /// then in place, so a failure never leaves half a file. Nothing is
    /// written when it is empty and there is no sidecar yet; an existing
    /// one is emptied rather than deleted. The error is a sentence.
    pub fn write_for(&self, score: &Path) -> Result<(), String> {
        let path = path_for(score);
        if self.is_empty() && !path.exists() {
            return Ok(());
        }
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let temp = path.with_file_name(format!(".{name}.oxiguitar-saving"));
        std::fs::write(&temp, self.to_text())
            .and_then(|()| std::fs::rename(&temp, &path))
            .map_err(|e| {
                let _ = std::fs::remove_file(&temp);
                format!("Could not save {name}, which holds the tracks' plugin settings: {e}.")
            })
    }

    /// Each of the tracks named `names` (in the score's order) and its
    /// entry (empty when it has none): at its own place if the names agree,
    /// else the first unused entry with its name.
    pub fn settle(&self, names: &[&str]) -> Vec<TrackEntry> {
        let mut used = vec![false; self.tracks.len()];
        let mut out = vec![None; names.len()];
        for (i, name) in names.iter().enumerate() {
            if let Some(entry) = self.tracks.get(i)
                && entry.name == *name
            {
                used[i] = true;
                out[i] = Some(entry.clone());
            }
        }
        for (i, name) in names.iter().enumerate() {
            if out[i].is_some() {
                continue;
            }
            if let Some(j) =
                (0..self.tracks.len()).find(|&j| !used[j] && self.tracks[j].name == *name)
            {
                used[j] = true;
                out[i] = Some(self.tracks[j].clone());
            }
        }
        out.into_iter().map(Option::unwrap_or_default).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, plugins: &[(&str, &str)]) -> TrackEntry {
        TrackEntry {
            name: name.into(),
            plugins: plugins
                .iter()
                .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
                .collect(),
            effects: Vec::new(),
            chords: false,
            chords_from: None,
            instrument: None,
            kept: Vec::new(),
        }
    }

    #[test]
    fn the_whole_score_is_kept_for_the_file_it_was_saved_beside() {
        use oxiguitar_plugin_api::score::Score;
        let mut score = Score::default();
        score.info.title = "Kept".to_owned();
        let file = b"the score file's bytes";
        let sidecar = Sidecar {
            score: KeptScore::of(file, &score),
            ..Sidecar::default()
        };
        assert!(!sidecar.is_empty());
        let text = sidecar.to_text();
        // On one line at the end, so the rest stays readable.
        assert!(text.contains("\n  \"score\": {\"bytes\":22,"), "{text}");
        let read = Sidecar::parse(&text).unwrap();
        assert_eq!(read, sidecar);
        match read.kept_score(file) {
            Kept::Score(s) => assert_eq!(s.info.title, "Kept"),
            other => panic!("{other:?}"),
        }
        // Another program changed the file: the file counts.
        assert!(matches!(
            read.kept_score(b"the score file's bytez"),
            Kept::Stale
        ));
        assert!(matches!(read.kept_score(b"shorter"), Kept::Stale));
        assert!(matches!(Sidecar::default().kept_score(file), Kept::None));
        // A score this OxiGuitar can't read says why.
        let mut odd = read.clone();
        odd.score.as_mut().unwrap().is = serde_json::json!({ "info": 7 });
        assert!(matches!(odd.kept_score(file), Kept::Unreadable(_)));
        assert_eq!(mark_of(b""), "cbf29ce484222325");
    }

    #[test]
    fn what_plugins_keep_anywhere_is_kept_and_read_back() {
        let entry = |at: &[usize], marks: bool| KeptEntry {
            at: at.to_vec(),
            plugins: [("me.pedal".to_owned(), r#"{"q":6.5}"#.to_owned())].into(),
            marks: if marks {
                [("me.pedal".to_owned(), "wah".to_owned())].into()
            } else {
                BTreeMap::new()
            },
        };
        let sidecar = Sidecar {
            tracks: vec![TrackEntry {
                name: "Lead".into(),
                // A staff's bar, a beat with a mark, a note.
                kept: vec![
                    entry(&[0, 3], false),
                    entry(&[0, 3, 1, 2], true),
                    entry(&[0, 3, 1, 2, 4], false),
                ],
                ..Default::default()
            }],
            plugins: [("me.song".to_owned(), r#"{"key":"A"}"#.to_owned())].into(),
            bars: vec![entry(&[7], false)],
            ..Default::default()
        };
        assert!(!sidecar.is_empty());
        let text = sidecar.to_text();
        assert_eq!(Sidecar::parse(&text).unwrap(), sidecar, "{text}");
        // Each alone keeps the file from being empty.
        for only in [
            Sidecar {
                plugins: sidecar.plugins.clone(),
                ..Default::default()
            },
            Sidecar {
                bars: sidecar.bars.clone(),
                ..Default::default()
            },
        ] {
            assert!(!only.is_empty());
        }
        // An entry that isn't one, or keeps nothing, is left out; the rest
        // of the file is read.
        let odd = r#"{"oxiguitar":1,"tracks":[{"name":"Lead","plugins":{},
            "kept":[{"at":[],"plugins":{"a.b":{}}},
                     {"at":[0,0,0,0,0,0],"plugins":{"a.b":{}}},
                     {"at":[0,0,0,0],"plugins":{"a.b":7}},
                     {"at":[0,"x"],"plugins":{"a.b":{}}},
                     {"at":[0,0,0,1],"plugins":{"a.b":{"x":1}}}]}]}"#;
        let read = Sidecar::parse(odd).unwrap();
        assert_eq!(read.tracks[0].kept.len(), 1);
        assert_eq!(read.tracks[0].kept[0].at, [0, 0, 0, 1]);
    }

    #[test]
    fn the_sidecar_is_the_file_name_plus_oxg() {
        assert_eq!(
            path_for(Path::new("/music/song.gp3")),
            PathBuf::from("/music/song.gp3.oxg")
        );
        assert_eq!(path_for(Path::new("song")), PathBuf::from("song.oxg"));
    }

    #[test]
    fn it_round_trips_and_refuses_what_it_can_t_read() {
        let s = Sidecar {
            tracks: vec![
                entry(
                    "Lead",
                    &[("oxiguitar.nam", r#"{"level":0.5,"model":"5150.nam"}"#)],
                ),
                entry("Bass", &[]),
            ],
            ..Default::default()
        };
        let text = s.to_text();
        assert!(text.contains("\"oxiguitar\": 1"), "{text}");
        assert_eq!(Sidecar::parse(&text).unwrap(), s);
        assert!(Sidecar::parse("[]").is_err());
        assert!(Sidecar::parse(r#"{"tracks": []}"#).is_err());
        assert!(
            Sidecar::parse(r#"{"oxiguitar": 2}"#)
                .unwrap_err()
                .contains("newer OxiGuitar")
        );
        // What isn't an object is left out, the rest kept.
        let odd = r#"{"oxiguitar": 1, "tracks": [{"name": "A", "plugins": {"x": 3, "y": {}}}]}"#;
        assert_eq!(
            Sidecar::parse(odd).unwrap().tracks[0],
            entry("A", &[("y", "{}")])
        );
    }

    #[test]
    fn tracks_find_their_entries_by_place_then_by_name() {
        let s = Sidecar {
            tracks: vec![
                entry("Lead", &[("p", "{\"a\":1}")]),
                entry("Rhythm", &[("p", "{\"a\":2}")]),
                entry("Rhythm", &[("p", "{\"a\":3}")]),
            ],
            ..Default::default()
        };
        let got = s.settle(&["Rhythm", "Lead", "Rhythm", "Rhythm", "Keys"]);
        let a = |i: usize| got[i].plugins.get("p").cloned().unwrap_or_default();
        // Track 2 sits where its name was; the others are found by name.
        assert_eq!(a(0), "{\"a\":2}");
        assert_eq!(a(1), "{\"a\":1}");
        assert_eq!(a(2), "{\"a\":3}");
        assert_eq!(a(3), "");
        assert_eq!(a(4), "");
    }

    #[test]
    fn writing_keeps_quiet_until_there_is_something_to_keep() {
        let dir = crate::folders::tests::scratch("sidecar");
        let score = dir.join("song.gp");
        let empty = Sidecar {
            tracks: vec![entry("Lead", &[])],
            ..Default::default()
        };
        empty.write_for(&score).unwrap();
        assert!(!path_for(&score).exists());
        assert_eq!(Sidecar::read_for(&score), Ok(None));
        let kept = Sidecar {
            tracks: vec![entry("Lead", &[("p", "{}")])],
            ..Default::default()
        };
        kept.write_for(&score).unwrap();
        assert_eq!(Sidecar::read_for(&score), Ok(Some(kept)));
        // Emptied, not deleted.
        empty.write_for(&score).unwrap();
        assert_eq!(Sidecar::read_for(&score), Ok(Some(empty)));
        std::fs::write(path_for(&score), "not json").unwrap();
        assert!(
            Sidecar::read_for(&score)
                .unwrap_err()
                .contains("song.gp.oxg can't be used")
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_order_of_a_track_s_effects_is_kept_when_set() {
        let mut ordered = entry("Lead", &[("oxiguitar.nam", "{}")]);
        ordered.effects = vec!["oxiguitar.eq".into(), "oxiguitar.nam".into()];
        let s = Sidecar {
            tracks: vec![ordered.clone(), entry("Bass", &[])],
            ..Default::default()
        };
        let text = s.to_text();
        assert_eq!(text.matches("\"effects\"").count(), 1, "{text}");
        assert_eq!(Sidecar::parse(&text).unwrap(), s);
        assert_eq!(s.settle(&["Lead"])[0], ordered);
        // An order alone is worth keeping.
        let only = Sidecar {
            tracks: vec![TrackEntry {
                plugins: BTreeMap::new(),
                ..ordered
            }],
            ..Default::default()
        };
        assert!(!only.is_empty());
        // What isn't a plugin id is left out, and so is a second mention.
        let odd = r#"{"oxiguitar": 1, "tracks": [{"name": "A", "effects": ["b", 3, "a", "b"]}]}"#;
        assert_eq!(Sidecar::parse(odd).unwrap().tracks[0].effects, ["b", "a"]);
    }

    #[test]
    fn played_chords_are_kept_only_when_on() {
        let mut on = entry("Rhythm", &[]);
        on.chords = true;
        let s = Sidecar {
            tracks: vec![on.clone(), entry("Lead", &[])],
            ..Default::default()
        };
        let text = s.to_text();
        assert_eq!(text.matches("\"chords\": true").count(), 1, "{text}");
        assert_eq!(Sidecar::parse(&text).unwrap(), s);
        assert!(!s.is_empty());
        assert_eq!(s.settle(&["Rhythm"])[0], on);
        let odd = r#"{"oxiguitar": 1, "tracks": [{"name": "A", "chords": "yes"}]}"#;
        assert!(!Sidecar::parse(odd).unwrap().tracks[0].chords);
    }

    #[test]
    fn chords_from_round_trip() {
        let mut track = entry("Lead", &[]);
        track.chords_from = Some(1);
        let s = Sidecar {
            tracks: vec![track.clone(), entry("Rhythm", &[])],
            ..Default::default()
        };
        let text = s.to_text();
        assert!(text.contains("\"chords_from\": 1"), "{text}");
        assert_eq!(Sidecar::parse(&text).unwrap(), s);
        assert!(!s.is_empty());
        // None should be omitted from output.
        let none = Sidecar {
            tracks: vec![entry("Lead", &[])],
            ..Default::default()
        };
        let text2 = none.to_text();
        assert!(!text2.contains("\"chords_from\""), "{text2}");
        // Missing field should parse as None.
        let missing = r#"{"oxiguitar": 1, "tracks": [{"name": "A"}]}"#;
        assert_eq!(Sidecar::parse(missing).unwrap().tracks[0].chords_from, None);
    }

    #[test]
    fn the_instrument_chosen_for_a_track_round_trips_and_a_broken_one_is_none() {
        let mut track = entry("Lead", &[]);
        track.instrument = Some(("me.daw".into(), "midi-out".into()));
        let s = Sidecar {
            tracks: vec![track, entry("Rhythm", &[])],
            ..Default::default()
        };
        let text = s.to_text();
        assert!(text.contains("\"instrument\""), "{text}");
        assert_eq!(Sidecar::parse(&text).unwrap(), s);
        assert!(!s.is_empty());
        // The first installed instrument (none chosen) writes nothing.
        let none = Sidecar {
            tracks: vec![entry("Lead", &[])],
            ..Default::default()
        };
        assert!(!none.to_text().contains("\"instrument\""));
        assert!(none.is_empty());
        // Half an instrument, or not an object, is no choice.
        for odd in [
            r#"{"oxiguitar": 1, "tracks": [{"name": "A", "instrument": {"plugin": "me.daw"}}]}"#,
            r#"{"oxiguitar": 1, "tracks": [{"name": "A", "instrument": "midi-out"}]}"#,
        ] {
            assert_eq!(Sidecar::parse(odd).unwrap().tracks[0].instrument, None);
        }
    }

    fn colours(all: Vec<Option<Color>>, track: Option<(&str, Vec<Option<Color>>)>) -> BarColours {
        BarColours {
            all,
            tracks: track.into_iter().map(|(n, v)| (n.to_owned(), v)).collect(),
        }
    }

    const ORANGE: Color = Color {
        r: 255,
        g: 128,
        b: 0,
    };

    #[test]
    fn bar_colours_and_fills_round_trip() {
        let s = Sidecar {
            tracks: vec![entry("Lead", &[])],
            lines: colours(vec![None, Some(ORANGE), None], None),
            fills: colours(vec![], Some(("Lead", vec![None, Some(ORANGE)]))),
            ..Default::default()
        };
        let text = s.to_text();
        assert!(text.contains("\"bar_colors\""), "{text}");
        assert!(text.contains("\"track_bar_fills\""), "{text}");
        assert!(!text.contains("\"bar_fills\""), "nothing to write: {text}");
        assert!(!s.is_empty());
        assert_eq!(Sidecar::parse(&text).unwrap(), s);
    }

    #[test]
    fn colours_without_any_are_left_out() {
        let s = Sidecar {
            tracks: vec![entry("Lead", &[])],
            lines: colours(vec![None, None], Some(("Lead", vec![None]))),
            ..Default::default()
        };
        let text = s.to_text();
        assert!(!text.contains("bar_colors"), "{text}");
        assert!(s.is_empty());
    }

    #[test]
    fn colours_as_earlier_versions_wrote_them_are_read() {
        let text = r#"{"oxiguitar": 1, "tracks": [{"name": "A"}],
            "bar_colors": [null, {"r": 1, "g": 2, "b": 3}, "junk"],
            "track_bar_colors": {"A": [null, null, {"r": 68, "g": 136, "b": 255}]}}"#;
        let s = Sidecar::parse(text).unwrap();
        assert_eq!(
            s.lines.all,
            vec![None, Some(Color { r: 1, g: 2, b: 3 }), None]
        );
        assert_eq!(
            s.lines.tracks["A"],
            vec![
                None,
                None,
                Some(Color {
                    r: 68,
                    g: 136,
                    b: 255
                })
            ]
        );
        assert!(s.fills.is_empty());
    }

    #[test]
    fn missing_colour_fields_parse_as_empty() {
        let text = r#"{"oxiguitar": 1, "tracks": [{"name": "A"}]}"#;
        let s = Sidecar::parse(text).unwrap();
        assert!(s.lines.is_empty() && s.fills.is_empty());
    }
}
