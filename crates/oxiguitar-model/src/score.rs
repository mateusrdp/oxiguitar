// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The score, its header information and the bar layout shared by all
//! tracks. Every staff has one bar per master bar, and every bar at least
//! one voice: [`Score::check_structure`] says so, and every reader and edit
//! must keep it (the layout, the player and the writers index by it).
//!
//! A field added here doesn't compile in `wire.rs` until someone decides how
//! it crosses the plugin interface (a field of the matching type in the
//! plugin API's `score` module, which is a new major interface), and every format
//! plugin's writer then decides whether its format can hold it; what one
//! can't is kept in the `.oxg` file beside the score if the user says so.
//! Edits to it go through `oxiguitar-edit`'s commands, so undo works.

use crate::{Ratio, Track};

/// A whole piece of music: header information, the bar structure shared by
/// every track, and the tracks themselves.
///
/// Bars are split in two, as in Guitar Pro and TuxGuitar: [`MasterBar`] holds
/// what every track shares (time signature, repeats, tempo, sections), and
/// each track's [`Staff`](crate::Staff) holds one [`Bar`](crate::Bar) of
/// notes per master bar. A valid score has exactly as many bars in every
/// staff as it has master bars.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Score {
    /// Title, artist and the other header texts.
    pub info: ScoreInfo,
    /// Tempo at the start, in quarter notes per minute.
    pub initial_tempo: f64,
    /// Text shown with the initial tempo, such as "Moderate rock".
    pub tempo_label: String,
    /// The bar structure shared by every track.
    pub master_bars: Vec<MasterBar>,
    /// The tracks, in display order.
    pub tracks: Vec<Track>,
    /// Bars per system on the page when several tracks are shown, from
    /// the first system on (Design Mode); empty, or past its end, for the
    /// automatic layout.
    pub layout: Vec<u8>,
    /// Track index → one entry per bar: `None` for no custom colour.
    /// Populated from the sidecar; not in the wire format.
    pub track_bar_colors: std::collections::BTreeMap<usize, Vec<Option<Color>>>,
    /// What plugins keep on it, by plugin id: a JSON object as text each,
    /// opaque to the core. It goes where the score goes (edits, copies, undo)
    /// and is saved beside the score (`FILE.oxg`), since no score format holds
    /// it.
    pub plugins: std::collections::BTreeMap<String, String>,
}

impl Score {
    /// An empty score with a tempo of 120.
    pub fn new() -> Score {
        Score {
            initial_tempo: 120.0,
            ..Score::default()
        }
    }

    /// Number of bars.
    pub fn bar_count(&self) -> usize {
        self.master_bars.len()
    }

    /// Checks the invariants every reader and edit must keep: each staff has one
    /// bar per master bar, and each staff has at least one voice per bar.
    /// Returns a description of the first problem found.
    pub fn check_structure(&self) -> Result<(), String> {
        let bars = self.master_bars.len();
        for (ti, track) in self.tracks.iter().enumerate() {
            if track.staves.is_empty() {
                return Err(format!("track {} has no staff", ti + 1));
            }
            for (si, staff) in track.staves.iter().enumerate() {
                if staff.bars.len() != bars {
                    return Err(format!(
                        "track {} staff {} has {} bars, expected {}",
                        ti + 1,
                        si + 1,
                        staff.bars.len(),
                        bars
                    ));
                }
                if let Some(bi) = staff.bars.iter().position(|b| b.voices.is_empty()) {
                    return Err(format!(
                        "track {} staff {} bar {} has no voice",
                        ti + 1,
                        si + 1,
                        bi + 1
                    ));
                }
            }
        }
        Ok(())
    }
}

/// Header texts of a score. Empty strings mean "not set".
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScoreInfo {
    /// Title.
    pub title: String,
    /// Subtitle.
    pub subtitle: String,
    /// Performing artist.
    pub artist: String,
    /// Album.
    pub album: String,
    /// Author of the words.
    pub words: String,
    /// Composer.
    pub music: String,
    /// Copyright line.
    pub copyright: String,
    /// Who made this tablature or transcription.
    pub transcriber: String,
    /// Playing instructions.
    pub instructions: String,
    /// Free notes, one entry per line.
    pub notices: Vec<String>,
}

