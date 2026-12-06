// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The Bar tab's fields (M3 slice 4, moved from the Bar dialog into the
//! Inspector for issue #177), without window code: what the caret's bar
//! carries as the tab shows it, as rows of fields, and what a change to a
//! row makes of the bar.

use crate::effect_form::{self, Field, Part};
use oxiguitar_edit::{BarColours, BarState, ColourLayer};
use oxiguitar_model::{
    Clef, Color, Direction, DirectionSign, DirectionWord, KeyMode, KeySignature, Marker,
    TimeSignature, TripletFeel, Tuplet,
};

/// The Colours section's rows (#382): the lines' colour, the tint, and
/// whether they go on every track.
pub(crate) const LINE: &str = "bar-line";
pub(crate) const FILL: &str = "bar-fill";
pub(crate) const ALL_TRACKS: &str = "colour-all-tracks";

/// Which colour the row `id` sets, if it sets one.
pub(crate) fn colour_layer(id: &str) -> Option<ColourLayer> {
    match id {
        LINE => Some(ColourLayer::Line),
        FILL => Some(ColourLayer::Fill),
        _ => None,
    }
}

/// A colour row's value: `0xRRGGBB`, or -1 for none (the colour wheel's
/// Auto).
pub(crate) fn colour_value(c: Option<Color>) -> i32 {
    c.map_or(-1, |c| {
        (i32::from(c.r) << 16) | (i32::from(c.g) << 8) | i32::from(c.b)
    })
}

/// The colour a colour row's value names; `None` for a negative one.
pub(crate) fn colour_of(value: i32) -> Option<Color> {
    let [_, r, g, b] = u32::try_from(value).ok()?.to_be_bytes();
    Some(Color { r, g, b })
}

/// The bottom numbers a time signature offers.
pub(crate) const DENOMINATORS: [u8; 6] = [1, 2, 4, 8, 16, 32];

/// The clefs offered, in order. A staff that sounds an octave lower keeps
/// doing so (`oxiguitar_edit`'s clef command).
pub(crate) const CLEFS: [(&str, Clef); 5] = [
    ("Treble", Clef::Treble),
    ("Bass", Clef::Bass),
    ("Alto", Clef::Alto),
    ("Tenor", Clef::Tenor),
    ("Neutral", Clef::Neutral),
];

/// The feels offered, in order.
pub(crate) const FEELS: [(&str, TripletFeel); 7] = [
    ("None", TripletFeel::None),
    ("Triplet eighths", TripletFeel::Triplet8th),
    ("Triplet sixteenths", TripletFeel::Triplet16th),
    ("Dotted eighths", TripletFeel::Dotted8th),
    ("Dotted sixteenths", TripletFeel::Dotted16th),
    ("Scottish eighths", TripletFeel::Scottish8th),
    ("Scottish sixteenths", TripletFeel::Scottish16th),
];

/// The directions offered, in order: the signs, then the jumps.
pub(crate) const DIRECTIONS: [(&str, Direction); 19] = [
    ("Segno", Direction::Segno),
    ("Segno segno", Direction::SegnoSegno),
    ("Coda", Direction::Coda),
    ("Double coda", Direction::DoubleCoda),
    ("Fine", Direction::Fine),
    ("To coda", Direction::ToCoda),
    ("To double coda", Direction::ToDoubleCoda),
    ("D.C.", Direction::DaCapo),
    ("D.C. al coda", Direction::DaCapoAlCoda),
    ("D.C. al double coda", Direction::DaCapoAlDoubleCoda),
    ("D.C. al fine", Direction::DaCapoAlFine),
    ("D.S.", Direction::DalSegno),
    ("D.S. al coda", Direction::DalSegnoAlCoda),
    ("D.S. al double coda", Direction::DalSegnoAlDoubleCoda),
    ("D.S. al fine", Direction::DalSegnoAlFine),
    ("D.S.S.", Direction::DalSegnoSegno),
    ("D.S.S. al coda", Direction::DalSegnoSegnoAlCoda),
    (
        "D.S.S. al double coda",
        Direction::DalSegnoSegnoAlDoubleCoda,
    ),
    ("D.S.S. al fine", Direction::DalSegnoSegnoAlFine),
];

