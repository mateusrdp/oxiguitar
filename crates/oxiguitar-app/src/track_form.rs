// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The track dialog's and the Transpose dialog's fields (M3 slice 5),
//! without window code: a track's settings as the dialog shows them
//! (instrument, strings, tuning as a key and a pattern, capo, frets) and
//! back, and a transposition from its fields.

use crate::effect_form::{self, Field};
use crate::tunings::Tunings;
use oxiguitar_edit::{Scope, TrackSettings, Transposition};
use oxiguitar_host::Plugins;
use oxiguitar_host::api::class::InstrumentClass;
use oxiguitar_model::tuning::{self, Pattern};
use oxiguitar_model::{Instrument, Pitch, PlayedBy, Track};

/// The General MIDI instruments, by program, as the dialog lists them;
/// then the drum kit.
pub(crate) const INSTRUMENTS: [&str; 129] = [
    "Acoustic Grand Piano",
    "Bright Acoustic Piano",
    "Electric Grand Piano",
    "Honky-tonk Piano",
    "Electric Piano 1",
    "Electric Piano 2",
    "Harpsichord",
    "Clavinet",
    "Celesta",
    "Glockenspiel",
    "Music Box",
    "Vibraphone",
    "Marimba",
    "Xylophone",
    "Tubular Bells",
    "Dulcimer",
    "Drawbar Organ",
    "Percussive Organ",
    "Rock Organ",
    "Church Organ",
    "Reed Organ",
    "Accordion",
    "Harmonica",
    "Tango Accordion",
    "Nylon-string Guitar",
    "Steel-string Guitar",
    "Jazz Electric Guitar",
    "Clean Electric Guitar",
    "Muted Electric Guitar",
    "Overdriven Guitar",
    "Distortion Guitar",
    "Guitar Harmonics",
    "Acoustic Bass",
    "Fingered Electric Bass",
    "Picked Electric Bass",
    "Fretless Bass",
    "Slap Bass 1",
    "Slap Bass 2",
    "Synth Bass 1",
    "Synth Bass 2",
    "Violin",
    "Viola",
    "Cello",
    "Contrabass",
    "Tremolo Strings",
    "Pizzicato Strings",
    "Orchestral Harp",
    "Timpani",
    "String Ensemble 1",
    "String Ensemble 2",
    "Synth Strings 1",
    "Synth Strings 2",
    "Choir Aahs",
    "Voice Oohs",
    "Synth Voice",
    "Orchestra Hit",
    "Trumpet",
    "Trombone",
    "Tuba",
    "Muted Trumpet",
    "French Horn",
    "Brass Section",
    "Synth Brass 1",
    "Synth Brass 2",
    "Soprano Sax",
    "Alto Sax",
    "Tenor Sax",
    "Baritone Sax",
    "Oboe",
    "English Horn",
    "Bassoon",
    "Clarinet",
    "Piccolo",
    "Flute",
    "Recorder",
    "Pan Flute",
    "Blown Bottle",
    "Shakuhachi",
    "Whistle",
    "Ocarina",
    "Square Lead",
    "Sawtooth Lead",
    "Calliope Lead",
    "Chiff Lead",
    "Charang Lead",
    "Voice Lead",
    "Fifths Lead",
    "Bass and Lead",
    "New Age Pad",
    "Warm Pad",
    "Polysynth Pad",
    "Choir Pad",
    "Bowed Pad",
    "Metallic Pad",
    "Halo Pad",
    "Sweep Pad",
    "Rain",
    "Soundtrack",
    "Crystal",
    "Atmosphere",
    "Brightness",
    "Goblins",
    "Echoes",
    "Sci-fi",
    "Sitar",
    "Banjo",
    "Shamisen",
    "Koto",
    "Kalimba",
    "Bagpipe",
    "Fiddle",
    "Shanai",
    "Tinkle Bell",
    "Agogo",
    "Steel Drums",
    "Woodblock",
    "Taiko Drum",
    "Melodic Tom",
    "Synth Drum",
    "Reverse Cymbal",
    "Guitar Fret Noise",
    "Breath Noise",
    "Seashore",
    "Bird Tweet",
    "Telephone Ring",
    "Helicopter",
    "Applause",
    "Gunshot",
    "Drum Kit",
];

/// The string counts the dialog offers: none, then 3 to 10.
pub(crate) const STRING_COUNTS: [usize; 9] = [0, 3, 4, 5, 6, 7, 8, 9, 10];

