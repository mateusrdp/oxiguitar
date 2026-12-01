// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The `beat` tool: the Beat submenu's actions (insert, delete, clear,
//! move, move to a voice) and what is set on a beat but has no palette
//! button of its own: text, a chord, a tuplet of any size, the whammy
//! bar's curve. Note values, rests, dots and beat effects are the
//! `palette` tool's.
//!
//! Actions that add or remove beats run from the last place to the first,
//! so each place still names the beat it named when the tool started.

use oxiguitar_edit::{Command, chord_names};
use oxiguitar_model::{Bend, BendPoint, ChordDiagram, Ratio, Tuplet};
use serde_json::{Map, Value, json};

use crate::opts::Opts;
use crate::target::{self, Where};
use crate::{At, Session};

const ACTIONS: &[&str] = &[
    "set",
    "insert",
    "delete",
    "clear",
    "move-left",
    "move-right",
    "to-voice",
];

const FIELDS: &[&str] = &["text", "chord", "tuplet", "whammy"];

/// A curve's schema: points of time (percent of the note) and pitch
/// (semitones).
pub(crate) fn curve_schema(what: &str) -> Value {
    json!({
        "type": "array",
        "description": format!("{what}: points [percent of the note's length, 0 to 100; semitones, such as 1 for a half-step, 2 for a whole step, negative below], in time order; empty for none"),
        "items": {"type": "array", "items": {"type": "number"}, "minItems": 2, "maxItems": 2}
    })
}

pub(crate) fn schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "action": {"type": "string", "enum": ACTIONS, "default": "set",
                "description": "set: the values given; insert: a rest as long as the beat, before it; delete; clear: a rest of the same length, without effects, chord or text; move-left, move-right: swap with the beat beside it; to-voice: move to the voice given as to"},
            "where": target::schema(),
            "to": {"type": "integer", "minimum": 1, "maximum": 4, "description": "The voice to-voice moves to"},
            "text": {"type": "string", "description": "Free text above the beat; empty for none"},
            "chord": {"type": "string", "description": "A chord name, such as \"Am7\", with a diagram for the track's tuning; empty for none"},
            "tuplet": {"type": "string", "description": "Such as \"3:2\" (three in the time of two) or \"5:4\"; \"none\" to take one off"},
            "whammy": curve_schema("The whammy bar's curve")
        },
        "additionalProperties": false
    })
}

/// What to do.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Job {
    action: usize,
    to: Option<usize>,
    place: Where,
    text: Option<String>,
    chord: Option<String>,
    tuplet: Option<Option<Tuplet>>,
    whammy: Option<Option<Bend>>,
}

impl Job {
    pub(crate) fn parse(map: &Map<String, Value>) -> Result<Job, String> {
        let keys: Vec<&str> = ["action", "where", "to"]
            .into_iter()
            .chain(FIELDS.iter().copied())
            .collect();
        let o = Opts::new(map, &keys)?;
        let action = o.choice("action", ACTIONS)?.unwrap_or(0);
        let sets = o.any(FIELDS);
        if action == 0 && !sets {
            return Err(format!(
                "beat needs something to set: {}",
                FIELDS.join(", ")
            ));
        }
        if action != 0 && sets {
            return Err(format!(
                "{:?} sets nothing: set values with action \"set\"",
                ACTIONS[action]
            ));
        }
        let to = o.int("to", 1, 4)?.map(|v| v as usize - 1);
        if (ACTIONS[action] == "to-voice") != to.is_some() {
            return Err("to-voice needs \"to\", the voice, and only it takes one".to_owned());
        }
        let tuplet = match o.text("tuplet")? {
            None => None,
            Some(t) if t.trim().eq_ignore_ascii_case("none") => Some(None),
            Some(t) => Some(Some(tuplet(t)?)),
        };
        Ok(Job {
            action,
            to,
            place: target::of(map)?,
            text: o.text("text")?.map(str::to_owned),
            chord: o.text("chord")?.map(|c| c.trim().to_owned()),
            tuplet,
            whammy: o.get("whammy").map(|v| curve(v, "whammy")).transpose()?,
        })
    }

    pub(crate) fn run(&self, session: &mut Session, at: At) -> Result<String, String> {
        let places = self.place.places(&session.score, at)?;
        if places.is_empty() {
            return Err("no beat there matches; nothing was changed".to_owned());
        }
        let command = match ACTIONS[self.action] {
            "set" => return self.set(session, &places),
            "insert" => Command::InsertBeat,
            "delete" => Command::DeleteBeats,
            "clear" => Command::ClearBeats,
            "move-left" => Command::MoveBeatLeft,
            "move-right" => Command::MoveBeatRight,
            _ => Command::MoveToVoice(self.to.unwrap_or(0)),
        };
        let label = command.label().to_owned();
        // Moving right goes last first too, so beats keep their order.
        let moving_left = matches!(command, Command::MoveBeatLeft);
        let order: Box<dyn Iterator<Item = &target::Place>> = if moving_left {
            Box::new(places.iter())
        } else {
            Box::new(places.iter().rev())
        };
        for p in order {
            session.apply(p.caret, None, command.clone());
        }
        Ok(label)
    }

