// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! Where a tool works: the `where` option, or the caller's caret and
//! selection.
//!
//! Numbers count from 1 here, as people count tracks, bars, beats, voices
//! and strings, and as the app shows them; the editor counts from 0.
//! Tracks are named by number or by name (case aside), so "Rhythm Guitar"
//! is as good as 2.
//!
//! The rule: when `where` names a track or bars, those are the places
//! (the caret's track when it names only bars, every bar when it names
//! only a track); otherwise the selection, or the caret's beat when
//! nothing is selected. Either way, `voice` keeps one voice and `strings`,
//! `frets` and `pitches` keep the beats with matching notes, and those
//! notes alone.

use oxiguitar_edit::{Caret, Selection};
use oxiguitar_model::{Beat, NotePlace, Score, Staff};
use serde_json::{Map, Value, json};

use crate::At;
use crate::opts::{Opts, int};

/// The keys of the `where` option.
const KEYS: &[&str] = &[
    "track", "bars", "beats", "voice", "strings", "frets", "pitches",
];

/// The JSON Schema of a track: its number or its name.
pub fn track_schema(what: &str) -> Value {
    json!({
        "oneOf": [
            {"type": "integer", "minimum": 1},
            {"type": "string", "minLength": 1}
        ],
        "description": format!("{what}: its number, from 1, or its name; \"all\" for every track")
    })
}

/// The JSON Schema of the `where` option.
pub fn schema() -> Value {
    let range = |what: &str| {
        json!({
            "oneOf": [
                {"type": "integer", "minimum": 1},
                {"type": "array", "items": {"type": "integer", "minimum": 1}, "minItems": 2, "maxItems": 2}
            ],
            "description": what
        })
    };
    json!({
        "type": "object",
        "description": "Where to work. Absent: the selection, or the caret's beat when nothing is selected. With a track or bars: those (the caret's track when only bars are given, every bar when only a track is given). voice, strings, frets and pitches narrow either down to the matching beats and notes.",
        "properties": {
            "track": track_schema("The track"),
            "bars": range("A bar, or the first and last bars, from 1"),
            "beats": range("A beat, or the first beat of the first bar and the last beat of the last bar, from 1, counted in each voice"),
            "voice": {"type": "integer", "minimum": 1, "maximum": 4, "description": "Only this voice; every voice when absent and a track or bars are given"},
            "strings": {"type": "array", "items": {"type": "integer", "minimum": 1}, "description": "Only notes on these strings, from 1, the highest"},
            "frets": {"type": "array", "items": {"type": "integer", "minimum": 0}, "description": "Only notes at these frets (0 is an open string)"},
            "pitches": {"type": "array", "items": {"type": "string"}, "description": "Only notes of these pitches, as \"E2\" or \"C#4\""}
        },
        "additionalProperties": false
    })
}

/// The track `value` names: a number from 1 or a name.
pub fn track(score: &Score, value: &Value) -> Result<usize, String> {
    match value {
        Value::Number(_) => {
            let n = int(value, 1, score.tracks.len().max(1) as i64).map_err(|_| {
                format!(
                    "there is no track {value}: the song has {} track(s)",
                    score.tracks.len()
                )
            })?;
            Ok(n as usize - 1)
        }
        Value::String(name) => track_named(score, name),
        _ => Err("a track is its number, from 1, or its name".to_owned()),
    }
}

fn track_named(score: &Score, name: &str) -> Result<usize, String> {
    let name = name.trim();
    if let Ok(n) = name.parse::<usize>() {
        return track(score, &Value::from(n));
    }
    let found: Vec<usize> = (0..score.tracks.len())
        .filter(|&i| score.tracks[i].name.trim().eq_ignore_ascii_case(name))
        .collect();
    let found = if found.is_empty() {
        (0..score.tracks.len())
            .filter(|&i| score.tracks[i].short_name.trim().eq_ignore_ascii_case(name))
            .collect()
    } else {
        found
    };
    match found.as_slice() {
        [one] => Ok(*one),
        [] => Err(format!(
            "no track is named {name:?}; the tracks are {}",
            names(score)
        )),
        _ => Err(format!(
            "{} tracks are named {name:?}: name it by number ({})",
            found.len(),
            names(score)
        )),
    }
}