/// [`Pattern::Other`] in [`Pattern::ALL`]. The Track tab's list goes on
/// after it with the user's own tunings.
pub(crate) const OTHER: i32 = 4;

/// The track dialog's fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TrackForm {
    pub(crate) name: String,
    pub(crate) short_name: String,
    /// Index in [`INSTRUMENTS`]: the program, or 128 for drums.
    pub(crate) instrument: i32,
    /// Index in [`STRING_COUNTS`].
    pub(crate) strings: i32,
    /// The tuning's key, a pitch class (0 = C).
    pub(crate) key: i32,
    /// Index in [`Pattern::ALL`].
    pub(crate) pattern: i32,
    /// The notes from the lowest string, for Other ("D2 A2 D3 G3 A3 D4").
    pub(crate) notes: String,
    pub(crate) capo: i32,
    pub(crate) frets: i32,
    /// Keep the notes' pitches (else their frets) when the strings change.
    pub(crate) keep_pitches: bool,
    /// What the plugins' sections of the dialog hold, by plugin id.
    pub(crate) plugins: std::collections::BTreeMap<String, String>,
    /// The order of the track's effects, by plugin id (#152).
    pub(crate) effects: Vec<String>,
    /// Play the track's chord diagrams (#151).
    pub(crate) play_chords: bool,
    /// The instrument chosen to play the track; `None` for the first
    /// installed one (#424).
    pub(crate) played_by: Option<PlayedBy>,
    /// The track whose chords show above this one; -1 for none, which the
    /// Chords list shows as the track itself (#353: every track listed,
    /// itself meaning none).
    pub(crate) chords_from: i32,
}

impl TrackForm {
    /// The fields for a track.
    pub(crate) fn of(track: &Track) -> TrackForm {
        let s = TrackSettings::of(track);
        let bass = s.instrument.is_bass();
        let (pattern, key) = tuning::recognise(&s.tuning, bass);
        let chords_from = if track.chords_from == usize::MAX {
            -1
        } else {
            i32::try_from(track.chords_from).unwrap_or(-1)
        };
        TrackForm {
            name: s.name,
            short_name: s.short_name,
            instrument: if s.instrument.percussion {
                128
            } else {
                i32::from(s.instrument.midi_program)
            },
            strings: STRING_COUNTS
                .iter()
                .position(|n| *n == s.tuning.len())
                .map_or(0, |i| i as i32),
            key: i32::from(key),
            pattern: Pattern::ALL
                .iter()
                .position(|p| *p == pattern)
                .map_or(OTHER, |i| i as i32),
            notes: notes_text(&s.tuning),
            capo: i32::from(s.capo),
            frets: i32::from(s.fret_count),
            keep_pitches: true,
            plugins: s.plugins,
            effects: s.effects,
            play_chords: s.play_chords,
            played_by: s.played_by,
            chords_from,
        }
    }

    /// The General MIDI instrument the fields give.
    pub(crate) fn instrument(&self) -> Instrument {
        match u8::try_from(self.instrument) {
            Ok(p) if p < 128 => Instrument {
                midi_program: p,
                percussion: false,
            },
            _ => Instrument {
                midi_program: 0,
                percussion: true,
            },
        }
    }

    /// The tuning the fields give, highest string first, or why they
    /// give none.
    pub(crate) fn tuning(&self) -> Result<Vec<Pitch>, String> {
        let instrument = self.instrument();
        let strings = STRING_COUNTS
            .get(usize::try_from(self.strings).unwrap_or(0))
            .copied()
            .unwrap_or(0);
        if instrument.percussion || strings == 0 {
            return Ok(Vec::new());
        }
        let pattern = Pattern::ALL
            .get(usize::try_from(self.pattern).unwrap_or(4))
            .copied()
            .unwrap_or(Pattern::Other);
        if pattern == Pattern::Other {
            let low_first = parse_notes(&self.notes)?;
            if low_first.len() != strings {
                return Err(format!("{} notes for {strings} strings", low_first.len()));
            }
            return Ok(low_first.into_iter().rev().collect());
        }
        let key = u8::try_from(self.key.rem_euclid(12)).unwrap_or(4);
        tuning::tuning(pattern, key, strings, instrument.is_bass()).ok_or_else(|| {
            // Short for the sidebar (#353); Other is the way out.
            "Six strings only".to_owned()
        })
    }

