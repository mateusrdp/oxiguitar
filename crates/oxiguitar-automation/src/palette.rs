// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The palette's tools as commands ([`command_of`]: the app's palette uses
//! it too, so a tool does the same from a button and from here), and the
//! `palette` automation tool, which puts any of them on the places asked.
//!
//! A button switches: on, unless everything selected has it already, then
//! off. A caller asking from afar needs to say which, so here `on` sets:
//! `true` puts the item where it isn't, `false` takes it off where it is,
//! and places already so are left alone. Items that are values (a note
//! value, a dynamic, an accidental) or steps (a semitone up) are only put.

use oxiguitar_edit::{Caret, Command, Effect, Selection};
use oxiguitar_model::{BeatKind, Dynamic, NoteValue, Score, Simile, Tuplet};
use serde_json::{Map, Value, json};

use crate::target::{self, Place, Where, beat_at};
use crate::{At, Session, opts::Opts};

/// Every palette tool this tool puts, by its palette id.
pub const ITEMS: &[&str] = &[
    // Note values and rhythm.
    "whole",
    "half",
    "quarter",
    "eighth",
    "16th",
    "32nd",
    "64th",
    "rest",
    "dotted",
    "double-dotted",
    "tie",
    "multiple-ties",
    "triplet",
    // Bars.
    "repeat-start",
    "repeat-close",
    "free-time",
    "double-bar",
    "repeat-1-bar",
    "repeat-2-bars",
    // Pitch and spelling.
    "semitone-up",
    "semitone-down",
    "double-flat",
    "flat",
    "natural",
    "sharp",
    "double-sharp",
    "change-accidental",
    // Dynamics and marks.
    "ppp",
    "pp",
    "p",
    "mp",
    "mf",
    "f",
    "ff",
    "fff",
    "fermata",
    "sustain-pedal",
    "crescendo",
    "decrescendo",
    // Note effects.
    "dead",
    "ghost",
    "accent",
    "heavy-accent",
    "staccato",
    "let-ring",
    "palm-mute",
    "natural-harmonic",
    "artificial-harmonic",
    "hammer",
    "left-hand-tapping",
    "legato-slide",
    "shift-slide",
    "slide-in-below",
    "slide-in-above",
    "slide-out-down",
    "slide-out-up",
    "trill",
    "vibrato",
    "wide-vibrato",
    "upper-mordent",
    "lower-mordent",
    "turn",
    "inverted-turn",
    "string-number",
    // Beat effects.
    "grace-before",
    "grace-on",
    "tremolo-picking",
    "wide-bridge-vibrato",
    "bridge-vibrato",
    "fade-in",
    "fade-out",
    "volume-swell",
    "brush-down",
    "brush-up",
    "arpeggio-down",
    "arpeggio-up",
    "rasgueado",
    "tapping",
    "slap",
    "pop",
    "finger-golpe",
    "thumb-golpe",
    "pick-scrape-up",
    "pick-scrape-down",
    "dead-slap",
    "legato",
    "8va",
    "8vb",
    "15ma",
    "15mb",
    "slash",
    "barre",
    "beams-auto",
    "beams-force",
    "beams-break",
    "beams-break-secondary",
    "tuplet-groups",
];

/// The edit a palette tool makes at the caret.
pub fn command_of(id: &str) -> Option<Command> {
    Some(match id {
        "whole" => Command::Value(NoteValue::Whole),
        "half" => Command::Value(NoteValue::Half),
        "quarter" => Command::Value(NoteValue::Quarter),
        "eighth" => Command::Value(NoteValue::Eighth),
        "16th" => Command::Value(NoteValue::Sixteenth),
        "32nd" => Command::Value(NoteValue::ThirtySecond),
        "64th" => Command::Value(NoteValue::SixtyFourth),
        "rest" => Command::Rest,
        "dotted" => Command::Dot,
        "double-dotted" => Command::DoubleDot,
        "tie" => Command::Tie,
        "triplet" => Command::Tuplet(Tuplet::TRIPLET),
        "repeat-start" => Command::RepeatStart,
        "repeat-close" => Command::RepeatEnd,
        "free-time" => Command::FreeTime,
        "double-bar" => Command::DoubleBar,
        "semitone-up" => Command::SemitoneUp,
        "semitone-down" => Command::SemitoneDown,
        "multiple-ties" => Command::TieBeat,
        "ppp" => Command::Dynamic(Dynamic::PPP),
        "pp" => Command::Dynamic(Dynamic::PP),
        "p" => Command::Dynamic(Dynamic::P),
        "mp" => Command::Dynamic(Dynamic::MP),
        "mf" => Command::Dynamic(Dynamic::MF),
        "f" => Command::Dynamic(Dynamic::F),
        "ff" => Command::Dynamic(Dynamic::FF),
        "fff" => Command::Dynamic(Dynamic::FFF),
        "fermata" => Command::Fermata(None),
        "repeat-1-bar" => Command::Simile(Simile::Simple),
        "repeat-2-bars" => Command::Simile(Simile::FirstOfDouble),
        "sustain-pedal" => Command::Pedal,
        "double-flat" => Command::Spell(-2),
        "flat" => Command::Spell(-1),
        "natural" => Command::Spell(0),
        "sharp" => Command::Spell(1),
        "double-sharp" => Command::Spell(2),
        "change-accidental" => Command::Respell,
        "left-hand-fingering" => Command::NextFinger { right: false },
        _ => return effect_of(id).map(Command::Effect),
    })
}

