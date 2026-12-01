// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! Helpers for a plugin's automation tools (interface 3.2): naming places
//! the way the core's own tools name them, so a caller learns one way.
//!
//! Numbers count from 1, as people count tracks, bars, beats and voices; a
//! track is named by number, by name (letter case aside) or as `"all"`. A
//! `where` option holds `track`, `bars` (one number, or the first and the
//! last), `beats` (the first beat of the first bar and the last beat of
//! the last) and `voice`; without a track or bars it means the selection.
//! Mistakes are sentences a caller can act on.

use serde_json::{Map, Value, json};

use crate::Selection;
use crate::score::Score;

/// The JSON Schema of a track option: a number from 1, a name, or
/// `"all"` when `all` (for tools that work on several).
pub fn track_schema(all: bool) -> Value {
    json!({
        "type": ["integer", "string"],
        "description": if all {
            "The track: its number from 1, its name, or \"all\"; the caret's when absent"
        } else {
            "The track: its number from 1 or its name; the caret's when absent"
        }
    })
}

/// The JSON Schema of a `where` option.
pub fn where_schema() -> Value {
    let range = |what: &str| {
        json!({
            "type": ["integer", "array"], "items": {"type": "integer", "minimum": 1},
            "minimum": 1, "minItems": 2, "maxItems": 2, "description": what
        })
    };
    json!({
        "type": "object",
        "description": "Where to work. Absent, or without track and bars: the selection, or the caret's beat when nothing is selected. With a track or bars: those (the caret's track when only bars are given, every bar when only a track is).",
        "properties": {
            "track": track_schema(true),
            "bars": range("A bar, or the first and last bars, from 1"),
            "beats": range("A beat, or the first beat of the first bar and the last of the last bar, from 1, counted in each voice"),
            "voice": {"type": "integer", "minimum": 1, "maximum": 4, "description": "Only this voice; every voice when absent"}
        },
        "additionalProperties": false
    })
}

/// "1 \"Lead\", 2 \"Bass\"": the tracks, for a sentence.
pub fn track_names(score: &Score) -> String {
    let all: Vec<String> = score
        .tracks
        .iter()
        .enumerate()
        .map(|(i, t)| format!("{} {:?}", i + 1, t.name))
        .collect();
    all.join(", ")
}

/// The track (from 0) `value` names: a number from 1, or a name (its full
/// name first, then its short name).
pub fn track(score: &Score, value: &Value) -> Result<usize, String> {
    let count = score.tracks.len();
    match value {
        Value::Number(n) => match n.as_u64() {
            Some(n @ 1..) if n as usize <= count => Ok(n as usize - 1),
            _ => Err(format!(
                "there is no track {n}: the tracks are {}",
                track_names(score)
            )),
        },
        Value::String(name) => {
            let name = name.trim();
            if let Ok(n) = name.parse::<u64>() {
                return track(score, &json!(n));
            }
            let named = |short: bool| -> Vec<usize> {
                (0..count)
                    .filter(|&i| {
                        let t = &score.tracks[i];
                        let n = if short { &t.short_name } else { &t.name };
                        n.trim().eq_ignore_ascii_case(name)
                    })
                    .collect()
            };
            let mut found = named(false);
            if found.is_empty() {
                found = named(true);
            }
            match found.as_slice() {
                [one] => Ok(*one),
                [] => Err(format!(
                    "no track is named {name:?}; the tracks are {}",
                    track_names(score)
                )),
                many => Err(format!(
                    "{} tracks are named {name:?}: name it by number ({})",
                    many.len(),
                    track_names(score)
                )),
            }
        }
        _ => Err("a track is its number, from 1, or its name".to_owned()),
    }
}

/// The caret's track, or the selection's first.
pub fn selected_track(selection: Selection) -> usize {
    match selection {
        Selection::Caret { track, .. } | Selection::Beats { track, .. } => track as usize,
        Selection::Bars { first_track, .. } => first_track as usize,
    }
}

/// The tracks (from 0) `value` names: one, or every one for `"all"`;
/// absent, the selection's.
pub fn tracks(
    score: &Score,
    value: Option<&Value>,
    selection: Option<Selection>,
) -> Result<Vec<usize>, String> {
    match value {
        Some(Value::String(s)) if s.trim().eq_ignore_ascii_case("all") => {
            Ok((0..score.tracks.len()).collect())
        }
        Some(v) => track(score, v).map(|t| vec![t]),
        None => selection
            .map(|s| vec![selected_track(s)])
            .ok_or_else(|| "no score is open".to_owned()),
    }
}

/// A beat, from 0: track, staff, voice, bar, beat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BeatPlace {
    /// The track.
    pub track: usize,
    /// The staff in the track.
    pub staff: usize,
    /// The voice, 0 to 3.
    pub voice: usize,
    /// The bar.
    pub bar: usize,
    /// The beat in its voice.
    pub beat: usize,
}

