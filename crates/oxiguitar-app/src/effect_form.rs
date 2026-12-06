// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The Note tab (M3 slice 6), without window code: the
//! caret's note and beat as rows of fields, and what a change to a field
//! does (Mateus, 20 Oct 2026: the right area edits them, and it is where
//! the effects' values change).
//!
//! A switch (a tickbox) sends the effect's own command, so it acts as its
//! key does, on the selection too; a choice or a number sets a value with
//! [`NoteChange`] or [`BeatChange`]; the bend and the whammy bar open
//! their editor.

use oxiguitar_edit::{BeatChange, Caret, Command, Effect, NoteChange};
use oxiguitar_model::{
    Accent, Barre, Beaming, Beat, BeatKind, BeatTechnique, Dynamic, Fade, FermataKind, GraceKind,
    Harmonic, Note, NotePlace, NoteValue, Ornament, Rasgueado, Score, Slide, Stroke,
    StrokeDirection, Trill, Vibrato,
};

/// What a row shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A heading.
    Heading,
    /// A tickbox.
    Switch,
    /// A drop-down.
    Choice,
    /// A number.
    Number,
    /// A button that opens an editor, with a summary beside it.
    Button,
    /// A line of text, set on Enter or when the keyboard leaves it.
    Text,
    /// A row of numbered tickboxes (the options are their numbers), the
    /// value one bit per box, the first box the lowest bit.
    Ticks,
    /// A line of small text; the value is 1 when it says what is wrong.
    Info,
    /// A colour, picked on a colour wheel (#383); `value` is `0xRRGGBB`, or
    /// -1 for none.
    Colour,
    /// A drop-down whose list narrows to the options holding the words
    /// typed (#381), for long lists such as the instruments.
    Search,
}

/// One row of the Note or Bar tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Field {
    /// What a change names.
    pub(crate) id: &'static str,
    pub(crate) label: String,
    pub(crate) kind: Kind,
    /// On or off; the option picked; the number.
    pub(crate) value: i32,
    /// A choice's options; a button's summary as its only entry.
    pub(crate) options: Vec<String>,
    /// A number's range.
    pub(crate) min: i32,
    pub(crate) max: i32,
    /// A text's text.
    pub(crate) text: String,
    /// What a tickbox reads in place of its label: words and symbols, a
    /// symbol by its key in [`crate::icons::INSPECTOR`] (#353: "Da", the
    /// segno, "al", the coda); empty for the label.
    pub(crate) parts: Vec<Part>,
}

/// A piece of a tickbox's reading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    Text(&'static str),
    Symbol(&'static str),
}

/// A section's heading; `id` names it for folding (#389).
pub(crate) fn heading(id: &'static str, label: String) -> Field {
    Field {
        id,
        label,
        kind: Kind::Heading,
        value: 0,
        options: Vec::new(),
        min: 0,
        max: 0,
        text: String::new(),
        parts: Vec::new(),
    }
}

pub(crate) fn switch(id: &'static str, label: &str, on: bool) -> Field {
    Field {
        id,
        label: label.to_owned(),
        kind: Kind::Switch,
        value: i32::from(on),
        options: Vec::new(),
        min: 0,
        max: 1,
        text: String::new(),
        parts: Vec::new(),
    }
}

pub(crate) fn choice(id: &'static str, label: &str, options: &[&str], picked: usize) -> Field {
    Field {
        id,
        label: label.to_owned(),
        kind: Kind::Choice,
        value: i32::try_from(picked).unwrap_or(0),
        options: options.iter().map(|o| (*o).to_owned()).collect(),
        min: 0,
        max: 0,
        text: String::new(),
        parts: Vec::new(),
    }
}

pub(crate) fn number(id: &'static str, label: &str, value: u8, max: u8) -> Field {
    number_in(id, label, i32::from(value), 0, i32::from(max))
}

/// A number in any range.
pub(crate) fn number_in(id: &'static str, label: &str, value: i32, min: i32, max: i32) -> Field {
    Field {
        id,
        label: label.to_owned(),
        kind: Kind::Number,
        value,
        options: Vec::new(),
        min,
        max,
        text: String::new(),
        parts: Vec::new(),
    }
}

/// A line of text.
pub(crate) fn text(id: &'static str, label: &str, text: &str) -> Field {
    Field {
        id,
        label: label.to_owned(),
        kind: Kind::Text,
        value: 0,
        options: Vec::new(),
        min: 0,
        max: 0,
        text: text.to_owned(),
        parts: Vec::new(),
    }
}

