// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The player in the window (M4 slice 4): the Player tab's controls, the
//! keys, the mixer's way to the sound, the frames drawn while the sound
//! runs, and what the player's thread says. The rules are in
//! [`crate::player`] and the thread in [`crate::sound`]; this joins them
//! to the window.

use std::time::{Duration, Instant};

use oxiguitar_host::Level;
use oxiguitar_host::api::event::{Event as PluginEvent, Playback, Position};
use slint::{ModelRc, SharedString, VecModel};

use oxiguitar_edit::{onsets, onsets_of};
use oxiguitar_model::{Ratio, Score};
use oxiguitar_play::Timeline;

use crate::player::{Do, Place, State, span_of};
use crate::sound::{FromSound, ToSound};
use crate::ui::PlayFrame;
use crate::{Shared, message, sync_footer};

/// How long the output stays open after the sound stops, for the last
/// notes to ring out, in seconds.
const RING_OUT: f64 = 2.5;

/// The key settings.json keeps the player's output under.
const KEY: &str = "player";

/// The player's thread said something.
pub(crate) fn from_sound(app: &Shared, m: FromSound) {
    let mut dos = Vec::new();
    match m {
        FromSound::Ready(ready) => {
            let silent = ready.silent.clone();
            dos = app.borrow_mut().player.ready(*ready);
            for s in silent {
                tell_once(app, Level::Warning, s, None);
            }
        }
        FromSound::Unplayable(why) => {
            dos = app.borrow_mut().player.unplayable_now(why.clone());
            // The plugin's own words: a plugin with a page to point at
            // says so itself, with its link (ADR 0012).
            tell_once(app, Level::Warning, why, None);
        }
        FromSound::NewEngine(control) => app.borrow_mut().player.new_engine(control),
        FromSound::Opened => dos = app.borrow_mut().player.opened(),
        FromSound::OpenFailed(why) => {
            app.borrow_mut().player.closed();
            message(app, Level::Error, format!("No sound: {why}."));
        }
        FromSound::Closed => app.borrow_mut().player.closed(),
        FromSound::Devices(devices) => outputs_found(app, devices),
    }
    act(app, dos);
    sync(app);
}

/// Says `text` in the footer, once a session.
fn tell_once(app: &Shared, level: Level, text: String, link: Option<(&str, &str)>) {
    {
        let mut s = app.borrow_mut();
        if !s.player_told.insert(text.clone()) {
            return;
        }
        match link {
            Some((t, url)) => s.footer.push_with_link(level, text, t, url),
            None => s.footer.push(level, text),
        }
    }
    sync_footer(app);
}

/// The outputs the audio-device plugin lists (`Err`: there is none).
fn outputs_found(app: &Shared, devices: Result<Vec<String>, String>) {
    let Some(ui) = app.borrow().ui.upgrade() else {
        return;
    };
    let mut s = app.borrow_mut();
    match devices {
        Ok(names) => {
            let mut all = vec!["System default".to_owned()];
            all.extend(names);
            let wanted = s
                .stored
                .get(KEY)
                .and_then(|v| v.get("output").and_then(|o| o.as_str()).map(str::to_owned))
                .unwrap_or_default();
            let index = all.iter().position(|n| *n == wanted).unwrap_or(0);
            s.output = if index == 0 { String::new() } else { wanted };
            ui.set_outputs(ModelRc::new(VecModel::from(
                all.iter().map(SharedString::from).collect::<Vec<_>>(),
            )));
            ui.set_output_index(index as i32);
            ui.set_outputs_available(true);
            s.outputs = all;
            s.outputs_available = true;
        }
        Err(why) => {
            s.outputs_available = false;
            ui.set_outputs_available(false);
            ui.set_outputs(ModelRc::new(VecModel::from(vec![SharedString::from(
                "No audio output plugin",
            )])));
            drop(s);
            tell_once(app, Level::Warning, why, None);
        }
    }
}

/// Does what the player asked of the window.
pub(crate) fn act(app: &Shared, dos: Vec<Do>) {
    for d in dos {
        match d {
            Do::Open => {
                let s = app.borrow();
                s.sound.send(ToSound::Open {
                    device: s.output.clone(),
                });
            }
            Do::Close => app.borrow().sound.send(ToSound::Close),
            Do::CloseAfter(n) => {
                let a = app.clone();
                slint::Timer::single_shot(Duration::from_secs_f64(RING_OUT), move || {
                    let dos = a.borrow_mut().player.close_if(n);
                    act(&a, dos);
                });
            }
        }
    }
}

