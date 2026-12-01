// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The `bar` tool: inserting, appending, deleting and clearing bars, and
//! what the Bar tab sets ([`Command::Bar`]).
//!
//! On a run of bars each value goes where a person would put it: time and
//! key signature, clef, tempo, triplet feel, section, directions and an
//! opening repeat at the first bar (the first four hold until the next
//! change); a closing repeat and a double bar line at the last; alternate
//! endings and free time on every bar.

use oxiguitar_edit::{BarState, Caret, Command, Selection};
use oxiguitar_model::{Clef, Direction, KeyMode, KeySignature, Marker, TimeSignature, TripletFeel};
use serde_json::{Map, Value, json};

use crate::opts::Opts;
use crate::target::{self, Where};
use crate::{At, Session};

const ACTIONS: &[&str] = &["set", "insert", "append", "delete", "clear"];

const CLEFS: &[&str] = &[
    "treble",
    "treble-8vb",
    "bass",
    "bass-8vb",
    "alto",
    "tenor",
    "neutral",
];
const FEELS: &[&str] = &[
    "none",
    "triplet-8th",
    "triplet-16th",
    "dotted-8th",
    "dotted-16th",
    "scottish-8th",
    "scottish-16th",
];
const DIRECTIONS: &[&str] = &[
    "segno",
    "segno-segno",
    "coda",
    "double-coda",
    "fine",
    "to-coda",
    "to-double-coda",
    "da-capo",
    "da-capo-al-coda",
    "da-capo-al-double-coda",
    "da-capo-al-fine",
    "dal-segno",
    "dal-segno-al-coda",
    "dal-segno-al-double-coda",
    "dal-segno-al-fine",
    "dal-segno-segno",
    "dal-segno-segno-al-coda",
    "dal-segno-segno-al-double-coda",
    "dal-segno-segno-al-fine",
];

const FIELDS: &[&str] = &[
    "time",
    "key",
    "clef",
    "tempo",
    "triplet_feel",
    "repeat_start",
    "repeat_end",
    "alternate_endings",
    "directions",
    "section",
    "double_bar",
    "free_time",
];

pub(crate) fn schema() -> Value {
    json!({
        "type": "object",
        "description": "On a run of bars: time, key, clef, tempo, triplet feel, section, directions and repeat_start go on the first bar; repeat_end and double_bar on the last; alternate_endings and free_time on every bar.",
        "properties": {
            "action": {"type": "string", "enum": ACTIONS, "default": "set",
                "description": "set: the values given; insert: count bars before the first bar; append: count bars at the end; delete: the bars, from every track; clear: empty the bars of the tracks given"},
            "where": target::schema(),
            "count": {"type": "integer", "minimum": 1, "maximum": 256, "default": 1, "description": "How many bars insert and append add"},
            "time": {"type": "string", "description": "Time signature, such as \"3/4\""},
            "key": {"type": "string", "description": "Key signature, such as \"G major\", \"Bb major\" or \"E minor\""},
            "clef": {"type": "string", "enum": CLEFS, "description": "The clef of the tracks' staves"},
            "tempo": {"type": "number", "minimum": 10, "maximum": 999, "description": "Quarter notes a minute"},
            "triplet_feel": {"type": "string", "enum": FEELS},
            "repeat_start": {"type": "boolean"},
            "repeat_end": {"type": "integer", "minimum": 0, "maximum": 99, "description": "How many times the repeat plays in all (2 for an ordinary repeat); 0 for none"},
            "alternate_endings": {"type": "array", "items": {"type": "integer", "minimum": 1, "maximum": 16}, "description": "The endings these bars belong to; empty for none"},
            "directions": {"type": "array", "items": {"type": "string", "enum": DIRECTIONS}, "description": "The bar's directions; empty for none"},
            "section": {"type": "string", "description": "The section the bar starts, such as \"Chorus\"; empty for none"},
            "double_bar": {"type": "boolean"},
            "free_time": {"type": "boolean"}
        },
        "additionalProperties": false
    })
}

