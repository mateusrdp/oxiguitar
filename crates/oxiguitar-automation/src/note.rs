// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The `note` tool: notes added as the keyboard enters them (a fret on a
//! string, a pitch, a drum), deleted, or changed as the Note tab changes
//! them (fret, fingers, bend). Note effects are the `palette` tool's.

use oxiguitar_edit::{Caret, Command, NoteChange};
use oxiguitar_model::{Bend, NotePlace, Pitch};
use serde_json::{Map, Value, json};

use crate::opts::Opts;
use crate::target::{self, Place, Where};
use crate::{At, Session};

const ACTIONS: &[&str] = &["set", "add", "delete"];
const FINGERS_RIGHT: &[&str] = &["p", "i", "m", "a", "c"];

pub(crate) fn schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "action": {"type": "string", "enum": ACTIONS, "default": "set",
                "description": "add: a note on each beat given (string and fret, a pitch, or a drum); delete: the matching notes; set: change the matching notes"},
            "where": target::schema(),
            "string": {"type": "integer", "minimum": 1, "maximum": 12, "description": "add: the string, from 1, the highest"},
            "fret": {"type": "integer", "minimum": 0, "maximum": 36, "description": "add: the fret on string; set: the matching notes' new fret, on their strings"},
            "pitch": {"type": "string", "description": "add: a pitch such as \"A3\", put at the lowest fret it can be played"},
            "drum": {"type": "integer", "minimum": 27, "maximum": 87, "description": "add, on a drum track: the General MIDI key (36 kick, 38 snare, 42 closed hi-hat)"},
            "left_finger": {"type": ["integer", "null"], "minimum": 0, "maximum": 4, "description": "set: left hand, 0 thumb to 4 little finger; null for none"},
            "right_finger": {"type": ["string", "null"], "enum": ["p", "i", "m", "a", "c", null], "description": "set: right hand; null for none"},
            "bend": crate::beat::curve_schema("set: the bend")
        },
        "additionalProperties": false
    })
}

/// What to do.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Job {
    action: usize,
    place: Where,
    add: Option<Command>,
    /// The string `add` puts a fret on.
    string: Option<u8>,
    fret: Option<u8>,
    left: Option<Option<u8>>,
    right: Option<Option<u8>>,
    bend: Option<Option<Bend>>,
}

impl Job {
    pub(crate) fn parse(map: &Map<String, Value>) -> Result<Job, String> {
        let o = Opts::new(
            map,
            &[
                "action",
                "where",
                "string",
                "fret",
                "pitch",
                "drum",
                "left_finger",
                "right_finger",
                "bend",
            ],
        )?;
        let action = o.choice("action", ACTIONS)?.unwrap_or(0);
        let fret = o.int("fret", 0, 36)?.map(|f| f as u8);
        let string = o.int("string", 1, 12)?.map(|s| s as u8);
        let pitch = o
            .text("pitch")?
            .map(|p| {
                target::pitch(p).ok_or_else(|| format!("{p:?} is no pitch: write one as \"A3\""))
            })
            .transpose()?;
        let drum = o.int("drum", 27, 87)?.map(|d| d as u8);
        let finger = |key: &str, choices: &[&str]| -> Result<Option<Option<u8>>, String> {
            match o.get(key) {
                None => Ok(None),
                Some(Value::Null) => Ok(Some(None)),
                Some(Value::String(s)) => choices
                    .iter()
                    .position(|c| c.eq_ignore_ascii_case(s.trim()))
                    .map(|i| Some(Some(i as u8)))
                    .ok_or_else(|| format!("{key:?} is one of {}, or null", choices.join(", "))),
                Some(v) => crate::opts::int(v, 0, choices.len() as i64 - 1)
                    .map(|n| Some(Some(n as u8)))
                    .map_err(|why| format!("{key:?} {why}, or null")),
            }
        };
        let left = finger("left_finger", &["0", "1", "2", "3", "4"])?;
        let right = finger("right_finger", FINGERS_RIGHT)?;
        let bend = o
            .get("bend")
            .map(|v| crate::beat::curve(v, "bend"))
            .transpose()?;
        let add = match ACTIONS[action] {
            "add" => Some(match (string, fret, pitch, drum) {
                (Some(_), Some(fret), None, None) => Command::Fret { fret, again: false },
                (None, None, Some(p), None) => Command::Pitch(Pitch(p)),
                (None, None, None, Some(key)) => Command::Drum(key),
                _ => {
                    return Err("add takes one of: string and fret, pitch, or drum".to_owned());
                }
            }),
            _ => None,
        };
        let sets = fret.is_some() || left.is_some() || right.is_some() || bend.is_some();
        match ACTIONS[action] {
            "set" if !sets => {
                return Err(
                    "note needs something to set: fret, left_finger, right_finger, bend".to_owned(),
                );
            }
            "set" if string.is_some() || pitch.is_some() || drum.is_some() => {
                return Err(
                    "string, pitch and drum are for add; to pick notes, use where".to_owned(),
                );
            }
            "delete" if sets || string.is_some() || pitch.is_some() || drum.is_some() => {
                return Err("delete takes only where".to_owned());
            }
            "add" if left.is_some() || right.is_some() || bend.is_some() => {
                return Err(
                    "add puts a note; set its fingers or bend with action \"set\" afterwards"
                        .to_owned(),
                );
            }
            _ => {}
        }
        Ok(Job {
            action,
            place: if ACTIONS[action] == "add" {
                target::of(map)?.for_entry()
            } else {
                target::of(map)?
            },
            add,
            string: string.filter(|_| ACTIONS[action] == "add"),
            fret: fret.filter(|_| ACTIONS[action] == "set"),
            left,
            right,
            bend,
        })
    }