/// Shows the player's state in the window, and tells the worker and the
/// plugins whether edits are refused.
pub(crate) fn sync(app: &Shared) {
    let Some(ui) = app.borrow().ui.upgrade() else {
        return;
    };
    let s = app.borrow();
    let p = &s.player;
    let has_score = s.track_count > 0;
    let exporting = s.export_cancel.is_some();
    let available = has_score && s.outputs_available && p.can_play() && !exporting;
    let why = if !has_score {
        " (open a score first)".to_owned()
    } else if exporting {
        " (an audio export is running)".to_owned()
    } else if !s.outputs_available {
        " (no audio output plugin: see the footer)".to_owned()
    } else if p.unplayable().is_some() {
        " (nothing can play this score: see the footer)".to_owned()
    } else if !p.can_play() {
        " (getting the sounds ready)".to_owned()
    } else {
        String::new()
    };
    ui.set_player_available(available);
    ui.set_player_why(why.into());
    ui.set_player_state(match p.state() {
        State::Stopped => 0,
        State::Starting => 1,
        State::Playing => 2,
        State::Paused => 3,
    });
    ui.set_count_in_on(p.count_in());
    ui.set_loop_on(p.looping());
    ui.set_metronome_on(p.metronome());
    ui.set_player_speed(p.speed() as i32);
    ui.set_player_speed_text(format!("{}%", p.speed()).into());
    ui.set_master_level(p.master());
    ui.set_player_running(p.state() == State::Playing);
    ui.set_visual_on(s.visual);
    // Paused, the cursor and the overview's playhead stay where the sound
    // stopped; stopped, nothing shows.
    let still = match p.state() {
        State::Paused => p.heard().map(|t| shown_at(&s, t, false)),
        // Stopped, the playhead shows where Play starts: the caret.
        _ => match (s.editing.score(), s.editing.caret(), p.timeline()) {
            (Some(score), Some(c), Some(tl)) if tl.length() > 0.0 => {
                crate::player::time_of(tl, Place::of_caret(c, &score), 0).map(|(_, t)| PlayFrame {
                    song: (t / tl.length()).clamp(0.0, 1.0) as f32,
                    ..Default::default()
                })
            }
            _ => None,
        },
    };
    ui.set_still_frame(still.unwrap_or_default());
    s.open_score.set_playing(p.refuses_edits());
    // The score changed while the song played (a track section's
    // settings, #232): what couldn't follow then is prepared now.
    let again = !p.refuses_edits() && s.changed_while_playing;
    drop(s);
    tell_playback(&mut app.borrow_mut());
    if again {
        let mut s = app.borrow_mut();
        s.changed_while_playing = false;
        if let Some(score) = s.editing.score() {
            send_score(&mut s, score, false);
        }
    }
}

/// The score was opened or changed: the player's thread builds it again.
pub(crate) fn score_changed(app: &Shared, opened: bool) {
    let dos = {
        let mut s = app.borrow_mut();
        let Some(score) = s.editing.score() else {
            return;
        };
        let mut dos = Vec::new();
        if opened {
            // Another song: the last one stops.
            dos = s.player.stop().1;
            s.began = None;
        }
        send_score(&mut s, score, false);
        dos
    };
    act(app, dos);
    sync(app);
}

/// The settings of the plugin `plugin` (its id) changed (#143). When it
/// makes sound (instruments or effects) or plays the notes its own way
/// (performs, #364), the song stops, as the Stop button stops it, and
/// the notes are played again and the instruments prepared again, so the
/// next Play sounds as the settings now say: a sound set picked in the
/// MIDI plugin's settings window is loaded, and the one it replaces let
/// go; the picking plugin's calibration is heard. The plugin reads its
/// settings each time it performs or prepares, so no plugin needs
/// telling.
pub(crate) fn settings_changed(app: &Shared, plugin: &str) {
    let sounds = {
        let s = app.borrow();
        s.plugins
            .found()
            .iter()
            .filter_map(|f| f.manifest.as_ref())
            .any(|m| m.id == plugin && sounds(m))
    };
    if !sounds || app.borrow().editing.score().is_none() {
        return;
    }
    let dos = stop(app);
    {
        let mut s = app.borrow_mut();
        if let Some(score) = s.editing.score() {
            send_score(&mut s, score, true);
        }
    }
    act(app, dos);
    sync(app);
}