/// A line of small text under the rows above it, red when `error`.
pub(crate) fn info(text: &str, error: bool) -> Field {
    Field {
        id: "",
        label: text.to_owned(),
        kind: Kind::Info,
        value: i32::from(error),
        options: Vec::new(),
        min: 0,
        max: 0,
        text: String::new(),
        parts: Vec::new(),
    }
}

/// A row of tickboxes labelled `names`, `bits` telling which are on.
pub(crate) fn ticks(id: &'static str, label: &str, names: Vec<String>, bits: i32) -> Field {
    Field {
        id,
        label: label.to_owned(),
        kind: Kind::Ticks,
        value: bits,
        options: names,
        min: 0,
        max: 0,
        text: String::new(),
        parts: Vec::new(),
    }
}

/// A colour row: `value` is `0xRRGGBB`, or -1 for none.
pub(crate) fn colour(id: &'static str, label: &str, value: i32) -> Field {
    Field {
        id,
        label: label.to_owned(),
        kind: Kind::Colour,
        value,
        options: Vec::new(),
        min: 0,
        max: 0,
        text: String::new(),
        parts: Vec::new(),
    }
}

pub(crate) fn button(id: &'static str, label: &str, summary: String) -> Field {
    Field {
        id,
        label: label.to_owned(),
        kind: Kind::Button,
        value: 0,
        options: vec![summary],
        min: 0,
        max: 0,
        text: String::new(),
        parts: Vec::new(),
    }
}

const ACCENTS: [&str; 3] = ["None", "Accent", "Heavy accent"];
const SLIDES_IN: [&str; 3] = ["None", "From below", "From above"];
const SLIDES_OUT: [&str; 5] = ["None", "Shift", "Legato", "Downwards", "Upwards"];
const HARMONICS: [&str; 7] = [
    "None",
    "Natural",
    "Artificial",
    "Tapped",
    "Pinch",
    "Semi",
    "Feedback",
];
const TRILLS: [&str; 4] = ["None", "Sixteenths", "Thirty-seconds", "Sixty-fourths"];
const TRILL_SPEEDS: [NoteValue; 3] = [
    NoteValue::Sixteenth,
    NoteValue::ThirtySecond,
    NoteValue::SixtyFourth,
];
const LEFT: [&str; 6] = ["None", "Thumb", "1", "2", "3", "4"];
const RIGHT: [&str; 6] = ["None", "p", "i", "m", "a", "c"];
const DYNAMICS: [&str; 8] = ["ppp", "pp", "p", "mp", "mf", "f", "ff", "fff"];
const DYNAMIC_VALUES: [Dynamic; 8] = [
    Dynamic::PPP,
    Dynamic::PP,
    Dynamic::P,
    Dynamic::MP,
    Dynamic::MF,
    Dynamic::F,
    Dynamic::FF,
    Dynamic::FFF,
];
const TREMOLOS: [&str; 4] = ["None", "Eighths", "Sixteenths", "Thirty-seconds"];
const TREMOLO_SPEEDS: [NoteValue; 3] = [
    NoteValue::Eighth,
    NoteValue::Sixteenth,
    NoteValue::ThirtySecond,
];
const DIRECTIONS: [&str; 3] = ["None", "Down", "Up"];
const BRUSH_SPEEDS: [&str; 5] = [
    "A sixty-fourth",
    "A thirty-second",
    "A sixteenth",
    "An eighth",
    "A quarter",
];
const BRUSH_VALUES: [NoteValue; 5] = [
    NoteValue::SixtyFourth,
    NoteValue::ThirtySecond,
    NoteValue::Sixteenth,
    NoteValue::Eighth,
    NoteValue::Quarter,
];
const TECHNIQUES: [&str; 4] = ["None", "Tapping", "Slap", "Pop"];
const BEAMINGS: [&str; 4] = ["Automatic", "Force", "Break", "Break secondary"];
const BEAMING_VALUES: [Beaming; 4] = [
    Beaming::Automatic,
    Beaming::Force,
    Beaming::Break,
    Beaming::BreakSecondary,
];
const GRACES: [&str; 3] = ["None", "Before the beat", "On the beat"];
const VIBRATOS: [&str; 3] = ["None", "Slight", "Wide"];
const VIBRATO_VALUES: [Vibrato; 2] = [Vibrato::Slight, Vibrato::Wide];
const ORNAMENTS: [&str; 5] = [
    "None",
    "Upper mordent",
    "Lower mordent",
    "Turn",
    "Inverted turn",
];
const ORNAMENT_VALUES: [Ornament; 4] = [
    Ornament::UpperMordent,
    Ornament::LowerMordent,
    Ornament::Turn,
    Ornament::InvertedTurn,
];
const FADES: [&str; 4] = ["None", "Fade in", "Fade out", "Volume swell"];
const FADE_VALUES: [Fade; 3] = [Fade::In, Fade::Out, Fade::Swell];
const FERMATAS: [&str; 4] = ["None", "Short", "Medium", "Long"];
const FERMATA_VALUES: [FermataKind; 3] =
    [FermataKind::Short, FermataKind::Medium, FermataKind::Long];
