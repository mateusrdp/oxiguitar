// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The messages that cross the C tables.
//!
//! The host sends a plugin [`Request`]s and gets [`Answer`]s (or an
//! [`Error`]); a plugin sends the host [`HostRequest`]s and gets
//! [`HostAnswer`]s. Everything is encoded with postcard ([`encode`],
//! [`decode`]): compact, fast, with no schema in the bytes. A message is
//! numbered by its place in its enum, and new messages go at the end, so a
//! message keeps its number. A side that gets a message it doesn't know
//! says so and refuses it ([`crate::abi::Status::MALFORMED`]); nothing else
//! is negotiated. A change to a message's fields is a new major version of
//! the interface (the crate's "Versions" section).
//!
//! Upstream (postcard 1.2): the host and plugins never share a postcard,
//! only its bytes, and postcard's wire format is stable through 1.x. A
//! postcard 2.0 (or any format change) would be a new major version of
//! the interface, never a plain dependency bump.
//!
//! Contributions are named by the ids in the plugin's manifest: a format's
//! `id`, a service's `interface` and `id`, a tool's, a view's `id`.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::Blob;
use crate::abi::Status;
use crate::class::InstrumentClass;
use crate::event::Event;
use crate::score::Score;

/// Encodes a message.
pub fn encode<T: Serialize + ?Sized>(message: &T) -> Result<Vec<u8>, DecodeError> {
    postcard::to_allocvec(message).map_err(|e| DecodeError(e.to_string()))
}

/// Decodes a message, borrowing [`Blob`]s from `bytes`. Bytes left over
/// after the message are an error: they mean the two sides disagree about
/// the message's shape.
pub fn decode<'a, T: Deserialize<'a>>(bytes: &'a [u8]) -> Result<T, DecodeError> {
    match postcard::take_from_bytes(bytes) {
        Ok((message, [])) => Ok(message),
        Ok((_, rest)) => Err(DecodeError(format!(
            "{} bytes left over after the message",
            rest.len()
        ))),
        Err(e) => Err(DecodeError(e.to_string())),
    }
}

/// A message that couldn't be encoded or decoded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodeError(pub String);

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "malformed message: {}", self.0)
    }
}

impl std::error::Error for DecodeError {}

/// What a call's answer means, from its [`Status`]: the answer message's
/// bytes on success, the error otherwise. A panic, a malformed request or
/// a plugin that wasn't started become [`ErrorKind::Failed`] errors whose
/// message says so.
pub fn outcome(status: Status, answer: &[u8]) -> Result<&[u8], Error> {
    let text = || String::from_utf8_lossy(answer).into_owned();
    match status {
        Status::OK => Ok(answer),
        Status::FAILED => Err(decode::<Error>(answer).unwrap_or_else(|e| {
            Error::new(
                ErrorKind::Failed,
                format!("an error came back unreadable ({e})"),
            )
        })),
        Status::PANICKED => Err(Error::new(
            ErrorKind::Failed,
            format!("it crashed (a panic: {})", text()),
        )),
        Status::MALFORMED => Err(Error::new(
            ErrorKind::Unsupported,
            format!(
                "it doesn't know the request, or couldn't read it ({}): it may be built for an older interface",
                text()
            ),
        )),
        Status::NOT_STARTED => Err(Error::new(
            ErrorKind::Failed,
            "it was called before it started",
        )),
        Status(other) => Err(Error::new(
            ErrorKind::Failed,
            format!("it answered with the unknown status {other}"),
        )),
    }
}

/// What the host asks a plugin.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Request<'a> {
    /// Read a file of the format `format` (a format id from the manifest).
    /// Answered with [`Answer::Read`].
    Read {
        /// The format's id.
        format: String,
        /// The file's contents.
        #[serde(borrow)]
        data: Blob<'a>,
    },
    /// Write `score` in the format `format`. Answered with
    /// [`Answer::Written`].
    Write {
        /// The format's id.
        format: String,
        /// The score to write.
        score: Box<Score>,
    },
    /// Say whether a service can work here (a sound server is running, a
    /// device is present). Answered with [`Answer::Probe`]. The host asks
    /// before the first use, and tries the next service on
    /// [`Availability::Unavailable`].
    Probe {
        /// The service's interface.
        interface: String,
        /// The service's id.
        id: String,
    },
    /// Call a service. The interface defines the methods and what their
    /// input and output bytes hold. Answered with [`Answer::Service`].
    Service {
        /// The service's interface.
        interface: String,
        /// The service's id.
        id: String,
        /// The method's name.
        method: String,
        /// The method's input, as the interface defines it.
        #[serde(borrow)]
        input: Blob<'a>,
    },
    /// Something the plugin subscribed to happened. Answered with
    /// [`Answer::Done`].
    Event(Event),
    /// Run the tool `tool` (an id from the manifest's `tools`). Without
    /// `options` the user picked it (from its menu, its shortcut or its
    /// button) and it may ask them in its own view; with `options`, a JSON
    /// object its manifest's options schema
    /// ([`crate::manifest::ToolSpec::options`]) describes, another plugin
    /// asked for it ([`HostRequest::RunTool`]) and it runs as told, without
    /// asking. A tool that changes the score asks for it
    /// ([`HostRequest::Score`]) and hands back its change
    /// ([`HostRequest::Apply`]). Answered with [`Answer::Report`].
    Tool {
        /// The tool's id.
        tool: String,
        /// Its options, JSON text, when another plugin runs it.
        options: Option<String>,
    },
    /// Get the instrument `prepare.instrument` ready to play its tracks:
    /// load their sounds now, off the audio thread. Answered with
    /// [`Answer::Prepared`], an instance the audio thread renders
    /// ([`crate::realtime::RealtimeTable::render`]).
    Prepare(Box<Prepare>),
    /// Get the effect `prepare.effect` ready for one track (with its marked
    /// beats when its manifest entry says it follows the score). Answered
    /// with [`Answer::Prepared`].
    PrepareEffect(Box<PrepareEffect>),
    /// The host is done with `instance` (it is no longer rendered): free
    /// it. Answered with [`Answer::Done`].
    Release {
        /// The instance.
        instance: u64,
    },
    /// Start an audio export with the exporter `exporter` (an id from the
    /// manifest's `exporters`, of kind `audio`). Answered with
    /// [`Answer::ExportStarted`]: the rate to render at and the file's
    /// first bytes. Then come [`Request::ExportSamples`] until the end,
    /// and [`Request::ExportFinish`]. One export at a time; a new start
    /// drops an unfinished one.
    ExportStart {
        /// The exporter's id.
        exporter: String,
    },
    /// The next piece of the export's sound: stereo frames, left and right
    /// interleaved, at the rate the start asked for, as the mixer leaves
    /// them (full scale is ±1; louder is possible). Answered with
    /// [`Answer::Exported`], the bytes that follow in the file.
    ExportSamples {
        /// The exporter's id.
        exporter: String,
        /// The frames, interleaved.
        samples: Vec<f32>,
    },
    /// The sound is over (or, with `cancelled`, the user stopped the export
    /// and the file is thrown away). Answered with
    /// [`Answer::ExportFinished`].
    ExportFinish {
        /// The exporter's id.
        exporter: String,
        /// The export was stopped; nothing more is written.
        cancelled: bool,
    },
    /// The track's settings for this plugin changed while `instance`, an
    /// effect this plugin prepared, runs on the audio thread (the user
    /// moved a slider of the plugin's section of the Track tab while the
    /// song plays). Off the audio thread, the plugin gets the new settings
    /// (`prepare.track.settings`) ready; the instance takes them between
    /// two of its `process` calls, without a click. `prepare` is what the
    /// instance was prepared with, but for the settings; `previous` are
    /// the settings it follows now, so the plugin can tell what changed.
    /// Answered with
    /// [`Answer::Updated`]: whether the instance will follow them. When it
    /// won't, the host prepares the effect again the next time the song
    /// starts. This request may come while the audio thread runs the
    /// instance, unlike every other; the SDK's glue keeps the two apart.
    ///
    UpdateEffect {
        /// The instance.
        instance: u64,
        /// What it is prepared for, with the track's new settings.
        prepare: Box<PrepareEffect>,
        /// The track's settings it follows now, a JSON object as text.
        previous: String,
    },
    /// Draw at these places of the open score, each a staff's bar or a beat
    /// that carries the plugin's data or marks (on the beat or on one of
    /// its notes). Sent each time the score is engraved, when the places
    /// changed since the last time, to plugins whose manifest `draws`.
    /// Answered with [`Answer::Drawn`].
    Draw {
        /// The places.
        places: Vec<DrawPlace>,
        /// When the places and the bars are played.
        times: DrawTimes,
    },
    /// How one track is to be played: its notes as the score gives them,
    /// for a plugin whose manifest `performs` to give back as they should
    /// sound. Sent when the song is got ready to play or export, when the
    /// notes changed since the last time. Answered with
    /// [`Answer::Performed`].
    Perform(Box<Perform>),
    /// The user clicked what the plugin drew ([`Request::Draw`]). Answered
    /// with [`Answer::Report`], a sentence for the footer or nothing, as a
    /// tool is. The caret is already at the click, so [`HostRequest::Selection`]
    /// names the beat.
    Clicked(Box<Clicked>),
    /// The view `view` was made: a window opened, a panel's tab shown, the
    /// Track tab showing `track` (for a [`crate::view::Place::Track`] view:
    /// the track and its settings for the plugin), the export dialog
    /// showing the exporter. Its properties are as the plugin last set
    /// them; set any that depend on what it is shown for. Answered with
    /// [`Answer::Done`].
    ViewShown {
        /// The view's id.
        view: String,
        /// The track, for a section of the track dialog.
        track: Option<crate::view::TrackView>,
    },
    /// A callback of the view's component was called: `callback` by its
    /// name in the `.slint` file, with its arguments. Answered with
    /// [`Answer::Done`]; a callback returns nothing to the UI.
    ViewCallback {
        /// The view's id.
        view: String,
        /// The callback's name.
        callback: String,
        /// Its arguments.
        args: Vec<crate::view::Value>,
    },
    /// The view is gone: its window closed, or the export dialog it was in
    /// closed, `accepted` when with OK (or the export's format changed). Answered
    /// with [`Answer::Done`].
    ViewClosed {
        /// The view's id.
        view: String,
        /// The dialog it was in was accepted.
        accepted: bool,
    },
}

