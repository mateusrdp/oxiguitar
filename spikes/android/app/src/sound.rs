// SPDX-License-Identifier: GPL-3.0-or-later

//! The player: OxiGuitar's own engine and instrument plugins, with the
//! device's stream opened here through cpal (AAudio on Android). A thread of
//! its own, asleep until asked.

use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use oxiguitar_host::Plugins;
use oxiguitar_model::Score;
use oxiguitar_play::engine::{MASTER_USUAL, RATE};
use oxiguitar_play::{Control, Schedule, Timeline, TrackMix, engine, plugin_source};

use crate::measure::{Audio, say};

/// The engine's largest piece, in frames.
const CAPACITY: usize = 512;

pub enum Ask {
    Play(Arc<Score>),
    Stop,
}

pub enum Tell {
    Playing(Playing),
    Stopped,
    /// Why it can't play.
    Failed(String),
}

/// A song that sounds, for the window.
#[derive(Clone)]
pub struct Playing {
    pub control: Arc<Mutex<Control>>,
    pub timeline: Arc<Timeline>,
    pub audio: Arc<Audio>,
    /// How long the instruments took to get ready, in milliseconds.
    pub ready_ms: f32,
}

impl Playing {
    /// The time being heard, and whether the song has ended.
    pub fn heard(&self) -> (Option<f64>, bool) {
        let mut c = self.control.lock().unwrap_or_else(PoisonError::into_inner);
        let ended = c.collect().ended;
        (c.heard(), ended)
    }
}

/// Starts the thread; `tell` is called on it.
pub fn start(plugins: Plugins, tell: impl Fn(Tell) + Send + 'static) -> Sender<Ask> {
    let (to, from) = channel();
    std::thread::Builder::new()
        .name("sound".into())
        .spawn(move || run(&plugins, &from, &tell))
        .expect("the system makes threads");
    to
}

fn run(plugins: &Plugins, from: &Receiver<Ask>, tell: &dyn Fn(Tell)) {
    // The open stream; dropping it stops its callback.
    let mut stream: Option<cpal::Stream> = None;
    while let Ok(ask) = from.recv() {
        drop(stream.take());
        match ask {
            Ask::Stop => tell(Tell::Stopped),
            Ask::Play(score) => match play(plugins, &score) {
                Ok((s, playing)) => {
                    stream = Some(s);
                    tell(Tell::Playing(playing));
                }
                Err(why) => tell(Tell::Failed(why)),
            },
        }
    }
}

fn play(plugins: &Plugins, score: &Arc<Score>) -> Result<(cpal::Stream, Playing), String> {
    let start = Instant::now();
    let mut timeline = Timeline::new(score);
    plugin_source::perform(plugins, score, &mut timeline);
    let plan = plugin_source::plan(plugins, score);
    let mut ready = plugin_source::prepare(plugins, score, &plan, RATE, CAPACITY)?;
    for s in &ready.silent {
        say("silent", s);
    }
    let schedule = Arc::new(Schedule::new(&timeline, &ready.routes, ready.count));
    ready.sources.fit(&schedule);
    let ready_ms = start.elapsed().as_secs_f32() * 1000.0;

    let (mut eng, mut control) = engine(RATE, CAPACITY);
    control.set_schedule(schedule);
    control.set_sources(ready.sources);
    control.set_master(MASTER_USUAL);
    for (t, track) in score.tracks.iter().enumerate() {
        let m = &track.mix;
        control.set_mix(
            t,
            TrackMix {
                volume: m.volume,
                pan: m.pan,
                mute: m.mute,
                solo: m.solo,
            },
        );
    }

    let audio = Arc::new(Audio::default());
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("there is no audio output")?;
    let config = cpal::StreamConfig {
        channels: 2,
        sample_rate: RATE,
        buffer_size: cpal::BufferSize::Default,
    };
    let (seen, told) = (audio.clone(), audio.clone());
    let stream = device
        .build_output_stream(
            config,
            move |out: &mut [f32], info: &cpal::OutputCallbackInfo| {
                let start = Instant::now();
                let ts = info.timestamp();
                let delay = ts.playback.duration_since(ts.callback).as_nanos() as u64;
                eng.render(out, 2, delay * u64::from(RATE) / 1_000_000_000);
                seen.callback(out.len() / 2, RATE, start.elapsed(), delay);
            },
            move |e: cpal::Error| {
                let count = if e.kind() == cpal::ErrorKind::Xrun {
                    &told.xruns
                } else {
                    &told.errors
                };
                count.fetch_add(1, Ordering::Relaxed);
            },
            None,
        )
        .map_err(|e| format!("the audio output didn't open: {e}"))?;
    stream
        .play()
        .map_err(|e| format!("the audio output didn't start: {e}"))?;
    control.play(0.0, false);
    Ok((
        stream,
        Playing {
            control: Arc::new(Mutex::new(control)),
            timeline: Arc::new(timeline),
            audio,
            ready_ms,
        },
    ))
}