/// What every track shares in one bar.
#[derive(Clone, Debug, PartialEq)]
pub struct MasterBar {
    /// Time signature in force in this bar.
    pub time_signature: TimeSignature,
    /// Key signature in force in this bar.
    pub key_signature: KeySignature,
    /// A repeat sign opens here.
    pub repeat_start: bool,
    /// A repeat sign closes here; the section plays this many times in all
    /// (2 for an ordinary repeat). `None` if there is no closing repeat.
    pub repeat_end: Option<u8>,
    /// Alternate ending numbers this bar belongs to, as a bit set:
    /// bit 0 is ending 1, bit 1 ending 2, and so on.
    pub alternate_endings: u16,
    /// Section marker (rehearsal mark), if any.
    pub marker: Option<Marker>,
    /// Double bar line at the end.
    pub double_bar: bool,
    /// Swing or triplet feel applied from this bar.
    pub triplet_feel: TripletFeel,
    /// Tempo changes inside this bar.
    pub tempo_changes: Vec<TempoChange>,
    /// Navigation signs and jumps: segno, coda, D.S., D.C., fine.
    pub directions: Vec<Direction>,
    /// The bar is in free time: no time signature to add up to (a
    /// cadenza). Its time signature is kept for the bars after it.
    pub free_time: bool,
    /// Fermatas, each holding every track at its moment in the bar.
    pub fermatas: Vec<Fermata>,
    /// Custom colour for this bar (global: all tracks). `None` for no custom colour.
    pub bar_color: Option<Color>,
    /// Custom colour for this bar on the selected track only. `None` for no custom colour.
    pub track_bar_color: Option<Color>,
    /// What plugins keep on it, by plugin id: a JSON object as text each,
    /// opaque to the core. It goes where the bar goes (edits, copies, undo)
    /// and is saved beside the score (`FILE.oxg`), since no score format holds
    /// it.
    pub plugins: std::collections::BTreeMap<String, String>,
}

/// A fermata at a moment of a bar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fermata {
    /// Where in the bar, in whole notes from its start.
    pub position: Ratio,
    /// How long it holds.
    pub kind: FermataKind,
    /// Guitar Pro's length value, kept for the round trip (0 if none).
    pub length: f32,
}

/// How long a fermata holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FermataKind {
    /// A short hold.
    Short,
    /// The usual hold.
    #[default]
    Medium,
    /// A long hold.
    Long,
}

impl FermataKind {
    /// How many times its beat's length the held beat lasts.
    pub fn hold(self) -> Ratio {
        match self {
            FermataKind::Short => Ratio::new(3, 2).unwrap_or(Ratio::ONE),
            FermataKind::Medium => Ratio::new(2, 1).unwrap_or(Ratio::ONE),
            FermataKind::Long => Ratio::new(3, 1).unwrap_or(Ratio::ONE),
        }
    }
}

impl Default for MasterBar {
    fn default() -> Self {
        MasterBar {
            time_signature: TimeSignature::COMMON,
            key_signature: KeySignature::default(),
            repeat_start: false,
            repeat_end: None,
            alternate_endings: 0,
            marker: None,
            double_bar: false,
            triplet_feel: TripletFeel::None,
            tempo_changes: Vec::new(),
            directions: Vec::new(),
            free_time: false,
            fermatas: Vec::new(),
            bar_color: None,
            track_bar_color: None,
            plugins: std::collections::BTreeMap::new(),
        }
    }
}

impl MasterBar {
    /// The length this bar should have, in whole notes.
    pub fn expected_length(&self) -> Option<Ratio> {
        self.time_signature.bar_length()
    }