/// A click on a drawing ([`Request::Clicked`]).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Clicked {
    /// The place the drawing was drawn at, as it is now.
    pub place: DrawPlace,
    /// Where in the drawing's box, in staff spaces from its top left
    /// corner.
    pub at: crate::display::Point,
    /// A double click (the first click of it came before, as a click).
    pub double: bool,
}

/// One track's notes as played ([`Request::Perform`]).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Perform {
    /// The track, from 0.
    pub track: u32,
    /// Its class of instrument.
    pub class: crate::class::InstrumentClass,
    /// The bar each visit plays, in playing order (repeats unrolled): a
    /// note's `visit` indexes it.
    pub visits: Vec<u32>,
    /// Its notes, by start time, as the score gives them (or as the
    /// performing plugins before this one gave them back).
    pub notes: Vec<PlayedNote>,
    /// Its beats that carry marks or plugins' data, as effects that follow
    /// the score get them ([`PlayedBeat`]): where a plugin finds its own.
    pub beats: Vec<PlayedBeat>,
    /// Its General MIDI program, 0 to 127.
    pub program: u8,
    /// Its staves' strings, by staff (a note's `staff` indexes it): what
    /// tells a note's fret, its key less its string's open key and the
    /// capo.
    pub staves: Vec<PerformStaff>,
    /// The track's settings for this plugin, a JSON object as text (`{}`
    /// when there are none), as its track section keeps them.
    pub settings: String,
}

/// A staff's strings, for a performing plugin ([`Perform::staves`]).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PerformStaff {
    /// Its open strings' MIDI keys, highest string first; empty without
    /// strings.
    pub tuning: Vec<u8>,
    /// Its capo's fret, 0 for none.
    pub capo: u8,
}

/// A note as played, in the form instruments get it
/// ([`crate::realtime::RtNote`]) with its place in the score.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlayedNote {
    /// Its staff in the track, from 0.
    pub staff: u32,
    /// Its voice.
    pub voice: u32,
    /// The visit of its bar ([`Perform::visits`]).
    pub visit: u32,
    /// Its beat in the voice.
    pub beat: u32,
    /// Its string, 1 for the highest; 0 for none.
    pub string: u8,
    /// The sounding MIDI key at its start, 0 to 127.
    pub key: u8,
    /// When it starts, in seconds of the score at 100 % speed.
    pub start: f64,
    /// When it ends; not before it starts.
    pub end: f64,
    /// MIDI velocity, 1 to 127.
    pub velocity: u8,
    /// [`crate::realtime::sound`].
    pub sound: u8,
    /// [`crate::realtime::harmonic`], for a harmonic.
    pub harmonic: u8,
    /// [`crate::realtime::attack`].
    pub attack: u8,
    /// [`crate::realtime::flags`].
    pub flags: u16,
    /// Its pitch curve: (seconds, cents from its key), in time order; none
    /// for a steady pitch.
    pub pitch: Vec<(f64, i32)>,
}

/// The most notes a performing plugin may give back for one track.
pub const PERFORMED_MAX: usize = 1_000_000;

impl PlayedNote {
    /// What is wrong with it, if anything, for a track with `visits`
    /// visits.
    pub fn problem(&self, visits: usize) -> Option<String> {
        if self.key > 127 || !(1..=127).contains(&self.velocity) {
            return Some(format!(
                "a note has key {} and velocity {}; keys are 0 to 127, velocities 1 to 127",
                self.key, self.velocity
            ));
        }
        if !self.start.is_finite()
            || !self.end.is_finite()
            || self.end < self.start
            || self.start < 0.0
        {
            return Some(format!(
                "a note starts at {} and ends at {} seconds",
                self.start, self.end
            ));
        }
        if self.visit as usize >= visits {
            return Some(format!("a note is in visit {}, of {visits}", self.visit));
        }
        if self.pitch.iter().any(|(t, _)| !t.is_finite()) {
            return Some("a note's pitch curve has a time that isn't a number".to_owned());
        }
        None
    }
}

/// A place a plugin draws at ([`Request::Draw`]).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum DrawPlace {
    /// A staff's bar with the plugin's data: drawn at its first beat.
    Bar {
        /// The track, staff and bar, from 0.
        at: [u32; 3],
        /// The plugin's data on it, a JSON object as text.
        data: String,
    },
    /// A beat with the plugin's data or mark, on it or on one of its notes.
    Beat {
        /// The track, staff, bar, voice and beat, from 0.
        at: [u32; 5],
        /// The whole beat, its notes included.
        beat: Box<crate::score::Beat>,
    },
}