/// Whether a plugin's settings change what is heard: it has instruments or
/// effects, or performs.
fn sounds(m: &oxiguitar_host::api::manifest::Manifest) -> bool {
    !m.instruments.is_empty() || !m.effects.is_empty() || m.performs
}

/// Tells the player's thread the score as it now is, under a new revision
/// (`fresh`: its instruments prepared again).
fn send_score(s: &mut crate::App, score: std::sync::Arc<oxiguitar_model::Score>, fresh: bool) {
    s.score_revision += 1;
    let revision = s.score_revision;
    s.player.score_changed(revision);
    let mixes: Vec<_> = (0..s.track_count).map(|i| s.mixer.get(i)).collect();
    s.player.set_mixes(&mixes);
    let live = s.player.refuses_edits();
    s.changed_while_playing |= live;
    s.sound.send(ToSound::Score {
        score,
        revision,
        fresh,
        live,
    });
}

/// A Player tab control was used.
pub(crate) fn action(app: &Shared, name: &str) {
    let dos = match name {
        "play-selection" => play(app, true),
        // The Play/Pause button, as Space does. Play's result may ask to open
        // the output first: it must reach `act`, or nothing plays (#284).
        "play-pause" => {
            let state = app.borrow().player.state();
            if matches!(state, State::Playing | State::Starting) {
                pause(app);
                Vec::new()
            } else if app.borrow().player.can_play() {
                play(app, false)
            } else {
                Vec::new()
            }
        }
        "rewind" => {
            let to = app.borrow_mut().player.rewind();
            if let Some(p) = to {
                put_caret_at(app, p);
            }
            Vec::new()
        }
        "count-in" => {
            let mut s = app.borrow_mut();
            let on = !s.player.count_in();
            s.player.set_count_in(on);
            Vec::new()
        }
        "metronome" => {
            let mut s = app.borrow_mut();
            let on = !s.player.metronome();
            s.player.set_metronome(on);
            Vec::new()
        }
        "loop" => {
            let mut s = app.borrow_mut();
            let on = !s.player.looping();
            let span = loop_span(&s);
            s.player.set_loop(on, span);
            Vec::new()
        }
        _ => Vec::new(),
    };
    act(app, dos);
    sync(app);
}

/// The selection's span, for Loop.
fn loop_span(s: &crate::App) -> Option<(Place, Place)> {
    let score = s.editing.score()?;
    span_of(s.editing.selection()?, &score)
}

fn play(app: &Shared, selection: bool) -> Vec<Do> {
    let mut s = app.borrow_mut();
    if s.export_cancel.is_some() {
        return Vec::new();
    }
    let (Some(score), Some(caret)) = (s.editing.score(), s.editing.caret()) else {
        return Vec::new();
    };
    let span = if selection {
        match s.editing.selection().and_then(|sel| span_of(sel, &score)) {
            Some(sp) => Some(sp),
            None => return Vec::new(),
        }
    } else {
        None
    };
    // The loop follows the selection as it is now.
    if s.player.looping() {
        let l = loop_span(&s);
        s.player.set_loop(true, l);
    }
    if s.player.state() != State::Playing {
        s.began = Some(caret);
    }
    s.followed = None;
    s.player.play(Place::of_caret(caret, &score), span)
}

fn pause(app: &Shared) {
    let moved = {
        let mut s = app.borrow_mut();
        let at = s.player.pause();
        let moved = at.is_some_and(|p| s.editing.put_caret_at(p.bar, p.offset));
        // Where the pause leaves it, before anyone hears it moved.
        s.paused_at = s.editing.caret();
        moved
    };
    if moved {
        crate::caret_moved(app);
    }
}

/// The caret moved: moved away from where Pause left it, the pause ends
/// (Play starts from the caret, so the paused cursor would show a place
/// nothing will play from).
pub(crate) fn caret_moved(app: &Shared) {
    let dos = {
        let mut s = app.borrow_mut();
        if s.player.state() != State::Paused || s.editing.caret() == s.paused_at {
            return;
        }
        s.paused_at = None;
        s.began = None;
        s.player.stop().1
    };
    act(app, dos);
    sync(app);
}

/// An audio export starts: the song stops as Stop stops it, and Play
/// waits until the export is done. Playback and an export never overlap,
/// so a plugin that only sounds live (MIDI sent to another program) tells
/// an export's render from playback by the playback events it hears.
pub(crate) fn stop_for_export(app: &Shared) {
    let dos = stop(app);
    act(app, dos);
    sync(app);
}

