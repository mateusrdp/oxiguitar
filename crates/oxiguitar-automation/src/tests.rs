// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

use super::*;
use oxiguitar_model::{BeatKind, NotePlace};

/// Runs tool `id` with `options` on `score` from the start, keeping the
/// change; the report.
fn run(score: &mut Score, id: &str, options: Value) -> String {
    run_at(score, id, options, At::start(score).unwrap())
}

fn run_at(score: &mut Score, id: &str, options: Value, at: At) -> String {
    let Run::Job(job) = parse(id, Some(&options.to_string())).unwrap() else {
        panic!("{id} is no automation tool");
    };
    let done = job
        .run(score, at)
        .unwrap_or_else(|e| panic!("{id} {options}: {e}"));
    if let Some(s) = done.score {
        *score = s;
    }
    done.report
}

fn fails(score: &Score, id: &str, options: Value) -> String {
    match parse(id, Some(&options.to_string())) {
        Err(why) => why,
        Ok(Run::Job(job)) => job.run(score, At::start(score).unwrap()).unwrap_err(),
        Ok(_) => panic!("{id} is no automation tool"),
    }
}

/// Two tracks, "Lead" and "Rhythm", four bars; the rhythm track plays
/// open low E quarters with a G on the third string on the second beat.
fn song() -> Score {
    let mut s = oxiguitar_edit::new_score();
    run(&mut s, "bar", json!({"action": "append", "count": 3}));
    run(&mut s, "track", json!({"action": "add", "name": "Rhythm"}));
    run(&mut s, "track", json!({"track": 1, "name": "Lead"}));
    for bar in 1..=4 {
        for beat in 1..=4 {
            run(
                &mut s,
                "note",
                json!({"action": "add", "string": 6, "fret": 0,
                    "where": {"track": "rhythm", "bars": bar, "beats": beat, "voice": 1}}),
            );
        }
        run(
            &mut s,
            "note",
            json!({"action": "add", "string": 3, "fret": 0,
                "where": {"track": "Rhythm", "bars": bar, "beats": 2, "voice": 1}}),
        );
    }
    s
}

fn rhythm(s: &Score, bar: usize) -> &[oxiguitar_model::Beat] {
    &s.tracks[1].staves[0].bars[bar].voices[0].beats
}

#[test]
fn every_entry_parses_and_has_an_object_schema() {
    let entries = entries();
    for (i, e) in entries.iter().enumerate() {
        assert_eq!(e.options["type"], "object", "{}", e.id);
        assert!(!e.description.is_empty() && e.edits);
        assert!(entries.iter().skip(i + 1).all(|o| o.id != e.id));
        // The tools that ran before automation run without options.
        if !matches!(e.id, PALETTE | SONG | TRACK | BAR | BEAT | NOTE) {
            parse(e.id, None).unwrap();
        }
    }
    assert!(parse("nope", None).is_err());
    assert!(parse(PALETTE, None).unwrap_err().contains("options"));
}

#[test]
fn every_palette_item_is_a_command() {
    for item in palette::ITEMS {
        assert!(palette::command_of(item).is_some(), "{item}");
    }
}

#[test]
fn the_song_is_built_as_asked() {
    let s = song();
    assert_eq!(s.bar_count(), 4);
    assert_eq!(s.tracks[0].name, "Lead");
    assert_eq!(s.tracks[1].name, "Rhythm");
    let beats = rhythm(&s, 2);
    assert_eq!(beats.len(), 4);
    assert!(beats.iter().all(|b| b.kind == BeatKind::Notes));
    assert_eq!(beats[1].notes.len(), 2);
}

#[test]
fn palm_mute_goes_on_the_pedal_notes_only_and_stays_on() {
    let mut s = song();
    let pedal = json!({"item": "palm-mute",
        "where": {"track": "Rhythm", "strings": [6], "frets": [0]}});
    let report = run(&mut s, "palette", pedal.clone());
    assert!(report.contains("16 change"), "{report}");
    for bar in 0..4 {
        for b in rhythm(&s, bar) {
            for n in &b.notes {
                assert_eq!(n.effects.palm_mute, n.string() == Some(6));
            }
        }
    }
    // Asked again, it stays on: nothing switches off.
    let again = parse(PALETTE, Some(&pedal.to_string())).unwrap();
    let Run::Job(job) = again else { unreachable!() };
    assert!(job.run(&s, At::start(&s).unwrap()).unwrap().score.is_none());
    // And off where it is.
    run(
        &mut s,
        "palette",
        json!({"item": "palm-mute", "on": false, "where": {"track": 2, "bars": [1, 2]}}),
    );
    assert!(!rhythm(&s, 0)[0].notes[0].effects.palm_mute);
    assert!(rhythm(&s, 2)[0].notes[0].effects.palm_mute);
}