/// When what a plugin draws at is played ([`Request::Draw`]), in seconds
/// of the score at 100 % speed from the song's start: the clock of
/// [`PlayedBeat`] and [`crate::realtime::ProcessCall::time`].
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DrawTimes {
    /// For each place, by its index in the request, when it starts each
    /// time it is played, in playing order (repeats unrolled); empty for a
    /// place that is never played.
    pub starts: Vec<Vec<f64>>,
    /// Every bar in playing order, each time it is played: where a jump
    /// (a repeat, an ending, a D.C.) is, the next bar is not the bar after.
    pub bars: Vec<PlayedBar>,
}

/// A bar as played ([`DrawTimes::bars`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PlayedBar {
    /// The bar, from 0.
    pub bar: u32,
    /// When it starts, in seconds of the score at 100 % speed.
    pub start: f64,
    /// When it ends.
    pub end: f64,
}

/// What a plugin draws at one place ([`Answer::Drawn`]): a box, measured in
/// staff spaces (the distance between two lines of a five-line staff),
/// with its items from the box's top left corner, y downwards. The core
/// stands it above the staff, in a lane of its own, from the place's
/// column rightwards, and scales it with the page.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Drawn {
    /// Which of the request's places, by its index.
    pub place: u32,
    /// The box's width, at most [`DRAWN_MAX`].
    pub width: f32,
    /// Its height, at most [`DRAWN_MAX`].
    pub height: f32,
    /// What is in it (a [`crate::display::Item::Text`]'s size is in staff
    /// spaces too), at most [`DRAWN_ITEMS_MAX`].
    pub items: Vec<crate::display::Item>,
    /// A line that goes on from the box's right edge, for as long as some
    /// seconds of the music last: across beats, bars and systems.
    pub run: Option<DrawnRun>,
}

/// A line from a drawing's box onwards, at the box's middle height, for
/// `seconds` of the music from the first time its place is played
/// ([`Drawn::run`]). The core finds where that time falls with its own
/// time map (tempo changes included) and draws the line to that point,
/// across systems. It ends early, with no hook, where the playing order
/// jumps (a repeat, an ending, a D.C.) or the song ends.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DrawnRun {
    /// How long it lasts, in seconds of the score at 100 % speed: more
    /// than 0, at most [`RUN_SECONDS_MAX`].
    pub seconds: f64,
    /// Its width, in staff spaces, at most 1.
    pub width: f32,
    /// Its colour.
    pub paint: crate::display::Paint,
    /// Dashed rather than solid.
    pub dashed: bool,
    /// A short downward hook where it ends (not where it is cut short).
    pub hook: bool,
}

/// The longest a run lasts: a day.
pub const RUN_SECONDS_MAX: f64 = 86_400.0;

/// The most staff spaces a drawing may be wide or tall.
pub const DRAWN_MAX: f32 = 40.0;

/// The most items one drawing may have.
pub const DRAWN_ITEMS_MAX: usize = 2000;

impl Drawn {
    /// What is wrong with it, if anything.
    pub fn problem(&self) -> Option<String> {
        let size = |v: f32| v.is_finite() && (0.0..=DRAWN_MAX).contains(&v);
        if !size(self.width) || !size(self.height) {
            return Some(format!(
                "a drawing is {} by {} staff spaces; at most {DRAWN_MAX} by {DRAWN_MAX}",
                self.width, self.height
            ));
        }
        if self.items.len() > DRAWN_ITEMS_MAX {
            return Some(format!(
                "a drawing has {} items; at most {DRAWN_ITEMS_MAX}",
                self.items.len()
            ));
        }
        if let Some(run) = &self.run {
            if !run.seconds.is_finite() || run.seconds <= 0.0 || run.seconds > RUN_SECONDS_MAX {
                return Some(format!(
                    "a drawing's run lasts {} seconds; more than 0, at most {RUN_SECONDS_MAX}",
                    run.seconds
                ));
            }
            if !run.width.is_finite() || !(0.0..=1.0).contains(&run.width) {
                return Some(format!(
                    "a drawing's run is {} staff spaces wide; at most 1",
                    run.width
                ));
            }
        }
        None
    }
}

/// A marked beat of a track as the player plays it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlayedBeat {
    /// When it starts, in seconds of the score at 100 % speed: the clock
    /// of [`crate::realtime::ProcessCall::time`].
    pub start: f64,
    /// When it ends.
    pub end: f64,
    /// Its staff in the track, from 0.
    pub staff: u32,
    /// Its bar, from 0.
    pub bar: u32,
    /// Its voice in the bar, from 0.
    pub voice: u32,
    /// Its place in the voice, from 0.
    pub beat: u32,
    /// The beat itself, its notes included.
    pub content: Box<crate::score::Beat>,
}

/// What an instrument is prepared for.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Prepare {
    /// The instrument's id, from the manifest's `instruments`.
    pub instrument: String,
    /// The sample rate, in frames a second.
    pub rate: u32,
    /// The most frames one render call asks for.
    pub frames: u32,
    /// The tracks it plays, in the order of their buffers
    /// ([`crate::realtime::RenderCall::outputs`]) and of
    /// [`crate::realtime::RtNote::track`].
    pub tracks: Vec<PreparedTrack>,
}

/// What an effect is prepared for.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PrepareEffect {
    /// The effect's id, from the manifest's `effects`.
    pub effect: String,
    /// The sample rate.
    pub rate: u32,
    /// The most frames one call asks for.
    pub frames: u32,
    /// The track it runs on.
    pub track: PreparedTrack,
    /// For an effect that follows the score (`"follows_score": true` in its
    /// manifest entry): every beat of the track that carries a mark (the
    /// notation's beyond notes and rests, or plugins' data or marks), each
    /// time it is played, in time order; a beat a repeat plays twice is
    /// here twice. Empty for any other effect.
    pub beats: Vec<PlayedBeat>,
}

/// A track as an instrument or effect is prepared for it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PreparedTrack {
    /// The track, as the track dialog's sections know it.
    pub info: TrackInfo,
    /// Its General MIDI program, 0 to 127.
    pub program: u8,
    /// A drum kit.
    pub percussion: bool,
    /// Its open strings' MIDI keys, highest string first; empty without
    /// strings.
    pub tuning: Vec<u8>,
    /// Its capo's fret, 0 for none.
    pub capo: u8,
    /// The track's settings for this plugin (its track section), a JSON
    /// object as text.
    pub settings: String,
}

/// A track, as the track dialog's sections are told about it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrackInfo {
    /// Its index in the score.
    pub index: u32,
    /// Its name.
    pub name: String,
    /// Its class of instrument.
    pub class: InstrumentClass,
}

