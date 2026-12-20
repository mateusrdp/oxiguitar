// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! Automation: the core's features as tools that run "as told", with
//! options in JSON that a JSON Schema describes (oxiguitar-ai#26).
//!
//! Optional by design: nothing here runs on its own or shows in a menu.
//! Another plugin lists these tools (`HostRequest::Tools`) and runs one
//! (`HostRequest::RunTool`), or the command line does (`oxiguitar-cli
//! run`); the app's own menus, palette and Inspector never go through here.
//! A language model is one such caller, a test or a script another: no
//! tool knows who asked.
//!
//! Every tool is a thin layer over the editor's own commands
//! ([`oxiguitar_edit::apply`]), so it edits exactly as the palette,
//! the Inspector and the menus do. One run is one change the user can
//! undo: the commands run on a copy of the score, which the caller records
//! as a whole ([`Done::score`]).
//!
//! Places: a tool works on the caret and the selection as the caller hands
//! them ([`At`]), or on the places its `where` option names (tracks by
//! number or by name, bars, beats, a voice, and notes by string, fret or
//! pitch; [`target`]).

use oxiguitar_edit::{Caret, Fit, FitHow, Harmonize, Scope, Selection, Transposition};
use oxiguitar_model::Score;
use serde_json::{Map, Value, json};

mod bar;
mod beat;
mod note;
mod opts;
pub mod palette;
mod song;
pub mod target;
mod track;

use opts::Opts;

/// The ids of the core's tools beside `oxiguitar_tools::all()`'s.
const TRANSPOSE: &str = "transpose";
const FINGERING: &str = "find-fingering";
const FIT: &str = "fit-bars";
const HARMONIZE: &str = "harmonize";
const PALETTE: &str = "palette";
const SONG: &str = "song";
const TRACK: &str = "track";
const BAR: &str = "bar";
const BEAT: &str = "beat";
const NOTE: &str = "note";

/// A tool as callers see it: what `HostRequest::Tools` lists for the core.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// Its id, unique among the core's tools.
    pub id: &'static str,
    /// Its name, as a menu would show it.
    pub name: &'static str,
    /// What it does, in a sentence or two.
    pub description: String,
    /// Whether it changes the score (all of them do).
    pub edits: bool,
    /// The JSON Schema of its options, an object.
    pub options: Value,
}

/// Where the caller's caret and selection are: what a tool works on when
/// its options name no place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct At {
    /// The caret.
    pub caret: Caret,
    /// The selection, if any.
    pub selection: Option<Selection>,
}

impl At {
    /// The caret at the start of the first track, nothing selected: where
    /// a caller without a window (the command line) starts. `None` for a
    /// score without tracks.
    pub fn start(score: &Score) -> Option<At> {
        Some(At {
            caret: Caret::at_start(score, 0)?,
            selection: None,
        })
    }
}

/// What a run did.
#[derive(Clone, Debug)]
pub struct Done {
    /// The changed score, to record as one change named [`Done::label`];
    /// `None` when nothing needed changing.
    pub score: Option<Score>,
    /// The change's name, as Edit → Undo shows it.
    pub label: String,
    /// A sentence for the caller and the footer.
    pub report: String,
    /// Where the caret goes.
    pub caret: Caret,
}

/// A core tool to run, as a caller asked.
#[derive(Clone, Debug, PartialEq)]
pub enum Run {
    /// One of `oxiguitar_tools::all()`, by its place there.
    Tool(usize),
    /// Transpose…; without options its dialog for every track.
    Transpose(Option<Transposition>),
    /// Find Fingering, which has no dialog.
    Fingering(Scope),
    /// Fit Bars to Time Signature…; without options its dialog for the
    /// whole song.
    Fit(Option<Fit>),
    /// Harmonize…; without options its dialog for the whole song.
    Harmonize(Option<Harmonize>),
    /// One of the automation tools, which run only with options.
    Job(Job),
}

