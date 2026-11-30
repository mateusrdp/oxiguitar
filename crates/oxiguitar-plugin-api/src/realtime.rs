// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The audio thread's side of the interface: plain C calls, no
//! messages, nothing allocated, nothing locked (docs/design/player.md).
//!
//! Everything else about instruments, effects and audio devices goes
//! through messages off the audio thread: an instrument is *prepared* for
//! its tracks with [`crate::message::Request::Prepare`] (it loads its
//! sounds then, and answers with an instance), and only then rendered here.
//!
//! ```text
//!  host (audio thread)                        plugin
//!  ───────────────────                        ──────
//!  rt.render(instance, &RenderCall) ────────▶ an instrument renders a
//!                                             piece of a callback: its
//!                                             events start on its first
//!                                             frame
//!  rt.process(instance, &ProcessCall) ──────▶ an effect changes a track's
//!                                             buffer in place
//!  device plugin, in its audio callback:
//!  host.render(stream, out, frames, …) ─────▶ the core fills the device's
//!                                             buffer (HostTable::render)
//! ```
//!
//! A note crosses by value, as an [`RtNote`]: plain data an instrument may
//! keep. Its pitch curve is a run of the call's [`RenderCall::pitch`]
//! points, which stay the same from the note's start to its end (the core
//! replaces the timeline only while nothing plays, after
//! [`RtEventKind::ALL_OFF`]). The core splits every device callback at each
//! event, so the events of a render call all happen on its first frame; a
//! call may have no frames, only events.

use std::ffi::c_void;

/// A point of a note's pitch curve: at `time` seconds of the score (100 %
/// speed), `cents` from the note's key. Between points the pitch moves in
/// a straight line; before the first and after the last it holds.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PitchPoint {
    /// Seconds from the score's start, at 100 % speed.
    pub time: f64,
    /// Cents from the note's key.
    pub cents: i32,
}

/// How a note sounds beyond its pitch ([`RtNote::sound`]).
pub mod sound {
    /// As fretted.
    pub const NORMAL: u8 = 0;
    /// Muted with the fretting hand: a percussive click with no pitch.
    pub const DEAD: u8 = 1;
    /// Muted with the side of the picking hand.
    pub const PALM_MUTE: u8 = 2;
    /// A harmonic, of the kind in [`super::RtNote::harmonic`]; the key is
    /// the harmonic's.
    pub const HARMONIC: u8 = 3;
}

/// The kinds of harmonic ([`RtNote::harmonic`], when the sound is
/// [`sound::HARMONIC`]).
pub mod harmonic {
    /// Natural.
    pub const NATURAL: u8 = 0;
    /// Artificial.
    pub const ARTIFICIAL: u8 = 1;
    /// Tapped.
    pub const TAPPED: u8 = 2;
    /// Pinch.
    pub const PINCH: u8 = 3;
    /// Semi-harmonic: the note with a little of its harmonic.
    pub const SEMI: u8 = 4;
    /// Feedback.
    pub const FEEDBACK: u8 = 5;
}

/// How a note is started ([`RtNote::attack`]).
pub mod attack {
    /// Picked, plucked or struck.
    pub const PICKED: u8 = 0;
    /// Not picked: hammer-on, pull-off, legato slide, trill.
    pub const LEGATO: u8 = 1;
    /// Tapped.
    pub const TAPPED: u8 = 2;
    /// Slapped.
    pub const SLAPPED: u8 = 3;
    /// Popped.
    pub const POPPED: u8 = 4;
}

/// A note's flags ([`RtNote::flags`]).
pub mod flags {
    /// A ghost note (already softer).
    pub const GHOST: u16 = 1;
    /// The note rings on (already lengthened).
    pub const LET_RING: u16 = 1 << 1;
    /// Swells in from silence.
    pub const FADE_IN: u16 = 1 << 2;
    /// Fades out as it ends.
    pub const FADE_OUT: u16 = 1 << 3;
    /// A grace note.
    pub const GRACE: u16 = 1 << 4;
    /// The fretting hand's vibrato.
    pub const VIBRATO: u16 = 1 << 5;
    /// A wide vibrato (the whammy bar's).
    pub const WIDE_VIBRATO: u16 = 1 << 6;