/// What plugins were told of playback: playing or not, the beat, the time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Told {
    playing: bool,
    at: Position,
    seconds: f64,
}

/// What plugins heard of playback, and the sound's clock as last seen
/// (`tell_playback`).
#[derive(Debug, Default)]
pub(crate) struct Heard {
    told: Option<Told>,
    /// The clock's time at the last frame or change, and when.
    seen: Option<(f64, Instant)>,
    /// A time the sound was sent to (Play's start, a seek) that the clock
    /// hasn't shown yet, and when. Until it does, the clock still shows the
    /// sound already on its way to the speaker, the old place, which is
    /// not news (discussion #417: a first Play event at the paused place).
    toward: Option<(f64, Instant)>,
}

/// The player's top speed, the Speed control's highest: the clock never
/// moves faster than this while it plays on, so moving faster is a jump.
/// Taken from the control's range, so raising it can't turn playing on
/// into a jump on every frame.
const TOP_SPEED: f64 = crate::player::SPEEDS.1 as f64 / 100.0;
/// Room for the clock's steps when telling a jump from playing on.
const JUMP_SLACK: f64 = 0.05;

impl Heard {
    fn playing(&self) -> bool {
        self.told.is_some_and(|t| t.playing)
    }

    /// The sound was sent to `told.seconds` (Play's start, a seek while it
    /// plays): news now, wherever the clock still is; nothing when that is
    /// what plugins heard last (Play shown again while it gets ready).
    fn sent(&mut self, told: Told, now: Instant) -> Option<Told> {
        if self.told == Some(told) {
            return None;
        }
        self.told = Some(told);
        self.seen = None;
        self.toward = told.playing.then_some((told.seconds, now));
        Some(told)
    }

    /// What the player shows `now` (playing or not, and the clock's place):
    /// the news plugins hear, if any. Starting or stopping; while it plays,
    /// another beat or a jump (the clock going back, or on faster than the
    /// top speed allows since the last frame: a loop going round); while
    /// it doesn't, any move. Nothing before anything has played.
    fn shown(&mut self, shown: Told, now: Instant) -> Option<Told> {
        if shown.playing
            && let Some((target, sent)) = self.toward
        {
            let since = now.saturating_duration_since(sent).as_secs_f64();
            let reached = shown.seconds >= target - 1e-3
                && shown.seconds <= target + since * TOP_SPEED + JUMP_SLACK;
            if !reached {
                return None;
            }
            self.toward = None;
        }
        if !shown.playing {
            self.toward = None;
        }
        let seen = self.seen.replace((shown.seconds, now));
        let told = self.told?;
        let news = if told.playing != shown.playing || told.at != shown.at {
            true
        } else if !shown.playing {
            (shown.seconds - told.seconds).abs() > 1e-9
        } else {
            seen.is_some_and(|(seconds, at)| {
                let moved = shown.seconds - seconds;
                let ran = now.saturating_duration_since(at).as_secs_f64();
                moved < -1e-6 || moved > ran * TOP_SPEED + JUMP_SLACK
            })
        };
        news.then(|| {
            self.told = Some(shown);
            shown
        })
    }
}

/// Tells the plugins that listen (`Event::Playback`) when playback starts
/// (at the time it starts from) or stops, when its cursor reaches another
/// beat, when it jumps (a seek, at the time sent to; a loop going round,
/// even within one beat), and when the place moves while it is stopped or
/// paused. A note's preview counts, as it is heard live; an export's
/// render sends nothing. Called as the player's state is shown and with
/// each frame drawn while the sound runs.
fn tell_playback(s: &mut crate::App) {
    let p = &s.player;
    let playing = matches!(p.state(), State::Starting | State::Playing);
    let (Some(tl), Some(score)) = (p.timeline(), s.editing.score()) else {
        return;
    };
    // Play, from stopped or again while it plays (it starts again from the
    // caret): the time it starts from is the news, not the clock.
    let starting = playing && (p.state() == State::Starting || !s.playback_heard.playing());
    // Where the sound is, or starts from; stopped, where Play would start.
    let seconds = if starting { p.start_time() } else { p.heard() }.or_else(|| {
        let c = s.editing.caret()?;
        crate::player::time_of(tl, Place::of_caret(c, &score), 0).map(|(_, t)| t)
    });
    let told = Told {
        playing,
        at: seconds.map_or_else(Position::default, |t| position_at(tl, &score, t)),
        seconds: seconds.unwrap_or(0.0),
    };
    let now = Instant::now();
    let news = if starting {
        s.playback_heard.sent(told, now)
    } else {
        s.playback_heard.shown(told, now)
    };
    if let Some(t) = news {
        push_playback(s, t);
    }
}

