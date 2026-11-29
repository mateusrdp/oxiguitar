// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The score as plugins see it.
//!
//! These types mirror the core's score model (`oxiguitar-model`, ADR 0002),
//! but they belong to the interface: the model can change as the editor
//! grows, and these change only with the interface's major version (they
//! are encoded field by field, so a field added or taken away is a new
//! major version and every plugin is built again). The core converts
//! between the two; a plugin builds or reads these directly.
//!
//! ```text
//! Score
//! ├── ScoreInfo              title, artist, …
//! ├── MasterBar × bars       time and key signature, repeats, tempo, markers
//! └── Track × tracks         name, instrument, mixer, chord diagrams, lyrics
//!     └── Staff              tuning, capo, notation/tab visibility
//!         └── Bar × bars     clef, simile
//!             └── Voice ×1–4
//!                 └── Beat   duration, notes or rest, beat effects
//!                     └── Note   string and fret (or pitch), note effects
//! ```
//!
//! Musical time is exact: positions and lengths are [`Ratio`]s of a whole
//! note. Strings are numbered from 1, the highest; pitches are MIDI note
//! numbers (60 = middle C).
//!
//! What plugins keep on the score, its bars, beats and notes (`plugins`,
//! and the marks a beat's [`BeatEffects::marks`] draws) is the core's to
//! carry and save beside the file: format plugins are never sent it.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// A fraction of a whole note: `num / den`, with `den` > 0. The core
/// reduces it when it converts; a zero `den` is rejected.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Ratio {
    /// Numerator.
    pub num: i64,
    /// Denominator, greater than zero.
    pub den: i64,
}

/// A whole piece: its metadata, the bars every track shares and the tracks.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Score {
    /// Title, artist and the rest.
    pub info: ScoreInfo,
    /// Tempo at the start, in quarter notes per minute.
    pub initial_tempo: f64,
    /// The text shown with the initial tempo, such as "Moderato".
    pub tempo_label: String,
    /// What every track shares in each bar.
    pub master_bars: Vec<MasterBar>,
    /// The tracks.
    pub tracks: Vec<Track>,
    /// Bars per system on the page when several tracks are shown, from the
    /// first system on (Design Mode); empty for the engraver's own.
    pub layout: Vec<u8>,
    /// Plugins' own data on the score, a JSON object as text by plugin id.
    pub plugins: BTreeMap<String, String>,
}

/// The score's metadata.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScoreInfo {
    /// Title.
    pub title: String,
    /// Subtitle.
    pub subtitle: String,
    /// Artist.
    pub artist: String,
    /// Album.
    pub album: String,
    /// Who wrote the words.
    pub words: String,
    /// Who wrote the music.
    pub music: String,
    /// Copyright notice.
    pub copyright: String,
    /// Who transcribed it.
    pub transcriber: String,
    /// Performance instructions.
    pub instructions: String,
    /// Further notices, one per line.
    pub notices: Vec<String>,
}

/// What every track shares in one bar. The default is a bar of 4/4 in C
/// major.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MasterBar {
    /// The time signature.
    pub time_signature: TimeSignature,
    /// The key signature.
    pub key_signature: KeySignature,
    /// A repeat starts at this bar.
    pub repeat_start: bool,
    /// A repeat ends at this bar, played this many times in all.
    pub repeat_end: Option<u8>,
    /// The endings this bar belongs to: bit 0 = first ending, and so on.
    pub alternate_endings: u16,
    /// A section marker.
    pub marker: Option<Marker>,
    /// A double bar line at the end.
    pub double_bar: bool,
    /// The bar's triplet feel.
    pub triplet_feel: TripletFeel,
    /// Tempo changes within the bar, in order.
    pub tempo_changes: Vec<TempoChange>,
    /// Navigation marks: segno, coda, D.C., D.S. and the rest.
    pub directions: Vec<Direction>,
    /// The bar is in free time: it has no time signature to add up to (a
    /// cadenza, a recitative).
    pub free_time: bool,
    /// Fermatas, holding every track at their moment in the bar.
    pub fermatas: Vec<Fermata>,
    /// Plugins' own data on the bar, for every track, by plugin id.
    pub plugins: BTreeMap<String, String>,
}

impl Default for MasterBar {
    fn default() -> Self {
        MasterBar {
            time_signature: TimeSignature {
                numerator: 4,
                denominator: 4,
            },
            key_signature: KeySignature {
                fifths: 0,
                mode: KeyMode::Major,
            },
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
            plugins: BTreeMap::new(),
        }
    }
}