    /// Takes one of the user's own tunings, with its number of strings.
    fn take_tuning(&mut self, tuning: &[Pitch]) {
        if let Some(i) = STRING_COUNTS.iter().position(|n| *n == tuning.len()) {
            self.strings = i as i32;
            self.pattern = OTHER;
            self.notes = notes_text(tuning);
        }
    }

    /// What the tuning comes to, for the dialog: its notes from the
    /// lowest string and its name (the user's own first), or why it is
    /// wrong.
    pub(crate) fn preview(&self, saved: &Tunings) -> String {
        match self.tuning() {
            Ok(t) if t.is_empty() => "No strings".to_owned(),
            Ok(t) => format!(
                "{} · {}",
                notes_text(&t),
                saved.find(&t).map_or_else(
                    || tuning::name(&t, self.instrument().is_bass()),
                    |(_, name)| name.to_owned()
                )
            ),
            Err(e) => e,
        }
    }

    /// The settings the fields ask for, or why they can't be.
    pub(crate) fn to_settings(&self) -> Result<TrackSettings, String> {
        let name = self.name.trim();
        if name.is_empty() {
            return Err("A track needs a name".to_owned());
        }
        Ok(TrackSettings {
            name: name.to_owned(),
            short_name: self.short_name.trim().to_owned(),
            instrument: self.instrument(),
            capo: u8::try_from(self.capo.clamp(0, 24)).unwrap_or(0),
            fret_count: u8::try_from(self.frets.clamp(12, 36)).unwrap_or(24),
            tuning: self.tuning()?,
            keep_pitches: self.keep_pitches,
            plugins: self.plugins.clone(),
            effects: self.effects.clone(),
            play_chords: self.play_chords,
            played_by: self.played_by.clone(),
        })
    }
}

/// An installed instrument that can play a track (#424), as the Track
/// tab's "Played by" list shows it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Player {
    /// What choosing it keeps in the track.
    pub(crate) choice: PlayedBy,
    /// Its name; with its plugin's when another instrument has the same.
    pub(crate) label: String,
}

/// The installed instruments that play `instrument`'s class, in the
/// order the player tries them (the first plays a track nobody chose
/// for). Ids and names come from the manifests: the core names no
/// plugin (ADR 0012).
pub(crate) fn players(plugins: &Plugins, instrument: Instrument) -> Vec<Player> {
    let found = plugins.instruments_for(InstrumentClass::of(
        instrument.midi_program,
        instrument.percussion,
    ));
    let named = |name: &str| found.iter().filter(|i| i.spec.name == name).count();
    found
        .iter()
        .filter_map(|i| {
            let plugin = i.plugin.manifest.as_ref()?;
            let label = if named(&i.spec.name) > 1 {
                format!("{} ({})", i.spec.name, i.plugin.name())
            } else {
                i.spec.name.clone()
            };
            Some(Player {
                choice: PlayedBy {
                    plugin: plugin.id.clone(),
                    instrument: i.spec.id.clone(),
                },
                label,
            })
        })
        .collect()
}

/// The choice `f` keeps after an edit that may have moved the track to
/// another class: dropped only when `before` (the instruments for its
/// class before the edit) offered it and `after` doesn't, so the track
/// plays on its new class's first instrument. A choice that isn't
/// installed here offers nothing either way and stays in the file, for
/// where it is (discussion #417): editing a track's name on a machine
/// without that plugin keeps it.
pub(crate) fn settle_player(f: &mut TrackForm, before: &[Player], after: &[Player]) {
    let offered = |players: &[Player], c: &PlayedBy| players.iter().any(|p| p.choice == *c);
    if f.played_by
        .as_ref()
        .is_some_and(|c| offered(before, c) && !offered(after, c))
    {
        f.played_by = None;
    }
}