/// A seek while the sound plays, to `seconds`: plugins hear it at once, at
/// the time sent to, as the clock reaches it only once the sound already
/// on its way to the speaker has played.
fn tell_seek(s: &mut crate::App, seconds: f64) {
    let (Some(tl), Some(score)) = (s.player.timeline(), s.editing.score()) else {
        return;
    };
    let told = Told {
        playing: true,
        at: position_at(tl, &score, seconds),
        seconds,
    };
    if let Some(t) = s.playback_heard.sent(told, Instant::now()) {
        push_playback(s, t);
    }
}

fn push_playback(s: &crate::App, t: Told) {
    s.plugins.push(PluginEvent::Playback(Playback {
        playing: t.playing,
        at: t.at,
        seconds: t.seconds,
    }));
}

/// The event's `Position` at score time `seconds`.
fn position_at(tl: &Timeline, score: &Score, seconds: f64) -> Position {
    crate::player::place_at(tl, seconds.min(tl.length() - 1e-6).max(0.0))
        .map_or_else(Position::default, |place| position(score, place))
}

/// The playback cursor's beat at `place`: the beat of the first voice of
/// the first track's first staff that sounds there, as the event's
/// `Position` counts beats.
fn position(score: &Score, place: Place) -> Position {
    let beat = score
        .tracks
        .first()
        .and_then(|t| t.staves.first())
        .and_then(|s| s.bars.get(place.bar))
        .and_then(|b| b.voices.first())
        .map_or(0, |v| {
            // Each frame while playing: counted as they come, no list.
            onsets_of(v)
                .take_while(|&o| o <= place.offset)
                .count()
                .saturating_sub(1)
        });
    Position {
        bar: place.bar as u32,
        beat: beat as u32,
    }
}

fn stop(app: &Shared) -> Vec<Do> {
    let (dos, back) = {
        let mut s = app.borrow_mut();
        let (_, dos) = s.player.stop();
        (dos, s.began.take())
    };
    if let Some(c) = back {
        let moved = app.borrow_mut().editing.put_caret(c);
        if moved {
            crate::caret_moved(app);
        }
    }
    dos
}

/// The score changed while a note's preview (#246) still sounds, as when
/// a fret's second digit follows the first (#314): the preview ends, its
/// solo undone, so the score goes to the sound as usual and the next
/// preview plays the score as it now is.
pub(crate) fn end_preview(app: &Shared) {
    let dos = {
        let mut s = app.borrow_mut();
        if !s.player.previewing() {
            return;
        }
        s.player.stop().1
    };
    act(app, dos);
    sync(app);
}

/// Play `count` beats starting at the caret as a preview (#246).
pub(crate) fn play_beats(app: &Shared, count: usize) -> Vec<Do> {
    let mut s = app.borrow_mut();
    // A preview is heard live too: it waits for the export, as Play does.
    if s.export_cancel.is_some() {
        return Vec::new();
    }
    let (Some(score), Some(caret)) = (s.editing.score(), s.editing.caret()) else {
        return Vec::new();
    };
    s.player.play_beats(caret, &score, count)
}

fn put_caret_at(app: &Shared, p: Place) {
    let moved = app.borrow_mut().editing.put_caret_at(p.bar, p.offset);
    if moved {
        crate::caret_moved(app);
    }
}

/// The player's keys, before the editor's: Space plays and pauses (as in
/// Guitar Pro 8). Ctrl + Left and Right move a bar back and on (the sound
/// while it runs, else the caret). Returns whether the key was taken.
pub(crate) fn key(app: &Shared, name: &str, shift: bool, ctrl: bool, alt: bool) -> bool {
    if name == " " && !shift && !ctrl && !alt {
        action(app, "play-pause");
        return true;
    }
    if ctrl && alt && !shift && name == "left" {
        // Ctrl + Alt + Left: rewind to the first bar (the toolbar button's action).
        action(app, "rewind");
        return true;
    }
    if ctrl && !shift && !alt && (name == "left" || name == "right") {
        let by = if name == "left" { -1 } else { 1 };
        if app.borrow_mut().player.skip_bars(by) {
            return true;
        }
        // Not playing: the caret goes a bar back or on, as Guitar Pro's
        // Rewind and Fast Forward move its cursor.
        let moved = {
            let mut s = app.borrow_mut();
            let bars = s.editing.score().map_or(0, |sc| sc.bar_count());
            match s.editing.caret() {
                Some(c) => {
                    let to = c.bar.saturating_add_signed(by).min(bars.saturating_sub(1));
                    to != c.bar && s.editing.go_to_bar(to)
                }
                None => false,
            }
        };
        if moved {
            crate::caret_moved(app);
        }
        return true;
    }
    false
}

