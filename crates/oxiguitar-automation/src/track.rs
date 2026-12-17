// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The `track` tool: the track list's actions (add, duplicate, delete, move)
//! and what the Track tab and the mixer set, through the same commands
//! ([`Command::TrackProperties`], [`Command::Mix`]). A track is named by
//! number or by name; absent, the caret's.

use oxiguitar_edit::{Caret, Command, TrackSettings};
use oxiguitar_model::{Mix, Pitch, PlayedBy};
use serde_json::{Map, Value, json};

use crate::opts::Opts;
use crate::{At, Session, target};

const ACTIONS: &[&str] = &["set", "add", "duplicate", "delete", "move-up", "move-down"];

/// The keys that change a track's properties or its mixer.
const FIELDS: &[&str] = &[
    "name",
    "short_name",
    "program",
    "drums",
    "tuning",
    "capo",
    "frets",
    "keep",
    "volume",
    "pan",
    "mute",
    "solo",
    "effects",
    "play_chords",
    "played_by",
];

pub(crate) fn schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "action": {"type": "string", "enum": ACTIONS, "default": "set",
                "description": "set: change the track's properties; add: a new track after it (after the last when no track is given), then set those given; duplicate, delete, move-up, move-down: as the track list does"},
            "track": target::track_schema("The track; the caret's when absent"),
            "name": {"type": "string"},
            "short_name": {"type": "string", "description": "Shown at the start of later systems"},
            "program": {"type": "integer", "minimum": 0, "maximum": 127, "description": "Its General MIDI program (25 is a steel-string guitar, 33 a fingered bass)"},
            "drums": {"type": "boolean", "description": "A drum kit"},
            "tuning": {"type": "string", "description": "Its strings' open notes from string 1, the highest, down: \"E4 B3 G3 D3 A2 E2\"; empty for no strings"},
            "capo": {"type": "integer", "minimum": 0, "maximum": 24},
            "frets": {"type": "integer", "minimum": 1, "maximum": 36, "description": "How many frets"},
            "keep": {"type": "string", "enum": ["pitches", "frets"], "default": "pitches",
                "description": "When the tuning or capo changes: keep the notes' pitches (moving their frets) or their frets"},
            "volume": {"type": "number", "minimum": 0, "maximum": 100, "description": "Mixer volume, percent"},
            "pan": {"type": "number", "minimum": -100, "maximum": 100, "description": "Mixer pan, -100 left to 100 right"},
            "mute": {"type": "boolean"},
            "solo": {"type": "boolean"},
            "effects": {"type": "array", "items": {"type": "string"}, "description": "The order of the track's effects, by plugin id; empty for the default"},
            "play_chords": {"type": "boolean", "description": "Whether its chord diagrams are played"},
            "played_by": {
                "type": ["object", "null"],
                "properties": {
                    "plugin": {"type": "string", "description": "The plugin's id"},
                    "instrument": {"type": "string", "description": "The instrument's id in that plugin's manifest"}
                },
                "required": ["plugin", "instrument"],
                "additionalProperties": false,
                "description": "The installed instrument that plays the track, as the Track tab's Played by picks it; null for the first installed one for its class. One that isn't installed, or doesn't play the track, plays as the first, and the player says so"
            }
        },
        "additionalProperties": false
    })
}

/// What to do.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Job {
    action: usize,
    track: Option<Value>,
    options: Map<String, Value>,
}

impl Job {
    pub(crate) fn parse(map: &Map<String, Value>) -> Result<Job, String> {
        let o = Opts::new(map, &all_keys())?;
        let action = o.choice("action", ACTIONS)?.unwrap_or(0);
        let sets = o.any(FIELDS);
        if action == 0 && !sets {
            return Err(format!(
                "track needs something to set: {}",
                FIELDS.join(", ")
            ));
        }
        if action > 1 && sets {
            return Err(format!(
                "{:?} sets nothing: set the properties with action \"set\"",
                ACTIONS[action]
            ));
        }
        // Read every field now, so a mistake is found before anything runs.
        Fields::read(&o)?;
        Ok(Job {
            action,
            track: o.get("track").cloned(),
            options: map.clone(),
        })
    }

    pub(crate) fn run(&self, session: &mut Session, at: At) -> Result<String, String> {
        let score = &session.score;
        let track = match &self.track {
            Some(v) => target::track(score, v)?,
            None if self.action == 1 => score.tracks.len().saturating_sub(1),
            None => at.caret.track,
        };
        let caret =
            Caret::at_start(score, track).ok_or("the song has no such track, or no bars")?;
        let command = match ACTIONS[self.action] {
            "set" => return self.set(session, track),
            "add" => Command::AddTrack,
            "duplicate" => Command::DuplicateTrack,
            "delete" => Command::DeleteTrack,
            "move-up" => Command::MoveTrackUp,
            _ => Command::MoveTrackDown,
        };
        let label = command.label().to_owned();
        if !session.apply(caret, None, command) {
            return Err(format!("{label} doesn't apply to track {}", track + 1));
        }
        if self.action == 1 && self.options.keys().any(|k| FIELDS.contains(&k.as_str())) {
            self.set(session, track + 1)?;
        }
        Ok(label)
    }