/// A fermata.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fermata {
    /// Where in the bar, in whole notes from its start.
    pub position: Ratio,
    /// How long it holds.
    pub kind: FermataKind,
    /// Guitar Pro's length value, kept for the round trip.
    pub length: f32,
}

/// How long a fermata holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FermataKind {
    /// Short.
    Short,
    /// Medium, the usual one.
    Medium,
    /// Long.
    Long,
}

/// A time signature, such as 6/8.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TimeSignature {
    /// Beats per bar.
    pub numerator: u8,
    /// The note value of a beat (4 = quarter note).
    pub denominator: u8,
}

/// A key signature.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct KeySignature {
    /// Sharps (positive) or flats (negative), -7 to 7.
    pub fifths: i8,
    /// Major or minor.
    pub mode: KeyMode,
}

/// Major or minor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum KeyMode {
    /// Major.
    Major,
    /// Minor.
    Minor,
}

/// A section marker, such as "A Verse".
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Marker {
    /// The section letter, such as "A".
    pub letter: String,
    /// The section's text, such as "Verse".
    pub text: String,
    /// Its colour.
    pub color: Color,
}

/// An RGB colour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Color {
    /// Red.
    pub r: u8,
    /// Green.
    pub g: u8,
    /// Blue.
    pub b: u8,
}

/// How evenly written notes are played.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TripletFeel {
    /// As written.
    None,
    /// Eighth notes as triplets.
    Triplet8th,
    /// Sixteenth notes as triplets.
    Triplet16th,
    /// Eighth notes dotted.
    Dotted8th,
    /// Sixteenth notes dotted.
    Dotted16th,
    /// Eighth notes as Scottish snaps.
    Scottish8th,
    /// Sixteenth notes as Scottish snaps.
    Scottish16th,
}

/// A tempo change.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TempoChange {
    /// Where in the bar, from its start.
    pub position: Ratio,
    /// The new tempo, in quarter notes per minute.
    pub bpm: f64,
    /// The text shown with it.
    pub label: String,
    /// Reached gradually from the previous tempo.
    pub linear: bool,
}

/// A navigation mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[allow(missing_docs)]
pub enum Direction {
    Segno,
    SegnoSegno,
    Coda,
    DoubleCoda,
    Fine,
    ToCoda,
    ToDoubleCoda,
    DaCapo,
    DaCapoAlCoda,
    DaCapoAlDoubleCoda,
    DaCapoAlFine,
    DalSegno,
    DalSegnoAlCoda,
    DalSegnoAlDoubleCoda,
    DalSegnoAlFine,
    DalSegnoSegno,
    DalSegnoSegnoAlCoda,
    DalSegnoSegnoAlDoubleCoda,
    DalSegnoSegnoAlFine,
}

/// A track: one instrument with its staves.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Track {
    /// Name.
    pub name: String,
    /// Short name, shown at the start of later systems.
    pub short_name: String,
    /// Colour.
    pub color: Color,
    /// The General MIDI instrument.
    pub instrument: Instrument,
    /// Volume, pan, mute and solo.
    pub mix: Mix,
    /// The staves (two for a grand staff), each with its bars.
    pub staves: Vec<Staff>,
    /// Chord diagrams, referred to by beats by index.
    pub chords: Vec<ChordDiagram>,
    /// Lyrics.
    pub lyrics: Vec<LyricLine>,
    /// Bars per system on the page when the track is shown alone, from the
    /// first system on (Design Mode); empty for the engraver's own.
    pub layout: Vec<u8>,
    /// Another track whose chord diagrams are shown above this one's
    /// staves, by index.
    pub chords_from: Option<u32>,
    /// The voice Guitar Pro keeps the track's chords in, by index, kept
    /// for the round trip.
    pub chords_voice: Option<u32>,
}

/// A General MIDI instrument.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Instrument {
    /// The program, 0–127.
    pub midi_program: u8,
    /// A drum kit.
    pub percussion: bool,
}

/// A track's mixer settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Mix {
    /// Volume, 0 to 1.
    pub volume: f32,
    /// Pan, -1 (left) to 1 (right).
    pub pan: f32,
    /// Muted.
    pub mute: bool,
    /// Soloed.
    pub solo: bool,
}