/// A plugin's answer to a [`Request`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Answer<'a> {
    /// The score read from a file, and what couldn't be carried over.
    Read {
        /// The score.
        score: Box<Score>,
        /// What the reader couldn't carry over faithfully (FMT-2).
        log: Vec<LogEntry>,
    },
    /// The written file, and what the format couldn't hold.
    Written {
        /// The file's contents.
        #[serde(borrow)]
        data: Blob<'a>,
        /// What the format can't hold and was left out (FMT-3).
        losses: Vec<LogEntry>,
    },
    /// Whether a service can work here.
    Probe(Availability),
    /// A service method's output.
    Service(#[serde(borrow)] Blob<'a>),
    /// Done.
    Done,
    /// What a tool did, in a sentence for the footer ("Transposed 3
    /// tracks up a tone."); empty to say nothing.
    Report(String),
    /// An instrument or effect, ready.
    Prepared {
        /// The instance the audio thread names in its calls.
        instance: u64,
        /// The frames its sound comes late by.
        latency: u32,
        /// How many frames late a note may start, at most: a synthesiser
        /// that renders in blocks starts notes on the next block (7 for
        /// blocks of 8); 0 for one that starts every note on its frame.
        resolution: u32,
    },
    /// An audio export started.
    ExportStarted {
        /// The rate to render at, in frames a second.
        rate: u32,
        /// The file's first bytes (a header), perhaps none.
        #[serde(borrow)]
        data: Blob<'a>,
    },
    /// The bytes that follow in the file, perhaps none.
    Exported(#[serde(borrow)] Blob<'a>),
    /// An audio export finished.
    ExportFinished {
        /// The file's last bytes, perhaps none.
        #[serde(borrow)]
        data: Blob<'a>,
        /// Bytes to write over the file's start once all is written (a
        /// header that names the length, as WAV's does), or none. At most
        /// as long as what was written.
        start: Option<Blob<'a>>,
    },
    /// The answer to [`Request::UpdateEffect`]: true when the instance
    /// will follow the new settings (from its next `process` call), false
    /// when it can't while it runs.
    Updated(bool),
    /// What the plugin draws, for [`Request::Draw`]: at most one drawing a
    /// place, none where it draws nothing.
    Drawn(Vec<Drawn>),
    /// The track's notes as they should sound, for [`Request::Perform`]:
    /// changed, added or left out as the plugin plays them.
    Performed(Vec<PlayedNote>),
}

impl Answer<'_> {
    /// A copy that owns all its bytes.
    pub fn into_owned(self) -> Answer<'static> {
        match self {
            Answer::Read { score, log } => Answer::Read { score, log },
            Answer::Written { data, losses } => Answer::Written {
                data: data.into_owned(),
                losses,
            },
            Answer::Probe(a) => Answer::Probe(a),
            Answer::Service(b) => Answer::Service(b.into_owned()),
            Answer::Done => Answer::Done,
            Answer::Report(r) => Answer::Report(r),
            Answer::Prepared {
                instance,
                latency,
                resolution,
            } => Answer::Prepared {
                instance,
                latency,
                resolution,
            },
            Answer::ExportStarted { rate, data } => Answer::ExportStarted {
                rate,
                data: data.into_owned(),
            },
            Answer::Exported(b) => Answer::Exported(b.into_owned()),
            Answer::ExportFinished { data, start } => Answer::ExportFinished {
                data: data.into_owned(),
                start: start.map(Blob::into_owned),
            },
            Answer::Updated(applied) => Answer::Updated(applied),
            Answer::Drawn(d) => Answer::Drawn(d),
            Answer::Performed(n) => Answer::Performed(n),
        }
    }
}

/// Whether a service can work here.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Availability {
    /// It can.
    Available,
    /// It can't; the text says why, for the plugin manager and the footer.
    Unavailable(String),
}

/// Why a call failed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Error {
    /// What kind of failure.
    pub kind: ErrorKind,
    /// One sentence for the user.
    pub message: String,
    /// The byte offset in the input where it was found, if known.
    pub offset: Option<u64>,
    /// What was being done at the time, such as "bar 12, track 2".
    pub context: String,
}

impl Error {
    /// An error of `kind` with `message`.
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Error {
        Error {
            kind,
            message: message.into(),
            offset: None,
            context: String::new(),
        }
    }

    /// The plugin has no contribution of that name.
    pub fn not_found(what: impl Into<String>) -> Error {
        Error::new(ErrorKind::NotFound, what)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)?;
        if !self.context.is_empty() {
            write!(f, " (in {})", self.context)?;
        }
        if let Some(offset) = self.offset {
            write!(f, " at byte {offset}")?;
        }
        Ok(())
    }
}

impl std::error::Error for Error {}

/// The kinds of [`Error`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ErrorKind {
    /// The plugin has no contribution of the requested id, or doesn't
    /// implement the requested operation for it.
    NotFound,
    /// The input is of a kind or version this plugin can't handle.
    Unsupported,
    /// The input is damaged or breaks the format's rules.
    Invalid,
    /// The input ends before the data it promises.
    UnexpectedEnd,
    /// Anything else went wrong.
    Failed,
}

/// How serious a log entry or a footer message is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Level {
    /// Worth knowing; nothing was lost.
    Info,
    /// Something was lost or changed, or doesn't work until the user acts.
    Warning,
    /// Something went wrong.
    Error,
}

/// One entry of an import log or a list of losses. Repeats of the same
/// message are counted, not repeated.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogEntry {
    /// How serious it is.
    pub level: Level,
    /// What happened.
    pub message: String,
    /// The first place it happened, such as "bar 3, track 1".
    pub place: String,
    /// How many times it happened.
    pub count: u32,
}