    pub(crate) fn run(&self, session: &mut Session, at: At) -> Result<String, String> {
        let places = self.place.places(&session.score, at)?;
        if places.is_empty() {
            return Err("no beat or note there matches; nothing was changed".to_owned());
        }
        match ACTIONS[self.action] {
            "add" => {
                let command = self.add.clone().ok_or("nothing to add")?;
                for p in &places {
                    let c = Caret {
                        string: self.string.unwrap_or(p.caret.string),
                        ..p.caret
                    };
                    session.apply(c, None, command.clone());
                }
                Ok(command.label().to_owned())
            }
            "delete" => {
                for p in &places {
                    for (c, key) in notes(p) {
                        let command = match key {
                            Some(key) => Command::DeleteDrum(key),
                            None => Command::DeleteNote,
                        };
                        session.apply(c, None, command);
                    }
                }
                Ok("Delete Note".to_owned())
            }
            _ => {
                for p in &places {
                    for (c, _) in notes(p) {
                        self.set(session, c);
                    }
                }
                Ok("Note".to_owned())
            }
        }
    }

    fn set(&self, session: &mut Session, c: Caret) {
        let note = target::beat_at(&session.score, c)
            .and_then(|b| {
                b.notes
                    .iter()
                    .find(|n| n.string().is_none_or(|s| s == c.string))
            })
            .cloned();
        let Some(note) = note else { return };
        if let Some(fret) = self.fret
            && !matches!(note.place, NotePlace::Fretted { fret: f, .. } if f == fret)
        {
            session.apply(c, None, Command::Fret { fret, again: false });
        }
        if let Some(left) = self.left
            && note.effects.left_finger != left
        {
            session.apply(c, None, Command::Note(NoteChange::LeftFinger(left)));
        }
        if let Some(right) = self.right
            && note.effects.right_finger != right
        {
            session.apply(c, None, Command::Note(NoteChange::RightFinger(right)));
        }
        if let Some(bend) = &self.bend
            && note.effects.bend != *bend
        {
            session.apply(c, None, Command::Bend(bend.clone()));
        }
    }
}

/// The matching notes of a place, each as a caret on its string (and, on
/// a staff without strings, the note's drum key, which names it there).
fn notes(p: &Place) -> Vec<(Caret, Option<u8>)> {
    if !p.strings.is_empty() {
        return p
            .strings
            .iter()
            .map(|&string| (Caret { string, ..p.caret }, None))
            .collect();
    }
    if !p.notes {
        return Vec::new();
    }
    p.keys.iter().map(|&key| (p.caret, Some(key))).collect()
}