/// What to do.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Job {
    action: usize,
    count: usize,
    place: Where,
    set: Set,
}

/// The Bar tab's values given.
#[derive(Clone, Debug, Default, PartialEq)]
struct Set {
    time: Option<TimeSignature>,
    key: Option<KeySignature>,
    clef: Option<Clef>,
    tempo: Option<f64>,
    feel: Option<TripletFeel>,
    repeat_start: Option<bool>,
    repeat_end: Option<Option<u8>>,
    endings: Option<u16>,
    directions: Option<Vec<Direction>>,
    section: Option<String>,
    double_bar: Option<bool>,
    free_time: Option<bool>,
}

impl Job {
    pub(crate) fn parse(map: &Map<String, Value>) -> Result<Job, String> {
        let keys: Vec<&str> = ["action", "where", "count"]
            .into_iter()
            .chain(FIELDS.iter().copied())
            .collect();
        let o = Opts::new(map, &keys)?;
        let action = o.choice("action", ACTIONS)?.unwrap_or(0);
        let sets = o.any(FIELDS);
        if action == 0 && !sets {
            return Err(format!("bar needs something to set: {}", FIELDS.join(", ")));
        }
        if action != 0 && sets {
            return Err(format!(
                "{:?} sets nothing: set values with action \"set\"",
                ACTIONS[action]
            ));
        }
        Ok(Job {
            action,
            count: o.int("count", 1, 256)?.unwrap_or(1) as usize,
            place: target::of(map)?,
            set: Set::read(&o)?,
        })
    }

    pub(crate) fn run(&self, session: &mut Session, at: At) -> Result<String, String> {
        let (first, last) = self.place.bars(&session.score, at)?;
        let tracks = self.place.tracks(&session.score, at)?;
        let track = tracks.first().copied().unwrap_or(at.caret.track);
        let start = Caret::at_start(&session.score, track).ok_or("the song has no such track")?;
        let caret = |bar| Caret { bar, ..start };
        match ACTIONS[self.action] {
            "set" => {
                self.set.apply(session, &tracks, first, last)?;
                Ok("Bar Properties".to_owned())
            }
            "insert" => {
                for _ in 0..self.count {
                    session.apply(caret(first), None, Command::InsertBar);
                }
                Ok("Insert Bar".to_owned())
            }
            "append" => {
                for _ in 0..self.count {
                    let end = session.score.bar_count().saturating_sub(1);
                    session.apply(caret(end), None, Command::AppendBar);
                }
                Ok("Append Bar".to_owned())
            }
            "delete" => {
                if last + 1 - first >= session.score.bar_count() {
                    return Err("a song keeps at least one bar: delete fewer".to_owned());
                }
                let selection = Selection::Bars {
                    tracks: (track, track),
                    bars: (first, last),
                };
                session.apply(caret(first), Some(selection), Command::DeleteBars);
                Ok("Delete Bars".to_owned())
            }
            _ => {
                for &t in &tracks {
                    let staves = session.score.tracks.get(t).map_or(0, |t| t.staves.len());
                    for staff in 0..staves {
                        for bar in first..=last {
                            let Some(c) = Caret::at_start(&session.score, t) else {
                                continue;
                            };
                            session.apply(Caret { staff, bar, ..c }, None, Command::ClearBar);
                        }
                    }
                }
                Ok("Clear Bar".to_owned())
            }
        }
    }
}