/// The Track tab's rows for a track (issue #177, moved from the track
/// dialog): `message` is what the tuning comes to, or, when `error`, why
/// the fields can't be applied. `saved` are the user's own tunings, listed
/// after the patterns.
pub(crate) fn fields(
    f: &TrackForm,
    saved: &Tunings,
    message: &str,
    error: bool,
    current_track: usize,
    track_names: &[String],
    players: &[Player],
) -> Vec<Field> {
    let pick = |i: i32| usize::try_from(i).unwrap_or(0);
    let list = |id, label, options: Vec<String>, at| Field {
        options,
        ..effect_form::choice(id, label, &[], pick(at))
    };
    let mut rows = vec![
        effect_form::text("name", "Name", &f.name),
        effect_form::text("short-name", "Short name", &f.short_name),
        // 128 instruments: typing narrows the list (#381).
        Field {
            kind: effect_form::Kind::Search,
            ..list(
                "instrument",
                "Instrument",
                INSTRUMENTS.iter().map(|n| (*n).to_owned()).collect(),
                f.instrument,
            )
        },
    ];
    // Which installed instrument plays the track: shown only when there
    // is a choice (#424); a track nobody chose for plays on the first.
    if players.len() > 1 {
        let at = f
            .played_by
            .as_ref()
            .and_then(|c| players.iter().position(|p| p.choice == *c))
            .unwrap_or(0);
        rows.push(list(
            "played-by",
            "Played by",
            players.iter().map(|p| p.label.clone()).collect(),
            at as i32,
        ));
    }
    let tuning = f.tuning().unwrap_or_default();
    let own = saved.find(&tuning);
    let own_at = own.and_then(|(i, _)| i32::try_from(Pattern::ALL.len() + i).ok());
    rows.extend([
        list(
            "strings",
            "Strings",
            STRING_COUNTS
                .iter()
                .map(|n| {
                    if *n == 0 {
                        "None".to_owned()
                    } else {
                        n.to_string()
                    }
                })
                .collect(),
            f.strings,
        ),
        effect_form::number_in("capo", "Capo", f.capo, 0, 24),
        effect_form::number_in("frets", "Frets", f.frets, 12, 36),
        effect_form::switch("chords", "Play chords", f.play_chords),
        effect_form::heading("heading-tuning", "Tuning".to_owned()),
        // What the tuning comes to (or why it can't be), first under its
        // heading (#353).
        effect_form::info(message, error),
        list(
            "key",
            "Key",
            (0..12u8).map(|k| tuning::key_name(k).to_owned()).collect(),
            f.key,
        ),
        list(
            "pattern",
            "Pattern",
            Pattern::ALL
                .iter()
                .map(|p| p.label())
                .chain(saved.names())
                .map(str::to_owned)
                .collect(),
            own_at.unwrap_or(f.pattern),
        ),
    ]);
    if f.pattern == OTHER || own.is_some() {
        rows.push(effect_form::text("notes", "Notes, lowest first", &f.notes));
        if f.strings > 0 {
            let name = own.map_or("", |(_, name)| name);
            rows.push(effect_form::text("tuning-name", "Save as", name));
        }
    }
    // Every track, the list's index being the track's; the track itself
    // stands for none (#353).
    let chords_at = usize::try_from(f.chords_from).unwrap_or(current_track);
    rows.push(Field {
        options: track_names.to_vec(),
        ..effect_form::choice("chords-from", "Chords", &[], chords_at)
    });
    rows.push(effect_form::choice(
        "keep",
        "On change",
        &["Keep pitches", "Keep frets"],
        usize::from(!f.keep_pitches),
    ));
    rows
}

/// A row of the Track tab was used: the fields as they become. `value` is
/// a drop-down's index or a number, `text` a line of text.
pub(crate) fn changed(f: &mut TrackForm, saved: &Tunings, id: &str, value: i32, text: &str) {
    match id {
        "name" => f.name = text.to_owned(),
        "short-name" => f.short_name = text.to_owned(),
        "instrument" => f.instrument = value,
        "strings" => f.strings = value,
        "capo" => f.capo = value,
        "frets" => f.frets = value,
        "key" => f.key = value,
        "pattern" => {
            let own = usize::try_from(value)
                .ok()
                .and_then(|v| v.checked_sub(Pattern::ALL.len()))
                .and_then(|i| saved.get(i));
            match own {
                Some(tuning) => f.take_tuning(tuning),
                None => f.pattern = value,
            }
        }
        // Typed notes are Other's even while the track's strings still
        // make a tuning with a name, as they do just after it is picked.
        "notes" => {
            f.pattern = OTHER;
            f.notes = text.to_owned();
        }
        "keep" => f.keep_pitches = value == 0,
        "chords" => f.play_chords = value != 0,
        "chords-from" => f.chords_from = value,
        _ => {}
    }
}