    fn set(&self, session: &mut Session, places: &[target::Place]) -> Result<String, String> {
        for p in places {
            let c = p.caret;
            let beat = target::beat_at(&session.score, c).cloned();
            let Some(beat) = beat else { continue };
            if let Some(text) = &self.text
                && beat.text != *text
            {
                session.apply(c, None, Command::Text(text.clone()));
            }
            if let Some(name) = &self.chord {
                let diagram = if name.is_empty() {
                    None
                } else {
                    Some(diagram(session, c, name)?)
                };
                let now = beat
                    .chord
                    .and_then(|i| session.score.tracks.get(c.track)?.chords.get(i));
                if now != diagram.as_ref() {
                    session.apply(c, None, Command::Chord(diagram));
                }
            }
            if let Some(t) = self.tuplet {
                let now = beat.duration.tuplets.first().copied();
                match (t, now) {
                    (Some(t), now) if now != Some(t) => {
                        if let Some(old) = now {
                            session.apply(c, None, Command::Tuplet(old));
                        }
                        session.apply(c, None, Command::Tuplet(t));
                    }
                    (None, Some(old)) => {
                        session.apply(c, None, Command::Tuplet(old));
                    }
                    _ => {}
                }
            }
            if let Some(w) = &self.whammy
                && beat.effects.whammy != *w
            {
                session.apply(c, None, Command::Whammy(w.clone()));
            }
        }
        Ok("Beat".to_owned())
    }
}

/// "3:2", "3/2" or "3" (three in the time of two).
fn tuplet(text: &str) -> Result<Tuplet, String> {
    let bad = || format!("{text:?} is no tuplet: write one as \"3:2\" or \"5:4\"");
    let (n, d) = match text.trim().split_once([':', '/']) {
        Some((n, d)) => (n.trim().parse::<u8>().ok(), d.trim().parse::<u8>().ok()),
        None => {
            let n = text.trim().parse::<u8>().ok();
            // The usual time: the power of two just below.
            (
                n,
                n.filter(|n| *n >= 2)
                    .map(|n| 1u8 << (7 - n.leading_zeros())),
            )
        }
    };
    match (n, d) {
        (Some(notes @ 2..=32), Some(in_time_of @ 1..=32)) if notes != in_time_of => {
            Ok(Tuplet { notes, in_time_of })
        }
        _ => Err(bad()),
    }
}

/// A curve as the options write it: `[]` for none.
pub(crate) fn curve(value: &Value, what: &str) -> Result<Option<Bend>, String> {
    let bad = || {
        format!(
            "{what:?} is a list of [percent, semitones] points, such as [[0, 0], [50, 2], [100, 2]]"
        )
    };
    let Value::Array(points) = value else {
        return Err(bad());
    };
    if points.is_empty() {
        return Ok(None);
    }
    let mut out = Vec::with_capacity(points.len());
    let mut last = -1i64;
    for p in points {
        let Some([at, semitones]) = p.as_array().map(Vec::as_slice) else {
            return Err(bad());
        };
        let (Some(at), Some(semitones)) = (at.as_f64(), semitones.as_f64()) else {
            return Err(bad());
        };
        let percent = at.round() as i64;
        if !(0..=100).contains(&percent) || percent < last || !(-24.0..=24.0).contains(&semitones) {
            return Err(format!(
                "{what:?}'s points go from 0 to 100 percent in time order, within 24 semitones"
            ));
        }
        last = percent;
        out.push(BendPoint {
            offset: Ratio::new(percent, 100).ok_or_else(bad)?,
            cents: (semitones * 100.0).round() as i32,
        });
    }
    Ok(Some(Bend { points: out }))
}

/// A diagram of the chord `name` for the track's tuning: its easiest
/// shape, or none when the chord can't be read or played there.
fn diagram(
    session: &Session,
    c: oxiguitar_edit::Caret,
    name: &str,
) -> Result<ChordDiagram, String> {
    let reading = chord_names::read(name)
        .ok_or_else(|| format!("{name:?} is no chord name OxiGuitar can read"))?;
    let staff = session
        .score
        .tracks
        .get(c.track)
        .and_then(|t| t.staves.get(c.staff))
        .ok_or("no such track")?;
    let tuning: Vec<u8> = staff.tuning.iter().map(|p| p.0).collect();
    let frets = reading
        .voicings(&tuning, staff.fret_count, 1)
        .into_iter()
        .next()
        .unwrap_or_default();
    let fretted = frets.iter().flatten().copied().filter(|f| *f > 0);
    let (low, high) = (
        fretted.clone().min().unwrap_or(1),
        fretted.max().unwrap_or(1),
    );
    Ok(ChordDiagram {
        name: name.to_owned(),
        first_fret: if high <= 5 { 1 } else { low },
        frets,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tuplets_and_curves_read_as_written() {
        assert_eq!(tuplet("3:2").unwrap(), Tuplet::TRIPLET);
        assert_eq!(tuplet("3").unwrap(), Tuplet::TRIPLET);
        assert_eq!(
            tuplet("5").unwrap(),
            Tuplet {
                notes: 5,
                in_time_of: 4
            }
        );
        assert!(tuplet("2:2").is_err());
        let b = curve(&json!([[0, 0], [50, 2], [100, 2]]), "bend")
            .unwrap()
            .unwrap();
        assert_eq!(b.points[1].cents, 200);
        assert_eq!(curve(&json!([]), "bend").unwrap(), None);
        assert!(curve(&json!([[50, 0], [10, 1]]), "bend").is_err());
    }
}