/// What a plugin asks the host.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum HostRequest<'a> {
    /// Show a message in the footer, perhaps with a link the user can
    /// click to open in the system's browser (an `https:` address; others
    /// are refused). Answered with [`HostAnswer::Done`].
    Notify {
        /// How much it matters. The footer shows only warnings and errors.
        level: Level,
        /// One or two sentences.
        text: String,
        /// A link, after the text.
        link: Option<Link>,
    },
    /// The plugin's own settings, the object under its id in
    /// settings.json, as JSON text (`{}` when there are none). Answered
    /// with [`HostAnswer::Settings`].
    Settings,
    /// Replace the plugin's own settings with `json` (a JSON object), and
    /// save settings.json. Answered with [`HostAnswer::Done`].
    SetSettings {
        /// The new settings.
        json: String,
    },
    /// Call the service the host chose for `interface` (declared under
    /// `requires` in the manifest). Answered with [`HostAnswer::Service`].
    Service {
        /// The service's interface.
        interface: String,
        /// The method's name.
        method: String,
        /// The method's input.
        #[serde(borrow)]
        input: Blob<'a>,
    },
    /// The open score and its revision. Answered with
    /// [`HostAnswer::Score`].
    Score,
    /// Change the open score to `score`, as one change the user can undo,
    /// named `name` in the Edit menu ("Undo Transpose"). `revision` is the
    /// revision the change was made from ([`HostAnswer::Score`]): if the
    /// score has changed since, the host refuses the change with an error,
    /// and the plugin may ask for the score again and redo it. Answered
    /// with [`HostAnswer::Done`] once the change is accepted; it shows a
    /// moment later.
    Apply {
        /// The revision the change was made from.
        revision: u64,
        /// The change's name, a few words.
        name: String,
        /// The whole score, changed.
        score: Box<Score>,
    },
    /// The plugin's folders: its own data and cache folders and the shared
    /// folders its manifest lists. Answered with [`HostAnswer::Folders`].
    ///
    Folders,
    /// Show the user advice: a dialog with a title, a text and up to three
    /// links, once the window is up and one dialog at a time, with a
    /// "Don't show this again" box. The host keeps what the user ticked,
    /// and answers [`HostAnswer::Done`] whether it showed the dialog or
    /// not: a plugin can't tell, and asks again whenever its reason holds.
    ///
    Advise(Advice),
    /// The open score as it is engraved in the window now: every page's
    /// drawing and where each beat is on it. Answered with
    /// [`HostAnswer::Engraving`].
    Engraving,
    /// The caret or the selection in the open score as it is now, for a
    /// plugin that didn't hear of it as an event (it listens to none, or
    /// was loaded since). Answered with [`HostAnswer::Selection`].
    Selection,
    /// Where the shared folder `name` of the plugin's manifest is: every
    /// OxiGuitar folder that holds one. Answered with
    /// [`HostAnswer::Folder`]; an error when the manifest doesn't list the
    /// name.
    Folder {
        /// The folder's name, as the manifest lists it.
        name: String,
    },
    /// The open score's file: for a plugin that keeps paths relative to
    /// it. Answered with [`HostAnswer::ScoreFile`].
    ScoreFile,
    /// Where each character of `text` would be drawn on one line, in the
    /// core's font `font` at `size` (the font's em), as a drawing on the
    /// page would place it. Answered with
    /// [`HostAnswer::Measured`].
    MeasureText {
        /// The text.
        text: String,
        /// Its size: the font's em.
        size: f32,
        /// The font.
        font: crate::display::Font,
    },
    /// Put `text` on the system's clipboard (a Copy button of a plugin's
    /// view, say; no plugin reads the clipboard).
    /// Answered with [`HostAnswer::Done`].
    Copy {
        /// The text.
        text: String,
    },
    /// Every tool there is: the core's and every usable plugin's, as
    /// [`ToolEntry`]s. Answered with [`HostAnswer::Tools`].
    Tools,
    /// Run a tool ([`HostRequest::Tools`]) as if the user had picked it:
    /// with `options` (JSON text matching its schema) it runs as told;
    /// without, it runs as from its menu, asking the user in its dialog if
    /// it has one. An edit runs only with a score open and not while the
    /// song plays, as one change the user can undo. Answered with
    /// [`HostAnswer::Report`] once it has run.
    RunTool {
        /// Whose tool: [`CORE_TOOLS`] for the core's own, otherwise the
        /// plugin's id.
        owner: String,
        /// The tool's id.
        tool: String,
        /// Its options, JSON text, for a tool that has an options schema.
        options: Option<String>,
    },
    /// Move the caret or the selection in the open score, as the user
    /// would. Answered with [`HostAnswer::Done`]; an error when no score is
    /// open or it has no such place.
    Select(crate::event::Selection),
    /// Every plugin file the host found in the plugin folders, usable or
    /// not, copies another file replaces included, and the user's plugin
    /// folder: for a plugin that manages the others. Answered with
    /// [`HostAnswer::PluginFiles`].
    PluginFiles,
    /// Show the view `view` (manifest `views`): open its window, or bring
    /// its panel's tab to the front. Answered with [`HostAnswer::Done`]; an
    /// error for a view shown only where the user opens it (a track
    /// section, an export's options). A component that can't be made is
    /// named in the footer.
    ShowView {
        /// The view's id.
        view: String,
    },
    /// Close the view's window. Answered with [`HostAnswer::Done`].
    CloseView {
        /// The view's id.
        view: String,
    },
    /// Set properties of the view's component, by their names in the
    /// `.slint` file. They are kept: a view made later (a window opened
    /// again, a panel shown again) starts with them. Answered with
    /// [`HostAnswer::Done`] at once: a property the component doesn't have,
    /// or a value not of its type, is named in the footer when it is set.
    /// An image of the wrong size is an error.
    SetView {
        /// The view's id.
        view: String,
        /// The properties and their values.
        properties: Vec<(String, crate::view::Value)>,
    },
    /// The track's settings for the plugin, as its Track-tab view changed
    /// them: they go into the track as one change the user can undo, as a
    /// section's widgets' settings do. Answered with [`HostAnswer::Done`]
    /// at once; an error for a view that isn't a track section's or
    /// settings that aren't a JSON object. The footer says so when the
    /// Track tab no longer shows the view.
    SetTrackSettings {
        /// The view's id.
        view: String,
        /// The settings, a JSON object as text.
        settings: String,
    },
    /// The folder the plugin's `.oxp` file was unpacked into: its
    /// manifest, its library and whatever else it ships (its `.slint`
    /// files, pictures, data), as packed. To read: the host unpacks it
    /// again whenever the plugin file changes. Answered with
    /// [`HostAnswer::OwnFiles`].
    OwnFiles,
    /// The plugin's own settings for track `track` (from 0), as its
    /// Track-tab section keeps them (3.2): for an automation tool that
    /// works on any track, not only the one the Track tab shows. Answered
    /// with [`HostAnswer::TrackSettings`]; an error when no score is open or
    /// it has no such track.
    TrackSettings {
        /// The track, from 0.
        track: u32,
    },
    /// The plugin's own settings for track `track` (from 0) set to
    /// `settings` (3.2), as one change the user can undo, as its section
    /// would set them; allowed while the song plays, as a section's change
    /// is. Answered with [`HostAnswer::Done`] once the change is made (at
    /// once inside a tool's run); an error when no score is open, it has no
    /// such track, or the settings aren't a JSON object.
    SetTrackSettingsOf {
        /// The track, from 0.
        track: u32,
        /// The settings, a JSON object as text.
        settings: String,
    },
    /// What is installed and in use (3.3): OxiGuitar itself first, then
    /// every plugin it uses, in the order it looks at them, each with
    /// where its manual is. For a plugin that helps the user find their
    /// way, such as the AI assistant. Answered with
    /// [`HostAnswer::Packages`].
    Packages,
}

/// OxiGuitar or a plugin it uses, as [`HostRequest::Packages`] lists it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Package {
    /// Its id: [`CORE_TOOLS`] for OxiGuitar, the manifest's for a plugin.
    pub id: String,
    /// Its name, as the user sees it.
    pub name: String,
    /// Its version.
    pub version: String,
    /// What it does, one or two sentences.
    pub description: String,
    /// Where it comes from, and where its users report problems; may be
    /// empty.
    pub homepage: String,
    /// Where its manual is on the web, an `https:` address; empty when it
    /// declares none.
    pub manual: String,
}

/// What [`HostRequest::PluginFiles`] answers.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginFiles {
    /// The user's plugin folder, an absolute path as UTF-8 text: where a
    /// plugin the user adds goes. The host creates it at start.
    pub user_folder: String,
    /// Every `.oxp` file found, in the order the host examined them:
    /// folder by folder in search order, then by name.
    pub files: Vec<PluginFile>,
}

/// A plugin file the host found ([`HostRequest::PluginFiles`]).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginFile {
    /// The file, an absolute path as UTF-8 text.
    pub path: String,
    /// What kind of folder holds it.
    pub folder: PluginFolderKind,
    /// The id its manifest gives; `None` when the manifest can't be read.
    pub id: Option<String>,
    /// The name its manifest gives, empty when it can't be read.
    pub name: String,
    /// The version its manifest gives, empty when it can't be read.
    pub version: String,
    /// The homepage its manifest gives, empty when it can't be read.
    pub homepage: String,
    /// Whether the host uses it, and why not.
    pub state: PluginFileState,
    /// Whether its code is loaded in this session.
    pub loaded: bool,
}

/// What kind of plugin folder a file is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PluginFolderKind {
    /// The user's own plugin folder.
    User,
    /// The folder beside the program: a portable copy's, the AppImage's,
    /// the macOS app's own, or wherever the program was installed outside
    /// the system's places.
    Program,
    /// A system folder packages install into.
    System,
    /// A folder settings.json's `plugin_folders` lists that is none of the
    /// above.
    Listed,
}