/// A `where` option, read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Where {
    track: Option<Value>,
    bars: Option<Value>,
    beats: Option<Value>,
    voice: Option<usize>,
}

/// A number or a pair, from 1, as a range from 0 within `1..=last`.
fn range(value: &Value, what: &str, last: usize, ordered: bool) -> Result<(usize, usize), String> {
    let one = |v: &Value| match v.as_u64() {
        Some(n @ 1..) if n as usize <= last => Ok(n as usize - 1),
        _ => Err(format!("{what} are 1 to {last}")),
    };
    match value {
        Value::Array(pair) => match pair.as_slice() {
            [a, b] => {
                let (a, b) = (one(a)?, one(b)?);
                // Bars in either order; beats are the first bar's and the
                // last bar's, so they keep theirs.
                Ok(if ordered {
                    (a.min(b), a.max(b))
                } else {
                    (a, b)
                })
            }
            _ => Err(format!("{what} are one number or two")),
        },
        v => one(v).map(|n| (n, n)),
    }
}

impl Where {
    /// The `where` key of `options`, read; absent, the selection.
    pub fn of(options: &Map<String, Value>) -> Result<Where, String> {
        let Some(value) = options.get("where") else {
            return Ok(Where::default());
        };
        let Value::Object(map) = value else {
            return Err(
                "\"where\" is an object, such as {\"track\": \"Rhythm\", \"bars\": [1, 8]}"
                    .to_owned(),
            );
        };
        const KEYS: [&str; 4] = ["track", "bars", "beats", "voice"];
        if let Some(k) = map.keys().find(|k| !KEYS.contains(&k.as_str())) {
            return Err(format!(
                "\"where\" has no {k:?}; it takes {}",
                KEYS.join(", ")
            ));
        }
        let voice = match map.get("voice") {
            None => None,
            Some(v) => match v.as_u64() {
                Some(n @ 1..=4) => Some(n as usize - 1),
                _ => return Err("a voice is 1 to 4".to_owned()),
            },
        };
        Ok(Where {
            track: map.get("track").cloned(),
            bars: map.get("bars").cloned(),
            beats: map.get("beats").cloned(),
            voice,
        })
    }

    /// Every beat it names in `score`, in score order (track, staff,
    /// voice, bar, beat).
    pub fn beats(
        &self,
        score: &Score,
        selection: Option<Selection>,
    ) -> Result<Vec<BeatPlace>, String> {
        let selection = selection.ok_or("no score is open")?;
        let last_bar = score.master_bars.len();
        if last_bar == 0 {
            return Err("the song has no bars".to_owned());
        }
        let mut out = Vec::new();
        if self.track.is_none() && self.bars.is_none() {
            match selection {
                Selection::Caret {
                    track,
                    staff,
                    voice,
                    bar,
                    beat,
                    ..
                } => {
                    if self.voice.is_none_or(|v| v == voice as usize) {
                        let at = (bar as usize, beat as usize);
                        self.walk(score, (track, staff, voice), at, at, &mut out);
                    }
                    return Ok(out);
                }
                Selection::Beats {
                    track,
                    staff,
                    voice,
                    from,
                    to,
                } => {
                    if self.voice.is_none_or(|v| v == voice as usize) {
                        let from = (from.bar as usize, from.beat as usize);
                        let to = (to.bar as usize, to.beat as usize);
                        self.walk(score, (track, staff, voice), from, to, &mut out);
                    }
                    return Ok(out);
                }
                Selection::Bars { .. } => {}
            }
        }
        let (first, last) = match (&self.bars, &self.track, selection) {
            (Some(v), _, _) => range(v, "bars", last_bar, true)?,
            (None, Some(_), _) => (0, last_bar - 1),
            (
                None,
                None,
                Selection::Bars {
                    first_bar,
                    last_bar,
                    ..
                },
            ) => (first_bar as usize, last_bar as usize),
            (None, None, s) => {
                let b = match s {
                    Selection::Caret { bar, .. } => bar as usize,
                    Selection::Beats { from, .. } => from.bar as usize,
                    Selection::Bars { first_bar, .. } => first_bar as usize,
                };
                (b, b)
            }
        };
        let beats = self
            .beats
            .as_ref()
            .map(|v| range(v, "beats", 256, false))
            .transpose()?;
        let tracks = match (&self.track, selection) {
            (Some(v), _) => tracks(score, Some(v), None)?,
            (
                None,
                Selection::Bars {
                    first_track,
                    last_track,
                    ..
                },
            ) if self.bars.is_none() => (first_track as usize..=last_track as usize).collect(),
            (None, s) => vec![selected_track(s)],
        };
        for track in tracks {
            let staves = score.tracks.get(track).map_or(0, |t| t.staves.len());
            for staff in 0..staves {
                for voice in 0..4 {
                    if self.voice.is_some_and(|v| v != voice) {
                        continue;
                    }
                    let from = (first, beats.map_or(0, |b| b.0));
                    let to = (last, beats.map_or(usize::MAX, |b| b.1));
                    let at = (track as u32, staff as u32, voice as u32);
                    self.walk(score, at, from, to, &mut out);
                }
            }
        }
        Ok(out)
    }