/// How a direction reads in its tickbox: as on the page
/// (`Direction::reading`), its signs as symbols (#353).
fn parts_of(d: Direction) -> Vec<Part> {
    d.reading()
        .iter()
        .map(|w| match *w {
            DirectionWord::Text(t) => Part::Text(t),
            DirectionWord::Sign(DirectionSign::Segno) => Part::Symbol("segno"),
            DirectionWord::Sign(DirectionSign::Coda) => Part::Symbol("coda"),
            DirectionWord::Sign(DirectionSign::DoubleCoda) => Part::Symbol("double-coda"),
        })
        .collect()
}

/// How many alternate endings the dialog offers.
pub(crate) const ENDINGS: usize = 8;

/// The keys offered, from seven flats to seven sharps: the major key and
/// its relative minor, as "C / Am" and "G / Em (1♯)", short enough for the
/// Inspector's narrow tab.
pub(crate) fn key_names() -> Vec<String> {
    const MAJOR: [&str; 15] = [
        "C♭", "G♭", "D♭", "A♭", "E♭", "B♭", "F", "C", "G", "D", "A", "E", "B", "F♯", "C♯",
    ];
    const MINOR: [&str; 15] = [
        "A♭", "E♭", "B♭", "F", "C", "G", "D", "A", "E", "B", "F♯", "C♯", "G♯", "D♯", "A♯",
    ];
    MAJOR
        .iter()
        .zip(MINOR)
        .zip(-7i8..=7)
        .map(|((major, minor), fifths)| {
            let sign = match fifths {
                0 => String::new(),
                f if f > 0 => format!(" ({f}♯)"),
                f => format!(" ({}♭)", -f),
            };
            format!("{major} / {minor}m{sign}")
        })
        .collect()
}

/// What a change to a direction's tickbox names: `direction-N` for the
/// N-th of [`DIRECTIONS`].
const DIRECTION_IDS: [&str; 19] = [
    "direction-0",
    "direction-1",
    "direction-2",
    "direction-3",
    "direction-4",
    "direction-5",
    "direction-6",
    "direction-7",
    "direction-8",
    "direction-9",
    "direction-10",
    "direction-11",
    "direction-12",
    "direction-13",
    "direction-14",
    "direction-15",
    "direction-16",
    "direction-17",
    "direction-18",
];

/// The beat units a time signature's bottom number offers, as the tab
/// words them.
const UNITS: [&str; 6] = [
    "1 (whole)",
    "2 (half)",
    "4 (quarter)",
    "8 (eighth)",
    "16 (sixteenth)",
    "32 (thirty-second)",
];

/// The Bar tab's rows for a bar: its colours (`colours`, set on every
/// track when `all_tracks`), signatures, clef, tempo and feel, repeats and
/// endings, section, double bar line and directions, each as one row the
/// window draws.
pub(crate) fn fields(b: &BarState, colours: BarColours, all_tracks: bool) -> Vec<Field> {
    let f = BarForm::of(b);
    let pick = |i: i32| usize::try_from(i).unwrap_or(0);
    let mut rows = vec![
        effect_form::heading("heading-colours", "Colours".to_owned()),
        effect_form::colour(LINE, "Line", colour_value(colours.line)),
        effect_form::colour(FILL, "Fill", colour_value(colours.fill)),
        effect_form::switch(ALL_TRACKS, "All tracks", all_tracks),
        // The time signature's name after the heading: Time - Alla Breve
        // (#380).
        Field {
            text: f.time_signature().name().unwrap_or_default().to_owned(),
            ..effect_form::heading("heading-time", "Time".to_owned())
        },
        effect_form::number_in("numerator", "Beats a bar", f.numerator, 1, 32),
        effect_form::choice("denominator", "Beat unit", &UNITS, pick(f.denominator)),
        effect_form::switch("free-time", "Free time", f.free_time),
        effect_form::heading("heading-key-clef", "Key and clef".to_owned()),
        Field {
            options: key_names(),
            ..effect_form::choice("key", "Key", &[], pick(f.key))
        },
        effect_form::choice("minor", "Mode", &["Major", "Minor"], usize::from(f.minor)),
        Field {
            options: CLEFS.iter().map(|(n, _)| (*n).to_owned()).collect(),
            ..effect_form::choice("clef", "Clef", &[], pick(f.clef))
        },
        effect_form::heading("heading-tempo", "Tempo".to_owned()),
        effect_form::number_in("tempo", "BPM", f.tempo, 1, 2000),
        Field {
            options: FEELS.iter().map(|(n, _)| (*n).to_owned()).collect(),
            ..effect_form::choice("feel", "Feel", &[], pick(f.feel))
        },
        effect_form::heading("heading-repeats", "Repeats".to_owned()),
        effect_form::switch("repeat-start", "Opens", f.repeat_start),
        effect_form::switch("repeat-end", "Closes", f.repeat_count >= 2),
    ];
    if f.repeat_count >= 2 {
        rows.push(effect_form::number_in(
            "repeat-count",
            "Times played",
            f.repeat_count,
            2,
            99,
        ));
    }
    let bits = f
        .endings
        .iter()
        .enumerate()
        .filter(|(_, on)| **on)
        .fold(0, |bits, (i, _)| bits | 1 << i);
    rows.push(effect_form::ticks(
        "endings",
        "Alt. ending",
        (1..=ENDINGS).map(|n| n.to_string()).collect(),
        bits,
    ));
    rows.push(effect_form::heading(
        "heading-section",
        "Section".to_owned(),
    ));
    rows.push(effect_form::text("letter", "Letter", &f.letter));
    rows.push(effect_form::text("section", "Name", &f.section));
    rows.push(effect_form::heading(
        "heading-bar-line",
        "Bar line".to_owned(),
    ));
    rows.push(Field {
        parts: vec![Part::Symbol("double-bar")],
        ..effect_form::switch("double-bar", "Double bar line", f.double_bar)
    });
    rows.push(effect_form::heading(
        "heading-directions",
        "Directions".to_owned(),
    ));
    for (i, (name, d)) in DIRECTIONS.iter().enumerate() {
        rows.push(Field {
            parts: parts_of(*d),
            ..effect_form::switch(DIRECTION_IDS[i], name, f.directions[i])
        });
    }
    rows
}