/// The effect a palette effect tool switches.
pub fn effect_of(id: &str) -> Option<Effect> {
    use oxiguitar_edit::HarmonicKind as H;
    use oxiguitar_model::{
        Beaming, BeatTechnique, Golpe, GraceKind, Hairpin, Ornament, Ottava, Slide, StrokeDirection,
    };
    Some(match id {
        "ghost" => Effect::Ghost,
        "accent" => Effect::Accent,
        "heavy-accent" => Effect::HeavyAccent,
        "staccato" => Effect::Staccato,
        "let-ring" => Effect::LetRing,
        "palm-mute" => Effect::PalmMute,
        "dead" => Effect::Dead,
        "natural-harmonic" => Effect::Harmonic(H::Natural),
        "artificial-harmonic" => Effect::Harmonic(H::Artificial),
        "fade-in" => Effect::FadeIn,
        "grace-before" => Effect::Grace(GraceKind::BeforeBeat),
        "grace-on" => Effect::Grace(GraceKind::OnBeat),
        "hammer" => Effect::HammerPull,
        "tremolo-picking" => Effect::TremoloPicking,
        "left-hand-tapping" => Effect::LeftHandTap,
        "legato-slide" => Effect::Slide(Slide::Legato),
        "shift-slide" => Effect::Slide(Slide::Shift),
        "slide-in-below" => Effect::Slide(Slide::InFromBelow),
        "slide-in-above" => Effect::Slide(Slide::InFromAbove),
        "slide-out-down" => Effect::Slide(Slide::OutDown),
        "slide-out-up" => Effect::Slide(Slide::OutUp),
        "trill" => Effect::Trill,
        "vibrato" => Effect::Vibrato,
        "wide-bridge-vibrato" => Effect::WideVibrato,
        "brush-down" => Effect::Brush(StrokeDirection::Down),
        "brush-up" => Effect::Brush(StrokeDirection::Up),
        "tapping" => Effect::Technique(BeatTechnique::Tap),
        "slap" => Effect::Technique(BeatTechnique::Slap),
        "pop" => Effect::Technique(BeatTechnique::Pop),
        "wide-vibrato" => Effect::WideLeftVibrato,
        "bridge-vibrato" => Effect::BridgeVibrato,
        "upper-mordent" => Effect::Ornament(Ornament::UpperMordent),
        "lower-mordent" => Effect::Ornament(Ornament::LowerMordent),
        "turn" => Effect::Ornament(Ornament::Turn),
        "inverted-turn" => Effect::Ornament(Ornament::InvertedTurn),
        "string-number" => Effect::StringNumber,
        "fade-out" => Effect::FadeOut,
        "volume-swell" => Effect::VolumeSwell,
        "arpeggio-down" => Effect::Arpeggio(StrokeDirection::Down),
        "arpeggio-up" => Effect::Arpeggio(StrokeDirection::Up),
        "rasgueado" => Effect::Rasgueado,
        "finger-golpe" => Effect::Golpe(Golpe::Finger),
        "thumb-golpe" => Effect::Golpe(Golpe::Thumb),
        "pick-scrape-up" => Effect::PickScrape(StrokeDirection::Up),
        "pick-scrape-down" => Effect::PickScrape(StrokeDirection::Down),
        "dead-slap" => Effect::DeadSlap,
        // Legato is hammer-on and pull-off, sound and arc (#387): Guitar
        // Pro's slur (`Effect::Slur`) is read and kept, not put.
        "legato" => Effect::HammerPull,
        "crescendo" => Effect::Hairpin(Hairpin::Crescendo),
        "decrescendo" => Effect::Hairpin(Hairpin::Decrescendo),
        "8va" => Effect::Ottava(Ottava::Alta8),
        "8vb" => Effect::Ottava(Ottava::Bassa8),
        "15ma" => Effect::Ottava(Ottava::Alta15),
        "15mb" => Effect::Ottava(Ottava::Bassa15),
        "slash" => Effect::Slash,
        "barre" => Effect::Barre,
        "beams-auto" => Effect::Beaming(Beaming::Automatic),
        "beams-force" => Effect::Beaming(Beaming::Force),
        "beams-break" => Effect::Beaming(Beaming::Break),
        "beams-break-secondary" => Effect::Beaming(Beaming::BreakSecondary),
        "tuplet-groups" => Effect::TupletGroup,
        _ => return None,
    })
}