/// Whether the host uses a plugin file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PluginFileState {
    /// It is used, loaded when first needed.
    Used,
    /// settings.json disables it.
    Disabled,
    /// Another file holds the same plugin and is used instead: its path.
    Replaced(String),
    /// It can't be used here; the text says why.
    Unusable(String),
    /// A plugin it needs is missing or can't be used; the text says which.
    Unmet(String),
    /// It failed this session and was withdrawn; the text says how.
    Withdrawn(String),
}

/// The owner [`HostRequest::RunTool`] names for the core's own tools.
pub const CORE_TOOLS: &str = "oxiguitar";

/// A tool, as [`HostRequest::Tools`] lists it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolEntry {
    /// Whose it is: [`CORE_TOOLS`] or a plugin's id.
    pub owner: String,
    /// Its id, unique for its owner.
    pub id: String,
    /// Its name, as its menu entry shows it.
    pub name: String,
    /// What it does, in a sentence.
    pub description: String,
    /// Whether it changes the score.
    pub edits: bool,
    /// The JSON Schema of its options, as JSON text, for a tool that can
    /// run as told ([`HostRequest::RunTool`] with options); `None` for one
    /// that runs only as from its menu.
    pub options: Option<String>,
}

/// Where each character of a text would be drawn
/// ([`HostRequest::MeasureText`]).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TextMeasure {
    /// The left edge of each character and, last, the end of the text:
    /// one more than the text has characters, the first 0.
    pub edges: Vec<f32>,
    /// How far the font reaches above its baseline.
    pub ascent: f32,
    /// How far it reaches below, a positive number.
    pub descent: f32,
}

/// The open score as engraved: what the window shows, in
/// the layout and with the tracks the user chose. Lengths are points
/// (1/72 inch) from each page's top-left corner, y down.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Engraving {
    /// The score's revision the engraving is of.
    pub revision: u64,
    /// The pages (or the one long sheet of a layout without pages).
    pub pages: Vec<EngravedPage>,
    /// Where every beat is, in the order drawn: systems down the pages,
    /// staves down a system, bars and beats across.
    pub beats: Vec<EngravedBeat>,
}

/// One engraved page.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EngravedPage {
    /// Its width.
    pub width: f32,
    /// Its height.
    pub height: f32,
    /// What is drawn on it, in order, as a canvas's items are
    /// ([`crate::display`]): colours as roles, text in the text font or
    /// the music font.
    pub items: Vec<crate::display::Item>,
}

/// Where a beat is engraved.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EngravedBeat {
    /// Its track.
    pub track: u32,
    /// Its staff in the track.
    pub staff: u32,
    /// Its bar.
    pub bar: u32,
    /// Its voice in the bar.
    pub voice: u32,
    /// Its place in the voice.
    pub beat: u32,
    /// The page it is on, from 0.
    pub page: u32,
    /// The left of its column.
    pub x: f32,
    /// The top of its staff (standard notation and tablature together).
    pub y: f32,
    /// Its column's width.
    pub width: f32,
    /// Its staff's height.
    pub height: f32,
}

/// The longest an [`Advice`]'s id may be, in characters.
pub const ADVICE_ID_MAX: usize = 64;
/// The most links an [`Advice`] may have.
pub const ADVICE_LINKS_MAX: usize = 3;
/// The longest an [`Advice`]'s title may be, in characters.
pub const ADVICE_TITLE_MAX: usize = 80;
/// The longest an [`Advice`]'s text may be, in characters.
pub const ADVICE_TEXT_MAX: usize = 1200;
/// The longest an [`Advice`] link's words may be, in characters.
pub const ADVICE_LINK_TEXT_MAX: usize = 60;

/// Advice a plugin asks the host to show ([`HostRequest::Advise`]).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Advice {
    /// What the advice is about, unique within the plugin: lowercase
    /// letters, digits and hyphens (`no-sound-sets`). What the user
    /// silences is this id under the plugin's.
    pub id: String,
    /// The dialog's heading, a few words.
    pub title: String,
    /// What to tell the user, in a few sentences. Lines are separated by
    /// `\n`; there is no other markup.
    pub text: String,
    /// Up to three links, shown after the text; each opens in the
    /// system's browser only when the user clicks it.
    pub links: Vec<Link>,
}

impl Advice {
    /// What is wrong with the advice, as a sentence for the plugin's
    /// author, or `None` when the host can show it.
    pub fn problem(&self) -> Option<String> {
        let chars = |s: &str| s.chars().count();
        let id_ok = !self.id.is_empty()
            && chars(&self.id) <= ADVICE_ID_MAX
            && !self.id.starts_with('-')
            && !self.id.ends_with('-')
            && self
                .id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !id_ok {
            return Some(format!(
                "the advice id {:?} must be 1 to {ADVICE_ID_MAX} lowercase letters, digits and hyphens, not starting or ending with a hyphen",
                self.id
            ));
        }
        if self.title.trim().is_empty() || chars(&self.title) > ADVICE_TITLE_MAX {
            return Some(format!(
                "the advice's title must be 1 to {ADVICE_TITLE_MAX} characters"
            ));
        }
        if self.text.trim().is_empty() || chars(&self.text) > ADVICE_TEXT_MAX {
            return Some(format!(
                "the advice's text must be 1 to {ADVICE_TEXT_MAX} characters"
            ));
        }
        if self.links.len() > ADVICE_LINKS_MAX {
            return Some(format!(
                "the advice has {} links, more than {ADVICE_LINKS_MAX}",
                self.links.len()
            ));
        }
        for link in &self.links {
            if link.text.trim().is_empty() || chars(&link.text) > ADVICE_LINK_TEXT_MAX {
                return Some(format!(
                    "a link's words must be 1 to {ADVICE_LINK_TEXT_MAX} characters"
                ));
            }
            if !is_https(&link.url) {
                return Some(format!(
                    "a link must be an https: address, and {:?} isn't",
                    link.url
                ));
            }
        }
        None
    }
}

/// Whether `url` is an `https:` address with a host, and no white space:
/// the only addresses the host opens.
pub fn is_https(url: &str) -> bool {
    url.get(..8)
        .is_some_and(|scheme| scheme.eq_ignore_ascii_case("https://"))
        && url.len() > 8
        && !url[8..].starts_with('/')
        && !url.chars().any(char::is_whitespace)
}

/// A link in a footer message.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    /// What the link says: a few words ("Better sounds").
    pub text: String,
    /// Where it goes: an `https:` address.
    pub url: String,
}

/// A plugin's folders (paths as UTF-8 text).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginFolders {
    /// The plugin's own data folder, which only it uses: kept until the
    /// user deletes it. Created when this is asked for.
    pub data: String,
    /// The plugin's own cache folder, in the system's place for caches:
    /// for what it can make again (a decoded sound set), which the system
    /// or the user may delete at any time. Created when this is asked for.
    pub cache: String,
}

/// Where a shared folder of a plugin's is (paths as UTF-8 text).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderPlaces {
    /// The one in the user's OxiGuitar folder, beside `plugins`: where
    /// the user puts files, and the plugin may write. The host creates it
    /// at start.
    pub user: String,
    /// The same name where it exists beside a system plugin folder or
    /// beside the program (a package's or a portable copy's files): read
    /// only, in the order plugins are looked for.
    pub others: Vec<String>,
}