impl Set {
    fn read(o: &Opts<'_>) -> Result<Set, String> {
        let time = o.text("time")?.map(time).transpose()?;
        let key = o.text("key")?.map(key).transpose()?;
        let endings = match o.get("alternate_endings") {
            None => None,
            Some(Value::Array(list)) => {
                let mut bits = 0u16;
                for v in list {
                    let n =
                        crate::opts::int(v, 1, 16).map_err(|why| format!("each ending {why}"))?;
                    bits |= 1 << (n - 1);
                }
                Some(bits)
            }
            Some(_) => return Err("\"alternate_endings\" is a list such as [1, 2]".to_owned()),
        };
        let directions = match o.get("directions") {
            None => None,
            Some(Value::Array(list)) => Some(
                list.iter()
                    .map(|v| {
                        v.as_str()
                            .and_then(|s| {
                                DIRECTIONS
                                    .iter()
                                    .position(|d| d.eq_ignore_ascii_case(s.trim()))
                            })
                            .and_then(direction)
                            .ok_or_else(|| {
                                format!("{v} is no direction; they are {}", DIRECTIONS.join(", "))
                            })
                    })
                    .collect::<Result<_, _>>()?,
            ),
            Some(_) => return Err("\"directions\" is a list such as [\"segno\"]".to_owned()),
        };
        Ok(Set {
            time,
            key,
            clef: o.choice("clef", CLEFS)?.map(|i| {
                [
                    Clef::Treble,
                    Clef::Treble8vb,
                    Clef::Bass,
                    Clef::Bass8vb,
                    Clef::Alto,
                    Clef::Tenor,
                    Clef::Neutral,
                ][i]
            }),
            tempo: o.number("tempo", 10.0, 999.0)?,
            feel: o.choice("triplet_feel", FEELS)?.map(|i| {
                [
                    TripletFeel::None,
                    TripletFeel::Triplet8th,
                    TripletFeel::Triplet16th,
                    TripletFeel::Dotted8th,
                    TripletFeel::Dotted16th,
                    TripletFeel::Scottish8th,
                    TripletFeel::Scottish16th,
                ][i]
            }),
            repeat_start: o.bool("repeat_start")?,
            repeat_end: o
                .int("repeat_end", 0, 99)?
                .map(|n| (n >= 2).then_some(n as u8)),
            endings,
            directions,
            section: o.text("section")?.map(|s| s.trim().to_owned()),
            double_bar: o.bool("double_bar")?,
            free_time: o.bool("free_time")?,
        })
    }

    /// Each value on its bar (see the module), one Bar tab change a bar,
    /// on each track's staves for the clef.
    fn apply(
        &self,
        session: &mut Session,
        tracks: &[usize],
        first: usize,
        last: usize,
    ) -> Result<(), String> {
        let track = tracks.first().copied().unwrap_or(0);
        for bar in first..=last {
            let staves: Vec<(usize, usize)> = if self.clef.is_some() && bar == first {
                tracks
                    .iter()
                    .flat_map(|&t| {
                        let n = session.score.tracks.get(t).map_or(0, |t| t.staves.len());
                        (0..n).map(move |s| (t, s))
                    })
                    .collect()
            } else {
                vec![(track, 0)]
            };
            for (t, staff) in staves {
                let Some(start) = Caret::at_start(&session.score, t) else {
                    continue;
                };
                let c = Caret {
                    staff,
                    bar,
                    ..start
                };
                // As Command::Bar reads the bar it compares against.
                let Some(now) =
                    BarState::at(&session.score, c, false, &std::collections::BTreeMap::new())
                else {
                    return Err(format!("there is no bar {}", bar + 1));
                };
                let mut to = now.clone();
                self.put(&mut to, bar == first, bar == last);
                if to != now {
                    session.apply(c, None, Command::Bar(Box::new(to)));
                }
            }
        }
        Ok(())
    }

    fn put(&self, s: &mut BarState, first: bool, last: bool) {
        if first {
            if let Some(v) = self.time {
                s.time_signature = v;
            }
            if let Some(v) = self.key {
                s.key_signature = v;
            }
            if let Some(v) = self.clef {
                s.clef = v;
            }
            if let Some(v) = self.tempo {
                s.tempo = v;
            }
            if let Some(v) = self.feel {
                s.triplet_feel = v;
            }
            if let Some(v) = &self.directions {
                s.directions.clone_from(v);
            }
            if let Some(v) = self.repeat_start {
                s.repeat_start = v;
            }
            if let Some(text) = &self.section {
                s.marker = (!text.is_empty()).then(|| Marker {
                    text: text.clone(),
                    ..s.marker.clone().unwrap_or_default()
                });
            }
        }
        if last {
            if let Some(v) = self.repeat_end {
                s.repeat_end = v;
            }
            if let Some(v) = self.double_bar {
                s.double_bar = v;
            }
        }
        if let Some(v) = self.endings {
            s.alternate_endings = v;
        }
        if let Some(v) = self.free_time {
            s.free_time = v;
        }
    }
}