/// A staff with its bars.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Staff {
    /// Open-string pitches, from string 1 (the highest) down; empty for
    /// instruments without strings.
    pub tuning: Vec<Pitch>,
    /// Capo fret.
    pub capo: u8,
    /// Number of frets.
    pub fret_count: u8,
    /// Written transposition in semitones.
    pub transposition: i8,
    /// Standard notation shown.
    pub show_standard: bool,
    /// Tablature shown.
    pub show_tablature: bool,
    /// The bars, one for each master bar.
    pub bars: Vec<Bar>,
}

/// A chord diagram.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChordDiagram {
    /// The chord's name.
    pub name: String,
    /// The fret the diagram starts at.
    pub first_fret: u8,
    /// The fret on each string from string 1; `None` = not played.
    pub frets: Vec<Option<u8>>,
}

/// A line of lyrics.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LyricLine {
    /// The bar it starts at, from 0.
    pub start_bar: u32,
    /// The words, one syllable per note.
    pub text: String,
}

/// A MIDI note number (60 = middle C).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Pitch(pub u8);

/// One staff's content in one bar.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Bar {
    /// The clef.
    pub clef: Clef,
    /// The voices, 1 to 4.
    pub voices: Vec<Voice>,
    /// A simile sign drawn in place of the bar's music, which is a copy of
    /// the bar or bars it repeats.
    pub simile: Option<Simile>,
    /// Plugins' own data on this staff's bar, by plugin id.
    pub plugins: BTreeMap<String, String>,
}

/// A simile sign.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Simile {
    /// The bar repeats the bar before.
    Simple,
    /// The first of two bars repeating the two before them.
    FirstOfDouble,
    /// The second of two bars repeating the two before them.
    SecondOfDouble,
}

/// A clef; the default is the usual guitar clef, treble with an 8 below.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[allow(missing_docs)]
pub enum Clef {
    Treble,
    #[default]
    Treble8vb,
    Bass,
    Bass8vb,
    Alto,
    Tenor,
    Neutral,
}

/// A voice: a sequence of beats.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Voice {
    /// The beats, in order.
    pub beats: Vec<Beat>,
}

/// What a beat holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BeatKind {
    /// Notes (a chord when several).
    #[default]
    Notes,
    /// A rest.
    Rest,
    /// Nothing, not even a rest: an unused voice.
    Empty,
}

/// A beat: notes or a rest, with one duration. The default is a quarter
/// with no notes yet.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Beat {
    /// What it holds.
    pub kind: BeatKind,
    /// How long it lasts.
    pub duration: Duration,
    /// The notes.
    pub notes: Vec<Note>,
    /// A grace beat, and how it is placed.
    pub grace: Option<GraceKind>,
    /// Effects on the whole beat.
    pub effects: BeatEffects,
    /// The track's chord diagram shown over it, by index.
    pub chord: Option<u32>,
    /// Text shown with it.
    pub text: String,
    /// Slurred to the next beat of its voice.
    pub slur: bool,
    /// Under a hairpin. Marks that span several beats (hairpins, ottavas,
    /// barres) are on each beat they cover, as Guitar Pro stores them.
    pub hairpin: Option<Hairpin>,
    /// Under an ottava line.
    pub ottava: Option<Ottava>,
    /// Slash notation.
    pub slash: bool,
    /// How its beam joins the next beat's.
    pub beaming: Beaming,
    /// Equal tuplets from here are bracketed as one group.
    pub tuplet_group: bool,
    /// Under an extended barre.
    pub barre: Option<Barre>,
    /// Plugins' own data on the beat, by plugin id: the core carries it
    /// with the beat (through edits, copies and undo). A plugin changes
    /// only its own entry.
    pub plugins: BTreeMap<String, String>,
}

/// A hairpin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Hairpin {
    /// Crescendo.
    Crescendo,
    /// Decrescendo.
    Decrescendo,
}

/// An ottava line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Ottava {
    /// 8va.
    Alta8,
    /// 8vb.
    Bassa8,
    /// 15ma.
    Alta15,
    /// 15mb.
    Bassa15,
}

/// How a beat's beam joins the next beat's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Beaming {
    /// As the engraver beams it.
    #[default]
    Automatic,
    /// Beamed to the next beat.
    Force,
    /// Not beamed to the next beat.
    Break,
    /// Only the first beam continues to the next beat.
    BreakSecondary,
}

