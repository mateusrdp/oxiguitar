// SPDX-License-Identifier: GPL-3.0-or-later

//! What the spike measures, and how it says it: on the screen (Report) and,
//! for CI, as `SPIKE name=value` lines on the standard error, which Android
//! puts in its log.

use std::fmt::Display;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// Says one measurement to the log.
pub fn say(name: &str, value: impl Display) {
    eprintln!("SPIKE {name}={value}");
}

/// When the thread or process `stat` describes started, in milliseconds
/// since boot: its 22nd field, in clock ticks of 10 ms.
fn started(stat: &str) -> Option<f64> {
    let stat = std::fs::read_to_string(stat).ok()?;
    // The second field, a name, may hold spaces: count from the bracket
    // that ends it.
    let ticks: f64 = stat
        .rsplit_once(')')?
        .1
        .split_whitespace()
        .nth(19)?
        .parse()
        .ok()?;
    Some(ticks * 10.0)
}

/// Milliseconds since this process started, to 10 ms. Android apps can't
/// read `/proc/uptime`, so now is when a thread made for it starts.
pub fn since_start() -> Option<f64> {
    let now = std::thread::spawn(|| started("/proc/thread-self/stat"))
        .join()
        .ok()??;
    Some(now - started("/proc/self/stat")?)
}

/// The value `part` (0 to 1) of the way through `sorted`.
fn at(sorted: &[f32], part: f32) -> f32 {
    let i = ((sorted.len().saturating_sub(1)) as f32 * part).round() as usize;
    sorted.get(i).copied().unwrap_or(0.0)
}

/// A list of times in milliseconds, in one line.
pub fn spread(times: &[f32]) -> String {
    let mut t = times.to_vec();
    t.sort_by(f32::total_cmp);
    format!(
        "n {} median {:.1} p95 {:.1} p99 {:.1} worst {:.1} ms",
        t.len(),
        at(&t, 0.5),
        at(&t, 0.95),
        at(&t, 0.99),
        at(&t, 1.0)
    )
}

/// A gap longer than this between two frames means nothing was moving, so
/// it isn't a slow frame.
const STILL: Duration = Duration::from_millis(250);

/// The frames drawn while the page moves.
#[derive(Debug, Default)]
pub struct Frames {
    last: Option<Instant>,
    moved: Option<Instant>,
    /// The time from one frame to the next, in milliseconds.
    pub gaps: Vec<f32>,
    /// Frames shown with part of the page not drawn yet.
    pub unfinished: usize,
}

impl Frames {
    /// The page moved.
    pub fn moved(&mut self) {
        self.moved = Some(Instant::now());
    }

    /// A frame was drawn; `finished` when no tile in sight was missing.
    pub fn drawn(&mut self, finished: bool) {
        let now = Instant::now();
        let moving = self
            .moved
            .is_some_and(|m| now - m < Duration::from_millis(100));
        if let (true, Some(last)) = (moving, self.last)
            && now - last < STILL
        {
            self.gaps.push((now - last).as_secs_f32() * 1000.0);
            self.unfinished += usize::from(!finished);
        }
        self.last = Some(now);
    }
}

/// The audio callback's record: written on the audio thread, so atomics only.
#[derive(Debug, Default)]
pub struct Audio {
    /// Underruns the device reported.
    pub xruns: AtomicU32,
    pub errors: AtomicU32,
    callbacks: AtomicU64,
    frames: AtomicU64,
    /// Nanoseconds spent rendering.
    busy: AtomicU64,
    /// The slowest callback, in thousandths of the sound it made.
    worst: AtomicU64,
    /// Callbacks that took longer than the sound they made.
    late: AtomicU64,
    /// The latest delay to the speaker, in nanoseconds.
    delay: AtomicU64,
}

impl Audio {
    /// One callback of `frames` frames at `rate`, `took` long.
    pub fn callback(&self, frames: usize, rate: u32, took: Duration, delay: u64) {
        let took = took.as_nanos() as u64;
        let sound = (frames as u64 * 1_000_000_000 / u64::from(rate.max(1))).max(1);
        self.callbacks.fetch_add(1, Ordering::Relaxed);
        self.frames.fetch_add(frames as u64, Ordering::Relaxed);
        self.busy.fetch_add(took, Ordering::Relaxed);
        self.worst.fetch_max(took * 1000 / sound, Ordering::Relaxed);
        self.late
            .fetch_add(u64::from(took > sound), Ordering::Relaxed);
        self.delay.store(delay, Ordering::Relaxed);
    }

    /// The record in one line.
    pub fn line(&self, rate: u32) -> String {
        let get = |a: &AtomicU64| a.load(Ordering::Relaxed);
        let (calls, frames) = (get(&self.callbacks), get(&self.frames));
        let seconds = frames as f64 / f64::from(rate.max(1));
        format!(
            "{} underruns in {seconds:.1} s; load {:.1} % (slowest callback {:.0} %, {} late); {} frames a callback at {rate} Hz; {:.0} ms to the speaker; {} errors",
            self.xruns.load(Ordering::Relaxed),
            get(&self.busy) as f64 / 1e7 / seconds.max(1e-9),
            get(&self.worst) as f64 / 10.0,
            get(&self.late),
            frames / calls.max(1),
            get(&self.delay) as f64 / 1e6,
            self.errors.load(Ordering::Relaxed),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_process_started_before_now() {
        let ms = since_start().expect("this system has /proc");
        assert!((0.0..3_600_000.0).contains(&ms), "{ms}");
    }

    #[test]
    fn a_spread_orders_its_times() {
        assert_eq!(
            spread(&[3.0, 1.0, 2.0]),
            "n 3 median 2.0 p95 3.0 p99 3.0 worst 3.0 ms"
        );
    }
}
