// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The queue of events waiting to be pushed to plugins
//! ([`crate::Plugins::push`]).
//!
//! One thread delivers them, in order. It sleeps on a condition variable
//! until an event arrives, so nothing polls. Events that only say where
//! something is now (the selection, the playback position, the score's
//! revision) replace one of the same kind still waiting at the end of the
//! queue: a plugin that is slow to answer gets the latest, not a backlog.
//! Playback starting or stopping is never replaced, only positions within
//! the same state: a plugin that sounds only live must hear every Play and
//! Stop (discussion #417).

use std::collections::VecDeque;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

use oxiguitar_plugin_api::event::Event;

/// Events waiting, and whether one is being delivered.
#[derive(Debug, Default)]
pub(crate) struct Queue {
    state: Mutex<State>,
    changed: Condvar,
}

#[derive(Debug, Default)]
struct State {
    waiting: VecDeque<Event>,
    /// An event has been taken and is being delivered.
    busy: bool,
    /// The delivery thread has been started.
    started: bool,
    /// The host has gone (or the thread couldn't start): nothing more is
    /// delivered.
    closed: bool,
}

/// Whether `newer` replaces `older` while both wait: both say where
/// something is now, and neither starts or stops playback.
fn replaces(older: &Event, newer: &Event) -> bool {
    match (older, newer) {
        (Event::Playback(a), Event::Playback(b)) => a.playing == b.playing,
        _ => matches!(
            (older, newer),
            (Event::ScoreChanged { .. }, Event::ScoreChanged { .. })
                | (Event::Selection(_), Event::Selection(_))
        ),
    }
}

impl Queue {
    fn lock(&self) -> MutexGuard<'_, State> {
        // Every change below is complete before the lock is released.
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Adds `event`. True when the caller must start the delivery thread
    /// (the first event ever).
    pub(crate) fn push(&self, event: Event) -> bool {
        let mut s = self.lock();
        if s.closed {
            return false;
        }
        match s.waiting.back_mut() {
            Some(older) if replaces(older, &event) => *older = event,
            _ => s.waiting.push_back(event),
        }
        let start = !s.started;
        s.started = true;
        drop(s);
        self.changed.notify_all();
        start
    }

    /// The next event to deliver, waiting until there is one; `None` once
    /// the queue is closed. Call [`Queue::done`] after delivering it.
    pub(crate) fn next(&self) -> Option<Event> {
        let mut s = self.lock();
        loop {
            if s.closed {
                return None;
            }
            if let Some(event) = s.waiting.pop_front() {
                s.busy = true;
                return Some(event);
            }
            s = self.changed.wait(s).unwrap_or_else(PoisonError::into_inner);
        }
    }

    /// The event [`Queue::next`] gave has been delivered.
    pub(crate) fn done(&self) {
        self.lock().busy = false;
        self.changed.notify_all();
    }

    /// Delivers nothing more, and wakes everyone waiting.
    pub(crate) fn close(&self) {
        let mut s = self.lock();
        s.closed = true;
        s.waiting.clear();
        drop(s);
        self.changed.notify_all();
    }

    /// Waits until nothing is waiting or being delivered (or the queue is
    /// closed).
    pub(crate) fn wait_idle(&self) {
        let mut s = self.lock();
        while !s.closed && (s.busy || !s.waiting.is_empty()) {
            s = self.changed.wait(s).unwrap_or_else(PoisonError::into_inner);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxiguitar_plugin_api::event::{Playback, Position};
    use std::sync::Arc;

    fn playing(bar: u32) -> Event {
        Event::Playback(Playback {
            playing: true,
            at: Position { bar, beat: 0 },
            seconds: f64::from(bar),
        })
    }

    #[test]
    fn positions_replace_each_other_while_they_wait_and_scores_do_not() {
        let q = Queue::default();
        assert!(q.push(Event::ScoreOpened { revision: 1 }));
        assert!(!q.push(playing(1)));
        q.push(playing(2));
        q.push(Event::ScoreChanged { revision: 2 });
        q.push(Event::ScoreChanged { revision: 3 });
        q.push(Event::ScoreClosed);
        q.push(Event::ScoreClosed);
        q.push(playing(3));
        let mut got = Vec::new();
        while q.lock().waiting.front().is_some() {
            got.push(q.next().unwrap());
            q.done();
        }
        assert_eq!(
            got,
            [
                Event::ScoreOpened { revision: 1 },
                playing(2),
                Event::ScoreChanged { revision: 3 },
                Event::ScoreClosed,
                Event::ScoreClosed,
                playing(3),
            ]
        );
    }

    #[test]
    fn playback_starting_and_stopping_is_never_replaced() {
        let stopped = |bar: u32| {
            Event::Playback(Playback {
                playing: false,
                at: Position { bar, beat: 0 },
                seconds: f64::from(bar),
            })
        };
        let q = Queue::default();
        q.push(playing(1));
        q.push(playing(2));
        q.push(stopped(2));
        q.push(stopped(5));
        q.push(playing(5));
        let mut got = Vec::new();
        while q.lock().waiting.front().is_some() {
            got.push(q.next().unwrap());
            q.done();
        }
        assert_eq!(got, [playing(2), stopped(5), playing(5)]);
    }

    #[test]
    fn a_thread_waits_for_events_and_ends_when_closed() {
        let q = Arc::new(Queue::default());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let thread = {
            let (q, seen) = (Arc::clone(&q), Arc::clone(&seen));
            std::thread::spawn(move || {
                while let Some(e) = q.next() {
                    seen.lock().unwrap().push(e);
                    q.done();
                }
            })
        };
        q.push(Event::ScoreOpened { revision: 7 });
        q.wait_idle();
        assert_eq!(*seen.lock().unwrap(), [Event::ScoreOpened { revision: 7 }]);
        q.close();
        thread.join().unwrap();
        assert!(!q.push(Event::ScoreClosed));
        q.wait_idle();
    }
}