/// An extended barre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Barre {
    /// The fret, from the capo.
    pub fret: u8,
    /// A half barre.
    pub half: bool,
}

/// How a grace beat is placed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GraceKind {
    /// Before the beat, taking time from the previous one.
    BeforeBeat,
    /// On the beat, taking time from it.
    OnBeat,
}

/// Effects on a whole beat.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BeatEffects {
    /// A strum.
    pub stroke: Option<Stroke>,
    /// The pick's direction.
    pub pick_stroke: Option<StrokeDirection>,
    /// A whammy-bar curve.
    pub whammy: Option<Bend>,
    /// Tap, slap or pop.
    pub technique: Option<BeatTechnique>,
    /// A fade in, fade out or volume swell.
    pub fade: Option<Fade>,
    /// Vibrato with the whammy bar.
    pub bridge_vibrato: Option<Vibrato>,
    /// Tremolo picking at this note value.
    pub tremolo_picking: Option<NoteValue>,
    /// A dynamic marking.
    pub dynamic: Option<Dynamic>,
    /// Let ring.
    pub let_ring: bool,
    /// The sustain pedal goes down or up.
    pub pedal: Option<Pedal>,
    /// A wah-wah mark.
    pub wah: Option<Wah>,
    /// Marks plugins draw at the beat, by plugin id: a few characters (at
    /// most [`MARK_MAX`]) the engraver sets over the beat with the playing
    /// techniques, in the text font. Carried and saved as `plugins` are.
    pub marks: BTreeMap<String, String>,
    /// An arpeggio, up or down.
    pub arpeggio: Option<StrokeDirection>,
    /// A rasgueado.
    pub rasgueado: Option<Rasgueado>,
    /// A golpe.
    pub golpe: Option<Golpe>,
    /// A pick scrape, up (towards the neck) or down.
    pub pick_scrape: Option<StrokeDirection>,
    /// A dead slap.
    pub dead_slap: bool,
}

/// The most characters a plugin's mark on a beat may have
/// ([`BeatEffects::marks`]); the core draws no more.
pub const MARK_MAX: usize = 16;

/// A fade.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Fade {
    /// Fade in.
    In,
    /// Fade out.
    Out,
    /// Volume swell.
    Swell,
}

/// How wide a vibrato is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Vibrato {
    /// Slight.
    Slight,
    /// Wide.
    Wide,
}

/// The sustain pedal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Pedal {
    /// Pressed.
    Down,
    /// Released.
    Up,
}

/// A wah-wah mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Wah {
    /// Open.
    Open,
    /// Closed.
    Closed,
}

/// A golpe.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Golpe {
    /// With a finger.
    Finger,
    /// With the thumb.
    Thumb,
}

/// Guitar Pro's rasgueado patterns, by their fingers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[allow(missing_docs)]
pub enum Rasgueado {
    Ii,
    Mi,
    MiiTriplet,
    MiiAnapaest,
    PmpTriplet,
    PmpAnapaest,
    PeiTriplet,
    PeiAnapaest,
    PaiTriplet,
    PaiAnapaest,
    AmiTriplet,
    AmiAnapaest,
    Ppp,
    Amii,
    Amip,
    Eami,
    Eamii,
    Peami,
}

/// A strum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Stroke {
    /// Its direction.
    pub direction: StrokeDirection,
    /// How fast, as a note value.
    pub speed: NoteValue,
}

/// Down or up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[allow(missing_docs)]
pub enum StrokeDirection {
    Down,
    Up,
}

/// A right-hand technique.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[allow(missing_docs)]
pub enum BeatTechnique {
    Tap,
    Slap,
    Pop,
}

/// A written note value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[allow(missing_docs)]
pub enum NoteValue {
    DoubleWhole,
    Whole,
    Half,
    Quarter,
    Eighth,
    Sixteenth,
    ThirtySecond,
    SixtyFourth,
    OneTwentyEighth,
    TwoFiftySixth,
}

/// A tuplet: `notes` in the time of `in_time_of`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Tuplet {
    /// Notes played.
    pub notes: u8,
    /// In the time of this many.
    pub in_time_of: u8,
}

/// A beat's duration; the default is a quarter.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Duration {
    /// The note value.
    pub value: NoteValue,
    /// Dots.
    pub dots: u8,
    /// Tuplets, the outermost first.
    pub tuplets: Vec<Tuplet>,
}