/// "1 \"Lead\", 2 \"Rhythm\"".
pub fn names(score: &Score) -> String {
    let all: Vec<String> = score
        .tracks
        .iter()
        .enumerate()
        .map(|(i, t)| format!("{} {:?}", i + 1, t.name))
        .collect();
    all.join(", ")
}

/// The tracks `value` names: one, or `"all"`.
pub(crate) fn tracks(score: &Score, value: &Value) -> Result<Vec<usize>, String> {
    if value
        .as_str()
        .is_some_and(|s| s.trim().eq_ignore_ascii_case("all"))
    {
        return Ok((0..score.tracks.len()).collect());
    }
    track(score, value).map(|t| vec![t])
}

/// A range from 1, as an option gives it: one number or two.
fn range(value: &Value, what: &str, last: usize, ordered: bool) -> Result<(usize, usize), String> {
    let one = |v: &Value| {
        int(v, 1, last.max(1) as i64)
            .map(|n| n as usize - 1)
            .map_err(|_| format!("{what} are 1 to {last}"))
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

/// The `where` option, read but not yet resolved against a score.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Where {
    track: Option<Value>,
    bars: Option<Value>,
    beats: Option<Value>,
    voice: Option<usize>,
    strings: Vec<u8>,
    frets: Vec<u8>,
    pitches: Vec<u8>,
    /// Places for entering notes: a voice's end (where the next beat would
    /// be typed) counts as a beat, as the caret can stand there.
    entry: bool,
}

/// One beat to work on, with the notes on it that matched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Place {
    /// The beat (its string is the first matching note's, or 1).
    pub(crate) caret: Caret,
    /// The strings of the matching notes, on a staff with strings; on one
    /// without, empty.
    pub(crate) strings: Vec<u8>,
    /// The pitches of the matching notes written as pitches (drums, and
    /// staves without strings).
    pub(crate) keys: Vec<u8>,
    /// Whether the beat has matching notes (any note, without a filter).
    pub(crate) notes: bool,
}

impl Where {
    /// Reads `value`, the `where` option; absent, the caller's places.
    pub(crate) fn parse(value: Option<&Value>) -> Result<Where, String> {
        let Some(value) = value else {
            return Ok(Where::default());
        };
        let Value::Object(map) = value else {
            return Err(
                "\"where\" is an object, such as {\"track\": \"Rhythm\", \"bars\": [1, 8]}"
                    .to_owned(),
            );
        };
        let o = Opts::new(map, KEYS)?;
        let list = |key: &str, max: i64| -> Result<Vec<u8>, String> {
            match o.get(key) {
                None => Ok(Vec::new()),
                Some(Value::Array(items)) => items
                    .iter()
                    .map(|v| int(v, 0, max).map(|n| n as u8))
                    .collect::<Result<_, _>>()
                    .map_err(|why| format!("each of {key:?} {why}")),
                Some(_) => Err(format!("{key:?} is a list of numbers")),
            }
        };
        let strings = list("strings", 12)?;
        if strings.contains(&0) {
            return Err("strings count from 1, the highest".to_owned());
        }
        let pitches = match o.get("pitches") {
            None => Vec::new(),
            Some(Value::Array(items)) => items
                .iter()
                .map(|v| {
                    v.as_str()
                        .and_then(pitch)
                        .ok_or_else(|| format!("{v} is no pitch: write one as \"E2\" or \"C#4\""))
                })
                .collect::<Result<_, _>>()?,
            Some(_) => return Err("\"pitches\" is a list such as [\"E2\", \"A2\"]".to_owned()),
        };
        Ok(Where {
            track: o.get("track").cloned(),
            bars: o.get("bars").cloned(),
            beats: o.get("beats").cloned(),
            voice: o.int("voice", 1, 4)?.map(|v| v as usize - 1),
            strings,
            frets: list("frets", 99)?,
            pitches,
            entry: false,
        })
    }