    /// Resolve the effective colour for this bar by precedence:
    /// Track Bar Colour > Bar Colour > Section Colour > System Colour.
    ///
    /// Track bar colour is taken from the score's per-track map
    /// (passed as `track_bar_color`). Section colour is taken from
    /// `marker.color` when it is not `Color::default()` (0, 0, 0),
    /// which means "no section colour set".
    pub fn resolve_colour(&self, track_bar_color: Option<Color>, system_colour: Color) -> Color {
        track_bar_color
            .or(self.bar_color)
            .or(self.marker.as_ref().and_then(|m| {
                if m.color != Color::default() {
                    Some(m.color)
                } else {
                    None
                }
            }))
            .unwrap_or(system_colour)
    }
}

/// A time signature such as 4/4 or 7/8.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TimeSignature {
    /// Beats per bar (top number).
    pub numerator: u8,
    /// Beat unit (bottom number): 4 for quarter notes.
    pub denominator: u8,
}

impl TimeSignature {
    /// 4/4.
    pub const COMMON: TimeSignature = TimeSignature {
        numerator: 4,
        denominator: 4,
    };

    /// The length of a full bar in whole notes, or `None` for a zero denominator.
    pub fn bar_length(self) -> Option<Ratio> {
        Ratio::new(i64::from(self.numerator), i64::from(self.denominator))
    }

    /// The name music theory gives this time signature, if it has one
    /// (#380): Common Time (4/4) and Alla Breve (2/2) by their own names,
    /// the others by their metre. Two, three or four beats are simple
    /// metres; six, nine or twelve compound ones (beats in threes, as in
    /// 6/8); five and seven beats are quintuple and septuple metres.
    pub fn name(self) -> Option<&'static str> {
        Some(match (self.numerator, self.denominator) {
            (4, 4) => "Common Time",
            (2, 2) => "Alla Breve",
            (2, _) => "Simple Duple",
            (3, _) => "Simple Triple",
            (4, _) => "Simple Quadruple",
            (6, _) => "Compound Duple",
            (9, _) => "Compound Triple",
            (12, _) => "Compound Quadruple",
            (5, _) => "Quintuple",
            (7, _) => "Septuple",
            _ => return None,
        })
    }
}

/// A key signature as a position on the circle of fifths.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct KeySignature {
    /// Sharps (positive) or flats (negative), from -7 to 7.
    pub fifths: i8,
    /// Major or minor.
    pub mode: KeyMode,
}

/// Major or minor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum KeyMode {
    /// Major key.
    #[default]
    Major,
    /// Minor key.
    Minor,
}

/// A section marker, such as "Verse" or "Solo".
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Marker {
    /// Rehearsal letter shown in a box, such as "A"; empty for none.
    /// Guitar Pro 7 and 8 have it, Guitar Pro 5 does not.
    pub letter: String,
    /// The text.
    pub text: String,
    /// Display colour.
    pub color: Color,
}

/// An RGB colour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Color {
    /// Red.
    pub r: u8,
    /// Green.
    pub g: u8,
    /// Blue.
    pub b: u8,
}

/// Swing and triplet feel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TripletFeel {
    /// Played as written.
    #[default]
    None,
    /// Eighth notes swung as triplets.
    Triplet8th,
    /// Sixteenth notes swung as triplets.
    Triplet16th,
    /// Dotted eighth and sixteenth.
    Dotted8th,
    /// Dotted sixteenth and thirty-second.
    Dotted16th,
    /// Scottish snap on eighths.
    Scottish8th,
    /// Scottish snap on sixteenths.
    Scottish16th,
}

/// A tempo change at a point inside a bar.
#[derive(Clone, Debug, PartialEq)]
pub struct TempoChange {
    /// Where it happens, in whole notes from the start of the bar.
    pub position: Ratio,
    /// New tempo in quarter notes per minute.
    pub bpm: f64,
    /// Optional text, such as "a tempo".
    pub label: String,
    /// If true, the tempo moves gradually to the next change instead of jumping.
    pub linear: bool,
}