/// The host's answer to a [`HostRequest`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum HostAnswer<'a> {
    /// Done.
    Done,
    /// The plugin's settings, as JSON text.
    Settings(String),
    /// A service method's output.
    Service(#[serde(borrow)] Blob<'a>),
    /// The open score, or `None` when none is open, with its revision (as
    /// score events give it).
    Score {
        /// The score's revision.
        revision: u64,
        /// The score.
        score: Option<Box<Score>>,
    },
    /// The plugin's folders.
    Folders(PluginFolders),
    /// The open score as engraved; `None` when none is open or nothing is
    /// engraved yet.
    Engraving(Option<Box<Engraving>>),
    /// The caret or the selection; `None` when no score is open.
    Selection(Option<crate::event::Selection>),
    /// Where a shared folder is.
    Folder(FolderPlaces),
    /// The open score's file, an absolute path as UTF-8 text; `None` when
    /// no score is open or it was never saved.
    ScoreFile(Option<String>),
    /// Where a text's characters would be drawn.
    Measured(TextMeasure),
    /// Every tool there is.
    Tools(Vec<ToolEntry>),
    /// What a tool did: its report for the footer, which may be empty.
    ///
    Report(String),
    /// Every plugin file found.
    PluginFiles(PluginFiles),
    /// The folder a plugin's file was unpacked into, an absolute path as
    /// UTF-8 text.
    OwnFiles(String),
    /// A track's settings for the plugin, a JSON object as text (`{}` when
    /// it has none).
    TrackSettings(String),
    /// What is installed and in use, OxiGuitar first.
    Packages(Vec<Package>),
}