impl Default for Duration {
    fn default() -> Self {
        Duration {
            value: NoteValue::Quarter,
            dots: 0,
            tuplets: Vec::new(),
        }
    }
}

/// Where a note is played.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NotePlace {
    /// On a string and fret (strings from 1, the highest).
    Fretted {
        /// The string.
        string: u8,
        /// The fret.
        fret: u8,
    },
    /// At a pitch, on an instrument without strings.
    Pitched(Pitch),
}

/// A note.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Note {
    /// Where it is played.
    pub place: NotePlace,
    /// Tied to the previous note on the same string or pitch.
    pub tie: bool,
    /// How loud.
    pub dynamic: Dynamic,
    /// Its effects.
    pub effects: NoteEffects,
    /// How it is spelled on the staff, when chosen.
    pub spelling: Option<Spelling>,
    /// Plugins' own data on the note, by plugin id.
    pub plugins: BTreeMap<String, String>,
}

/// How a note is spelled on the staff.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Spelling {
    /// The step: 0 for C … 6 for B.
    pub step: u8,
    /// Semitones from the step's natural, -2 to 2.
    pub alter: i8,
}

/// A dynamic, from softest to loudest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[allow(missing_docs)]
pub enum Dynamic {
    PPP,
    PP,
    P,
    MP,
    MF,
    F,
    FF,
    FFF,
}

/// A note's effects.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NoteEffects {
    /// Hammer-on or pull-off to the next note.
    pub hammer_pull: bool,
    /// Slides.
    pub slides: Vec<Slide>,
    /// A bend.
    pub bend: Option<Bend>,
    /// A harmonic.
    pub harmonic: Option<Harmonic>,
    /// Left-hand vibrato.
    pub vibrato: Option<Vibrato>,
    /// Palm mute.
    pub palm_mute: bool,
    /// Let ring.
    pub let_ring: bool,
    /// A dead (muted) note.
    pub dead: bool,
    /// A ghost note.
    pub ghost: bool,
    /// An accent.
    pub accent: Option<Accent>,
    /// Staccato.
    pub staccato: bool,
    /// A trill.
    pub trill: Option<Trill>,
    /// Tremolo picking at this note value.
    pub tremolo_picking: Option<NoteValue>,
    /// Left-hand finger, 1 (index) to 5.
    pub left_finger: Option<u8>,
    /// Right-hand finger, 1 (thumb) to 5.
    pub right_finger: Option<u8>,
    /// Tapped with the left hand.
    pub left_hand_tap: bool,
    /// An ornament.
    pub ornament: Option<Ornament>,
    /// The string's number is shown.
    pub string_number: bool,
}

/// An ornament.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Ornament {
    /// Upper mordent.
    UpperMordent,
    /// Lower mordent.
    LowerMordent,
    /// Turn.
    Turn,
    /// Inverted turn.
    InvertedTurn,
}

/// An accent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Accent {
    /// Accent (>).
    Normal,
    /// Heavy accent (^).
    Heavy,
}

/// A slide.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Slide {
    /// To the next note, picking it.
    Shift,
    /// To the next note, without picking it.
    Legato,
    /// Into the note from below.
    InFromBelow,
    /// Into the note from above.
    InFromAbove,
    /// Out of the note, downwards.
    OutDown,
    /// Out of the note, upwards.
    OutUp,
}

/// A bend or whammy curve.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bend {
    /// Its points, in order.
    pub points: Vec<BendPoint>,
}

/// A point of a bend curve.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BendPoint {
    /// Where in the note, from 0 (its start) to 1 (its end).
    pub offset: Ratio,
    /// How far, in cents (100 = a semitone).
    pub cents: i32,
}

/// A harmonic.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Harmonic {
    /// Natural.
    Natural,
    /// Artificial, this many semitones above the fretted note.
    Artificial {
        /// Semitones above.
        semitones: u8,
    },
    /// Tapped at a fret.
    Tapped {
        /// The fret.
        fret: u8,
    },
    /// Pinch.
    Pinch,
    /// Semi.
    Semi,
    /// Feedback.
    Feedback,
}

/// A trill.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Trill {
    /// The other fret.
    pub fret: u8,
    /// How fast, as a note value.
    pub speed: NoteValue,
}