#[test]
fn beat_and_bar_items_go_once_a_place() {
    let mut s = song();
    run(
        &mut s,
        "palette",
        json!({"item": "mf", "where": {"track": "Rhythm", "bars": 1}}),
    );
    assert!(rhythm(&s, 0).iter().all(|b| {
        b.effects.dynamic == Some(oxiguitar_model::Dynamic::MF)
            || b.notes
                .iter()
                .all(|n| n.dynamic == oxiguitar_model::Dynamic::MF)
    }));
    run(
        &mut s,
        "palette",
        json!({"item": "repeat-start", "where": {"bars": [2, 3]}}),
    );
    assert!(s.master_bars[1].repeat_start && s.master_bars[2].repeat_start);
    run(
        &mut s,
        "palette",
        json!({"item": "repeat-start", "where": {"bars": [2, 3]}}),
    );
    assert!(s.master_bars[1].repeat_start, "a second run leaves it on");
    assert!(
        fails(&s, "palette", json!({"item": "mf", "on": false})).contains("can't be taken off")
    );
}

/// Legato is hammer-on and pull-off (#387): on every note of the beats
/// given, as the palette's button puts it.
#[test]
fn legato_hammers_and_pulls_the_notes_it_is_given() {
    let mut s = song();
    run(
        &mut s,
        "palette",
        json!({"item": "legato", "where": {"track": "Rhythm", "bars": 1, "beats": [1, 3], "voice": 1}}),
    );
    let legato: Vec<bool> = rhythm(&s, 0)
        .iter()
        .map(|b| !b.notes.is_empty() && b.notes.iter().all(|n| n.effects.hammer_pull))
        .collect();
    assert_eq!(legato, [true, true, true, false]);
    assert!(rhythm(&s, 0).iter().all(|b| !b.slur), "no slur");
}

#[test]
fn tracks_are_named_by_number_or_name() {
    let s = song();
    assert_eq!(target::track(&s, &json!("rhythm")).unwrap(), 1);
    assert_eq!(target::track(&s, &json!(1)).unwrap(), 0);
    assert_eq!(target::track(&s, &json!("2")).unwrap(), 1);
    let why = target::track(&s, &json!("Bass")).unwrap_err();
    assert!(
        why.contains("\"Lead\"") && why.contains("\"Rhythm\""),
        "{why}"
    );
    assert!(target::track(&s, &json!(3)).is_err());
}

#[test]
fn track_properties_and_mixer() {
    let mut s = song();
    run(
        &mut s,
        "track",
        json!({"track": "Rhythm", "name": "Chug", "volume": 50, "pan": -100, "mute": true,
            "program": 30, "tuning": "E4 B3 G3 D3 A2 D2", "keep": "frets"}),
    );
    let t = &s.tracks[1];
    assert_eq!(t.name, "Chug");
    assert_eq!(t.instrument.midi_program, 30);
    assert!((t.mix.volume - 0.5).abs() < 1e-6 && t.mix.pan == -1.0 && t.mix.mute);
    assert_eq!(t.staves[0].tuning[5].0, 38);
    // The frets stayed: the low string's open notes are a D now.
    assert!(matches!(
        t.staves[0].bars[0].voices[0].beats[0].notes[0].place,
        NotePlace::Fretted { string: 6, fret: 0 }
    ));
    run(
        &mut s,
        "track",
        json!({"track": "Chug", "action": "move-up"}),
    );
    assert_eq!(s.tracks[0].name, "Chug");
    run(
        &mut s,
        "track",
        json!({"track": "Lead", "action": "delete"}),
    );
    assert_eq!(s.tracks.len(), 1);
    assert!(fails(&s, "track", json!({"action": "delete", "name": "x"})).contains("sets nothing"));
}

/// The instrument that plays a track, as the Track tab's Played by sets it
/// (#424): chosen by ids, one undoable change, and null for the first.
#[test]
fn the_instrument_that_plays_a_track_is_chosen_and_cleared() {
    let mut s = song();
    let chosen = oxiguitar_model::PlayedBy {
        plugin: "me.daw".into(),
        instrument: "midi-out".into(),
    };
    run(
        &mut s,
        "track",
        json!({"track": "Rhythm", "played_by": {"plugin": "me.daw", "instrument": "midi-out"}}),
    );
    assert_eq!(s.tracks[1].played_by, Some(chosen));
    assert_eq!(s.tracks[0].played_by, None);
    run(
        &mut s,
        "track",
        json!({"track": "Rhythm", "played_by": null}),
    );
    assert_eq!(s.tracks[1].played_by, None);
    for odd in [
        json!({"played_by": "midi-out"}),
        json!({"played_by": {"plugin": "me.daw"}}),
        json!({"played_by": {"plugin": "me.daw", "instrument": 3}}),
    ] {
        assert!(fails(&s, "track", odd).contains("\"played_by\" is"));
    }
}

#[test]
fn song_information() {
    let mut s = song();
    run(
        &mut s,
        "song",
        json!({"title": "Pedal", "artist": "Us", "notices": ["one", "two"]}),
    );
    assert_eq!(s.info.title, "Pedal");
    assert_eq!(s.info.artist, "Us");
    assert_eq!(s.info.notices, ["one", "two"]);
    assert!(fails(&s, "song", json!({"tittle": "x"})).contains("unknown option"));
}

