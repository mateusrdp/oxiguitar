// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! OxiGuitar's editor, without a window (M3).
//!
//! Everything here works on the score model alone, so the window stays a
//! thin shell and every rule is tested without a display:
//!
//! - [`Caret`]: where typing goes, in the model's own terms (track, staff,
//!   voice, bar, beat, string), and how the keys move it, as Guitar Pro 8
//!   moves its cursor.
//! - [`Selection`]: a run of beats in one voice, or whole bars across
//!   tracks.
//! - [`History`]: edits as commands, with unlimited undo and redo (EDIT-5).
//!   A command says which parts of the score it changes ([`Region`]); only
//!   those are copied, before and after, so undoing a note costs a bar, not
//!   the score.
//! - [`apply`]: note entry, each [`Command`] typed at the caret one
//!   undoable change.
//! - Effects ([`Effect`], slice 6): switched on and off at the caret or
//!   on a selection, with a default for those that hold a value.
//! - [`BarCheck`]: the bars whose beats don't add up to their time
//!   signature. Every bar is checked once when a file opens; after that only
//!   the bars an edit touched ([`Touched`]), nothing more (Mateus, 19 Oct
//!   2026: speed first). Such bars are allowed; the window marks them.
//!
//! - Automatic fingering ([`Command::Fingering`], [`finger_pitched`],
//!   #157): a string and fret for each note, by the cheapest path through
//!   the passage (`docs/design/fingering.md`).
//!
//! - Fitting bars to their time signature ([`Command::FitBars`], #222):
//!   the music re-barred across the bar lines, or each bar stretched to
//!   fill its time signature (`docs/design/fit-bars.md`).
//!
//! - Chords found for a melody ([`Command::Harmonize`], #235): the
//!   cheapest chain of chords for what every track plays, written on the
//!   caret's track (`docs/design/harmonize.md`).
//!
//! - Chord names ([`chord_names`], #278): a name in any convention read
//!   into its notes, the names a diagram's notes can take, the ways to play
//!   a name, and names rewritten in a chord notation style, with the
//!   chordparser crate; [`Command::RenameChords`] restyles a whole song.
//!
//! - Merging tracks ([`Command::MergeTracks`], #312): one track's notes
//!   written alongside another's, beats cut and tied where the rhythms
//!   differ, then the first track deleted.
//!
//! See `docs/design/editor.md` for the rules and the parity checklist.

mod bars;
mod caret;
mod check;
pub mod chord_names;
mod clip;
mod effects;
mod entry;
mod fingering;
mod fit;
mod harmonize;
pub mod harmony;
mod history;
mod marks;
mod merge;
mod notation;
mod selection;
mod tracks;
mod transpose;

pub use bars::{BarColours, BarState, ColourLayer};
pub use caret::{Caret, StaffBar, VOICES, beat_at, onsets, onsets_of};
pub use check::{BarCheck, adds_up};
pub use clip::{Clip, ClipTrack, Paste, PasteBars, copy, copy_bars};
pub use effects::{BeatChange, Effect, HarmonicKind, NoteChange, trill_fret};
pub use entry::{Command, Edited, apply, new_score};
pub use fingering::{HARD_FINGERS, HARD_SHIFT, HARD_STRETCH, finger_pitched};
pub use fit::{Fit, FitHow};
pub use harmonize::{Harmonize, HarmonizeReport, harmonize_report};
pub use history::{Change, History, Region, Touched};
pub use marks::plain_spellings;
pub use merge::{Merge, MergeError, merge_lost};
pub use notation::{LYRIC_LINES, tidy_info};
pub use selection::{Selection, Span};
pub use tracks::{TrackSettings, notes_lost};
/// How many notes a transposition would leave out.
pub use transpose::notes_lost as notes_lost_transposing;
pub use transpose::{Scope, Transposition};