    // How the picking hand struck it (3.1, mateusrdp/oxiguitar#364). The
    // timeline sets what the score writes (pick strokes, brushes, tremolo
    // picking, rasgueados and right-hand fingers); a performing plugin may
    // decide the rest. An instrument that knows none of it plays as before.

    /// Struck downwards: towards the floor, from the lowest string.
    pub const DOWNSTROKE: u16 = 1 << 7;
    /// Struck upwards. Neither bit: the direction isn't known.
    pub const UPSTROKE: u16 = 1 << 8;
    /// The right-hand finger that struck it, in three bits ([`finger`],
    /// [`with_finger`]): 0 for none (a plectrum, or not said), then p, i,
    /// m, a and c as 1 to 5.
    pub const FINGER: u16 = 0b111 << FINGER_SHIFT;
    /// Where [`FINGER`] starts.
    pub const FINGER_SHIFT: u16 = 9;
    /// The stroke kept the direction of the one before it on the same
    /// string, still ringing: the pick (or finger) lands on the vibrating
    /// string first, which sounds percussive.
    pub const RESTRIKE: u16 = 1 << 12;
    /// The stroke kept the direction of the one before it, onto another
    /// string: it carries on through, which sounds smoother.
    pub const GLIDE: u16 = 1 << 13;

    /// The right-hand finger in `flags`, p = 0, i = 1, m = 2, a = 3, c = 4
    /// (as the score numbers them), or `None`.
    pub const fn finger(flags: u16) -> Option<u8> {
        match (flags & FINGER) >> FINGER_SHIFT {
            0 => None,
            f => Some(f as u8 - 1),
        }
    }

    /// `flags` with its right-hand finger set to `finger` (p = 0 … c = 4;
    /// anything past c is none).
    pub const fn with_finger(flags: u16, finger: Option<u8>) -> u16 {
        let bits = match finger {
            Some(f) if f < 5 => (f as u16 + 1) << FINGER_SHIFT,
            _ => 0,
        };
        (flags & !FINGER) | bits
    }
}

/// One note, as an instrument plays it: what it means, not MIDI.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RtNote {
    /// Unique among the notes of a timeline.
    pub id: u32,
    /// The track's place among the tracks the instrument was prepared for.
    pub track: u32,
    /// The sounding MIDI key at its start.
    pub key: u8,
    /// MIDI velocity, 1 to 127.
    pub velocity: u8,
    /// The string, 1 for the highest; 0 for none (drums, keyboards).
    pub string: u8,
    /// [`sound`].
    pub sound: u8,
    /// [`harmonic`], for a harmonic.
    pub harmonic: u8,
    /// [`attack`].
    pub attack: u8,
    /// [`flags`].
    pub flags: u16,
    /// When it starts and ends, in seconds of the score at 100 % speed.
    pub start: f64,
    /// The end.
    pub end: f64,
    /// Its pitch curve (bends, the whammy bar, slides): `pitch_len` points
    /// of [`RenderCall::pitch`] from `pitch_start`; none for a steady
    /// pitch.
    pub pitch_start: u32,
    /// The number of points.
    pub pitch_len: u32,
}

/// The kinds of [`RtEvent`].
pub struct RtEventKind;

impl RtEventKind {
    /// A note starts.
    pub const NOTE_ON: u32 = 1;
    /// A note ends (the same note as its start; its `id` names it).
    pub const NOTE_OFF: u32 = 2;
    /// Every note stops at once (stop, seek, loop, speed).
    pub const ALL_OFF: u32 = 3;
}

/// Something that happens on the first frame of a render call.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RtEvent {
    /// [`RtEventKind`]; an instrument ignores kinds it doesn't know.
    pub kind: u32,
    /// The note, for `NOTE_ON` and `NOTE_OFF`.
    pub note: RtNote,
}