/// What a change to the row `id` makes of the bar `was`: `value` for a
/// tickbox (0 or 1), a drop-down's index, a number, or the endings' bits;
/// `text` for a line of text. `None` when nothing changes (or the row is
/// unknown).
pub(crate) fn changed(was: &BarState, id: &str, value: i32, text: &str) -> Option<BarState> {
    let mut f = BarForm::of(was);
    let on = value == 1;
    match id {
        "numerator" => f.numerator = value,
        "denominator" => f.denominator = value,
        "free-time" => f.free_time = on,
        "key" => f.key = value,
        "minor" => f.minor = on,
        "clef" => f.clef = value,
        "tempo" => f.tempo = value,
        "feel" => f.feel = value,
        "repeat-start" => f.repeat_start = on,
        // Closing starts at twice; the count row then sets it.
        "repeat-end" => f.repeat_count = if on { f.repeat_count.max(2) } else { 0 },
        "repeat-count" => f.repeat_count = value,
        "endings" => f.endings = (0..ENDINGS).map(|i| value & (1 << i) != 0).collect(),
        "letter" => f.letter = text.to_owned(),
        "section" => f.section = text.to_owned(),
        "double-bar" => f.double_bar = on,
        _ => {
            let i = DIRECTION_IDS.iter().position(|d| *d == id)?;
            f.directions[i] = on;
        }
    }
    let now = f.to_state(was);
    (now != *was).then_some(now)
}

/// The tab's fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BarForm {
    pub(crate) numerator: i32,
    /// Index in [`DENOMINATORS`].
    pub(crate) denominator: i32,
    /// Index in key names (0 = C♭, 7 = C, 14 = C♯).
    pub(crate) key: i32,
    pub(crate) minor: bool,
    /// Index in [`CLEFS`].
    pub(crate) clef: i32,
    pub(crate) tempo: i32,
    /// Index in [`FEELS`].
    pub(crate) feel: i32,
    pub(crate) repeat_start: bool,
    /// How many times the repeat closing here plays; 0 for none.
    pub(crate) repeat_count: i32,
    pub(crate) letter: String,
    pub(crate) section: String,
    pub(crate) double_bar: bool,
    pub(crate) free_time: bool,
    /// One per ending, from 1.
    pub(crate) endings: Vec<bool>,
    /// One per [`DIRECTIONS`] entry.
    pub(crate) directions: Vec<bool>,
}