impl Score {
    /// Leaves out what plugins keep on the score, its bars, beats and notes
    /// (`plugins`, and the beats' marks): for a score on its way to a
    /// format plugin, which never gets it (the core saves it beside the
    /// score, so it is no loss either).
    pub fn drop_plugin_data(&mut self) {
        self.plugins.clear();
        for m in &mut self.master_bars {
            m.plugins.clear();
        }
        for t in &mut self.tracks {
            for s in &mut t.staves {
                for b in &mut s.bars {
                    b.plugins.clear();
                    for v in &mut b.voices {
                        for beat in &mut v.beats {
                            beat.plugins.clear();
                            beat.effects.marks.clear();
                            for n in &mut beat.notes {
                                n.plugins.clear();
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn small() -> Score {
        let note = Note {
            place: NotePlace::Fretted { string: 1, fret: 3 },
            tie: false,
            dynamic: Dynamic::F,
            effects: NoteEffects {
                bend: Some(Bend {
                    points: vec![BendPoint {
                        offset: Ratio { num: 1, den: 2 },
                        cents: 100,
                    }],
                }),
                vibrato: Some(Vibrato::Wide),
                ..NoteEffects::default()
            },
            spelling: Some(Spelling { step: 4, alter: 0 }),
            plugins: BTreeMap::from([("a.b".into(), "{}".into())]),
        };
        let beat = Beat {
            kind: BeatKind::Notes,
            duration: Duration {
                value: NoteValue::Quarter,
                dots: 1,
                tuplets: vec![Tuplet {
                    notes: 3,
                    in_time_of: 2,
                }],
            },
            notes: vec![note],
            grace: None,
            effects: BeatEffects {
                fade: Some(Fade::Out),
                marks: BTreeMap::from([("a.b".into(), "x".into())]),
                ..BeatEffects::default()
            },
            chord: Some(0),
            text: "x".into(),
            slur: true,
            hairpin: None,
            ottava: Some(Ottava::Alta8),
            slash: false,
            beaming: Beaming::Break,
            tuplet_group: false,
            barre: Some(Barre {
                fret: 5,
                half: true,
            }),
            plugins: BTreeMap::from([("a.b".into(), "{}".into())]),
        };
        Score {
            info: ScoreInfo {
                title: "T".into(),
                ..ScoreInfo::default()
            },
            initial_tempo: 120.0,
            master_bars: vec![MasterBar {
                time_signature: TimeSignature {
                    numerator: 4,
                    denominator: 4,
                },
                key_signature: KeySignature {
                    fifths: -1,
                    mode: KeyMode::Minor,
                },
                repeat_start: true,
                repeat_end: Some(2),
                alternate_endings: 1,
                marker: None,
                double_bar: false,
                triplet_feel: TripletFeel::None,
                tempo_changes: vec![],
                directions: vec![Direction::Fine],
                free_time: true,
                fermatas: vec![],
                plugins: BTreeMap::from([("a.b".into(), "{}".into())]),
            }],
            tracks: vec![Track {
                name: "G".into(),
                instrument: Instrument {
                    midi_program: 25,
                    percussion: false,
                },
                staves: vec![Staff {
                    tuning: vec![Pitch(64)],
                    fret_count: 24,
                    show_tablature: true,
                    bars: vec![Bar {
                        clef: Clef::Treble8vb,
                        voices: vec![Voice { beats: vec![beat] }],
                        simile: None,
                        plugins: BTreeMap::new(),
                    }],
                    ..Staff::default()
                }],
                chords_from: Some(1),
                ..Track::default()
            }],
            plugins: BTreeMap::from([("a.b".into(), "{}".into())]),
            ..Score::default()
        }
    }

    #[test]
    fn a_score_round_trips() {
        let score = small();
        let bytes = crate::encode(&score).unwrap();
        assert_eq!(crate::decode::<Score>(&bytes).unwrap(), score);
    }

    #[test]
    fn plugins_data_is_left_out_for_a_format_plugin() {
        let mut score = small();
        score.drop_plugin_data();
        assert!(score.plugins.is_empty() && score.master_bars[0].plugins.is_empty());
        let beat = &score.tracks[0].staves[0].bars[0].voices[0].beats[0];
        assert!(beat.plugins.is_empty() && beat.effects.marks.is_empty());
        assert!(beat.notes[0].plugins.is_empty());
        // The notation stays.
        assert_eq!(beat.effects.fade, Some(Fade::Out));
        assert_eq!(beat.notes[0].effects.vibrato, Some(Vibrato::Wide));
    }
}