#[test]
fn bar_values_go_where_people_put_them() {
    let mut s = song();
    run(
        &mut s,
        "bar",
        json!({"where": {"bars": [2, 3]}, "time": "3/4", "key": "E minor",
            "repeat_start": true, "repeat_end": 3, "section": "Verse", "alternate_endings": [1]}),
    );
    let m = &s.master_bars;
    assert_eq!(m[1].time_signature.numerator, 3);
    assert_eq!(m[1].key_signature.fifths, 1);
    assert!(m[1].repeat_start && !m[2].repeat_start);
    assert_eq!((m[1].repeat_end, m[2].repeat_end), (None, Some(3)));
    assert_eq!(m[1].marker.as_ref().map(|k| k.text.as_str()), Some("Verse"));
    assert_eq!((m[1].alternate_endings, m[2].alternate_endings), (1, 1));
    run(
        &mut s,
        "bar",
        json!({"action": "insert", "count": 2, "where": {"bars": 1}}),
    );
    assert_eq!(s.bar_count(), 6);
    run(
        &mut s,
        "bar",
        json!({"action": "delete", "where": {"bars": [1, 2]}}),
    );
    assert_eq!(s.bar_count(), 4);
    assert!(
        fails(
            &s,
            "bar",
            json!({"action": "delete", "where": {"bars": [1, 4]}})
        )
        .contains("at least one bar")
    );
}

#[test]
fn beats_text_chords_and_moves() {
    let mut s = song();
    run(
        &mut s,
        "beat",
        json!({"where": {"track": "Rhythm", "bars": 1, "beats": 1, "voice": 1}, "text": "chug", "chord": "Em"}),
    );
    let b = &rhythm(&s, 0)[0];
    assert_eq!(b.text, "chug");
    let chord = b.chord.and_then(|i| s.tracks[1].chords.get(i));
    assert_eq!(chord.map(|c| c.name.as_str()), Some("Em"));
    run(
        &mut s,
        "beat",
        json!({"action": "delete", "where": {"track": "Rhythm", "bars": 1, "beats": [1, 2], "voice": 1}}),
    );
    assert_eq!(rhythm(&s, 0).len(), 2);
}

#[test]
fn notes_change_and_go() {
    let mut s = song();
    let g = json!({"track": "Rhythm", "strings": [3]});
    run(
        &mut s,
        "note",
        json!({"where": g, "fret": 2, "left_finger": 2, "right_finger": "m"}),
    );
    let n = &rhythm(&s, 3)[1].notes;
    let g = n.iter().find(|n| n.string() == Some(3)).unwrap();
    assert!(matches!(g.place, NotePlace::Fretted { fret: 2, .. }));
    assert_eq!(
        (g.effects.left_finger, g.effects.right_finger),
        (Some(2), Some(2))
    );
    run(
        &mut s,
        "note",
        json!({"action": "delete", "where": {"track": "Rhythm", "strings": [3]}}),
    );
    assert!(rhythm(&s, 3).iter().all(|b| b.notes.len() == 1));
    run(
        &mut s,
        "note",
        json!({"where": {"track": "Rhythm", "bars": 1}, "bend": [[0, 0], [100, 2]]}),
    );
    assert_eq!(
        rhythm(&s, 0)[0].notes[0]
            .effects
            .bend
            .as_ref()
            .map(|b| b.points.len()),
        Some(2)
    );
}

#[test]
fn without_where_the_caret_is_the_place() {
    let mut s = song();
    let at = At {
        caret: Caret {
            track: 1,
            string: 6,
            ..Caret::at_start(&s, 1).unwrap()
        },
        selection: None,
    };
    run_at(&mut s, "palette", json!({"item": "accent"}), at);
    let accents: usize = (0..4)
        .flat_map(|bar| rhythm(&s, bar).iter())
        .flat_map(|b| b.notes.iter())
        .filter(|n| n.effects.accent.is_some())
        .count();
    assert_eq!(accents, 1);
}

#[test]
fn mistakes_are_sentences() {
    let s = song();
    for (id, options, says) in [
        ("palette", json!({"item": "palmmute"}), "no item"),
        (
            "palette",
            json!({"item": "accent", "where": {"track": "Bass"}}),
            "no track",
        ),
        (
            "palette",
            json!({"item": "accent", "where": {"bars": 9}}),
            "bars are 1 to 4",
        ),
        ("bar", json!({"time": "3/5"}), "no time signature"),
        ("bar", json!({"key": "H"}), "no key"),
        ("note", json!({"action": "add", "pitch": "Q4"}), "no pitch"),
        ("track", json!({"tuning": "E4 X"}), "no note"),
    ] {
        let why = fails(&s, id, options);
        assert!(why.contains(says), "{id}: {why}");
    }
}