impl BarForm {
    /// The fields for a bar.
    pub(crate) fn of(b: &BarState) -> BarForm {
        let index = |found: Option<usize>| found.map_or(0, |i| i as i32);
        let clef = match b.clef {
            Clef::Treble8vb => Clef::Treble,
            Clef::Bass8vb => Clef::Bass,
            c => c,
        };
        BarForm {
            numerator: i32::from(b.time_signature.numerator),
            denominator: index(
                DENOMINATORS
                    .iter()
                    .position(|d| *d == b.time_signature.denominator),
            ),
            key: i32::from(b.key_signature.fifths.clamp(-7, 7)) + 7,
            minor: b.key_signature.mode == KeyMode::Minor,
            clef: index(CLEFS.iter().position(|(_, c)| *c == clef)),
            tempo: b.tempo.round().clamp(1.0, 2000.0) as i32,
            feel: index(FEELS.iter().position(|(_, f)| *f == b.triplet_feel)),
            repeat_start: b.repeat_start,
            repeat_count: b.repeat_end.map_or(0, i32::from),
            letter: b
                .marker
                .as_ref()
                .map(|m| m.letter.clone())
                .unwrap_or_default(),
            section: b
                .marker
                .as_ref()
                .map(|m| m.text.clone())
                .unwrap_or_default(),
            double_bar: b.double_bar,
            free_time: b.free_time,
            endings: (0..ENDINGS)
                .map(|i| b.alternate_endings & (1 << i) != 0)
                .collect(),
            directions: DIRECTIONS
                .iter()
                .map(|(_, d)| b.directions.contains(d))
                .collect(),
        }
    }

    /// The bar the fields ask for, from `was` (what the bar had, so what
    /// the dialog doesn't show, a section's colour or endings past the
    /// eighth, is kept).
    /// The time signature the fields say.
    pub(crate) fn time_signature(&self) -> TimeSignature {
        TimeSignature {
            numerator: u8::try_from(self.numerator.clamp(1, 32)).unwrap_or(4),
            denominator: DENOMINATORS
                .get(usize::try_from(self.denominator).unwrap_or(0))
                .copied()
                .unwrap_or(4),
        }
    }

    pub(crate) fn to_state(&self, was: &BarState) -> BarState {
        let pick = |i: i32| usize::try_from(i).unwrap_or(0);
        let clef = CLEFS.get(pick(self.clef)).map_or(was.clef, |(_, c)| *c);
        // The same clef as before, whatever its octave, is no change.
        let clef = match (clef, was.clef) {
            (Clef::Treble, Clef::Treble8vb) | (Clef::Bass, Clef::Bass8vb) => was.clef,
            (c, _) => c,
        };
        let mut endings = was.alternate_endings & !((1u16 << ENDINGS) - 1);
        for (i, on) in self.endings.iter().enumerate().take(ENDINGS) {
            if *on {
                endings |= 1 << i;
            }
        }
        let marker =
            (!(self.letter.trim().is_empty() && self.section.trim().is_empty())).then(|| Marker {
                letter: self.letter.trim().to_owned(),
                text: self.section.trim().to_owned(),
                color: was.marker.as_ref().map(|m| m.color).unwrap_or_default(),
            });
        // Directions the dialog lists keep its order; any others stay.
        let mut directions: Vec<Direction> = was
            .directions
            .iter()
            .copied()
            .filter(|d| !DIRECTIONS.iter().any(|(_, x)| x == d))
            .collect();
        directions.extend(
            DIRECTIONS
                .iter()
                .zip(&self.directions)
                .filter(|(_, on)| **on)
                .map(|((_, d), _)| *d),
        );
        // Kept in the bar's own order where it had them, so an untouched
        // list is no change.
        if directions.len() == was.directions.len()
            && directions.iter().all(|d| was.directions.contains(d))
        {
            directions.clone_from(&was.directions);
        }
        BarState {
            time_signature: self.time_signature(),
            key_signature: KeySignature {
                fifths: i8::try_from(self.key.clamp(0, 14) - 7).unwrap_or(0),
                mode: if self.minor {
                    KeyMode::Minor
                } else {
                    KeyMode::Major
                },
            },
            clef,
            tempo: if self.tempo.clamp(1, 2000) == was.tempo.round().clamp(1.0, 2000.0) as i32 {
                was.tempo
            } else {
                f64::from(self.tempo.clamp(1, 2000))
            },
            triplet_feel: FEELS
                .get(pick(self.feel))
                .map_or(was.triplet_feel, |(_, f)| *f),
            repeat_start: self.repeat_start,
            repeat_end: (self.repeat_count >= 2)
                .then(|| u8::try_from(self.repeat_count.min(99)).unwrap_or(2)),
            alternate_endings: endings,
            directions,
            marker,
            double_bar: self.double_bar,
            free_time: self.free_time,
        }
    }
}