/// One frame while the sound runs: what the engine handed back is
/// dropped, the song's end noticed, and where the sound is, for what the
/// frame shows. Called by the window while drawing, so anything that
/// changes the window (the page turning, the song's end) waits until the
/// frame is done.
pub(crate) fn frame(app: &Shared) -> PlayFrame {
    let Ok(mut s) = app.try_borrow_mut() else {
        return PlayFrame::default();
    };
    let (ended, dos) = s.player.frame();
    let out = match s.player.heard() {
        Some(t) => shown_at(&s, t, true),
        None => PlayFrame::default(),
    };
    tell_playback(&mut s);
    // A new line or system: turn the page if the cursor nears its edge.
    let turn = out.shown && (s.followed != Some((out.top as i32, out.x as i32 / 64)));
    if turn {
        s.followed = Some((out.top as i32, out.x as i32 / 64));
    }
    drop(s);
    if turn {
        let a = app.clone();
        let f = out.clone();
        slint::Timer::single_shot(Duration::ZERO, move || follow(&a, f));
    }
    if ended {
        // Restore the mix if a preview solo was active (#246).
        app.borrow_mut().player.restore_preview_solo();
        let back = app.borrow_mut().began.take();
        let a = app.clone();
        slint::Timer::single_shot(Duration::ZERO, move || {
            if let Some(c) = back {
                let moved = a.borrow_mut().editing.put_caret(c);
                if moved {
                    crate::caret_moved(&a);
                }
            }
            act(&a, dos);
            sync(&a);
        });
    }
    out
}