impl Run {
    /// What the tool is called.
    pub fn name(&self) -> &'static str {
        match self {
            Run::Tool(i) => oxiguitar_tools::all().get(*i).map_or("Tool", |t| t.name()),
            Run::Transpose(_) => "Transpose",
            Run::Fingering(_) => "Find Fingering",
            Run::Fit(_) => "Fit Bars to Time Signature",
            Run::Harmonize(_) => "Harmonize",
            Run::Job(job) => job.name(),
        }
    }

    /// The tool as a job that runs without a window, from the caret: every
    /// run but those that would open a dialog (no options).
    pub fn job(&self) -> Option<Job> {
        let edit = |c| Some(Job(Box::new(Kind::Edit(c, self.name()))));
        match self {
            Run::Tool(i) => Some(Job(Box::new(Kind::Tool(*i)))),
            Run::Transpose(Some(t)) => edit(oxiguitar_edit::Command::Transpose(*t)),
            Run::Fingering(s) => edit(oxiguitar_edit::Command::Fingering(*s)),
            Run::Fit(Some(f)) => edit(oxiguitar_edit::Command::FitBars(*f)),
            Run::Harmonize(Some(h)) => edit(oxiguitar_edit::Command::Harmonize(*h)),
            Run::Job(job) => Some(job.clone()),
            _ => None,
        }
    }
}

/// One of the automation tools with its options read: run it on a score
/// with [`Job::run`].
#[derive(Clone, Debug, PartialEq)]
pub struct Job(Box<Kind>);

#[derive(Clone, Debug, PartialEq)]
enum Kind {
    Palette(palette::Job),
    Song(song::Job),
    Track(track::Job),
    Bar(bar::Job),
    Beat(beat::Job),
    Note(note::Job),
    /// One command at the caret and selection: the Tools menu's tools.
    Edit(oxiguitar_edit::Command, &'static str),
    /// One of `oxiguitar_tools::all()`.
    Tool(usize),
}

impl Job {
    /// The tool's name.
    pub fn name(&self) -> &'static str {
        match &*self.0 {
            Kind::Palette(_) => "Palette",
            Kind::Song(_) => "Song",
            Kind::Track(_) => "Track",
            Kind::Bar(_) => "Bar",
            Kind::Beat(_) => "Beat",
            Kind::Note(_) => "Note",
            Kind::Edit(_, name) => name,
            Kind::Tool(i) => oxiguitar_tools::all().get(*i).map_or("Tool", |t| t.name()),
        }
    }

    /// Runs the tool on a copy of `score` from `at`: the copy as changed,
    /// or why it couldn't run. Never panics on a damaged score.
    pub fn run(&self, score: &Score, at: At) -> Result<Done, String> {
        let mut session = Session::new(score, at.caret);
        let label = match &*self.0 {
            Kind::Palette(job) => job.run(&mut session, at)?,
            Kind::Song(job) => job.run(&mut session)?,
            Kind::Track(job) => job.run(&mut session, at)?,
            Kind::Bar(job) => job.run(&mut session, at)?,
            Kind::Beat(job) => job.run(&mut session, at)?,
            Kind::Note(job) => job.run(&mut session, at)?,
            Kind::Edit(command, name) => {
                session.apply(at.caret, at.selection, command.clone());
                (*name).to_owned()
            }
            Kind::Tool(i) => {
                let tool = oxiguitar_tools::all().get(*i).ok_or("no such tool")?;
                let outcome = tool.apply(&session.score);
                return Ok(Done {
                    label: tool.name().to_owned(),
                    report: format!("{}: {}", tool.name(), outcome.report),
                    caret: at.caret,
                    score: outcome.score,
                });
            }
        };
        Ok(session.done(label))
    }
}

/// A run in progress: the commands go to a copy of the score, with a
/// history of their own that is thrown away; the caller records the
/// result once.
pub(crate) struct Session {
    pub(crate) score: Score,
    history: oxiguitar_edit::History,
    pub(crate) caret: Caret,
    /// Commands that changed something.
    pub(crate) changed: usize,
    /// Places a command didn't apply to.
    pub(crate) skipped: usize,
}

impl Session {
    fn new(score: &Score, caret: Caret) -> Session {
        Session {
            score: score.clone(),
            history: oxiguitar_edit::History::new(),
            caret,
            changed: 0,
            skipped: 0,
        }
    }

    /// Runs `command` at `caret` (on `selection` where it takes one), as
    /// the editor would. Whether it changed anything.
    pub(crate) fn apply(
        &mut self,
        caret: Caret,
        selection: Option<Selection>,
        command: oxiguitar_edit::Command,
    ) -> bool {
        match oxiguitar_edit::apply(
            &mut self.score,
            &mut self.history,
            caret,
            selection,
            command,
        ) {
            Some(edited) => {
                self.caret = edited.caret;
                self.changed += 1;
                true
            }
            None => {
                self.skipped += 1;
                false
            }
        }
    }