const BARRES: [&str; 3] = ["None", "Full", "Half"];

/// The index of `v` in `values`, from 1, or 0 for none.
fn pick_of<T: PartialEq>(values: &[T], v: Option<T>) -> usize {
    v.and_then(|v| values.iter().position(|x| *x == v))
        .map_or(0, |i| i + 1)
}

/// The value picked at `pick` (0 for none) in `values`.
fn picked<T: Copy>(values: &[T], pick: usize) -> Option<Option<T>> {
    match pick {
        0 => Some(None),
        i => values.get(i - 1).copied().map(Some),
    }
}

/// The rasgueado patterns' names, "None" first.
fn rasgueados() -> Vec<String> {
    std::iter::once("None".to_owned())
        .chain(Rasgueado::ALL.iter().map(|r| r.name()))
        .collect()
}

/// The caret's beat, its note (on the caret's string; on a staff without
/// strings, the beat's first), and whether the staff has strings.
fn here(
    score: &Score,
    c: Caret,
    drum_step: Option<i32>,
) -> Option<(&Beat, Option<&Note>, bool, u8)> {
    let track = score.tracks.get(c.track)?;
    let staff = track.staves.get(c.staff)?;
    let strings = staff.string_count() > 0 && !track.instrument.percussion;
    let beat = c.voice_in(score)?.beats.get(c.beat)?;
    if beat.kind == BeatKind::Empty {
        return None;
    }
    let on_step = |n: &&Note| match n.place {
        NotePlace::Pitched(p) => Some(oxiguitar_model::drums::element(p).step) == drum_step,
        NotePlace::Fretted { .. } => false,
    };
    let note = if staff.string_count() > 0 {
        beat.notes.iter().find(|n| n.string() == Some(c.string))
    } else if track.instrument.percussion && drum_step.is_some() {
        // A drum track's caret on a line or space: the element there.
        beat.notes.iter().find(on_step)
    } else {
        beat.notes.first()
    };
    let note = note.filter(|_| beat.kind == BeatKind::Notes);
    Some((beat, note, strings, staff.fret_count))
}

/// A bend's or whammy curve's summary: its furthest pitch.
fn curve_summary(b: Option<&oxiguitar_model::Bend>) -> String {
    let Some(far) = b.and_then(|b| {
        b.points
            .iter()
            .map(|p| p.cents)
            .max_by_key(|c| c.unsigned_abs())
    }) else {
        return "None".to_owned();
    };
    let rows = (far / crate::bend_form::ROW_CENTS).abs();
    let names = crate::bend_form::amounts();
    let name = usize::try_from(rows - 1)
        .ok()
        .and_then(|i| names.get(i).cloned())
        .unwrap_or_else(|| format!("{far} cents"));
    if far < 0 { format!("−{name}") } else { name }
}

/// A note value as the Note tab's heading names it: in numbers, "16th"
/// (#353), and in words where a number reads oddly (a whole note isn't a
/// "1st").
fn note_value_name(v: NoteValue) -> &'static str {
    match v {
        NoteValue::DoubleWhole => "double whole",
        NoteValue::Whole => "whole",
        NoteValue::Half => "2nd",
        NoteValue::Quarter => "4th",
        NoteValue::Eighth => "8th",
        NoteValue::Sixteenth => "16th",
        NoteValue::ThirtySecond => "32nd",
        NoteValue::SixtyFourth => "64th",
        _ => "note",
    }
}