/// One render call to an instrument: `frames` frames of every track it
/// plays, into the host's buffers.
#[repr(C)]
#[derive(Debug)]
pub struct RenderCall {
    /// `size_of::<RenderCall>()` in the host's build.
    pub size: u32,
    /// The frames to render, at most the largest the instrument was
    /// prepared for.
    pub frames: u32,
    /// The events on the first frame: `event_count` from `events`.
    pub events: *const RtEvent,
    /// The number of events.
    pub event_count: u32,
    /// The score's time at the first frame, in seconds at 100 % speed.
    pub time: f64,
    /// The score's seconds per frame: the speed over the sample rate. A
    /// pitch curve's times map to frames with it.
    pub step: f64,
    /// The timeline's pitch points, which notes' curves are runs of:
    /// `pitch_count` from `pitch`.
    pub pitch: *const PitchPoint,
    /// The number of points.
    pub pitch_count: u32,
    /// Two buffers per track, left then right, in the order the tracks were
    /// prepared: `outputs[2 * t]` and `outputs[2 * t + 1]`, each `frames`
    /// floats, zeroed by the host. The instrument adds into them.
    pub outputs: *const *mut f32,
    /// The number of buffers (twice the tracks).
    pub output_count: u32,
}

/// One call to an effect: change a track's buffers in place.
#[repr(C)]
#[derive(Debug)]
pub struct ProcessCall {
    /// `size_of::<ProcessCall>()` in the host's build.
    pub size: u32,
    /// The frames.
    pub frames: u32,
    /// Left then right, each `frames` floats.
    pub buffers: *const *mut f32,
    /// 2.
    pub buffer_count: u32,
    /// The score's time at the first frame, in seconds at 100 % speed, as
    /// the times an effect that follows the score was prepared with
    /// ([`crate::message::PlayedBeat`]).
    pub time: f64,
    /// The score's seconds per frame (the speed over the sample rate), and
    /// 0 while the score isn't playing (stopped, paused, the count-in).
    pub step: f64,
}

/// The plugin's real-time functions, which its [`crate::abi::PluginTable`]
/// points to. Each may be called only on the audio thread
/// with an instance the plugin made, never for one instance from two
/// threads at once, and must return without allocating, locking, waiting
/// or making a system call.
#[repr(C)]
#[derive(Debug)]
pub struct RealtimeTable {
    /// `size_of::<RealtimeTable>()` in the plugin's build.
    pub size: u32,
    /// Renders an instrument instance. [`crate::abi::Status::OK`], or
    /// [`crate::abi::Status::PANICKED`] once it panicked (the host then
    /// silences it and withdraws the plugin off the audio thread).
    pub render: unsafe extern "C" fn(instance: u64, call: *const RenderCall) -> crate::abi::Status,
    /// Runs an effect instance.
    pub process:
        unsafe extern "C" fn(instance: u64, call: *const ProcessCall) -> crate::abi::Status,
    /// How many times the plugin's memory allocator was used while one of
    /// these functions ran, since the plugin started; `u64::MAX` when the
    /// plugin can't tell (built without the SDK's allocator). For the
    /// contract suite.
    pub allocations: unsafe extern "C" fn() -> u64,
}

/// The audio device's request to the core from its callback
/// ([`crate::abi::HostTable`]'s `render`): fill `out`
/// with `frames` interleaved frames of `channels` channels for `stream`
/// (the number the host gave the device when it opened the stream), which
/// reach the speaker `delay_ns` nanoseconds after the call. `ctx` is the
/// host table's. Called on the device's audio thread only, never for one
/// stream from two threads at once, and never after the stream's `close`
/// has returned.
pub type HostRender = unsafe extern "C" fn(
    ctx: *const c_void,
    stream: u64,
    out: *mut f32,
    frames: u32,
    channels: u32,
    delay_ns: u64,
);

#[cfg(test)]
mod tests {
    use super::flags;

    #[test]
    fn a_right_hand_finger_fits_its_three_bits_and_leaves_the_others() {
        let others = flags::GHOST | flags::UPSTROKE | flags::GLIDE;
        for f in 0..5 {
            let set = flags::with_finger(others, Some(f));
            assert_eq!(flags::finger(set), Some(f));
            assert_eq!(set & !flags::FINGER, others);
        }
        assert_eq!(flags::finger(others), None);
        assert_eq!(
            flags::with_finger(flags::with_finger(others, Some(3)), None),
            others
        );
        assert_eq!(flags::with_finger(others, Some(5)), others);
        // The striking bits overlap nothing older.
        let older = (1u16 << 7) - 1;
        let striking =
            flags::DOWNSTROKE | flags::UPSTROKE | flags::FINGER | flags::RESTRIKE | flags::GLIDE;
        assert_eq!(older & striking, 0);
    }
}