/// Navigation signs and jumps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    /// Segno sign.
    Segno,
    /// Double segno sign.
    SegnoSegno,
    /// Coda sign.
    Coda,
    /// Double coda sign.
    DoubleCoda,
    /// Fine.
    Fine,
    /// "To coda".
    ToCoda,
    /// "To double coda".
    ToDoubleCoda,
    /// Da capo.
    DaCapo,
    /// Da capo al coda.
    DaCapoAlCoda,
    /// Da capo al double coda.
    DaCapoAlDoubleCoda,
    /// Da capo al fine.
    DaCapoAlFine,
    /// Dal segno.
    DalSegno,
    /// Dal segno al coda.
    DalSegnoAlCoda,
    /// Dal segno al double coda.
    DalSegnoAlDoubleCoda,
    /// Dal segno al fine.
    DalSegnoAlFine,
    /// Dal segno segno.
    DalSegnoSegno,
    /// Dal segno segno al coda.
    DalSegnoSegnoAlCoda,
    /// Dal segno segno al double coda.
    DalSegnoSegnoAlDoubleCoda,
    /// Dal segno segno al fine.
    DalSegnoSegnoAlFine,
}

/// A sign a direction is drawn with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DirectionSign {
    /// The segno.
    Segno,
    /// The coda.
    Coda,
    /// The double coda (the square coda).
    DoubleCoda,
}

/// One piece of a direction as it reads: words, or a sign.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DirectionWord {
    /// Words in the text font.
    Text(&'static str),
    /// A sign of the music font.
    Sign(DirectionSign),
}