/// What an item acts on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Level {
    /// Each matching note.
    Note,
    /// Each beat.
    Beat,
    /// Each run of consecutive beats in one voice, as one selection.
    Run,
    /// Each bar of a staff.
    StaffBar,
    /// Each bar, every track at once.
    Bar,
}

/// How an item goes on and off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// On or off, and what the place has can be read.
    Switch,
    /// A value or a step: only put, where it isn't already.
    Put,
}

fn level(c: &Command) -> Level {
    match c {
        Command::Effect(Effect::Slur) | Command::Pedal => Level::Run,
        Command::Effect(e) if e.on_notes() => Level::Note,
        Command::Tie
        | Command::SemitoneUp
        | Command::SemitoneDown
        | Command::Spell(_)
        | Command::Respell => Level::Note,
        Command::RepeatStart | Command::RepeatEnd | Command::FreeTime | Command::DoubleBar => {
            Level::Bar
        }
        Command::Simile(_) => Level::StaffBar,
        _ => Level::Beat,
    }
}

fn kind(c: &Command) -> Kind {
    match c {
        Command::Effect(_)
        | Command::Dot
        | Command::DoubleDot
        | Command::Tie
        | Command::TieBeat
        | Command::Tuplet(_)
        | Command::RepeatStart
        | Command::RepeatEnd
        | Command::FreeTime
        | Command::DoubleBar
        | Command::Fermata(_)
        | Command::Simile(_) => Kind::Switch,
        _ => Kind::Put,
    }
}

/// Whether the place at `c` has the item now; `None` when it can't be
/// read (a step, which is always taken).
fn has(score: &Score, c: Caret, command: &Command) -> Option<bool> {
    let beat = beat_at(score, c);
    let bar = score.master_bars.get(c.bar);
    let note = beat.and_then(|b| {
        b.notes
            .iter()
            .find(|n| n.string().is_none_or(|s| s == c.string))
    });
    Some(match command {
        Command::Effect(e) if e.on_notes() => match (beat, note) {
            (Some(b), Some(n)) => e.on_note(b, n),
            _ => false,
        },
        Command::Effect(e) => beat.is_some_and(|b| e.on_beat(b)),
        Command::Value(v) => beat.is_some_and(|b| b.duration.value == *v),
        Command::Rest => beat.is_some_and(|b| b.kind == BeatKind::Rest),
        Command::Dot => beat.is_some_and(|b| b.duration.dots == 1),
        Command::DoubleDot => beat.is_some_and(|b| b.duration.dots == 2),
        Command::Tie => note.is_some_and(|n| n.tie),
        Command::TieBeat => {
            beat.is_some_and(|b| !b.notes.is_empty() && b.notes.iter().all(|n| n.tie))
        }
        Command::Tuplet(t) => beat.is_some_and(|b| b.duration.tuplets == [*t]),
        Command::RepeatStart => bar.is_some_and(|b| b.repeat_start),
        Command::RepeatEnd => bar.is_some_and(|b| b.repeat_end.is_some()),
        Command::FreeTime => bar.is_some_and(|b| b.free_time),
        Command::DoubleBar => bar.is_some_and(|b| b.double_bar),
        Command::Dynamic(d) => beat.is_some_and(|b| {
            b.effects.dynamic.or_else(|| {
                (b.kind == BeatKind::Notes)
                    .then(|| b.notes.first().map(|n| n.dynamic))
                    .flatten()
            }) == Some(*d)
        }),
        Command::Fermata(_) => c.voice_in(score).is_some_and(|v| {
            let at = oxiguitar_edit::onsets(v).get(c.beat).copied();
            bar.is_some_and(|m| m.fermatas.iter().any(|f| Some(f.position) == at))
        }),
        Command::Simile(s) => score
            .tracks
            .get(c.track)
            .and_then(|t| t.staves.get(c.staff))
            .and_then(|st| st.bars.get(c.bar))
            .is_some_and(|b| b.simile == Some(*s)),
        _ => return None,
    })
}

/// The tool's description, naming every item.
pub(crate) fn description() -> String {
    format!(
        "Puts a palette item on notes, beats or bars, or takes it off, as the palette's button does; on = true puts it where it isn't, false takes it off where it is. Items: {}.",
        ITEMS.join(", ")
    )
}

pub(crate) fn schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "item": {"type": "string", "enum": ITEMS,
                "description": "The palette item, by its id: note values, rest, dots, ties, triplet, repeats, dynamics, accidentals, and every note and beat effect"},
            "on": {"type": "boolean", "default": true,
                "description": "true puts it, false takes it off (only items that switch: effects, dots, ties, triplet, repeats, double bar, free time, fermata, repeat signs)"},
            "where": target::schema()
        },
        "required": ["item"],
        "additionalProperties": false
    })
}