impl HostAnswer<'_> {
    /// A copy that owns all its bytes.
    pub fn into_owned(self) -> HostAnswer<'static> {
        match self {
            HostAnswer::Done => HostAnswer::Done,
            HostAnswer::Settings(s) => HostAnswer::Settings(s),
            HostAnswer::Service(b) => HostAnswer::Service(b.into_owned()),
            HostAnswer::Score { revision, score } => HostAnswer::Score { revision, score },
            HostAnswer::Folders(f) => HostAnswer::Folders(f),
            HostAnswer::Engraving(e) => HostAnswer::Engraving(e),
            HostAnswer::Selection(s) => HostAnswer::Selection(s),
            HostAnswer::Folder(f) => HostAnswer::Folder(f),
            HostAnswer::ScoreFile(f) => HostAnswer::ScoreFile(f),
            HostAnswer::Measured(m) => HostAnswer::Measured(m),
            HostAnswer::Tools(t) => HostAnswer::Tools(t),
            HostAnswer::Report(r) => HostAnswer::Report(r),
            HostAnswer::PluginFiles(f) => HostAnswer::PluginFiles(f),
            HostAnswer::OwnFiles(f) => HostAnswer::OwnFiles(f),
            HostAnswer::TrackSettings(t) => HostAnswer::TrackSettings(t),
            HostAnswer::Packages(p) => HostAnswer::Packages(p),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_round_trip() {
        let data = b"FICHIER GUITAR PRO v5.10".to_vec();
        let request = Request::Read {
            format: "gp5".into(),
            data: Blob::borrowed(&data),
        };
        let bytes = encode(&request).unwrap();
        assert_eq!(decode::<Request<'_>>(&bytes).unwrap(), request);

        let error = Error {
            offset: Some(31),
            context: "bar 2".into(),
            ..Error::new(ErrorKind::UnexpectedEnd, "the file ends too early")
        };
        assert_eq!(
            error.to_string(),
            "the file ends too early (in bar 2) at byte 31"
        );
        let bytes = encode(&error).unwrap();
        assert_eq!(decode::<Error>(&bytes).unwrap(), error);
    }

    #[test]
    fn export_messages_round_trip() {
        let requests = [
            Request::ExportStart {
                exporter: "wav".into(),
            },
            Request::ExportSamples {
                exporter: "wav".into(),
                samples: vec![0.5, -0.25, 1.5, -1.0],
            },
            Request::ExportFinish {
                exporter: "wav".into(),
                cancelled: true,
            },
        ];
        for request in requests {
            let bytes = encode(&request).unwrap();
            assert_eq!(decode::<Request<'_>>(&bytes).unwrap(), request);
        }
        let header = b"RIFF".to_vec();
        let answers = [
            Answer::ExportStarted {
                rate: 48_000,
                data: Blob::borrowed(&header),
            },
            Answer::Exported(Blob::owned(vec![1, 2, 3])),
            Answer::ExportFinished {
                data: Blob::owned(Vec::new()),
                start: Some(Blob::borrowed(&header)),
            },
        ];
        for answer in answers {
            let bytes = encode(&answer).unwrap();
            assert_eq!(decode::<Answer<'_>>(&bytes).unwrap(), answer);
        }
    }

    fn prepare_effect() -> PrepareEffect {
        PrepareEffect {
            effect: "eq".into(),
            rate: 48_000,
            frames: 512,
            track: PreparedTrack {
                info: TrackInfo {
                    index: 1,
                    name: "Lead".into(),
                    class: InstrumentClass::Fretted,
                },
                program: 29,
                percussion: false,
                tuning: vec![64, 59, 55, 50, 45, 40],
                capo: 0,
                settings: r#"{"mode":"basic"}"#.into(),
            },
            beats: vec![],
        }
    }

    fn played_beat() -> PlayedBeat {
        use crate::score::{Beaming, Beat, BeatEffects, BeatKind, Duration, NoteValue};
        PlayedBeat {
            start: 0.0,
            end: 0.0,
            staff: 0,
            bar: 0,
            voice: 0,
            beat: 0,
            content: Box::new(Beat {
                kind: BeatKind::Rest,
                duration: Duration {
                    value: NoteValue::Quarter,
                    dots: 0,
                    tuplets: vec![],
                },
                notes: vec![],
                grace: None,
                effects: BeatEffects {
                    wah: Some(crate::score::Wah::Open),
                    ..BeatEffects::default()
                },
                chord: None,
                text: String::new(),
                slur: false,
                hairpin: None,
                ottava: None,
                slash: false,
                beaming: Beaming::Automatic,
                tuplet_group: false,
                barre: None,
                plugins: Default::default(),
            }),
        }
    }

    #[test]
    fn effect_messages_round_trip() {
        let update = Request::UpdateEffect {
            instance: 7,
            prepare: Box::new(prepare_effect()),
            previous: "{}".into(),
        };
        let bytes = encode(&update).unwrap();
        assert_eq!(decode::<Request<'_>>(&bytes).unwrap(), update);
        let mut following = prepare_effect();
        following.beats.push(PlayedBeat {
            start: 1.0,
            end: 1.5,
            staff: 0,
            bar: 2,
            voice: 0,
            beat: 3,
            ..played_beat()
        });
        let prepare = Request::PrepareEffect(Box::new(following));
        let bytes = encode(&prepare).unwrap();
        assert_eq!(decode::<Request<'_>>(&bytes).unwrap(), prepare);
        for answer in [Answer::Updated(true), Answer::Updated(false)] {
            let encoded = encode(&answer).unwrap();
            assert_eq!(decode::<Answer<'_>>(&encoded).unwrap(), answer);
        }
    }

    #[test]
    fn footer_folder_and_advice_messages_round_trip() {
        let link = Link {
            text: "Better sounds".into(),
            url: "https://example.org/sounds".into(),
        };
        let host = [
            HostRequest::Notify {
                level: Level::Warning,
                text: "Only a basic sound set plays.".into(),
                link: Some(link.clone()),
            },
            HostRequest::Notify {
                level: Level::Error,
                text: "No sound.".into(),
                link: None,
            },
            HostRequest::Folders,
            HostRequest::Advise(Advice {
                id: "no-sound-sets".into(),
                title: "Better sounds".into(),
                text: "Only the system's sound set is installed.".into(),
                links: vec![link],
            }),
        ];
        for request in host {
            let bytes = encode(&request).unwrap();
            assert_eq!(decode::<HostRequest<'_>>(&bytes).unwrap(), request);
        }
        let folders = HostAnswer::Folders(PluginFolders {
            data: "/d".into(),
            cache: "/c".into(),
        });
        assert_eq!(
            decode::<HostAnswer<'_>>(&encode(&folders).unwrap()).unwrap(),
            folders
        );
    }

    #[test]
    fn left_over_bytes_and_unknown_messages_are_errors() {
        let mut bytes = encode(&HostRequest::Settings).unwrap();
        bytes.push(0);
        assert!(decode::<HostRequest<'_>>(&bytes).is_err());
        // A message number past the last: one added after this side was
        // built.
        assert!(decode::<HostRequest<'_>>(&[200]).is_err());
        assert!(decode::<Request<'_>>(&[200]).is_err());
    }

    #[test]
    fn outcomes() {
        assert_eq!(outcome(Status::OK, b"x"), Ok(&b"x"[..]));
        let e = Error::not_found("no format \"x\"");
        assert_eq!(outcome(Status::FAILED, &encode(&e).unwrap()), Err(e));
        let crash = outcome(Status::PANICKED, b"index out of bounds").unwrap_err();
        assert_eq!(crash.message, "it crashed (a panic: index out of bounds)");
        assert_eq!(
            outcome(Status::FAILED, &[0xff]).unwrap_err().kind,
            ErrorKind::Failed
        );
        assert!(outcome(Status(77), b"").unwrap_err().message.contains("77"));
    }

    /// A message's number is its place in its enum (postcard writes a
    /// variant's index first). This test pins every enum's first and last
    /// messages and a few between, so a message inserted anywhere but at
    /// the end, or taken away, fails here instead of breaking built
    /// plugins: new messages go at the end.
    #[test]
    fn message_numbers_are_frozen() {
        let first = |b: Vec<u8>| b[0];
        let s = || String::from("a");
        let requests = [
            (
                Request::Read {
                    format: s(),
                    data: Blob::owned(vec![]),
                },
                0,
            ),
            (
                Request::Probe {
                    interface: s(),
                    id: s(),
                },
                2,
            ),
            (Request::Event(Event::ScoreClosed), 4),
            (
                Request::Tool {
                    tool: s(),
                    options: None,
                },
                5,
            ),
            (Request::PrepareEffect(Box::new(prepare_effect())), 7),
            (Request::Release { instance: 0 }, 8),
            (Request::ExportStart { exporter: s() }, 9),
            (
                Request::ExportFinish {
                    exporter: s(),
                    cancelled: false,
                },
                11,
            ),
            (
                Request::Draw {
                    places: vec![],
                    times: DrawTimes::default(),
                },
                13,
            ),
            (
                Request::ViewShown {
                    view: s(),
                    track: None,
                },
                16,
            ),
            (
                Request::ViewClosed {
                    view: s(),
                    accepted: false,
                },
                18,
            ),
        ];
        for (request, n) in requests {
            assert_eq!(first(encode(&request).unwrap()), n, "{request:?}");
        }
        let answers = [
            (
                Answer::Read {
                    score: Box::default(),
                    log: vec![],
                },
                0,
            ),
            (Answer::Probe(Availability::Available), 2),
            (Answer::Done, 4),
            (Answer::Report(String::new()), 5),
            (Answer::Exported(Blob::owned(Vec::new())), 8),
            (Answer::Updated(true), 10),
            (Answer::Performed(vec![]), 12),
        ];
        for (answer, n) in answers {
            assert_eq!(first(encode(&answer).unwrap()), n, "{answer:?}");
        }
        let host = [
            (
                HostRequest::Notify {
                    level: Level::Info,
                    text: s(),
                    link: None,
                },
                0,
            ),
            (HostRequest::Settings, 1),
            (HostRequest::Score, 4),
            (
                HostRequest::Apply {
                    revision: 3,
                    name: s(),
                    score: Box::default(),
                },
                5,
            ),
            (HostRequest::Folders, 6),
            (HostRequest::Selection, 9),
            (HostRequest::Copy { text: s() }, 13),
            (
                HostRequest::RunTool {
                    owner: CORE_TOOLS.into(),
                    tool: s(),
                    options: None,
                },
                15,
            ),
            (HostRequest::PluginFiles, 17),
            (HostRequest::ShowView { view: s() }, 18),
            (
                HostRequest::SetTrackSettings {
                    view: s(),
                    settings: "{}".into(),
                },
                21,
            ),
            (HostRequest::OwnFiles, 22),
            (HostRequest::TrackSettings { track: 0 }, 23),
            (
                HostRequest::SetTrackSettingsOf {
                    track: 0,
                    settings: "{}".into(),
                },
                24,
            ),
            (HostRequest::Packages, 25),
        ];
        for (request, n) in host {
            assert_eq!(first(encode(&request).unwrap()), n, "{request:?}");
        }
        let answers = [
            (HostAnswer::Done, 0),
            (
                HostAnswer::Score {
                    revision: 1,
                    score: None,
                },
                3,
            ),
            (HostAnswer::Selection(None), 6),
            (HostAnswer::Measured(TextMeasure::default()), 9),
            (HostAnswer::Report(String::new()), 11),
            (HostAnswer::OwnFiles(String::new()), 13),
            (HostAnswer::TrackSettings(String::new()), 14),
            (HostAnswer::Packages(Vec::new()), 15),
        ];
        for (answer, n) in answers {
            assert_eq!(first(encode(&answer).unwrap()), n, "{answer:?}");
        }
    }

    fn advice(id: &str, links: &[&str]) -> Advice {
        Advice {
            id: id.into(),
            title: "Title".into(),
            text: "Text.".into(),
            links: links
                .iter()
                .map(|u| Link {
                    text: "Words".into(),
                    url: (*u).into(),
                })
                .collect(),
        }
    }

    #[test]
    fn advice_is_checked() {
        assert_eq!(
            advice("no-model", &["https://example.org/a"]).problem(),
            None
        );
        assert_eq!(advice("a1-b2", &[]).problem(), None);
        for id in ["", "No-Model", "no model", "-a", "a-", "é", &"a".repeat(65)] {
            assert!(advice(id, &[]).problem().is_some(), "{id:?}");
        }
        let four = [
            "https://a.org/",
            "https://b.org/",
            "https://c.org/",
            "https://d.org/",
        ];
        assert!(advice("a", &four).problem().unwrap().contains("4 links"));
        for url in [
            "http://example.org",
            "file:///etc/passwd",
            "https://",
            "https:///x",
            "https://a b",
            "javascript:alert(1)",
        ] {
            assert!(advice("a", &[url]).problem().is_some(), "{url:?}");
        }
        let mut a = advice("a", &[]);
        a.title = " ".into();
        assert!(a.problem().is_some());
        a.title = "t".into();
        a.text = "x".repeat(ADVICE_TEXT_MAX + 1);
        assert!(a.problem().is_some());
    }
}