    fn done(self, label: String) -> Done {
        let report = match (self.changed, self.skipped) {
            (0, 0) => format!("{label}: nothing to change."),
            (0, s) => format!(
                "{label}: nothing changed: the {s} place(s) asked were already so, or it doesn't apply there."
            ),
            (c, 0) => format!("{label}: {c} change(s)."),
            (c, s) => {
                format!("{label}: {c} change(s); {s} place(s) it doesn't apply to were left.")
            }
        };
        Done {
            score: (self.changed > 0).then_some(self.score),
            label,
            report,
            caret: self.caret,
        }
    }
}

fn scope_schema(what: &str) -> Value {
    json!({
        "type": "string",
        "enum": ["selection", "track", "all"],
        "default": "all",
        "description": format!("{what}: the selection (the caret's beat when nothing is selected), the caret's track, or every track")
    })
}

/// The core's tools.
pub fn entries() -> Vec<Entry> {
    let entry = |id, name, description: &str, options: Value| Entry {
        id,
        name,
        description: description.to_owned(),
        edits: true,
        options,
    };
    let mut out: Vec<Entry> = oxiguitar_tools::all()
        .iter()
        .map(|t| {
            entry(
                t.id(),
                t.name(),
                t.description(),
                json!({"type": "object", "properties": {}, "additionalProperties": false}),
            )
        })
        .collect();
    out.push(entry(
        TRANSPOSE,
        "Transpose…",
        "Moves notes up or down by semitones or by steps of the key.",
        json!({
            "type": "object",
            "properties": {
                "amount": {"type": "integer", "minimum": -48, "maximum": 48, "not": {"const": 0},
                    "description": "How far: semitones, or steps of the key with diatonic"},
                "diatonic": {"type": "boolean", "default": false,
                    "description": "Move by steps of the key rather than semitones"},
                "keep_fingering": {"type": "boolean", "default": false,
                    "description": "Keep each note on its string where it can be played there"},
                "scope": scope_schema("What to transpose")
            },
            "required": ["amount"],
            "additionalProperties": false
        }),
    ));
    out.push(entry(
        FINGERING,
        "Find Fingering",
        "Puts notes on the strings and frets that are easiest to play.",
        json!({
            "type": "object",
            "properties": {"scope": scope_schema("What to finger")},
            "additionalProperties": false
        }),
    ));
    out.push(entry(
        FIT,
        "Fit Bars to Time Signature…",
        "Makes bars that don't add up fit their time signature.",
        json!({
            "type": "object",
            "properties": {
                "how": {"type": "string", "enum": ["stretch", "rebar"], "default": "rebar",
                    "description": "stretch: scale each bar's durations to fit; rebar: move the notes across bar lines"},
                "whole_song": {"type": "boolean", "default": true,
                    "description": "Every bar, or only the selected bars (the caret's bar when nothing is selected)"}
            },
            "additionalProperties": false
        }),
    ));
    out.push(entry(
        HARMONIZE,
        "Harmonize…",
        "Finds chord names for the notes and puts them above the bars.",
        json!({
            "type": "object",
            "properties": {
                "sevenths": {"type": "boolean", "default": false, "description": "Allow seventh chords"},
                "inside_bars": {"type": "boolean", "default": false, "description": "Allow chord changes inside a bar"},
                "keep": {"type": "boolean", "default": false, "description": "Keep the chords already there"},
                "all_tracks": {"type": "boolean", "default": true, "description": "Read every track's notes, not only the caret's track"},
                "whole_song": {"type": "boolean", "default": true, "description": "Every bar, or only the selected bars"}
            },
            "additionalProperties": false
        }),
    ));
    out.push(entry(
        PALETTE,
        "Palette",
        &palette::description(),
        palette::schema(),
    ));
    out.push(entry(
        SONG,
        "Song",
        "Sets the song's information, as the Song tab does: title, subtitle, artist, album, words, music, copyright, transcriber, instructions and notices.",
        song::schema(),
    ));
    out.push(entry(
        TRACK,
        "Track",
        "Adds, duplicates, deletes or moves a track, or sets its properties as the Track tab and the mixer do: name, instrument, the installed instrument that plays it, tuning, capo, frets, volume, pan, mute, solo, the order of its effects, played chords.",
        track::schema(),
    ));
    out.push(entry(
        BAR,
        "Bar",
        "Inserts, appends, deletes or clears bars, or sets what the Bar tab sets: time and key signature, clef, tempo, triplet feel, repeats, alternate endings, directions, section, double bar line, free time.",
        bar::schema(),
    ));
    out.push(entry(
        BEAT,
        "Beat",
        "Inserts, deletes, clears or moves beats, moves them to another voice, or sets a beat's text, chord, tuplet or whammy-bar curve.",
        beat::schema(),
    ));
    out.push(entry(
        NOTE,
        "Note",
        "Adds notes (a fret on a string, a pitch or a drum), changes or deletes them, or sets a note's fingers or bend.",
        note::schema(),
    ));
    out
}