/// A tuning's notes from the lowest string, with octaves: "E2 A2 D3 G3
/// B3 E4".
pub(crate) fn notes_text(tuning_high_first: &[Pitch]) -> String {
    tuning_high_first
        .iter()
        .rev()
        .map(|p| format!("{}{}", tuning::key_name(p.0 % 12), i32::from(p.0 / 12) - 1))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Notes from the lowest string ("D2 A2 D3", sharps as ♯ or #, flats as
/// ♭ or b), as MIDI pitches lowest first; a note without an octave takes
/// the first one above the note before it (D2 A D G A D).
pub(crate) fn parse_notes(text: &str) -> Result<Vec<Pitch>, String> {
    let mut out: Vec<Pitch> = Vec::new();
    for word in text.split_whitespace() {
        let mut chars = word.chars().peekable();
        let letter = chars.next().ok_or("an empty note")?;
        let mut pc: i32 = match letter.to_ascii_uppercase() {
            'C' => 0,
            'D' => 2,
            'E' => 4,
            'F' => 5,
            'G' => 7,
            'A' => 9,
            'B' => 11,
            _ => return Err(format!("\"{word}\" is not a note")),
        };
        while let Some(&c) = chars.peek() {
            match c {
                '#' | '♯' => pc += 1,
                'b' | '♭' => pc -= 1,
                _ => break,
            }
            chars.next();
        }
        let rest: String = chars.collect();
        let midi = if rest.is_empty() {
            // The first one above the note before, or in octave 2.
            match out.last() {
                Some(prev) => {
                    let p = i32::from(prev.0);
                    let mut m = p - p.rem_euclid(12) + pc.rem_euclid(12);
                    while m <= p {
                        m += 12;
                    }
                    m
                }
                None => 36 + pc,
            }
        } else {
            let octave: i32 = rest
                .parse()
                .map_err(|_| format!("\"{word}\" is not a note"))?;
            (octave + 1) * 12 + pc
        };
        let p = u8::try_from(midi)
            .ok()
            .filter(|m| *m <= 127)
            .ok_or_else(|| format!("\"{word}\" is out of range"))?;
        out.push(Pitch(p));
    }
    if out.is_empty() {
        return Err("No notes".to_owned());
    }
    Ok(out)
}

/// A transposition from the Transpose dialog's fields.
pub(crate) fn transposition(
    amount: i32,
    steps: bool,
    keep_fingering: bool,
    scope: Scope,
) -> Option<Transposition> {
    let amount = i8::try_from(amount.clamp(-48, 48))
        .ok()
        .filter(|a| *a != 0)?;
    Some(Transposition {
        amount,
        diatonic: steps,
        keep_fingering,
        scope,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxiguitar_model::Staff;

    fn guitar() -> Track {
        Track {
            name: "Lead".into(),
            staves: vec![Staff {
                tuning: Staff::standard_guitar_tuning(),
                ..Staff::default()
            }],
            ..Track::default()
        }
    }

    #[test]
    fn the_tab_shows_the_track_and_a_change_is_a_field() {
        let unsaved = Tunings::default();
        let t = guitar();
        let mut f = TrackForm::of(&t);
        let rows = fields(&f, &unsaved, &f.preview(&unsaved), false, 0, &[], &[]);
        let row = |id: &str| rows.iter().find(|r| r.id == id).unwrap();
        assert_eq!(row("name").text, "Lead");
        assert_eq!((row("instrument").value, row("strings").value), (25, 4));
        // The instruments' long list narrows as one types (#381).
        assert_eq!(row("instrument").kind, effect_form::Kind::Search);
        let guitars: Vec<&String> = row("instrument")
            .options
            .iter()
            .filter(|o| crate::palette::matches(o, "guitar"))
            .collect();
        assert!(guitars.len() >= 7 && guitars.iter().all(|o| o.contains("Guitar")));
        assert_eq!((row("capo").value, row("frets").value), (0, 24));
        assert_eq!(row("key").options.len(), 12);
        // Notes show only for the Other pattern.
        assert!(rows.iter().all(|r| r.id != "notes"));
        let info = rows
            .iter()
            .find(|r| r.kind == effect_form::Kind::Info)
            .unwrap();
        assert_eq!(info.label, "E2 A2 D3 G3 B3 E4 \u{b7} E Standard");
        assert_eq!(info.value, 0);
        assert_eq!(row("keep").value, 0);

        changed(&mut f, &unsaved, "pattern", 4, "");
        assert!(
            fields(&f, &unsaved, "", false, 0, &[], &[])
                .iter()
                .any(|r| r.id == "notes")
        );
        changed(&mut f, &unsaved, "notes", 0, "D2 A D G A D");
        changed(&mut f, &unsaved, "capo", 2, "");
        changed(&mut f, &unsaved, "name", 0, "Rhythm");
        changed(&mut f, &unsaved, "keep", 1, "");
        assert!(!f.keep_pitches);
        let s = f.to_settings().unwrap();
        assert_eq!((s.name.as_str(), s.capo), ("Rhythm", 2));
        assert_eq!(s.tuning.len(), 6);
        // A wrong tuning says why and applies nothing.
        changed(&mut f, &unsaved, "notes", 0, "D2 A");
        assert_eq!(f.to_settings().unwrap_err(), "2 notes for 6 strings");
        // An unchanged form is the track's own settings.
        let same = TrackForm::of(&t);
        assert_eq!(same.to_settings().unwrap(), TrackSettings::of(&t));
        changed(&mut f, &unsaved, "nonsense", 1, "");
    }

    /// Chords lists every track; the track itself, picked when it shows
    /// none, means none (#353). The tuning's notes come first under Tuning.
    #[test]
    fn chords_lists_every_track_and_the_tuning_comes_first() {
        let unsaved = Tunings::default();
        let mut t = guitar();
        let names = ["A".to_owned(), "B".to_owned(), "C".to_owned()];
        let chords = |t: &Track| {
            fields(&TrackForm::of(t), &unsaved, "", false, 1, &names, &[])
                .into_iter()
                .find(|r| r.id == "chords-from")
                .unwrap()
        };
        let none = chords(&t);
        assert_eq!((none.options.len(), none.value), (3, 1));
        t.chords_from = 2;
        assert_eq!(chords(&t).value, 2);
        let rows = fields(&TrackForm::of(&t), &unsaved, "x", false, 1, &names, &[]);
        let at = |id: &str| rows.iter().position(|r| r.id == id).unwrap();
        let info = rows
            .iter()
            .position(|r| r.kind == effect_form::Kind::Info)
            .unwrap();
        assert!(info < at("key"));
    }

    /// "Played by" shows only when more than one installed instrument can
    /// play the track (#424); a track nobody chose for shows the first, a
    /// choice is kept in the settings, and a choice the track's class no
    /// longer offers is dropped.
    #[test]
    fn played_by_shows_a_real_choice_and_keeps_it() {
        let unsaved = Tunings::default();
        let player = |plugin: &str, instrument: &str, label: &str| Player {
            choice: PlayedBy {
                plugin: plugin.into(),
                instrument: instrument.into(),
            },
            label: label.into(),
        };
        let two = [
            player("me.sounds", "guitar", "Guitar"),
            player("me.daw", "midi-out", "MIDI Out"),
        ];
        let t = guitar();
        let row = |f: &TrackForm, players: &[Player]| {
            fields(f, &unsaved, "", false, 0, &[], players)
                .into_iter()
                .find(|r| r.id == "played-by")
        };
        let mut f = TrackForm::of(&t);
        assert!(row(&f, &two[..1]).is_none(), "one instrument: no choice");
        let shown = row(&f, &two).unwrap();
        assert_eq!((shown.options.len(), shown.value), (2, 0));
        assert_eq!(shown.options[1], "MIDI Out");
        f.played_by = Some(two[1].choice.clone());
        assert_eq!(row(&f, &two).unwrap().value, 1);
        assert_eq!(
            f.to_settings().unwrap().played_by,
            Some(two[1].choice.clone())
        );
        // Kept while offered; dropped when the track's new class lacks it.
        settle_player(&mut f, &two, &two);
        assert!(f.played_by.is_some());
        settle_player(&mut f, &two, &two[..1]);
        assert_eq!(f.played_by, None);
        // Not installed here: offered neither before nor after, so any edit
        // keeps it for the machine that has it.
        f.played_by = Some(two[1].choice.clone());
        settle_player(&mut f, &two[..1], &two[..1]);
        settle_player(&mut f, &[], &two[..1]);
        assert_eq!(f.played_by, Some(two[1].choice.clone()));
    }

    #[test]
    fn a_guitar_round_trips_and_retunes() {
        let unsaved = Tunings::default();
        let t = guitar();
        let f = TrackForm::of(&t);
        assert_eq!((f.instrument, f.strings, f.key, f.pattern), (25, 4, 4, 0));
        assert_eq!(f.notes, "E2 A2 D3 G3 B3 E4");
        assert_eq!(f.preview(&unsaved), "E2 A2 D3 G3 B3 E4 · E Standard");
        let s = f.to_settings().unwrap();
        assert_eq!(s, TrackSettings::of(&t));
        // Drop D.
        let mut d = f.clone();
        d.pattern = 1;
        d.key = 2;
        assert_eq!(d.preview(&unsaved), "D2 A2 D3 G3 B3 E4 · Drop D");
        // Other: DADGAD, octaves inferred.
        let mut o = f.clone();
        o.pattern = 4;
        o.notes = "D2 A D G A D".into();
        assert_eq!(o.preview(&unsaved), "D2 A2 D3 G3 A3 D4 · D A D G A D");
        o.notes = "D2 A D".into();
        assert_eq!(o.preview(&unsaved), "3 notes for 6 strings");
        // Seven strings, open: none.
        let mut seven = f.clone();
        seven.strings = 5;
        seven.pattern = 2;
        assert!(seven.to_settings().is_err());
        // Drums: no strings.
        let mut drums = f.clone();
        drums.instrument = 128;
        let s = drums.to_settings().unwrap();
        assert!(s.instrument.percussion && s.tuning.is_empty());
        let mut nameless = f;
        nameless.name = "  ".into();
        assert!(nameless.to_settings().is_err());
    }

    /// #447: Other shows the notes even while they make a named tuning, and
    /// a tuning of the user's own is listed, picked and named like any other.
    #[test]
    fn the_users_own_tunings_are_listed_after_other() {
        let t = guitar();
        let row = |f: &TrackForm, saved: &Tunings, id: &str| {
            fields(f, saved, "", false, 0, &[], &[])
                .into_iter()
                .find(|r| r.id == id)
        };
        let mut saved = Tunings::default();
        assert_eq!(Pattern::ALL[OTHER as usize], Pattern::Other);
        let mut f = TrackForm::of(&t);
        assert!(row(&f, &saved, "tuning-name").is_none());
        changed(&mut f, &saved, "pattern", OTHER, "");
        assert_eq!(row(&f, &saved, "notes").unwrap().text, "E2 A2 D3 G3 B3 E4");
        assert_eq!(row(&f, &saved, "tuning-name").unwrap().text, "");

        // The window makes the form from the track again for each change:
        // typed notes count without Other being picked in it.
        let mut f = TrackForm::of(&t);
        changed(&mut f, &saved, "notes", 0, "B1 A2 E3 B3 E4 D5");
        let six = f.tuning().unwrap();
        assert!(saved.save("Portuguese", &six));
        assert_eq!(f.preview(&saved), "B1 A2 E3 B3 E4 D5 \u{b7} Portuguese");
        let pattern = row(&f, &saved, "pattern").unwrap();
        assert_eq!(pattern.options.last().unwrap(), "Portuguese");
        assert_eq!(pattern.value, OTHER + 1);
        assert_eq!(row(&f, &saved, "tuning-name").unwrap().text, "Portuguese");

        // Picked on another track, it brings its number of strings.
        let seven = parse_notes("A1 D2 A2 D3 G3 A3 D4").unwrap();
        let seven: Vec<Pitch> = seven.into_iter().rev().collect();
        assert!(saved.save("Low A", &seven));
        let mut f = TrackForm::of(&t);
        changed(&mut f, &saved, "pattern", OTHER + 1, "");
        assert_eq!(f.to_settings().unwrap().tuning, seven);
        changed(&mut f, &saved, "pattern", OTHER + 2, "");
        assert_eq!(f.to_settings().unwrap().tuning, six);
    }

    #[test]
    fn notes_parse() {
        let p = |s: &str| parse_notes(s).map(|v| v.iter().map(|p| p.0).collect::<Vec<_>>());
        assert_eq!(p("E2 A2 D3").unwrap(), [40, 45, 50]);
        assert_eq!(p("Eb2 Ab Db").unwrap(), [39, 44, 49]);
        assert_eq!(p("C♯3").unwrap(), [49]);
        assert!(p("H2").is_err());
        assert!(p("").is_err());
        assert_eq!(transposition(0, false, true, Scope::Track), None);
        assert_eq!(
            transposition(-3, true, false, Scope::All).unwrap().amount,
            -3
        );
    }
}