    fn set(&self, session: &mut Session, track: usize) -> Result<String, String> {
        let o = Opts::new(&self.options, &all_keys())?;
        let fields = Fields::read(&o)?;
        let caret = Caret::at_start(&session.score, track).ok_or("the song has no such track")?;
        let Some(t) = session.score.tracks.get(track) else {
            return Err(format!("there is no track {}", track + 1));
        };
        let mut settings = TrackSettings::of(t);
        let mut before = settings.clone();
        fields.apply(&mut settings);
        before.keep_pitches = settings.keep_pitches;
        if settings != before {
            session.apply(caret, None, Command::TrackProperties(Box::new(settings)));
        }
        let mut mix = session
            .score
            .tracks
            .get(track)
            .map(|t| t.mix)
            .unwrap_or_default();
        let old = mix;
        fields.mix(&mut mix);
        if mix != old {
            session.apply(caret, None, Command::Mix { track, mix });
        }
        Ok("Track Properties".to_owned())
    }
}

fn all_keys() -> Vec<&'static str> {
    ["action", "track"]
        .into_iter()
        .chain(FIELDS.iter().copied())
        .collect()
}

/// The properties and mixer values given.
#[derive(Default)]
struct Fields {
    name: Option<String>,
    short_name: Option<String>,
    program: Option<u8>,
    drums: Option<bool>,
    tuning: Option<Vec<Pitch>>,
    capo: Option<u8>,
    frets: Option<u8>,
    keep_frets: bool,
    volume: Option<f32>,
    pan: Option<f32>,
    mute: Option<bool>,
    solo: Option<bool>,
    effects: Option<Vec<String>>,
    play_chords: Option<bool>,
    /// Given: the instrument chosen, or none for the first installed one.
    played_by: Option<Option<PlayedBy>>,
}

impl Fields {
    fn read(o: &Opts<'_>) -> Result<Fields, String> {
        let tuning = match o.text("tuning")? {
            None => None,
            Some(t) => Some(
                t.split_whitespace()
                    .map(|n| {
                        target::pitch(n).map(Pitch).ok_or_else(|| {
                            format!("{n:?} is no note: write a tuning as \"E4 B3 G3 D3 A2 E2\"")
                        })
                    })
                    .collect::<Result<Vec<_>, _>>()?,
            ),
        };
        let effects = match o.get("effects") {
            None => None,
            Some(Value::Array(ids)) => Some(
                ids.iter()
                    .map(|v| {
                        v.as_str()
                            .map(str::to_owned)
                            .ok_or("each effect is a plugin id")
                    })
                    .collect::<Result<_, _>>()?,
            ),
            Some(_) => return Err("\"effects\" is a list of plugin ids".to_owned()),
        };
        // Ids as the manifests have them, unchecked as "effects" are: the
        // automation knows no installed plugin, and the player falls back
        // to the first instrument and says so (#424).
        let played_by = match o.get("played_by") {
            None => None,
            Some(Value::Null) => Some(None),
            Some(Value::Object(m))
                if m.len() == 2
                    && m.get("plugin").is_some_and(Value::is_string)
                    && m.get("instrument").is_some_and(Value::is_string) =>
            {
                let id = |key: &str| m[key].as_str().unwrap_or_default().to_owned();
                Some(Some(PlayedBy {
                    plugin: id("plugin"),
                    instrument: id("instrument"),
                }))
            }
            Some(_) => {
                return Err(
                    "\"played_by\" is {\"plugin\": id, \"instrument\": id}, or null for the first installed instrument"
                        .to_owned(),
                );
            }
        };
        Ok(Fields {
            name: o.text("name")?.map(str::to_owned),
            short_name: o.text("short_name")?.map(str::to_owned),
            program: o.int("program", 0, 127)?.map(|n| n as u8),
            drums: o.bool("drums")?,
            tuning,
            capo: o.int("capo", 0, 24)?.map(|n| n as u8),
            frets: o.int("frets", 1, 36)?.map(|n| n as u8),
            keep_frets: o.choice("keep", &["pitches", "frets"])? == Some(1),
            volume: o.number("volume", 0.0, 100.0)?.map(|v| (v / 100.0) as f32),
            pan: o.number("pan", -100.0, 100.0)?.map(|v| (v / 100.0) as f32),
            mute: o.bool("mute")?,
            solo: o.bool("solo")?,
            effects,
            play_chords: o.bool("play_chords")?,
            played_by,
        })
    }

    fn apply(&self, s: &mut TrackSettings) {
        if let Some(v) = &self.name {
            s.name.clone_from(v);
        }
        if let Some(v) = &self.short_name {
            s.short_name.clone_from(v);
        }
        if let Some(v) = self.program {
            s.instrument.midi_program = v;
        }
        if let Some(v) = self.drums {
            s.instrument.percussion = v;
        }
        if let Some(v) = &self.tuning {
            s.tuning.clone_from(v);
        }
        if let Some(v) = self.capo {
            s.capo = v;
        }
        if let Some(v) = self.frets {
            s.fret_count = v;
        }
        s.keep_pitches = !self.keep_frets;
        if let Some(v) = &self.effects {
            s.effects.clone_from(v);
        }
        if let Some(v) = self.play_chords {
            s.play_chords = v;
        }
        if let Some(v) = &self.played_by {
            s.played_by.clone_from(v);
        }
    }

    fn mix(&self, m: &mut Mix) {
        if let Some(v) = self.volume {
            m.volume = v;
        }
        if let Some(v) = self.pan {
            m.pan = v;
        }
        if let Some(v) = self.mute {
            m.mute = v;
        }
        if let Some(v) = self.solo {
            m.solo = v;
        }
    }
}