/// The core tool `id` to run with `options` (JSON text), or why it can't.
pub fn parse(id: &str, options: Option<&str>) -> Result<Run, String> {
    let options = match options {
        None => None,
        Some(text) => match serde_json::from_str::<Value>(text) {
            Ok(Value::Object(map)) => Some(map),
            _ => return Err(format!("the options of {id:?} must be a JSON object")),
        },
    };
    if let Some(i) = oxiguitar_tools::all().iter().position(|t| t.id() == id) {
        if let Some(map) = &options {
            Opts::new(map, &[])?;
        }
        return Ok(Run::Tool(i));
    }
    let job = |kind: fn(&Map<String, Value>) -> Result<Kind, String>| match &options {
        Some(map) => kind(map).map(|k| Run::Job(Job(Box::new(k)))),
        None => Err(format!(
            "the tool {id:?} runs only with options, as its schema says"
        )),
    };
    match id {
        TRANSPOSE => options
            .map(|map| {
                let o = Opts::new(&map, &["amount", "diatonic", "keep_fingering", "scope"])?;
                let amount = o
                    .int("amount", -48, 48)?
                    .filter(|a| *a != 0)
                    .ok_or("Transpose needs an amount, -48 to 48 and not 0")?;
                Ok(Transposition {
                    amount: amount as i8,
                    diatonic: o.flag("diatonic", false)?,
                    keep_fingering: o.flag("keep_fingering", false)?,
                    scope: scope(&o)?,
                })
            })
            .transpose()
            .map(Run::Transpose),
        FINGERING => {
            let scope = match &options {
                None => Scope::All,
                Some(map) => scope(&Opts::new(map, &["scope"])?)?,
            };
            Ok(Run::Fingering(scope))
        }
        FIT => options
            .map(|map| {
                let o = Opts::new(&map, &["how", "whole_song"])?;
                let how = match o.choice("how", &["rebar", "stretch"])? {
                    None | Some(0) => FitHow::Rebar,
                    Some(_) => FitHow::Stretch,
                };
                Ok(Fit {
                    how,
                    whole_song: o.flag("whole_song", true)?,
                })
            })
            .transpose()
            .map(Run::Fit),
        HARMONIZE => options
            .map(|map| {
                let o = Opts::new(
                    &map,
                    &[
                        "sevenths",
                        "inside_bars",
                        "keep",
                        "all_tracks",
                        "whole_song",
                    ],
                )?;
                Ok(Harmonize {
                    sevenths: o.flag("sevenths", false)?,
                    inside_bars: o.flag("inside_bars", false)?,
                    keep: o.flag("keep", false)?,
                    all_tracks: o.flag("all_tracks", true)?,
                    whole_song: o.flag("whole_song", true)?,
                })
            })
            .transpose()
            .map(Run::Harmonize),
        PALETTE => job(|m| palette::Job::parse(m).map(Kind::Palette)),
        SONG => job(|m| song::Job::parse(m).map(Kind::Song)),
        TRACK => job(|m| track::Job::parse(m).map(Kind::Track)),
        BAR => job(|m| bar::Job::parse(m).map(Kind::Bar)),
        BEAT => job(|m| beat::Job::parse(m).map(Kind::Beat)),
        NOTE => job(|m| note::Job::parse(m).map(Kind::Note)),
        _ => Err(format!("OxiGuitar has no tool {id:?}")),
    }
}

fn scope(o: &Opts<'_>) -> Result<Scope, String> {
    Ok(match o.choice("scope", &["all", "track", "selection"])? {
        None | Some(0) => Scope::All,
        Some(1) => Scope::Track,
        Some(_) => Scope::Selection,
    })
}

#[cfg(test)]
mod tests;