    /// The same places, for entering notes ([`Where::entry`]).
    pub(crate) fn for_entry(mut self) -> Where {
        self.entry = true;
        self
    }

    /// Whether it names a track or bars rather than using the caller's
    /// places.
    pub(crate) fn names_places(&self) -> bool {
        self.track.is_some() || self.bars.is_some()
    }

    fn filters(&self) -> bool {
        !(self.strings.is_empty() && self.frets.is_empty() && self.pitches.is_empty())
    }

    /// The tracks it names (or the caret's, or the selection's).
    pub(crate) fn tracks(&self, score: &Score, at: At) -> Result<Vec<usize>, String> {
        match (&self.track, at.selection) {
            (Some(v), _) => tracks(score, v),
            (None, Some(Selection::Bars { tracks: (a, b), .. })) if !self.names_places() => {
                Ok((a..=b).collect())
            }
            _ => Ok(vec![at.caret.track]),
        }
    }

    /// The first and last bars it names (or the selection's, or the
    /// caret's).
    pub(crate) fn bars(&self, score: &Score, at: At) -> Result<(usize, usize), String> {
        let last = score.bar_count();
        if last == 0 {
            return Err("the song has no bars".to_owned());
        }
        match (&self.bars, self.track.is_some(), at.selection) {
            (Some(v), _, _) => range(v, "bars", last, true),
            (None, true, _) => Ok((0, last - 1)),
            (None, false, Some(Selection::Bars { bars, .. })) => Ok(bars),
            (None, false, Some(Selection::Beats { from, to, .. })) => Ok((from.0, to.0)),
            (None, false, None) => Ok((at.caret.bar, at.caret.bar)),
        }
    }

    /// Every beat it names, in score order (track, staff, voice, bar,
    /// beat), with the notes on each that match.
    pub(crate) fn places(&self, score: &Score, at: At) -> Result<Vec<Place>, String> {
        let mut out = Vec::new();
        // The caller's places, as the palette takes them.
        if !self.names_places() {
            match at.selection {
                None => {
                    let c = at.caret;
                    if self.voice.is_none_or(|v| v == c.voice) {
                        let only = (!self.filters()).then_some(c.string);
                        self.push(score, c, only, &mut out);
                    }
                    return Ok(out);
                }
                Some(Selection::Beats {
                    track,
                    staff,
                    voice,
                    from,
                    to,
                }) => {
                    if self.voice.is_none_or(|v| v == voice) {
                        self.walk(score, track, staff, voice, from, to, &mut out);
                    }
                    return Ok(out);
                }
                Some(Selection::Bars { .. }) => {}
            }
        }
        let (first, last) = self.bars(score, at)?;
        let beats = match &self.beats {
            None => None,
            Some(v) => Some(range(v, "beats", 256, false)?),
        };
        for track in self.tracks(score, at)? {
            let Some(t) = score.tracks.get(track) else {
                continue;
            };
            for staff in 0..t.staves.len() {
                for voice in 0..oxiguitar_edit::VOICES {
                    if self.voice.is_some_and(|v| v != voice) {
                        continue;
                    }
                    let from = (first, beats.map_or(0, |b| b.0));
                    let to = (last, beats.map_or(usize::MAX, |b| b.1));
                    self.walk(score, track, staff, voice, from, to, &mut out);
                }
            }
        }
        Ok(out)
    }

    /// The beats of one voice from `from` to `to`, (bar, beat) each.
    #[allow(clippy::too_many_arguments)]
    fn walk(
        &self,
        score: &Score,
        track: usize,
        staff: usize,
        voice: usize,
        from: (usize, usize),
        to: (usize, usize),
        out: &mut Vec<Place>,
    ) {
        let Some(st) = score.tracks.get(track).and_then(|t| t.staves.get(staff)) else {
            return;
        };
        for bar in from.0..=to.0.min(st.bars.len().saturating_sub(1)) {
            let Some(v) = st.bars.get(bar).and_then(|b| b.voices.get(voice)) else {
                continue;
            };
            let start = if bar == from.0 { from.1 } else { 0 };
            let end = if bar == to.0 { to.1 } else { usize::MAX };
            // Entering, a beat named past the last is the voice's end, and
            // an empty voice has its end as its one place.
            let last = match (self.entry, self.beats.is_some()) {
                (true, true) => v.beats.len(),
                (true, false) if v.beats.is_empty() => 0,
                _ if v.beats.is_empty() => continue,
                _ => v.beats.len() - 1,
            };
            for beat in start..=end.min(last) {
                let caret = Caret {
                    track,
                    staff,
                    voice,
                    bar,
                    beat,
                    string: 1,
                };
                self.push(score, caret, None, out);
            }
        }
    }