    fn walk(
        &self,
        score: &Score,
        (track, staff, voice): (u32, u32, u32),
        from: (usize, usize),
        to: (usize, usize),
        out: &mut Vec<BeatPlace>,
    ) {
        let (track, staff, voice) = (track as usize, staff as usize, voice as usize);
        let Some(st) = score.tracks.get(track).and_then(|t| t.staves.get(staff)) else {
            return;
        };
        for bar in from.0..=to.0 {
            let Some(v) = st.bars.get(bar).and_then(|b| b.voices.get(voice)) else {
                continue;
            };
            let start = if bar == from.0 { from.1 } else { 0 };
            let end = if bar == to.0 { to.1 } else { usize::MAX };
            let end = end.min(v.beats.len().saturating_sub(1));
            if v.beats.is_empty() {
                continue;
            }
            out.extend((start..=end).map(|beat| BeatPlace {
                track,
                staff,
                voice,
                bar,
                beat,
            }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Position;
    use crate::score::{Bar, Beat, MasterBar, Staff, Track, Voice};

    fn song() -> Score {
        let bar = || Bar {
            voices: vec![Voice {
                beats: vec![Beat::default(); 4],
            }],
            ..Bar::default()
        };
        let track = |name: &str| Track {
            name: name.into(),
            staves: vec![Staff {
                bars: vec![bar(), bar(), bar()],
                ..Staff::default()
            }],
            ..Track::default()
        };
        Score {
            master_bars: vec![MasterBar::default(); 3],
            tracks: vec![track("Lead"), track("Rhythm")],
            ..Score::default()
        }
    }

    fn caret() -> Option<Selection> {
        Some(Selection::Caret {
            track: 1,
            staff: 0,
            voice: 0,
            bar: 2,
            beat: 3,
            string: 1,
        })
    }

    #[test]
    fn tracks_by_number_name_or_all() {
        let s = song();
        assert_eq!(track(&s, &json!("rhythm")), Ok(1));
        assert_eq!(track(&s, &json!(1)), Ok(0));
        assert_eq!(track(&s, &json!("2")), Ok(1));
        assert!(
            track(&s, &json!("Bass"))
                .unwrap_err()
                .contains("1 \"Lead\", 2 \"Rhythm\"")
        );
        assert!(track(&s, &json!(3)).is_err());
        assert_eq!(tracks(&s, Some(&json!("ALL")), None), Ok(vec![0, 1]));
        assert_eq!(tracks(&s, None, caret()), Ok(vec![1]));
    }

    #[test]
    fn where_names_beats_or_falls_back_on_the_selection() {
        let s = song();
        let beats = |w: Value| {
            let map = json!({ "where": w }).as_object().unwrap().clone();
            Where::of(&map).unwrap().beats(&s, caret()).unwrap()
        };
        let here = Where::default().beats(&s, caret()).unwrap();
        assert_eq!(
            here,
            [BeatPlace {
                track: 1,
                staff: 0,
                voice: 0,
                bar: 2,
                beat: 3
            }]
        );
        assert_eq!(beats(json!({"track": "Lead"})).len(), 12);
        assert_eq!(beats(json!({"bars": [2, 3]})).len(), 8);
        let some = beats(json!({"track": 1, "bars": [1, 2], "beats": [3, 2]}));
        assert_eq!(some.len(), 4);
        assert_eq!((some[0].bar, some[0].beat), (0, 2));
        assert_eq!((some[3].bar, some[3].beat), (1, 1));
        let selected = Some(Selection::Beats {
            track: 0,
            staff: 0,
            voice: 0,
            from: Position { bar: 0, beat: 1 },
            to: Position { bar: 1, beat: 0 },
        });
        assert_eq!(Where::default().beats(&s, selected).unwrap().len(), 4);
        for bad in [
            json!({"bars": 9}),
            json!({"voice": 5}),
            json!({"tracks": 1}),
            json!(3),
        ] {
            let map = json!({ "where": bad }).as_object().unwrap().clone();
            let read = Where::of(&map).and_then(|w| w.beats(&s, caret()));
            assert!(read.is_err(), "{bad}");
        }
    }
}