/// The rows for the caret's note and beat: none on an empty place.
pub(crate) fn fields(score: &Score, c: Caret, drum_step: Option<i32>) -> Vec<Field> {
    let Some((beat, note, strings, frets)) = here(score, c, drum_step) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let drums = score
        .tracks
        .get(c.track)
        .is_some_and(|t| t.instrument.percussion);
    if let Some(n) = note {
        let fx = &n.effects;
        out.push(heading(
            "heading-note",
            match n.place {
                // The string and fret are on the page already (#353).
                NotePlace::Fretted { .. } => "Note".to_owned(),
                NotePlace::Pitched(p) if drums => {
                    let e = oxiguitar_model::drums::element(p);
                    format!("Note · {} ({})", e.name, e.key)
                }
                NotePlace::Pitched(p) => format!("Note · {}", p.name()),
            },
        ));
        if let (true, NotePlace::Pitched(p)) = (drums, n.place) {
            // Any General MIDI drum, for the elements of the middle line and
            // to change one without the keys.
            let all = oxiguitar_model::drums::all();
            let names: Vec<String> = all
                .iter()
                .map(|e| format!("{} ({})", e.name, e.key))
                .collect();
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            let at = all.iter().position(|e| e.key == p.0).unwrap_or(0);
            out.push(choice("drum", "Drum", &names, at));
        }
        out.push(switch("dead", "Dead note", fx.dead));
        out.push(switch("ghost", "Ghost note", fx.ghost));
        out.push(choice(
            "accent",
            "Accent",
            &ACCENTS,
            match fx.accent {
                None => 0,
                Some(Accent::Normal) => 1,
                Some(Accent::Heavy) => 2,
            },
        ));
        out.push(switch("staccato", "Staccato", fx.staccato));
        let fretted = strings && matches!(n.place, NotePlace::Fretted { .. });
        if fretted {
            // Legato is hammer-on and pull-off (#387).
            out.push(switch(
                "hammer",
                "Legato (hammer-on / pull-off)",
                fx.hammer_pull,
            ));
            let slide_in = fx.slides.iter().find_map(|s| match s {
                Slide::InFromBelow => Some(1),
                Slide::InFromAbove => Some(2),
                _ => None,
            });
            let slide_out = fx.slides.iter().find_map(|s| match s {
                Slide::Shift => Some(1),
                Slide::Legato => Some(2),
                Slide::OutDown => Some(3),
                Slide::OutUp => Some(4),
                _ => None,
            });
            out.push(choice(
                "slide-in",
                "Slide in",
                &SLIDES_IN,
                slide_in.unwrap_or(0),
            ));
            out.push(choice(
                "slide-out",
                "Slide out",
                &SLIDES_OUT,
                slide_out.unwrap_or(0),
            ));
            out.push(choice(
                "vibrato",
                "Vibrato",
                &VIBRATOS,
                pick_of(&VIBRATO_VALUES, fx.vibrato),
            ));
            out.push(switch("palm-mute", "Palm mute", fx.palm_mute));
            out.push(switch(
                "let-ring",
                "Let ring",
                fx.let_ring || beat.effects.let_ring,
            ));
            out.push(switch("lh-tap", "Tapping", fx.left_hand_tap));
            let (h, value) = match fx.harmonic {
                None => (0, None),
                Some(Harmonic::Natural) => (1, None),
                Some(Harmonic::Artificial { semitones }) => (2, Some(semitones)),
                Some(Harmonic::Tapped { fret }) => (3, Some(fret)),
                Some(Harmonic::Pinch) => (4, None),
                Some(Harmonic::Semi) => (5, None),
                Some(Harmonic::Feedback) => (6, None),
            };
            out.push(choice("harmonic", "Harmonic", &HARMONICS, h));
            if let Some(v) = value {
                let label = if h == 2 {
                    "Semitones up"
                } else {
                    "Frets up, tapped"
                };
                out.push(number("harmonic-value", label, v, 48));
            }
            let speed = fx
                .trill
                .and_then(|t| TRILL_SPEEDS.iter().position(|s| *s == t.speed))
                .map_or(if fx.trill.is_some() { 1 } else { 0 }, |i| i + 1);
            out.push(choice("trill", "Trill", &TRILLS, speed));
            if let Some(t) = fx.trill {
                out.push(number("trill-fret", "With fret", t.fret, frets.min(99)));
            }
            out.push(button("bend", "Bend", curve_summary(fx.bend.as_ref())));
        }
        out.push(choice(
            "ornament",
            "Ornament",
            &ORNAMENTS,
            pick_of(&ORNAMENT_VALUES, fx.ornament),
        ));
        out.push(choice(
            "left-finger",
            "Left hand",
            &LEFT,
            fx.left_finger.map_or(0, |f| usize::from(f) + 1),
        ));
        out.push(choice(
            "right-finger",
            "Right hand",
            &RIGHT,
            fx.right_finger.map_or(0, |f| usize::from(f) + 1),
        ));
    }
    let fx = &beat.effects;
    let rest = beat.kind == BeatKind::Rest;
    out.push(heading(
        "heading-beat",
        format!(
            "{} · {}",
            if rest { "Rest" } else { "Beat" },
            note_value_name(beat.duration.value)
        ),
    ));
    let dynamic = fx
        .dynamic
        .or_else(|| beat.notes.first().map(|n| n.dynamic))
        .unwrap_or_default();
    out.push(choice(
        "dynamic",
        "Dynamic",
        &DYNAMICS,
        DYNAMIC_VALUES
            .iter()
            .position(|d| *d == dynamic)
            .unwrap_or(5),
    ));
    let chord = beat
        .chord
        .and_then(|i| score.tracks.get(c.track)?.chords.get(i))
        .map_or_else(|| "None".to_owned(), |d| d.name.clone());
    out.push(button("chord", "Chord", chord));
    // The text shown at this beat, whichever voice holds it (#153).
    let shown = c
        .text_beat(score)
        .and_then(|t| t.voice_in(score)?.beats.get(t.beat))
        .map_or("", |b| b.text.as_str());
    let text = if shown.is_empty() {
        "None".to_owned()
    } else {
        shown.to_owned()
    };
    out.push(button("text", "Text", text));
    let fermata = c.voice_in(score).and_then(|v| {
        let at = oxiguitar_edit::onsets(v).get(c.beat).copied()?;
        score
            .master_bars
            .get(c.bar)?
            .fermatas
            .iter()
            .find(|f| f.position == at)
            .map(|f| f.kind)
    });
    out.push(choice(
        "fermata",
        "Fermata",
        &FERMATAS,
        pick_of(&FERMATA_VALUES, fermata),
    ));
    if rest {
        return out;
    }
    // Beaming left the palette for here (#387).
    out.push(choice(
        "beaming",
        "Beaming",
        &BEAMINGS,
        BEAMING_VALUES
            .iter()
            .position(|m| *m == beat.beaming)
            .unwrap_or(0),
    ));
    let tremolo = fx
        .tremolo_picking
        .or_else(|| beat.notes.iter().find_map(|n| n.effects.tremolo_picking));
    out.push(choice(
        "tremolo",
        "Tremolo picking",
        &TREMOLOS,
        tremolo.map_or(0, |t| {
            TREMOLO_SPEEDS
                .iter()
                .position(|s| *s == t)
                .map_or(2, |i| i + 1)
        }),
    ));
    out.push(choice(
        "grace",
        "Grace note",
        &GRACES,
        match beat.grace {
            None => 0,
            Some(GraceKind::BeforeBeat) => 1,
            Some(GraceKind::OnBeat) => 2,
        },
    ));
    out.push(choice(
        "fade",
        "Fade",
        &FADES,
        pick_of(&FADE_VALUES, fx.fade),
    ));
    if strings && !beat.notes.is_empty() {
        let direction = |d: Option<StrokeDirection>| match d {
            None => 0,
            Some(StrokeDirection::Down) => 1,
            Some(StrokeDirection::Up) => 2,
        };
        out.push(choice(
            "brush",
            "Brush",
            &DIRECTIONS,
            direction(fx.stroke.map(|s| s.direction)),
        ));
        if let Some(s) = fx.stroke {
            out.push(choice(
                "brush-speed",
                "Brush over",
                &BRUSH_SPEEDS,
                BRUSH_VALUES.iter().position(|v| *v == s.speed).unwrap_or(2),
            ));
        }
        out.push(choice(
            "arpeggio",
            "Arpeggio",
            &DIRECTIONS,
            direction(fx.arpeggio),
        ));
        out.push(choice(
            "pick",
            "Pick stroke",
            &DIRECTIONS,
            direction(fx.pick_stroke),
        ));
        out.push(choice(
            "pick-scrape",
            "Pick scrape",
            &DIRECTIONS,
            direction(fx.pick_scrape),
        ));
        out.push(choice(
            "technique",
            "Technique",
            &TECHNIQUES,
            match fx.technique {
                None => 0,
                Some(BeatTechnique::Tap) => 1,
                Some(BeatTechnique::Slap) => 2,
                Some(BeatTechnique::Pop) => 3,
            },
        ));
        // The whammy bar's vibrato, then its curve (#353: one short label
        // each, side by side).
        out.push(choice(
            "bridge-vibrato",
            "Whammy",
            &VIBRATOS,
            pick_of(&VIBRATO_VALUES, fx.bridge_vibrato),
        ));
        out.push(button(
            "whammy",
            "Whammy bar",
            curve_summary(fx.whammy.as_ref()),
        ));
        let names = rasgueados();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        out.push(choice(
            "rasgueado",
            "Rasgueado",
            &names,
            pick_of(&Rasgueado::ALL, fx.rasgueado),
        ));
        out.push(choice(
            "barre",
            "Extended barre",
            &BARRES,
            beat.barre.map_or(0, |b| if b.half { 2 } else { 1 }),
        ));
        if let Some(b) = beat.barre {
            out.push(number("barre-fret", "Barre fret", b.fret, frets.min(99)));
        }
    }
    out
}