impl Direction {
    /// How the direction reads, left to right, the same on the page and in
    /// the Bar tab (#353, Mateus: "Da `<symbol>` al `<symbol>`", and "Al
    /// `<symbol>`" for To Coda): a segno or coda in a jump is its sign. Da
    /// capo has no sign and stays "D.C.".
    pub fn reading(self) -> &'static [DirectionWord] {
        use Direction::*;
        use DirectionSign::{Coda as C, DoubleCoda as CC, Segno as S};
        use DirectionWord::{Sign as G, Text as T};
        match self {
            Segno => &[G(S)],
            SegnoSegno => &[G(S), G(S)],
            Coda => &[G(C)],
            DoubleCoda => &[G(CC)],
            Fine => &[T("Fine")],
            ToCoda => &[T("Al"), G(C)],
            ToDoubleCoda => &[T("Al"), G(CC)],
            DaCapo => &[T("D.C.")],
            DaCapoAlCoda => &[T("D.C. al"), G(C)],
            DaCapoAlDoubleCoda => &[T("D.C. al"), G(CC)],
            DaCapoAlFine => &[T("D.C. al Fine")],
            DalSegno => &[T("Da"), G(S)],
            DalSegnoAlCoda => &[T("Da"), G(S), T("al"), G(C)],
            DalSegnoAlDoubleCoda => &[T("Da"), G(S), T("al"), G(CC)],
            DalSegnoAlFine => &[T("Da"), G(S), T("al Fine")],
            DalSegnoSegno => &[T("Da"), G(S), G(S)],
            DalSegnoSegnoAlCoda => &[T("Da"), G(S), G(S), T("al"), G(C)],
            DalSegnoSegnoAlDoubleCoda => &[T("Da"), G(S), G(S), T("al"), G(CC)],
            DalSegnoSegnoAlFine => &[T("Da"), G(S), G(S), T("al Fine")],
        }
    }

    /// Whether it is a sign alone (drawn at the start of its bar) rather
    /// than words with signs (a jump or Fine, at the end of its bar).
    pub fn is_sign(self) -> bool {
        self.reading()
            .iter()
            .all(|w| matches!(w, DirectionWord::Sign(_)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_signatures_have_the_names_music_theory_gives_them() {
        let name = |numerator, denominator| {
            TimeSignature {
                numerator,
                denominator,
            }
            .name()
        };
        assert_eq!(name(4, 4), Some("Common Time"));
        assert_eq!(name(2, 2), Some("Alla Breve"));
        assert_eq!(name(2, 4), Some("Simple Duple"));
        assert_eq!(name(3, 4), Some("Simple Triple"));
        assert_eq!(name(3, 8), Some("Simple Triple"));
        assert_eq!(name(4, 2), Some("Simple Quadruple"));
        assert_eq!(name(6, 8), Some("Compound Duple"));
        assert_eq!(name(9, 8), Some("Compound Triple"));
        assert_eq!(name(12, 8), Some("Compound Quadruple"));
        assert_eq!(name(5, 4), Some("Quintuple"));
        assert_eq!(name(7, 8), Some("Septuple"));
        assert_eq!(name(11, 8), None);
    }

    #[test]
    fn master_bar_default_has_no_colours() {
        let bar = MasterBar::default();
        assert!(bar.bar_color.is_none());
        assert!(bar.track_bar_color.is_none());
    }

    #[test]
    fn resolve_colour_returns_track_bar_when_set() {
        let bar = MasterBar {
            track_bar_color: Some(Color { r: 255, g: 0, b: 0 }),
            ..Default::default()
        };
        let system = Color {
            r: 128,
            g: 128,
            b: 128,
        };
        assert_eq!(
            bar.resolve_colour(Some(Color { r: 255, g: 0, b: 0 }), system),
            Color { r: 255, g: 0, b: 0 }
        );
    }

    #[test]
    fn resolve_colour_falls_back_to_bar_colour() {
        let bar = MasterBar {
            bar_color: Some(Color { r: 0, g: 255, b: 0 }),
            ..Default::default()
        };
        let system = Color {
            r: 128,
            g: 128,
            b: 128,
        };
        assert_eq!(
            bar.resolve_colour(None, system),
            Color { r: 0, g: 255, b: 0 }
        );
    }

    #[test]
    fn resolve_colour_falls_back_to_section_colour() {
        let bar = MasterBar {
            marker: Some(Marker {
                letter: String::new(),
                text: String::new(),
                color: Color { r: 0, g: 0, b: 255 },
            }),
            ..Default::default()
        };
        let system = Color {
            r: 128,
            g: 128,
            b: 128,
        };
        assert_eq!(
            bar.resolve_colour(None, system),
            Color { r: 0, g: 0, b: 255 }
        );
    }

    #[test]
    fn resolve_colour_bar_overrides_section() {
        let bar = MasterBar {
            marker: Some(Marker {
                letter: String::new(),
                text: String::new(),
                color: Color { r: 0, g: 0, b: 255 },
            }),
            bar_color: Some(Color {
                r: 255,
                g: 255,
                b: 0,
            }),
            ..Default::default()
        };
        let system = Color {
            r: 128,
            g: 128,
            b: 128,
        };
        assert_eq!(
            bar.resolve_colour(None, system),
            Color {
                r: 255,
                g: 255,
                b: 0
            }
        );
    }

    #[test]
    fn resolve_colour_track_overrides_bar() {
        let bar = MasterBar {
            bar_color: Some(Color { r: 0, g: 255, b: 0 }),
            ..Default::default()
        };
        let track = Color { r: 255, g: 0, b: 0 };
        let system = Color {
            r: 128,
            g: 128,
            b: 128,
        };
        assert_eq!(
            bar.resolve_colour(Some(track), system),
            Color { r: 255, g: 0, b: 0 }
        );
    }

    #[test]
    fn resolve_colour_skips_default_section_colour() {
        let bar = MasterBar {
            marker: Some(Marker {
                letter: String::new(),
                text: String::new(),
                color: Color::default(),
            }),
            bar_color: Some(Color {
                r: 255,
                g: 100,
                b: 50,
            }),
            ..Default::default()
        };
        let system = Color {
            r: 128,
            g: 128,
            b: 128,
        };
        assert_eq!(
            bar.resolve_colour(None, system),
            Color {
                r: 255,
                g: 100,
                b: 50
            }
        );
    }

    #[test]
    fn resolve_colour_falls_to_system_when_nothing_set() {
        let bar = MasterBar::default();
        let system = Color {
            r: 42,
            g: 99,
            b: 17,
        };
        assert_eq!(
            bar.resolve_colour(None, system),
            Color {
                r: 42,
                g: 99,
                b: 17
            }
        );
    }
}