/// The tool with its options read.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Job {
    item: &'static str,
    on: bool,
    place: Where,
}

impl Job {
    pub(crate) fn parse(map: &Map<String, Value>) -> Result<Job, String> {
        let o = Opts::new(map, &["item", "on", "where"])?;
        let name = o
            .text("item")?
            .ok_or("palette needs an item, such as \"palm-mute\"")?;
        let Some(item) = ITEMS
            .iter()
            .copied()
            .find(|i| i.eq_ignore_ascii_case(name.trim()))
        else {
            return Err(format!(
                "the palette has no item {name:?}; the items are {}",
                ITEMS.join(", ")
            ));
        };
        let on = o.flag("on", true)?;
        if !on && command_of(item).is_some_and(|c| kind(&c) == Kind::Put) {
            return Err(format!(
                "{item:?} can't be taken off: put another value in its place"
            ));
        }
        Ok(Job {
            item,
            on,
            place: target::of(map)?,
        })
    }

    pub(crate) fn run(&self, session: &mut Session, at: At) -> Result<String, String> {
        let command = command_of(self.item).ok_or("no such palette item")?;
        let level = level(&command);
        if matches!(level, Level::Bar | Level::StaffBar) {
            // Bars, whether or not they hold beats.
            let (first, last) = self.place.bars(&session.score, at)?;
            let tracks = match level {
                Level::Bar => vec![
                    self.place
                        .tracks(&session.score, at)?
                        .first()
                        .copied()
                        .unwrap_or(0),
                ],
                _ => self.place.tracks(&session.score, at)?,
            };
            for track in tracks {
                let staves = session
                    .score
                    .tracks
                    .get(track)
                    .map_or(0, |t| t.staves.len());
                let staves = if level == Level::Bar {
                    staves.min(1)
                } else {
                    staves
                };
                for staff in 0..staves {
                    let Some(start) = Caret::at_start(&session.score, track) else {
                        continue;
                    };
                    for bar in first..=last {
                        self.put(
                            session,
                            Caret {
                                staff,
                                bar,
                                ..start
                            },
                            &command,
                        );
                    }
                }
            }
            return Ok(command.label().to_owned());
        }
        let places = self.place.places(&session.score, at)?;
        if places.is_empty() {
            return Err("no beat or note there matches; nothing was changed".to_owned());
        }
        match level {
            Level::Note => {
                for p in &places {
                    if p.strings.is_empty() {
                        if p.notes {
                            self.put(session, p.caret, &command);
                        }
                    } else {
                        for &string in &p.strings {
                            self.put(session, Caret { string, ..p.caret }, &command);
                        }
                    }
                }
            }
            Level::Beat | Level::Bar | Level::StaffBar => {
                for p in &places {
                    self.put(session, p.caret, &command);
                }
            }
            Level::Run => self.runs(session, &places, &command),
        }
        Ok(command.label().to_owned())
    }

    /// The item at one place, when it isn't already as asked.
    fn put(&self, session: &mut Session, c: Caret, command: &Command) {
        if has(&session.score, c, command) == Some(self.on) {
            return;
        }
        session.apply(c, None, command.clone());
    }

    /// Slurs and the sustain pedal span beats: each run of consecutive
    /// beats in one voice is one selection, as if the user had selected
    /// it. Taken off, a slur goes beat by beat, as at the caret.
    fn runs(&self, session: &mut Session, places: &[Place], command: &Command) {
        if !self.on {
            for p in places {
                self.put(session, p.caret, command);
            }
            return;
        }
        let mut i = 0;
        while let Some(first) = places.get(i) {
            let mut j = i + 1;
            while let (Some(a), Some(b)) = (places.get(j - 1), places.get(j)) {
                let (a, b) = (a.caret, b.caret);
                let follows = (a.track, a.staff, a.voice) == (b.track, b.staff, b.voice)
                    && ((a.bar == b.bar && a.beat + 1 == b.beat)
                        || (a.bar + 1 == b.bar && b.beat == 0));
                if !follows {
                    break;
                }
                j += 1;
            }
            let run = places.get(i..j).unwrap_or_default();
            let all = run
                .iter()
                .all(|p| has(&session.score, p.caret, command) == Some(true));
            if !all {
                let (c, l) = (first.caret, run.last().map_or(first.caret, |p| p.caret));
                let selection = (run.len() > 1).then_some(Selection::Beats {
                    track: c.track,
                    staff: c.staff,
                    voice: c.voice,
                    from: (c.bar, c.beat),
                    to: (l.bar, l.beat),
                });
                session.apply(c, selection, command.clone());
            }
            i = j;
        }
    }
}