/// The usual "in the time of" for `n` notes: the power of two just below
/// it (3 in the time of 2, 5 to 7 in the time of 4, 9 to 15 of 8, as
/// TuxGuitar offers them); for a power of two, the compound-time grouping
/// (2 in the time of 3, 4 of 3, 8 of 6).
pub(crate) fn usual_in_time_of(n: u8) -> u8 {
    if n == 2 {
        return 3;
    }
    if n.is_power_of_two() {
        return n / 4 * 3;
    }
    let mut m: u8 = 1;
    while m.saturating_mul(2) < n {
        m *= 2;
    }
    m
}

/// The tuplet a Custom N-tuplet dialog asks for, if it is one.
pub(crate) fn tuplet(n: i32, m: i32) -> Option<Tuplet> {
    let notes = u8::try_from(n).ok().filter(|n| (2..=32).contains(n))?;
    let in_time_of = u8::try_from(m).ok().filter(|m| (1..=32).contains(m))?;
    (notes != in_time_of).then_some(Tuplet { notes, in_time_of })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> BarState {
        BarState {
            time_signature: TimeSignature {
                numerator: 6,
                denominator: 8,
            },
            key_signature: KeySignature {
                fifths: -3,
                mode: KeyMode::Minor,
            },
            clef: Clef::Treble8vb,
            tempo: 92.5,
            triplet_feel: TripletFeel::Dotted8th,
            repeat_start: true,
            repeat_end: Some(3),
            alternate_endings: 0b1_0000_0101,
            directions: vec![Direction::Fine, Direction::Segno],
            marker: Some(Marker {
                letter: "A".into(),
                text: "Verse".into(),
                color: oxiguitar_model::Color { r: 9, g: 9, b: 9 },
            }),
            double_bar: true,
            free_time: false,
        }
    }

    #[test]
    fn an_untouched_dialog_changes_nothing() {
        let s = state();
        let f = BarForm::of(&s);
        assert_eq!((f.numerator, f.denominator, f.key, f.clef), (6, 3, 4, 0));
        assert_eq!(
            f.endings,
            [true, false, true, false, false, false, false, false]
        );
        assert_eq!(f.to_state(&s), s);
    }

    #[test]
    fn fields_become_the_bar() {
        let s = state();
        let mut f = BarForm::of(&s);
        f.numerator = 7;
        f.denominator = 2;
        f.key = 9;
        f.minor = false;
        f.clef = 1;
        f.tempo = 140;
        f.repeat_count = 0;
        f.letter = String::new();
        f.section = "  ".into();
        f.endings = vec![false; ENDINGS];
        f.directions = vec![false; DIRECTIONS.len()];
        f.directions[2] = true;
        let t = f.to_state(&s);
        assert_eq!(t.time_signature.numerator, 7);
        assert_eq!(t.time_signature.denominator, 4);
        assert_eq!(t.key_signature.fifths, 2);
        assert_eq!(t.clef, Clef::Bass);
        assert_eq!(t.tempo, 140.0);
        assert_eq!(t.repeat_end, None);
        assert_eq!(t.marker, None);
        // The ninth ending, which the dialog doesn't show, stays.
        assert_eq!(t.alternate_endings, 0b1_0000_0000);
        assert_eq!(t.directions, [Direction::Coda]);
        assert_eq!(key_names()[7], "C / Am");
        assert_eq!(key_names()[0], "C♭ / A♭m (7♭)");
    }

    fn row<'a>(rows: &'a [Field], id: &str) -> &'a Field {
        rows.iter().find(|r| r.id == id).unwrap()
    }

    #[test]
    fn the_tab_shows_the_bar() {
        let red = Color { r: 255, g: 0, b: 0 };
        let colours = BarColours {
            line: Some(red),
            fill: None,
        };
        let rows = fields(&state(), colours, true);
        // The Colours section first (#382).
        assert_eq!(row(&rows, "heading-colours").label, "Colours");
        assert_eq!(row(&rows, LINE).value, 0xFF0000);
        assert_eq!(row(&rows, FILL).value, -1);
        assert_eq!(row(&rows, ALL_TRACKS).value, 1);
        assert_eq!(
            (
                row(&rows, "numerator").value,
                row(&rows, "denominator").value
            ),
            (6, 3)
        );
        // 6/8 named after the Time heading (#380).
        assert_eq!(row(&rows, "heading-time").text, "Compound Duple");
        assert_eq!(row(&rows, "key").value, 4);
        assert_eq!(row(&rows, "key").options.len(), 15);
        assert_eq!(row(&rows, "minor").value, 1);
        assert_eq!(row(&rows, "tempo").value, 93);
        assert_eq!(row(&rows, "repeat-start").value, 1);
        assert_eq!(row(&rows, "repeat-end").value, 1);
        assert_eq!(row(&rows, "repeat-count").value, 3);
        assert_eq!(row(&rows, "endings").value, 0b101);
        assert_eq!(row(&rows, "letter").text, "A");
        assert_eq!(row(&rows, "section").text, "Verse");
        // Fine is the fifth and Segno the first of the directions.
        assert_eq!(row(&rows, "direction-4").value, 1);
        assert_eq!(row(&rows, "direction-0").value, 1);
        assert_eq!(row(&rows, "direction-1").value, 0);
        assert_eq!(
            rows.iter()
                .filter(|r| r.id.starts_with("direction-"))
                .count(),
            19
        );
        // Ids are unique, or a change would find the wrong row.
        let mut ids: Vec<_> = rows
            .iter()
            .map(|r| r.id)
            .filter(|i| !i.is_empty())
            .collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), rows.iter().filter(|r| !r.id.is_empty()).count());
        // The times played show only while a repeat closes here.
        let mut open = state();
        open.repeat_end = None;
        assert!(
            fields(&open, BarColours::default(), false)
                .iter()
                .all(|r| r.id != "repeat-count")
        );
    }

    #[test]
    fn a_colour_row_holds_its_colour_as_one_number() {
        for c in [
            Color { r: 0, g: 0, b: 0 },
            Color {
                r: 255,
                g: 255,
                b: 255,
            },
            Color {
                r: 18,
                g: 52,
                b: 86,
            },
        ] {
            assert_eq!(colour_of(colour_value(Some(c))), Some(c));
        }
        assert_eq!(colour_value(None), -1);
        assert_eq!(colour_of(-1), None);
        assert_eq!(colour_layer(FILL), Some(ColourLayer::Fill));
        assert_eq!(colour_layer("numerator"), None);
    }

    #[test]
    fn a_change_to_a_row_is_one_change_to_the_bar() {
        let s = state();
        let t = changed(&s, "tempo", 140, "").unwrap();
        assert_eq!(t.tempo, 140.0);
        assert_eq!(
            BarState {
                tempo: s.tempo,
                ..t
            },
            s
        );
        assert_eq!(
            changed(&s, "numerator", 3, "")
                .unwrap()
                .time_signature
                .numerator,
            3
        );
        assert_eq!(
            changed(&s, "denominator", 2, "")
                .unwrap()
                .time_signature
                .denominator,
            4
        );
        assert_eq!(changed(&s, "clef", 1, "").unwrap().clef, Clef::Bass);
        assert_eq!(
            changed(&s, "minor", 0, "").unwrap().key_signature.mode,
            KeyMode::Major
        );
        assert_eq!(changed(&s, "repeat-end", 0, "").unwrap().repeat_end, None);
        assert_eq!(
            changed(&s, "repeat-count", 5, "").unwrap().repeat_end,
            Some(5)
        );
        assert_eq!(
            changed(&s, "endings", 0b11, "").unwrap().alternate_endings,
            0b1_0000_0011
        );
        assert_eq!(
            changed(&s, "section", 0, " Chorus ")
                .unwrap()
                .marker
                .unwrap()
                .text,
            "Chorus"
        );
        assert!(changed(&s, "double-bar", 0, "").is_some_and(|b| !b.double_bar));
        let coda = changed(&s, "direction-2", 1, "").unwrap().directions;
        assert!(coda.contains(&Direction::Coda) && coda.contains(&Direction::Fine));
        // Closing a repeat that wasn't closed plays it twice.
        let mut open = state();
        open.repeat_end = None;
        assert_eq!(
            changed(&open, "repeat-end", 1, "").unwrap().repeat_end,
            Some(2)
        );
        // Setting a row to what it already is, or an unknown row, is nothing.
        assert!(changed(&s, "numerator", 6, "").is_none());
        assert!(changed(&s, "letter", 0, "A").is_none());
        assert!(changed(&s, "nonsense", 1, "").is_none());
    }

    #[test]
    fn tuplets() {
        assert_eq!(
            (2..=13).map(usual_in_time_of).collect::<Vec<_>>(),
            [3, 2, 3, 4, 4, 4, 6, 8, 8, 8, 8, 8]
        );
        assert_eq!(tuplet(3, 2), Some(Tuplet::TRIPLET));
        assert_eq!(tuplet(4, 4), None);
        assert_eq!(tuplet(1, 1), None);
    }
}