    /// The beat at `caret` with its matching notes (`only`: just the note
    /// on that string, the caret's own), when it passes the filters.
    fn push(&self, score: &Score, caret: Caret, only: Option<u8>, out: &mut Vec<Place>) {
        let Some(st) = score
            .tracks
            .get(caret.track)
            .and_then(|t| t.staves.get(caret.staff))
        else {
            return;
        };
        let Some(voice) = caret.voice_in(score) else {
            return;
        };
        let Some(beat) = voice.beats.get(caret.beat) else {
            if self.entry && caret.beat == voice.beats.len() && !self.filters() {
                out.push(Place {
                    caret,
                    strings: Vec::new(),
                    keys: Vec::new(),
                    notes: false,
                });
            }
            return;
        };
        let strings: Vec<u8> = beat
            .notes
            .iter()
            .filter(|n| self.matches(st, n.place))
            .filter_map(|n| n.string())
            .filter(|s| only.is_none_or(|o| o == *s))
            .collect();
        let keys: Vec<u8> = beat
            .notes
            .iter()
            .filter(|n| self.matches(st, n.place))
            .filter_map(|n| match n.place {
                NotePlace::Pitched(p) => Some(p.0),
                NotePlace::Fretted { .. } => None,
            })
            .collect();
        let notes = if st.string_count() > 0 {
            !strings.is_empty()
        } else {
            !keys.is_empty()
        };
        if self.filters() && !notes {
            return;
        }
        let strings = if st.string_count() > 0 {
            strings
        } else {
            Vec::new()
        };
        let string = match (only, strings.first()) {
            (Some(o), _) => o,
            (None, Some(s)) => *s,
            (None, None) => 1,
        };
        out.push(Place {
            caret: Caret { string, ..caret },
            strings,
            keys,
            notes,
        });
    }

    fn matches(&self, staff: &Staff, place: NotePlace) -> bool {
        let (string, fret, pitch) = match place {
            NotePlace::Fretted { string, fret } => (
                Some(string),
                Some(fret),
                staff.pitch_of(string, fret).map(|p| p.0),
            ),
            NotePlace::Pitched(p) => (None, None, Some(p.0)),
        };
        let keep =
            |list: &[u8], v: Option<u8>| list.is_empty() || v.is_some_and(|v| list.contains(&v));
        keep(&self.strings, string) && keep(&self.frets, fret) && keep(&self.pitches, pitch)
    }
}

/// The beat a place names.
pub(crate) fn beat_at(score: &Score, c: Caret) -> Option<&Beat> {
    c.voice_in(score).and_then(|v| v.beats.get(c.beat))
}

/// A pitch named as "E2", "C#4", "Bb3" (scientific pitch notation, middle
/// C is C4).
pub fn pitch(name: &str) -> Option<u8> {
    let name = name.trim();
    let mut chars = name.chars();
    let step = match chars.next()?.to_ascii_uppercase() {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let rest = chars.as_str();
    let (alter, octave) = match rest.chars().next()? {
        '#' | '\u{266F}' => (1, &rest[rest.chars().next()?.len_utf8()..]),
        'b' | '\u{266D}' => (-1, &rest[rest.chars().next()?.len_utf8()..]),
        _ => (0, rest),
    };
    let octave: i32 = octave.parse().ok()?;
    let midi = (octave + 1) * 12 + step + alter;
    u8::try_from(midi).ok().filter(|m| *m <= 127)
}

/// A map's `where`, read.
pub(crate) fn of(map: &Map<String, Value>) -> Result<Where, String> {
    Where::parse(map.get("where"))
}