/// The direction a None / Down / Up row picks.
fn direction_of(pick: usize) -> Option<StrokeDirection> {
    match pick {
        0 => None,
        1 => Some(StrokeDirection::Down),
        _ => Some(StrokeDirection::Up),
    }
}

/// What a change to a field does.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Action {
    /// An edit at the caret (or on the selection).
    Edit(Command),
    /// The bend editor.
    Bend,
    /// The whammy bar's editor.
    Whammy,
    /// The chord dialog.
    Chord,
    /// The beat's text.
    Text,
}

/// The field `id` changed to `value` (on or off, the option picked, the
/// number): what to do. `None` when nothing changes.
pub(crate) fn changed(
    score: &Score,
    c: Caret,
    drum_step: Option<i32>,
    id: &str,
    value: i32,
) -> Option<Action> {
    let (beat, note, _, _) = here(score, c, drum_step)?;
    let pick = usize::try_from(value).ok();
    let fx = note.map(|n| &n.effects);
    let effect = |e: Effect| Some(Action::Edit(Command::Effect(e)));
    let note_change = |n: NoteChange| Some(Action::Edit(Command::Note(n)));
    let beat_change = |b: BeatChange| Some(Action::Edit(Command::Beat(b)));
    match id {
        "drum" => {
            let NotePlace::Pitched(from) = note?.place else {
                return None;
            };
            let to = oxiguitar_model::drums::all().get(pick?)?.key;
            Some(Action::Edit(Command::ChangeDrum { from: from.0, to }))
        }
        "dead" => effect(Effect::Dead),
        "ghost" => effect(Effect::Ghost),
        "staccato" => effect(Effect::Staccato),
        "hammer" => effect(Effect::HammerPull),
        "palm-mute" => effect(Effect::PalmMute),
        "let-ring" => effect(Effect::LetRing),
        "lh-tap" => effect(Effect::LeftHandTap),
        "vibrato" => note_change(NoteChange::Vibrato(picked(&VIBRATO_VALUES, pick?)?)),
        "ornament" => note_change(NoteChange::Ornament(picked(&ORNAMENT_VALUES, pick?)?)),
        "fade" => beat_change(BeatChange::Fade(picked(&FADE_VALUES, pick?)?)),
        "bridge-vibrato" => beat_change(BeatChange::BridgeVibrato(picked(&VIBRATO_VALUES, pick?)?)),
        "rasgueado" => beat_change(BeatChange::Rasgueado(picked(&Rasgueado::ALL, pick?)?)),
        "barre" => {
            let fret = beat.barre.map_or_else(
                || {
                    beat.notes
                        .iter()
                        .filter_map(|n| match n.place {
                            NotePlace::Fretted { fret, .. } if fret > 0 => Some(fret),
                            _ => None,
                        })
                        .min()
                        .unwrap_or(1)
                },
                |b| b.fret,
            );
            beat_change(BeatChange::Barre(match pick? {
                0 => None,
                i => Some(Barre { fret, half: i == 2 }),
            }))
        }
        "barre-fret" => beat_change(BeatChange::Barre(Some(Barre {
            fret: u8::try_from(value).ok()?,
            ..beat.barre?
        }))),
        "fermata" => Some(Action::Edit(Command::Fermata(match pick? {
            // None takes the one there off.
            0 => None,
            i => Some(*FERMATA_VALUES.get(i - 1)?),
        }))),
        "bend" => Some(Action::Bend),
        "whammy" => Some(Action::Whammy),
        "chord" => Some(Action::Chord),
        "text" => Some(Action::Text),
        "accent" => note_change(NoteChange::Accent(match pick? {
            0 => None,
            1 => Some(Accent::Normal),
            _ => Some(Accent::Heavy),
        })),
        "slide-in" => note_change(NoteChange::SlideIn(match pick? {
            0 => None,
            1 => Some(Slide::InFromBelow),
            _ => Some(Slide::InFromAbove),
        })),
        "slide-out" => note_change(NoteChange::SlideOut(match pick? {
            0 => None,
            1 => Some(Slide::Shift),
            2 => Some(Slide::Legato),
            3 => Some(Slide::OutDown),
            _ => Some(Slide::OutUp),
        })),
        "harmonic" => {
            // A value already set carries over between artificial and
            // tapped.
            let kept = match fx?.harmonic {
                Some(Harmonic::Artificial { semitones }) => semitones,
                Some(Harmonic::Tapped { fret }) => fret,
                _ => 12,
            };
            note_change(NoteChange::Harmonic(match pick? {
                0 => None,
                1 => Some(Harmonic::Natural),
                2 => Some(Harmonic::Artificial { semitones: kept }),
                3 => Some(Harmonic::Tapped { fret: kept }),
                4 => Some(Harmonic::Pinch),
                5 => Some(Harmonic::Semi),
                _ => Some(Harmonic::Feedback),
            }))
        }
        "harmonic-value" => {
            let v = u8::try_from(value).ok()?;
            note_change(NoteChange::Harmonic(match fx?.harmonic? {
                Harmonic::Artificial { .. } => Some(Harmonic::Artificial { semitones: v }),
                Harmonic::Tapped { .. } => Some(Harmonic::Tapped { fret: v }),
                _ => return None,
            }))
        }
        "trill" => {
            let n = note?;
            // A new trill alternates with the next note of the key (#385).
            let fret = match (fx?.trill, n.place) {
                (Some(t), _) => t.fret,
                (None, NotePlace::Fretted { string, fret }) => oxiguitar_edit::trill_fret(
                    score.tracks.get(c.track)?.staves.get(c.staff)?,
                    string,
                    fret,
                    score.master_bars.get(c.bar)?.key_signature.fifths,
                )?,
                (None, NotePlace::Pitched(_)) => return None,
            };
            note_change(NoteChange::Trill(match pick? {
                0 => None,
                i => Some(Trill {
                    fret,
                    speed: *TRILL_SPEEDS.get(i - 1)?,
                }),
            }))
        }
        "trill-fret" => {
            let t = fx?.trill?;
            note_change(NoteChange::Trill(Some(Trill {
                fret: u8::try_from(value).ok()?,
                ..t
            })))
        }
        "left-finger" | "right-finger" => {
            let f = match pick? {
                0 => None,
                i => Some(u8::try_from(i - 1).ok()?),
            };
            note_change(if id == "left-finger" {
                NoteChange::LeftFinger(f)
            } else {
                NoteChange::RightFinger(f)
            })
        }
        "dynamic" => Some(Action::Edit(Command::Dynamic(*DYNAMIC_VALUES.get(pick?)?))),
        "tremolo" => beat_change(BeatChange::Tremolo(match pick? {
            0 => None,
            i => Some(*TREMOLO_SPEEDS.get(i - 1)?),
        })),
        "grace" => beat_change(BeatChange::Grace(match pick? {
            0 => None,
            1 => Some(GraceKind::BeforeBeat),
            _ => Some(GraceKind::OnBeat),
        })),
        "brush" => {
            let speed = beat
                .effects
                .stroke
                .map_or(NoteValue::Sixteenth, |s| s.speed);
            beat_change(BeatChange::Stroke(match pick? {
                0 => None,
                1 => Some(Stroke {
                    direction: StrokeDirection::Down,
                    speed,
                }),
                _ => Some(Stroke {
                    direction: StrokeDirection::Up,
                    speed,
                }),
            }))
        }
        "brush-speed" => {
            let s = beat.effects.stroke?;
            beat_change(BeatChange::Stroke(Some(Stroke {
                speed: *BRUSH_VALUES.get(pick?)?,
                ..s
            })))
        }
        "pick" => beat_change(BeatChange::PickStroke(direction_of(pick?))),
        "arpeggio" => beat_change(BeatChange::Arpeggio(direction_of(pick?))),
        "pick-scrape" => beat_change(BeatChange::PickScrape(direction_of(pick?))),
        "beaming" => beat_change(BeatChange::Beaming(*BEAMING_VALUES.get(pick?)?)),
        "technique" => beat_change(BeatChange::Technique(match pick? {
            0 => None,
            1 => Some(BeatTechnique::Tap),
            2 => Some(BeatTechnique::Slap),
            _ => Some(BeatTechnique::Pop),
        })),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::indexing_slicing)]

    use super::*;
    use oxiguitar_edit::{History, apply, new_score};

    fn at(beat: usize, string: u8) -> Caret {
        Caret {
            beat,
            string,
            ..Caret::at_start(&new_score(), 0).unwrap()
        }
    }

    fn with_note() -> Score {
        let mut s = new_score();
        let mut h = History::new();
        apply(
            &mut s,
            &mut h,
            at(0, 2),
            None,
            Command::Fret {
                fret: 5,
                again: false,
            },
        )
        .unwrap();
        s
    }

    fn field<'a>(f: &'a [Field], id: &str) -> &'a Field {
        f.iter().find(|f| f.id == id).unwrap()
    }

    #[test]
    fn the_caret_s_note_and_beat_as_rows() {
        let mut s = with_note();
        let f = fields(&s, at(0, 2), None);
        assert_eq!(f[0].label, "Note");
        assert_eq!(f[0].kind, Kind::Heading);
        assert_eq!(field(&f, "bend").options, ["None"]);
        assert!(f.iter().any(|f| f.label == "Beat · 4th"));
        // No note on string 3: only the beat.
        let f = fields(&s, at(0, 3), None);
        assert_eq!(f[0].label, "Beat · 4th");
        // A trill shows its fret.
        let mut h = History::new();
        let c = at(0, 2);
        let a = changed(&s, c, None, "trill", 2).unwrap();
        let Action::Edit(cmd) = a else { panic!() };
        apply(&mut s, &mut h, c, None, cmd).unwrap();
        let f = fields(&s, c, None);
        assert_eq!(field(&f, "trill").value, 2);
        assert_eq!(field(&f, "trill-fret").value, 6);
        assert_eq!(field(&f, "trill-fret").max, 24);
        // A harmonic's value.
        let Action::Edit(cmd) = changed(&s, c, None, "harmonic", 3).unwrap() else {
            panic!()
        };
        apply(&mut s, &mut h, c, None, cmd).unwrap();
        let f = fields(&s, c, None);
        assert_eq!(field(&f, "harmonic-value").label, "Frets up, tapped");
        assert_eq!(field(&f, "harmonic-value").value, 12);
        assert_eq!(
            changed(&s, c, None, "harmonic-value", 7),
            Some(Action::Edit(Command::Note(NoteChange::Harmonic(Some(
                Harmonic::Tapped { fret: 7 }
            )))))
        );
        // A rest: its dynamic only.
        apply(&mut s, &mut h, at(1, 2), None, Command::Rest).unwrap();
        let f = fields(&s, at(1, 2), None);
        assert_eq!(f[0].label, "Rest · 4th");
        assert_eq!(f.len(), 5, "dynamic, chord, text and fermata");
    }

    /// The rows the palette's single tools left to the Note tab (#387):
    /// an arpeggio's and a pick scrape's direction, and the beaming.
    #[test]
    fn arpeggio_pick_scrape_and_beaming_rows() {
        let mut s = with_note();
        let mut h = History::new();
        let c = at(0, 2);
        for (id, pick) in [("arpeggio", 2), ("pick-scrape", 1), ("beaming", 2)] {
            let Some(Action::Edit(cmd)) = changed(&s, c, None, id, pick) else {
                panic!("{id}")
            };
            apply(&mut s, &mut h, c, None, cmd).unwrap();
            assert_eq!(field(&fields(&s, c, None), id).value, pick, "{id}");
        }
        let beat = &s.tracks[0].staves[0].bars[0].voices[0].beats[0];
        assert_eq!(beat.effects.arpeggio, Some(StrokeDirection::Up));
        assert_eq!(beat.effects.pick_scrape, Some(StrokeDirection::Down));
        assert_eq!(beat.beaming, Beaming::Break);
        assert_eq!(
            field(&fields(&s, c, None), "hammer").label,
            "Legato (hammer-on / pull-off)"
        );
    }

    #[test]
    fn changes_become_commands() {
        let s = with_note();
        let c = at(0, 2);
        assert_eq!(
            changed(&s, c, None, "palm-mute", 1),
            Some(Action::Edit(Command::Effect(Effect::PalmMute)))
        );
        assert_eq!(changed(&s, c, None, "bend", 0), Some(Action::Bend));
        assert_eq!(
            changed(&s, c, None, "slide-out", 2),
            Some(Action::Edit(Command::Note(NoteChange::SlideOut(Some(
                Slide::Legato
            )))))
        );
        assert_eq!(
            changed(&s, c, None, "brush", 2),
            Some(Action::Edit(Command::Beat(BeatChange::Stroke(Some(
                Stroke {
                    direction: StrokeDirection::Up,
                    speed: NoteValue::Sixteenth
                }
            )))))
        );
        assert_eq!(
            changed(&s, c, None, "dynamic", 0),
            Some(Action::Edit(Command::Dynamic(Dynamic::PPP)))
        );
        assert_eq!(
            changed(&s, c, None, "left-finger", 1),
            Some(Action::Edit(Command::Note(NoteChange::LeftFinger(Some(0)))))
        );
        assert_eq!(changed(&s, c, None, "trill-fret", 3), None, "no trill yet");
        assert_eq!(changed(&s, c, None, "nonsense", 0), None);
    }
}