/// What shows of playback at score time `t`: the overview's playhead, the
/// cursor on the page and, while the sound runs (`running`), the visual
/// metronome's flash.
fn shown_at(s: &crate::App, t: f64, running: bool) -> PlayFrame {
    let Some(tl) = s.player.timeline() else {
        return PlayFrame::default();
    };
    let length = tl.length();
    let song = if length > 0.0 {
        (t / length).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    let mut out = PlayFrame {
        song,
        ..Default::default()
    };
    if let (Some(score), Some((v, offset))) = (s.editing.score(), tl.find(t)) {
        let bar = tl.visits()[v].visit.bar;
        let bar_length = tl.map.bar_length(bar).to_f64();
        if let Some(c) = crate::cursor::at(s.editing.hits(), &score, bar, offset, bar_length)
            && let Some(o) = s.sheets.rects.get(c.sheet)
        {
            out.shown = true;
            out.x = o.x + c.x;
            out.top = o.y + c.top;
            out.bottom = o.y + c.bottom;
            out.beat = crate::ui::BoxItem {
                x: o.x + c.beat.x,
                y: o.y + c.beat.y,
                w: c.beat.width,
                h: c.beat.height,
            };
        }
    }
    if running {
        // The latest click: bright for a moment, then dark.
        let i = tl.clicks.partition_point(|c| c.time <= t);
        if let Some(c) = i.checked_sub(1).and_then(|i| tl.clicks.get(i)) {
            let age = (t - c.time).max(0.0);
            let strength = if c.strong { 1.0 } else { 0.55 };
            out.flash = (strength * (1.0 - age / FLASH).max(0.0)) as f32;
            out.strong = c.strong;
        }
    }
    out
}

/// How long a flash of the visual metronome lasts, in score seconds.
const FLASH: f64 = 0.12;

/// Turns the page to keep the cursor in sight.
fn follow(app: &Shared, f: PlayFrame) {
    let Some(ui) = app.borrow().ui.upgrade() else {
        return;
    };
    let px = crate::PX_PER_PT * app.borrow().zoom;
    let (ox, oy) = (ui.get_origin_x(), ui.get_origin_y());
    let view = (
        ui.get_view_x(),
        ui.get_view_y(),
        ui.get_view_width(),
        ui.get_view_height(),
    );
    if let Some((x, y)) =
        crate::cursor::follow(view, ox + f.x * px, oy + f.top * px, oy + f.bottom * px)
    {
        ui.invoke_scroll_to(x, y);
    }
}

/// A click on a track's overview, at `fraction` of the song: the sound
/// goes there while it plays, else the caret does. Always attempts the
/// seek (so the engine updates its position) and moves the caret as a
/// fallback when not playing.
pub(crate) fn overview_clicked(app: &Shared, fraction: f32) {
    let place = {
        let mut s = app.borrow_mut();
        let Some(tl) = s.player.timeline().cloned() else {
            return;
        };
        let t = f64::from(fraction.clamp(0.0, 1.0)) * tl.length();
        if s.player.seek(t) {
            tell_seek(&mut s, t);
        }
        crate::player::place_at(&tl, t.min(tl.length() - 1e-6).max(0.0))
    };
    if let Some(p) = place {
        put_caret_at(app, p);
    }
}

/// A click on the page's notation, at (`x`, `y`) on sheet `sheet` (in
/// points): the sound goes there while it plays, else the caret does.
/// Uses the hit map to find the nearest beat, converts it to audio time,
/// and seeks.
pub(crate) fn notation_clicked(app: &Shared, sheet: usize, x: f32, y: f32) {
    let place = {
        let mut s = app.borrow_mut();
        let Some(tl) = s.player.timeline().cloned() else {
            return;
        };
        let Some(score) = s.editing.score() else {
            return;
        };
        let hits = s.editing.hits().clone();
        let voice = s.editing.caret().map_or(0, |c| c.voice);
        let spot = match hits.hit(sheet, x, y, voice) {
            Some(s) => s,
            None => return,
        };
        // Convert Spot → Place: beat index → whole-note offset.
        let bar = match score
            .tracks
            .get(spot.track)
            .and_then(|t| t.staves.get(spot.staff))
            .and_then(|s| s.bars.get(spot.bar))
        {
            Some(b) => b,
            None => return,
        };
        let bar_len = bar
            .voices
            .first()
            .and_then(|v| v.length())
            .unwrap_or(Ratio::ZERO);
        let offset = match spot.beat {
            Some(beat) => {
                // Try the clicked voice first, then fall back to voice 0.
                let onset = bar
                    .voices
                    .get(voice)
                    .map(onsets)
                    .or_else(|| bar.voices.first().map(onsets))
                    .and_then(|o| o.get(beat).copied())
                    .unwrap_or(bar_len);
                if onset >= bar_len {
                    // Past the bar: seek to its end.
                    bar_len
                } else {
                    onset
                }
            }
            None => Ratio::ZERO, // No beat in this voice: seek to bar start.
        };
        let place = Place {
            bar: spot.bar,
            offset,
        };
        let Some((_, t)) = crate::player::time_of(&tl, place, 0) else {
            return;
        };
        if s.player.seek(t) {
            tell_seek(&mut s, t);
        }
        crate::player::place_at(&tl, t.min(tl.length() - 1e-6).max(0.0))
    };
    if let Some(p) = place {
        put_caret_at(app, p);
        sync(app);
    }
}

/// The Output drop-down: `index` into the outputs listed, 0 the system's
/// default; kept in settings.json for next time.
pub(crate) fn output_chosen(app: &Shared, index: usize) {
    let mut s = app.borrow_mut();
    let Some(name) = s.outputs.get(index).cloned() else {
        return;
    };
    s.output = if index == 0 { String::new() } else { name };
    let value = serde_json::json!({ "output": s.output });
    if let Err(e) = s.stored.set(KEY, value) {
        s.footer.push(Level::Error, e);
        drop(s);
        sync_footer(app);
        return;
    }
    // A stream open now goes on with its output; the next one opens the
    // new one.
    if s.player.state() == State::Stopped {
        s.sound.send(ToSound::Close);
    }
}

#[cfg(test)]
mod tests {
    use oxiguitar_host::api::event::Position;
    use oxiguitar_host::api::manifest::Manifest;

    fn manifest(extra: &str) -> Manifest {
        serde_json::from_str(&format!(
            r#"{{"interface": "3.1", "id": "me.it", "name": "It", "version": "0.1.0"{extra}}}"#
        ))
        .unwrap()
    }

    #[test]
    fn a_performers_settings_change_what_is_heard_as_an_instruments_do() {
        assert!(super::sounds(&manifest(r#", "performs": true"#)));
        assert!(super::sounds(&manifest(
            r#", "instruments": [{"id": "i", "name": "I"}]"#
        )));
        assert!(super::sounds(&manifest(
            r#", "effects": [{"id": "e", "name": "E"}]"#
        )));
        assert!(!super::sounds(&manifest("")));
    }

    fn at(bar: u32, beat: u32) -> Position {
        Position { bar, beat }
    }

    #[test]
    fn plugins_hear_playback_start_stop_each_new_beat_jumps_and_moves() {
        use super::{Heard, Told};
        use std::time::{Duration, Instant};
        let start = Instant::now();
        let after = |s: f64| start + Duration::from_secs_f64(s);
        let told = |playing, at: Position, seconds| Told {
            playing,
            at,
            seconds,
        };
        // Nothing to say before anything plays.
        let mut h = Heard::default();
        assert_eq!(h.shown(told(false, at(0, 0), 0.0), after(0.0)), None);
        // Play from 2.0 s: news at once, at the start, though the clock
        // still shows the paused place (3.19 s) until the new sound is heard.
        let begin = told(true, at(1, 0), 2.0);
        assert_eq!(h.sent(begin, after(0.0)), Some(begin));
        assert_eq!(h.sent(begin, after(0.005)), None, "Play shown again");
        assert_eq!(h.shown(told(true, at(1, 2), 3.19), after(0.01)), None);
        assert_eq!(h.shown(told(true, at(1, 0), 2.03), after(0.05)), None);
        // Playing on within a beat, at up to twice the speed: nothing new.
        assert_eq!(h.shown(told(true, at(1, 0), 2.10), after(0.10)), None);
        assert_eq!(h.shown(told(true, at(1, 0), 2.18), after(0.14)), None);
        // The next beat: news.
        let beat = told(true, at(1, 1), 2.25);
        assert_eq!(h.shown(beat, after(0.18)), Some(beat));
        // A small jump ahead within the beat, long after the last event
        // (discussion #417: 0.33 s to 0.58 s went unseen): judged against
        // the last frame, not the last event.
        assert_eq!(h.shown(told(true, at(1, 1), 2.27), after(2.0)), None);
        let ahead = told(true, at(1, 1), 2.52);
        assert_eq!(h.shown(ahead, after(2.016)), Some(ahead));
        // Back within the beat (a loop going round): news.
        let back = told(true, at(1, 1), 2.26);
        assert_eq!(h.shown(back, after(2.032)), Some(back));
        // A seek, sent: news at its target; the clock's old place after it
        // is not, the target once reached is not either.
        let seek = told(true, at(1, 1), 2.40);
        assert_eq!(h.sent(seek, after(2.05)), Some(seek));
        assert_eq!(h.shown(told(true, at(1, 1), 2.27), after(2.06)), None);
        assert_eq!(h.shown(told(true, at(1, 1), 2.41), after(2.08)), None);
        // Stopping is news, and so is any move while stopped or paused.
        let paused = told(false, at(1, 1), 2.45);
        assert_eq!(h.shown(paused, after(2.1)), Some(paused));
        assert_eq!(h.shown(paused, after(5.0)), None);
        let moved = told(false, at(4, 0), 6.0);
        assert_eq!(h.shown(moved, after(5.1)), Some(moved));
    }

    #[test]
    fn the_playback_cursors_beat_is_the_first_voices_beat_sounding_there() {
        use crate::player::Place;
        use oxiguitar_model::{
            Bar, Beat, Duration, MasterBar, Note, NoteValue, Ratio, Score, Staff, Track, Voice,
        };
        // One bar: a half note, then two quarters.
        let beat = |v| Beat {
            duration: Duration::new(v),
            notes: vec![Note::fretted(1, 0)],
            ..Beat::default()
        };
        let score = Score {
            master_bars: vec![MasterBar::default()],
            tracks: vec![Track {
                staves: vec![Staff {
                    bars: vec![Bar {
                        voices: vec![Voice {
                            beats: vec![
                                beat(NoteValue::Half),
                                beat(NoteValue::Quarter),
                                beat(NoteValue::Quarter),
                            ],
                        }],
                        ..Bar::default()
                    }],
                    ..Staff::default()
                }],
                ..Track::default()
            }],
            ..Score::new()
        };
        let place = |n: i64, d: i64| Place {
            bar: 0,
            offset: Ratio::new(n, d).unwrap(),
        };
        assert_eq!(super::position(&score, place(0, 1)), at(0, 0));
        assert_eq!(super::position(&score, place(1, 4)), at(0, 0));
        assert_eq!(super::position(&score, place(1, 2)), at(0, 1));
        assert_eq!(super::position(&score, place(7, 8)), at(0, 2));
    }
}