fn time(text: &str) -> Result<TimeSignature, String> {
    let bad = || format!("{text:?} is no time signature: write one as \"3/4\"");
    let (n, d) = text.trim().split_once('/').ok_or_else(bad)?;
    let numerator: u8 = n
        .trim()
        .parse()
        .ok()
        .filter(|n| (1..=32).contains(n))
        .ok_or_else(bad)?;
    let denominator: u8 = d
        .trim()
        .parse()
        .ok()
        .filter(|d: &u8| [1, 2, 4, 8, 16, 32].contains(d))
        .ok_or_else(bad)?;
    Ok(TimeSignature {
        numerator,
        denominator,
    })
}

/// "G major", "Bb minor", "F#" (major).
fn key(text: &str) -> Result<KeySignature, String> {
    let bad = || format!("{text:?} is no key: write one as \"G major\" or \"E minor\"");
    let mut words = text.split_whitespace();
    let tonic = words.next().ok_or_else(bad)?;
    let mode = match words.next().map(str::to_ascii_lowercase).as_deref() {
        None | Some("major") => KeyMode::Major,
        Some("minor") => KeyMode::Minor,
        _ => return Err(bad()),
    };
    let mut chars = tonic.chars();
    let letter: i8 = match chars.next().map(|c| c.to_ascii_uppercase()) {
        Some('C') => 0,
        Some('D') => 2,
        Some('E') => 4,
        Some('F') => -1,
        Some('G') => 1,
        Some('A') => 3,
        Some('B') => 5,
        _ => return Err(bad()),
    };
    let alter: i8 = match chars.as_str() {
        "" => 0,
        "#" | "\u{266F}" => 7,
        "b" | "\u{266D}" => -7,
        _ => return Err(bad()),
    };
    let fifths = letter + alter - if mode == KeyMode::Minor { 3 } else { 0 };
    if !(-7..=7).contains(&fifths) {
        return Err(format!(
            "{text:?} has more than seven sharps or flats: name it another way"
        ));
    }
    Ok(KeySignature { fifths, mode })
}

fn direction(i: usize) -> Option<Direction> {
    use Direction as D;
    [
        D::Segno,
        D::SegnoSegno,
        D::Coda,
        D::DoubleCoda,
        D::Fine,
        D::ToCoda,
        D::ToDoubleCoda,
        D::DaCapo,
        D::DaCapoAlCoda,
        D::DaCapoAlDoubleCoda,
        D::DaCapoAlFine,
        D::DalSegno,
        D::DalSegnoAlCoda,
        D::DalSegnoAlDoubleCoda,
        D::DalSegnoAlFine,
        D::DalSegnoSegno,
        D::DalSegnoSegnoAlCoda,
        D::DalSegnoSegnoAlDoubleCoda,
        D::DalSegnoSegnoAlFine,
    ]
    .get(i)
    .copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_and_times_read_as_people_write_them() {
        let k = |t| key(t).unwrap();
        assert_eq!(k("G major").fifths, 1);
        assert_eq!(k("E minor").fifths, 1);
        assert_eq!(k("Bb").fifths, -2);
        assert_eq!(k("F# minor").fifths, 3);
        assert_eq!(k("D minor").mode, KeyMode::Minor);
        assert!(key("H major").is_err());
        assert!(key("Fb minor").is_err());
        assert_eq!(
            time("6/8").unwrap(),
            TimeSignature {
                numerator: 6,
                denominator: 8
            }
        );
        assert!(time("3/5").is_err());
    }
}
