// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! Converting between the model and the score as it crosses the plugin
//! interface (`oxiguitar_plugin_api::score`), which holds the whole model
//! but what stays in the core: nothing is lost either way
//! (`tests/wire.rs` in oxiguitar-guitarpro checks this on every fixture).
//! Every struct is taken apart field by field (and every wire struct built
//! field by field), so a field added to either doesn't compile here until
//! someone decides how it crosses the interface.

use std::collections::BTreeMap;

use oxiguitar_plugin_api::score as w;

use crate::*;

/// The wire form of `score`, for a plugin. Indices that don't fit in 32
/// bits (no real score has 4 billion chord diagrams) become `u32::MAX`,
/// which points at nothing.
pub fn to_wire(score: &Score) -> w::Score {
    let Score {
        info,
        initial_tempo,
        tempo_label,
        master_bars,
        tracks,
        layout,
        // The colours Guitar Pro gives bars of each track stay in the core.
        track_bar_colors: _,
        plugins,
    } = score;
    w::Score {
        info: info_to(info),
        initial_tempo: *initial_tempo,
        tempo_label: tempo_label.clone(),
        master_bars: master_bars.iter().map(master_bar_to).collect(),
        tracks: tracks.iter().map(track_to).collect(),
        layout: layout.clone(),
        plugins: plugins.clone(),
    }
}

/// The model form of a score a plugin sent. Fails only on a fraction with
/// a zero denominator, or one too large to reduce; the caller should then
/// check the score's structure ([`Score::check_structure`]) too.
pub fn from_wire(score: w::Score) -> Result<Score, String> {
    let w::Score {
        info,
        initial_tempo,
        tempo_label,
        master_bars,
        tracks,
        layout,
        plugins,
    } = score;
    Ok(Score {
        info: info_from(info),
        initial_tempo,
        tempo_label,
        master_bars: master_bars
            .into_iter()
            .enumerate()
            .map(|(i, b)| master_bar_from(b).map_err(|e| format!("bar {}: {e}", i + 1)))
            .collect::<Result<_, _>>()?,
        tracks: tracks
            .into_iter()
            .enumerate()
            .map(|(i, t)| track_from(t).map_err(|e| format!("track {}: {e}", i + 1)))
            .collect::<Result<_, _>>()?,
        layout,
        track_bar_colors: BTreeMap::new(),
        plugins,
    })
}

/// One beat, its notes included: what a plugin that draws at it, or an
/// effect that follows it, is given without the whole score.
pub fn beat_to_wire(beat: &Beat) -> w::Beat {
    beat_to(beat)
}

/// Whether a beat carries a mark an effect that follows the score is told
/// of: notation beyond its notes or rest, or plugins' data or marks.
pub fn beat_is_marked(b: &Beat) -> bool {
    let plain = Beat {
        kind: b.kind,
        duration: b.duration.clone(),
        notes: Vec::new(),
        grace: b.grace,
        chord: b.chord,
        text: b.text.clone(),
        effects: BeatEffects {
            stroke: b.effects.stroke,
            pick_stroke: b.effects.pick_stroke,
            whammy: b.effects.whammy.clone(),
            technique: b.effects.technique,
            tremolo_picking: b.effects.tremolo_picking,
            dynamic: b.effects.dynamic,
            let_ring: b.effects.let_ring,
            ..BeatEffects::default()
        },
        ..Beat::default()
    };
    let mut b = b.clone();
    b.notes.clear();
    b != plain
}

fn info_to(i: &ScoreInfo) -> w::ScoreInfo {
    let ScoreInfo {
        title,
        subtitle,
        artist,
        album,
        words,
        music,
        copyright,
        transcriber,
        instructions,
        notices,
    } = i;
    w::ScoreInfo {
        title: title.clone(),
        subtitle: subtitle.clone(),
        artist: artist.clone(),
        album: album.clone(),
        words: words.clone(),
        music: music.clone(),
        copyright: copyright.clone(),
        transcriber: transcriber.clone(),
        instructions: instructions.clone(),
        notices: notices.clone(),
    }
}

fn info_from(i: w::ScoreInfo) -> ScoreInfo {
    let w::ScoreInfo {
        title,
        subtitle,
        artist,
        album,
        words,
        music,
        copyright,
        transcriber,
        instructions,
        notices,
    } = i;
    ScoreInfo {
        title,
        subtitle,
        artist,
        album,
        words,
        music,
        copyright,
        transcriber,
        instructions,
        notices,
    }
}

fn master_bar_to(b: &MasterBar) -> w::MasterBar {
    let MasterBar {
        time_signature,
        key_signature,
        repeat_start,
        repeat_end,
        alternate_endings,
        marker,
        double_bar,
        triplet_feel,
        tempo_changes,
        directions,
        free_time,
        fermatas,
        // Guitar Pro's bar colours stay in the core.
        bar_color: _,
        track_bar_color: _,
        plugins,
    } = b;
    w::MasterBar {
        time_signature: w::TimeSignature {
            numerator: time_signature.numerator,
            denominator: time_signature.denominator,
        },
        key_signature: w::KeySignature {
            fifths: key_signature.fifths,
            mode: match key_signature.mode {
                KeyMode::Major => w::KeyMode::Major,
                KeyMode::Minor => w::KeyMode::Minor,
            },
        },
        repeat_start: *repeat_start,
        repeat_end: *repeat_end,
        alternate_endings: *alternate_endings,
        marker: marker.as_ref().map(
            |Marker {
                 letter,
                 text,
                 color,
             }| w::Marker {
                letter: letter.clone(),
                text: text.clone(),
                color: color_to(*color),
            },
        ),
        double_bar: *double_bar,
        triplet_feel: match triplet_feel {
            TripletFeel::None => w::TripletFeel::None,
            TripletFeel::Triplet8th => w::TripletFeel::Triplet8th,
            TripletFeel::Triplet16th => w::TripletFeel::Triplet16th,
            TripletFeel::Dotted8th => w::TripletFeel::Dotted8th,
            TripletFeel::Dotted16th => w::TripletFeel::Dotted16th,
            TripletFeel::Scottish8th => w::TripletFeel::Scottish8th,
            TripletFeel::Scottish16th => w::TripletFeel::Scottish16th,
        },
        tempo_changes: tempo_changes
            .iter()
            .map(
                |TempoChange {
                     position,
                     bpm,
                     label,
                     linear,
                 }| w::TempoChange {
                    position: ratio_to(*position),
                    bpm: *bpm,
                    label: label.clone(),
                    linear: *linear,
                },
            )
            .collect(),
        directions: directions.iter().map(|&d| direction_to(d)).collect(),
        free_time: *free_time,
        fermatas: fermatas
            .iter()
            .map(
                |Fermata {
                     position,
                     kind,
                     length,
                 }| w::Fermata {
                    position: ratio_to(*position),
                    kind: match kind {
                        FermataKind::Short => w::FermataKind::Short,
                        FermataKind::Medium => w::FermataKind::Medium,
                        FermataKind::Long => w::FermataKind::Long,
                    },
                    length: *length,
                },
            )
            .collect(),
        plugins: plugins.clone(),
    }
}

fn master_bar_from(b: w::MasterBar) -> Result<MasterBar, String> {
    let w::MasterBar {
        time_signature,
        key_signature,
        repeat_start,
        repeat_end,
        alternate_endings,
        marker,
        double_bar,
        triplet_feel,
        tempo_changes,
        directions,
        free_time,
        fermatas,
        plugins,
    } = b;
    Ok(MasterBar {
        time_signature: TimeSignature {
            numerator: time_signature.numerator,
            denominator: time_signature.denominator,
        },
        key_signature: KeySignature {
            fifths: key_signature.fifths,
            mode: match key_signature.mode {
                w::KeyMode::Major => KeyMode::Major,
                w::KeyMode::Minor => KeyMode::Minor,
            },
        },
        repeat_start,
        repeat_end,
        alternate_endings,
        marker: marker.map(|m| Marker {
            letter: m.letter,
            text: m.text,
            color: color_from(m.color),
        }),
        double_bar,
        triplet_feel: match triplet_feel {
            w::TripletFeel::None => TripletFeel::None,
            w::TripletFeel::Triplet8th => TripletFeel::Triplet8th,
            w::TripletFeel::Triplet16th => TripletFeel::Triplet16th,
            w::TripletFeel::Dotted8th => TripletFeel::Dotted8th,
            w::TripletFeel::Dotted16th => TripletFeel::Dotted16th,
            w::TripletFeel::Scottish8th => TripletFeel::Scottish8th,
            w::TripletFeel::Scottish16th => TripletFeel::Scottish16th,
        },
        tempo_changes: tempo_changes
            .into_iter()
            .map(|t| {
                Ok(TempoChange {
                    position: ratio_from(t.position)?,
                    bpm: t.bpm,
                    label: t.label,
                    linear: t.linear,
                })
            })
            .collect::<Result<_, String>>()?,
        directions: directions.into_iter().map(direction_from).collect(),
        free_time,
        fermatas: fermatas
            .into_iter()
            .map(|f| {
                Ok(Fermata {
                    position: ratio_from(f.position)?,
                    kind: match f.kind {
                        w::FermataKind::Short => FermataKind::Short,
                        w::FermataKind::Medium => FermataKind::Medium,
                        w::FermataKind::Long => FermataKind::Long,
                    },
                    length: f.length,
                })
            })
            .collect::<Result<_, String>>()?,
        bar_color: None,
        track_bar_color: None,
        plugins,
    })
}

fn color_to(c: Color) -> w::Color {
    w::Color {
        r: c.r,
        g: c.g,
        b: c.b,
    }
}

fn color_from(c: w::Color) -> Color {
    Color {
        r: c.r,
        g: c.g,
        b: c.b,
    }
}

/// Pairs each model direction with its wire twin; one table for both ways.
macro_rules! directions {
    ($($name:ident),* $(,)?) => {
        fn direction_to(d: Direction) -> w::Direction {
            match d {
                $(Direction::$name => w::Direction::$name,)*
            }
        }

        fn direction_from(d: w::Direction) -> Direction {
            match d {
                $(w::Direction::$name => Direction::$name,)*
            }
        }
    };
}

directions!(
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
);

fn track_to(t: &Track) -> w::Track {
    let Track {
        name,
        short_name,
        color,
        instrument,
        mix,
        staves,
        chords,
        lyrics,
        // Plugins' settings for the track stay in the core: saved beside
        // the score (FILE.oxg), handed to a plugin only with its own
        // requests; the order of the track's effects too.
        plugins: _,
        effects: _,
        play_chords: _,
        layout,
        chords_from,
        chords_voice_index,
    } = t;
    let Instrument {
        midi_program,
        percussion,
    } = *instrument;
    let Mix {
        volume,
        pan,
        mute,
        solo,
    } = *mix;
    w::Track {
        name: name.clone(),
        short_name: short_name.clone(),
        color: color_to(*color),
        instrument: w::Instrument {
            midi_program,
            percussion,
        },
        mix: w::Mix {
            volume,
            pan,
            mute,
            solo,
        },
        staves: staves.iter().map(staff_to).collect(),
        chords: chords
            .iter()
            .map(
                |ChordDiagram {
                     name,
                     first_fret,
                     frets,
                 }| w::ChordDiagram {
                    name: name.clone(),
                    first_fret: *first_fret,
                    frets: frets.clone(),
                },
            )
            .collect(),
        lyrics: lyrics
            .iter()
            .map(|LyricLine { start_bar, text }| w::LyricLine {
                start_bar: index_to(*start_bar),
                text: text.clone(),
            })
            .collect(),
        layout: layout.clone(),
        chords_from: (*chords_from != usize::MAX).then(|| index_to(*chords_from)),
        chords_voice: (*chords_voice_index != usize::MAX).then(|| index_to(*chords_voice_index)),
    }
}

fn track_from(t: w::Track) -> Result<Track, String> {
    let w::Track {
        name,
        short_name,
        color,
        instrument,
        mix,
        staves,
        chords,
        lyrics,
        layout,
        chords_from,
        chords_voice,
    } = t;
    Ok(Track {
        name,
        short_name,
        color: color_from(color),
        instrument: Instrument {
            midi_program: instrument.midi_program,
            percussion: instrument.percussion,
        },
        mix: Mix {
            volume: mix.volume,
            pan: mix.pan,
            mute: mix.mute,
            solo: mix.solo,
        },
        staves: staves
            .into_iter()
            .map(staff_from)
            .collect::<Result<_, _>>()?,
        chords: chords
            .into_iter()
            .map(|c| ChordDiagram {
                name: c.name,
                first_fret: c.first_fret,
                frets: c.frets,
            })
            .collect(),
        lyrics: lyrics
            .into_iter()
            .map(|l| LyricLine {
                start_bar: index_from(l.start_bar),
                text: l.text,
            })
            .collect(),
        plugins: Default::default(),
        effects: Vec::new(),
        play_chords: false,
        layout,
        chords_from: chords_from.map_or(usize::MAX, index_from),
        chords_voice_index: chords_voice.map_or(usize::MAX, index_from),
    })
}

fn staff_to(s: &Staff) -> w::Staff {
    let Staff {
        tuning,
        capo,
        fret_count,
        transposition,
        show_standard,
        show_tablature,
        bars,
    } = s;
    w::Staff {
        tuning: tuning.iter().map(|p| w::Pitch(p.0)).collect(),
        capo: *capo,
        fret_count: *fret_count,
        transposition: *transposition,
        show_standard: *show_standard,
        show_tablature: *show_tablature,
        bars: bars.iter().map(bar_to).collect(),
    }
}

fn staff_from(s: w::Staff) -> Result<Staff, String> {
    let w::Staff {
        tuning,
        capo,
        fret_count,
        transposition,
        show_standard,
        show_tablature,
        bars,
    } = s;
    Ok(Staff {
        tuning: tuning.into_iter().map(|p| Pitch(p.0)).collect(),
        capo,
        fret_count,
        transposition,
        show_standard,
        show_tablature,
        bars: bars
            .into_iter()
            .enumerate()
            .map(|(i, b)| bar_from(b).map_err(|e| format!("bar {}: {e}", i + 1)))
            .collect::<Result<_, String>>()?,
    })
}

fn bar_to(b: &Bar) -> w::Bar {
    let Bar {
        clef,
        voices,
        simile,
        plugins,
    } = b;
    w::Bar {
        clef: clef_to(*clef),
        voices: voices
            .iter()
            .map(|Voice { beats }| w::Voice {
                beats: beats.iter().map(beat_to).collect(),
            })
            .collect(),
        simile: simile.map(|s| match s {
            Simile::Simple => w::Simile::Simple,
            Simile::FirstOfDouble => w::Simile::FirstOfDouble,
            Simile::SecondOfDouble => w::Simile::SecondOfDouble,
        }),
        plugins: plugins.clone(),
    }
}

fn bar_from(b: w::Bar) -> Result<Bar, String> {
    let w::Bar {
        clef,
        voices,
        simile,
        plugins,
    } = b;
    Ok(Bar {
        clef: clef_from(clef),
        voices: voices
            .into_iter()
            .map(|v| {
                Ok(Voice {
                    beats: v
                        .beats
                        .into_iter()
                        .map(beat_from)
                        .collect::<Result<_, String>>()?,
                })
            })
            .collect::<Result<_, String>>()?,
        simile: simile.map(|s| match s {
            w::Simile::Simple => Simile::Simple,
            w::Simile::FirstOfDouble => Simile::FirstOfDouble,
            w::Simile::SecondOfDouble => Simile::SecondOfDouble,
        }),
        plugins,
    })
}

fn clef_to(c: Clef) -> w::Clef {
    match c {
        Clef::Treble => w::Clef::Treble,
        Clef::Treble8vb => w::Clef::Treble8vb,
        Clef::Bass => w::Clef::Bass,
        Clef::Bass8vb => w::Clef::Bass8vb,
        Clef::Alto => w::Clef::Alto,
        Clef::Tenor => w::Clef::Tenor,
        Clef::Neutral => w::Clef::Neutral,
    }
}

fn clef_from(c: w::Clef) -> Clef {
    match c {
        w::Clef::Treble => Clef::Treble,
        w::Clef::Treble8vb => Clef::Treble8vb,
        w::Clef::Bass => Clef::Bass,
        w::Clef::Bass8vb => Clef::Bass8vb,
        w::Clef::Alto => Clef::Alto,
        w::Clef::Tenor => Clef::Tenor,
        w::Clef::Neutral => Clef::Neutral,
    }
}

fn beat_to(b: &Beat) -> w::Beat {
    let Beat {
        kind,
        duration,
        notes,
        grace,
        effects,
        chord,
        text,
        slur,
        hairpin,
        ottava,
        slash,
        beaming,
        tuplet_group,
        barre,
        plugins,
    } = b;
    let BeatEffects {
        stroke,
        pick_stroke,
        whammy,
        technique,
        fade,
        bridge_vibrato,
        tremolo_picking,
        dynamic,
        let_ring,
        pedal,
        wah,
        marks,
        arpeggio,
        rasgueado,
        golpe,
        pick_scrape,
        dead_slap,
    } = effects;
    w::Beat {
        kind: match kind {
            BeatKind::Notes => w::BeatKind::Notes,
            BeatKind::Rest => w::BeatKind::Rest,
            BeatKind::Empty => w::BeatKind::Empty,
        },
        duration: duration_to(duration),
        notes: notes.iter().map(note_to).collect(),
        grace: grace.map(|g| match g {
            GraceKind::BeforeBeat => w::GraceKind::BeforeBeat,
            GraceKind::OnBeat => w::GraceKind::OnBeat,
        }),
        effects: w::BeatEffects {
            stroke: stroke.map(|Stroke { direction, speed }| w::Stroke {
                direction: stroke_direction_to(direction),
                speed: value_to(speed),
            }),
            pick_stroke: pick_stroke.map(stroke_direction_to),
            whammy: whammy.as_ref().map(bend_to),
            technique: technique.map(|t| match t {
                BeatTechnique::Tap => w::BeatTechnique::Tap,
                BeatTechnique::Slap => w::BeatTechnique::Slap,
                BeatTechnique::Pop => w::BeatTechnique::Pop,
            }),
            fade: fade.map(|f| match f {
                Fade::In => w::Fade::In,
                Fade::Out => w::Fade::Out,
                Fade::Swell => w::Fade::Swell,
            }),
            bridge_vibrato: bridge_vibrato.map(vibrato_to),
            tremolo_picking: tremolo_picking.map(value_to),
            dynamic: dynamic.map(dynamic_to),
            let_ring: *let_ring,
            pedal: pedal.map(|p| match p {
                Pedal::Down => w::Pedal::Down,
                Pedal::Up => w::Pedal::Up,
            }),
            wah: wah.map(|x| match x {
                Wah::Open => w::Wah::Open,
                Wah::Closed => w::Wah::Closed,
            }),
            marks: marks.clone(),
            arpeggio: arpeggio.map(stroke_direction_to),
            rasgueado: rasgueado.and_then(|r| {
                RASGUEADOS
                    .iter()
                    .find(|(m, _)| *m == r)
                    .map(|(_, w)| *w)
            }),
            golpe: golpe.map(|g| match g {
                Golpe::Finger => w::Golpe::Finger,
                Golpe::Thumb => w::Golpe::Thumb,
            }),
            pick_scrape: pick_scrape.map(stroke_direction_to),
            dead_slap: *dead_slap,
        },
        chord: chord.map(index_to),
        text: text.clone(),
        slur: *slur,
        hairpin: hairpin.map(|h| match h {
            Hairpin::Crescendo => w::Hairpin::Crescendo,
            Hairpin::Decrescendo => w::Hairpin::Decrescendo,
        }),
        ottava: ottava.map(|o| match o {
            Ottava::Alta8 => w::Ottava::Alta8,
            Ottava::Bassa8 => w::Ottava::Bassa8,
            Ottava::Alta15 => w::Ottava::Alta15,
            Ottava::Bassa15 => w::Ottava::Bassa15,
        }),
        slash: *slash,
        beaming: match beaming {
            Beaming::Automatic => w::Beaming::Automatic,
            Beaming::Force => w::Beaming::Force,
            Beaming::Break => w::Beaming::Break,
            Beaming::BreakSecondary => w::Beaming::BreakSecondary,
        },
        tuplet_group: *tuplet_group,
        barre: barre.map(|Barre { fret, half }| w::Barre { fret, half }),
        plugins: plugins.clone(),
    }
}

fn beat_from(b: w::Beat) -> Result<Beat, String> {
    let w::Beat {
        kind,
        duration,
        notes,
        grace,
        effects,
        chord,
        text,
        slur,
        hairpin,
        ottava,
        slash,
        beaming,
        tuplet_group,
        barre,
        plugins,
    } = b;
    let w::BeatEffects {
        stroke,
        pick_stroke,
        whammy,
        technique,
        fade,
        bridge_vibrato,
        tremolo_picking,
        dynamic,
        let_ring,
        pedal,
        wah,
        marks,
        arpeggio,
        rasgueado,
        golpe,
        pick_scrape,
        dead_slap,
    } = effects;
    Ok(Beat {
        kind: match kind {
            w::BeatKind::Notes => BeatKind::Notes,
            w::BeatKind::Rest => BeatKind::Rest,
            w::BeatKind::Empty => BeatKind::Empty,
        },
        duration: duration_from(duration),
        notes: notes.into_iter().map(note_from).collect::<Result<_, _>>()?,
        grace: grace.map(|g| match g {
            w::GraceKind::BeforeBeat => GraceKind::BeforeBeat,
            w::GraceKind::OnBeat => GraceKind::OnBeat,
        }),
        effects: BeatEffects {
            stroke: stroke.map(|s| Stroke {
                direction: stroke_direction_from(s.direction),
                speed: value_from(s.speed),
            }),
            pick_stroke: pick_stroke.map(stroke_direction_from),
            whammy: whammy.map(bend_from).transpose()?,
            technique: technique.map(|t| match t {
                w::BeatTechnique::Tap => BeatTechnique::Tap,
                w::BeatTechnique::Slap => BeatTechnique::Slap,
                w::BeatTechnique::Pop => BeatTechnique::Pop,
            }),
            fade: fade.map(|f| match f {
                w::Fade::In => Fade::In,
                w::Fade::Out => Fade::Out,
                w::Fade::Swell => Fade::Swell,
            }),
            bridge_vibrato: bridge_vibrato.map(vibrato_from),
            tremolo_picking: tremolo_picking.map(value_from),
            dynamic: dynamic.map(dynamic_from),
            let_ring,
            pedal: pedal.map(|p| match p {
                w::Pedal::Down => Pedal::Down,
                w::Pedal::Up => Pedal::Up,
            }),
            wah: wah.map(|x| match x {
                w::Wah::Open => Wah::Open,
                w::Wah::Closed => Wah::Closed,
            }),
            // No more than the engraver draws; an empty mark is none.
            marks: marks
                .into_iter()
                .filter_map(|(plugin, text)| {
                    let text: String = text.chars().take(w::MARK_MAX).collect();
                    (!text.trim().is_empty()).then_some((plugin, text))
                })
                .collect(),
            arpeggio: arpeggio.map(stroke_direction_from),
            rasgueado: rasgueado.and_then(|r| {
                RASGUEADOS
                    .iter()
                    .find(|(_, w)| *w == r)
                    .map(|(m, _)| *m)
            }),
            golpe: golpe.map(|g| match g {
                w::Golpe::Finger => Golpe::Finger,
                w::Golpe::Thumb => Golpe::Thumb,
            }),
            pick_scrape: pick_scrape.map(stroke_direction_from),
            dead_slap,
        },
        chord: chord.map(index_from),
        text,
        slur,
        hairpin: hairpin.map(|h| match h {
            w::Hairpin::Crescendo => Hairpin::Crescendo,
            w::Hairpin::Decrescendo => Hairpin::Decrescendo,
        }),
        ottava: ottava.map(|o| match o {
            w::Ottava::Alta8 => Ottava::Alta8,
            w::Ottava::Bassa8 => Ottava::Bassa8,
            w::Ottava::Alta15 => Ottava::Alta15,
            w::Ottava::Bassa15 => Ottava::Bassa15,
        }),
        slash,
        beaming: match beaming {
            w::Beaming::Automatic => Beaming::Automatic,
            w::Beaming::Force => Beaming::Force,
            w::Beaming::Break => Beaming::Break,
            w::Beaming::BreakSecondary => Beaming::BreakSecondary,
        },
        tuplet_group,
        barre: barre.map(|w::Barre { fret, half }| Barre { fret, half }),
        plugins,
    })
}

fn vibrato_to(v: Vibrato) -> w::Vibrato {
    match v {
        Vibrato::Slight => w::Vibrato::Slight,
        Vibrato::Wide => w::Vibrato::Wide,
    }
}

fn vibrato_from(v: w::Vibrato) -> Vibrato {
    match v {
        w::Vibrato::Slight => Vibrato::Slight,
        w::Vibrato::Wide => Vibrato::Wide,
    }
}

fn stroke_direction_to(d: StrokeDirection) -> w::StrokeDirection {
    match d {
        StrokeDirection::Down => w::StrokeDirection::Down,
        StrokeDirection::Up => w::StrokeDirection::Up,
    }
}

fn stroke_direction_from(d: w::StrokeDirection) -> StrokeDirection {
    match d {
        w::StrokeDirection::Down => StrokeDirection::Down,
        w::StrokeDirection::Up => StrokeDirection::Up,
    }
}

fn value_to(v: NoteValue) -> w::NoteValue {
    match v {
        NoteValue::DoubleWhole => w::NoteValue::DoubleWhole,
        NoteValue::Whole => w::NoteValue::Whole,
        NoteValue::Half => w::NoteValue::Half,
        NoteValue::Quarter => w::NoteValue::Quarter,
        NoteValue::Eighth => w::NoteValue::Eighth,
        NoteValue::Sixteenth => w::NoteValue::Sixteenth,
        NoteValue::ThirtySecond => w::NoteValue::ThirtySecond,
        NoteValue::SixtyFourth => w::NoteValue::SixtyFourth,
        NoteValue::OneTwentyEighth => w::NoteValue::OneTwentyEighth,
        NoteValue::TwoFiftySixth => w::NoteValue::TwoFiftySixth,
    }
}

fn value_from(v: w::NoteValue) -> NoteValue {
    match v {
        w::NoteValue::DoubleWhole => NoteValue::DoubleWhole,
        w::NoteValue::Whole => NoteValue::Whole,
        w::NoteValue::Half => NoteValue::Half,
        w::NoteValue::Quarter => NoteValue::Quarter,
        w::NoteValue::Eighth => NoteValue::Eighth,
        w::NoteValue::Sixteenth => NoteValue::Sixteenth,
        w::NoteValue::ThirtySecond => NoteValue::ThirtySecond,
        w::NoteValue::SixtyFourth => NoteValue::SixtyFourth,
        w::NoteValue::OneTwentyEighth => NoteValue::OneTwentyEighth,
        w::NoteValue::TwoFiftySixth => NoteValue::TwoFiftySixth,
    }
}

fn duration_to(d: &Duration) -> w::Duration {
    let Duration {
        value,
        dots,
        tuplets,
    } = d;
    w::Duration {
        value: value_to(*value),
        dots: *dots,
        tuplets: tuplets
            .iter()
            .map(|&Tuplet { notes, in_time_of }| w::Tuplet { notes, in_time_of })
            .collect(),
    }
}

fn duration_from(d: w::Duration) -> Duration {
    Duration {
        value: value_from(d.value),
        dots: d.dots,
        tuplets: d
            .tuplets
            .into_iter()
            .map(|t| Tuplet {
                notes: t.notes,
                in_time_of: t.in_time_of,
            })
            .collect(),
    }
}

fn dynamic_to(d: Dynamic) -> w::Dynamic {
    match d {
        Dynamic::PPP => w::Dynamic::PPP,
        Dynamic::PP => w::Dynamic::PP,
        Dynamic::P => w::Dynamic::P,
        Dynamic::MP => w::Dynamic::MP,
        Dynamic::MF => w::Dynamic::MF,
        Dynamic::F => w::Dynamic::F,
        Dynamic::FF => w::Dynamic::FF,
        Dynamic::FFF => w::Dynamic::FFF,
    }
}

fn dynamic_from(d: w::Dynamic) -> Dynamic {
    match d {
        w::Dynamic::PPP => Dynamic::PPP,
        w::Dynamic::PP => Dynamic::PP,
        w::Dynamic::P => Dynamic::P,
        w::Dynamic::MP => Dynamic::MP,
        w::Dynamic::MF => Dynamic::MF,
        w::Dynamic::F => Dynamic::F,
        w::Dynamic::FF => Dynamic::FF,
        w::Dynamic::FFF => Dynamic::FFF,
    }
}

fn bend_to(Bend { points }: &Bend) -> w::Bend {
    w::Bend {
        points: points
            .iter()
            .map(|&BendPoint { offset, cents }| w::BendPoint {
                offset: ratio_to(offset),
                cents,
            })
            .collect(),
    }
}

fn bend_from(b: w::Bend) -> Result<Bend, String> {
    Ok(Bend {
        points: b
            .points
            .into_iter()
            .map(|p| {
                Ok(BendPoint {
                    offset: ratio_from(p.offset)?,
                    cents: p.cents,
                })
            })
            .collect::<Result<_, String>>()?,
    })
}

fn note_to(n: &Note) -> w::Note {
    let Note {
        place,
        tie,
        dynamic,
        effects,
        spelling,
        plugins,
    } = n;
    let NoteEffects {
        hammer_pull,
        slides,
        bend,
        harmonic,
        vibrato,
        palm_mute,
        let_ring,
        dead,
        ghost,
        accent,
        staccato,
        trill,
        tremolo_picking,
        left_finger,
        right_finger,
        left_hand_tap,
        ornament,
        string_number,
    } = effects;
    w::Note {
        place: match *place {
            NotePlace::Fretted { string, fret } => w::NotePlace::Fretted { string, fret },
            NotePlace::Pitched(p) => w::NotePlace::Pitched(w::Pitch(p.0)),
        },
        tie: *tie,
        dynamic: dynamic_to(*dynamic),
        effects: w::NoteEffects {
            hammer_pull: *hammer_pull,
            slides: slides
                .iter()
                .map(|s| match s {
                    Slide::Shift => w::Slide::Shift,
                    Slide::Legato => w::Slide::Legato,
                    Slide::InFromBelow => w::Slide::InFromBelow,
                    Slide::InFromAbove => w::Slide::InFromAbove,
                    Slide::OutDown => w::Slide::OutDown,
                    Slide::OutUp => w::Slide::OutUp,
                })
                .collect(),
            bend: bend.as_ref().map(bend_to),
            harmonic: harmonic.map(|h| match h {
                Harmonic::Natural => w::Harmonic::Natural,
                Harmonic::Artificial { semitones } => w::Harmonic::Artificial { semitones },
                Harmonic::Tapped { fret } => w::Harmonic::Tapped { fret },
                Harmonic::Pinch => w::Harmonic::Pinch,
                Harmonic::Semi => w::Harmonic::Semi,
                Harmonic::Feedback => w::Harmonic::Feedback,
            }),
            vibrato: vibrato.map(vibrato_to),
            palm_mute: *palm_mute,
            let_ring: *let_ring,
            dead: *dead,
            ghost: *ghost,
            accent: accent.map(|a| match a {
                Accent::Normal => w::Accent::Normal,
                Accent::Heavy => w::Accent::Heavy,
            }),
            staccato: *staccato,
            trill: trill.map(|Trill { fret, speed }| w::Trill {
                fret,
                speed: value_to(speed),
            }),
            tremolo_picking: tremolo_picking.map(value_to),
            left_finger: *left_finger,
            right_finger: *right_finger,
            left_hand_tap: *left_hand_tap,
            ornament: ornament.map(|o| match o {
                Ornament::UpperMordent => w::Ornament::UpperMordent,
                Ornament::LowerMordent => w::Ornament::LowerMordent,
                Ornament::Turn => w::Ornament::Turn,
                Ornament::InvertedTurn => w::Ornament::InvertedTurn,
            }),
            string_number: *string_number,
        },
        spelling: spelling.map(|Spelling { step, alter }| w::Spelling { step, alter }),
        plugins: plugins.clone(),
    }
}

fn note_from(n: w::Note) -> Result<Note, String> {
    let w::Note {
        place,
        tie,
        dynamic,
        effects,
        spelling,
        plugins,
    } = n;
    let w::NoteEffects {
        hammer_pull,
        slides,
        bend,
        harmonic,
        vibrato,
        palm_mute,
        let_ring,
        dead,
        ghost,
        accent,
        staccato,
        trill,
        tremolo_picking,
        left_finger,
        right_finger,
        left_hand_tap,
        ornament,
        string_number,
    } = effects;
    Ok(Note {
        place: match place {
            w::NotePlace::Fretted { string, fret } => NotePlace::Fretted { string, fret },
            w::NotePlace::Pitched(p) => NotePlace::Pitched(Pitch(p.0)),
        },
        tie,
        dynamic: dynamic_from(dynamic),
        effects: NoteEffects {
            hammer_pull,
            slides: slides
                .into_iter()
                .map(|s| match s {
                    w::Slide::Shift => Slide::Shift,
                    w::Slide::Legato => Slide::Legato,
                    w::Slide::InFromBelow => Slide::InFromBelow,
                    w::Slide::InFromAbove => Slide::InFromAbove,
                    w::Slide::OutDown => Slide::OutDown,
                    w::Slide::OutUp => Slide::OutUp,
                })
                .collect(),
            bend: bend.map(bend_from).transpose()?,
            harmonic: harmonic.map(|h| match h {
                w::Harmonic::Natural => Harmonic::Natural,
                w::Harmonic::Artificial { semitones } => Harmonic::Artificial { semitones },
                w::Harmonic::Tapped { fret } => Harmonic::Tapped { fret },
                w::Harmonic::Pinch => Harmonic::Pinch,
                w::Harmonic::Semi => Harmonic::Semi,
                w::Harmonic::Feedback => Harmonic::Feedback,
            }),
            vibrato: vibrato.map(vibrato_from),
            palm_mute,
            let_ring,
            dead,
            ghost,
            accent: accent.map(|a| match a {
                w::Accent::Normal => Accent::Normal,
                w::Accent::Heavy => Accent::Heavy,
            }),
            staccato,
            trill: trill.map(|t| Trill {
                fret: t.fret,
                speed: value_from(t.speed),
            }),
            tremolo_picking: tremolo_picking.map(value_from),
            left_finger,
            right_finger,
            left_hand_tap,
            ornament: ornament.map(|o| match o {
                w::Ornament::UpperMordent => Ornament::UpperMordent,
                w::Ornament::LowerMordent => Ornament::LowerMordent,
                w::Ornament::Turn => Ornament::Turn,
                w::Ornament::InvertedTurn => Ornament::InvertedTurn,
            }),
            string_number,
        },
        // A spelling the staff can't show is none.
        spelling: spelling
            .filter(|s| s.step < 7 && (-2..=2).contains(&s.alter))
            .map(|w::Spelling { step, alter }| Spelling { step, alter }),
        plugins,
    })
}

/// The two pairs of Rasgueado, model and wire, in the same order.
const RASGUEADOS: [(Rasgueado, w::Rasgueado); 18] = [
    (Rasgueado::Ii, w::Rasgueado::Ii),
    (Rasgueado::Mi, w::Rasgueado::Mi),
    (Rasgueado::MiiTriplet, w::Rasgueado::MiiTriplet),
    (Rasgueado::MiiAnapaest, w::Rasgueado::MiiAnapaest),
    (Rasgueado::PmpTriplet, w::Rasgueado::PmpTriplet),
    (Rasgueado::PmpAnapaest, w::Rasgueado::PmpAnapaest),
    (Rasgueado::PeiTriplet, w::Rasgueado::PeiTriplet),
    (Rasgueado::PeiAnapaest, w::Rasgueado::PeiAnapaest),
    (Rasgueado::PaiTriplet, w::Rasgueado::PaiTriplet),
    (Rasgueado::PaiAnapaest, w::Rasgueado::PaiAnapaest),
    (Rasgueado::AmiTriplet, w::Rasgueado::AmiTriplet),
    (Rasgueado::AmiAnapaest, w::Rasgueado::AmiAnapaest),
    (Rasgueado::Ppp, w::Rasgueado::Ppp),
    (Rasgueado::Amii, w::Rasgueado::Amii),
    (Rasgueado::Amip, w::Rasgueado::Amip),
    (Rasgueado::Eami, w::Rasgueado::Eami),
    (Rasgueado::Eamii, w::Rasgueado::Eamii),
    (Rasgueado::Peami, w::Rasgueado::Peami),
];

fn index_to(i: usize) -> u32 {
    u32::try_from(i).unwrap_or(u32::MAX)
}

fn index_from(i: u32) -> usize {
    usize::try_from(i).unwrap_or(usize::MAX)
}

fn ratio_to(r: Ratio) -> w::Ratio {
    w::Ratio {
        num: r.numer(),
        den: r.denom(),
    }
}

fn ratio_from(r: w::Ratio) -> Result<Ratio, String> {
    Ratio::new(r.num, r.den).ok_or_else(|| format!("{}/{} is not a valid fraction", r.num, r.den))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_zero_denominator_is_refused_and_fractions_are_reduced() {
        let mut score = Score::new();
        let mut bar = MasterBar::default();
        bar.tempo_changes.push(TempoChange {
            position: Ratio::new(1, 2).unwrap(),
            bpm: 90.0,
            label: String::new(),
            linear: false,
        });
        score.master_bars.push(bar);
        let mut wire = to_wire(&score);
        assert_eq!(from_wire(wire.clone()).unwrap(), score);
        wire.master_bars[0].tempo_changes[0].position = w::Ratio { num: 2, den: 4 };
        assert_eq!(
            from_wire(wire.clone()).unwrap(),
            score,
            "2/4 reduces to 1/2"
        );
        wire.master_bars[0].tempo_changes[0].position = w::Ratio { num: 1, den: 0 };
        assert_eq!(
            from_wire(wire).unwrap_err(),
            "bar 1: 1/0 is not a valid fraction"
        );
    }

    /// A score with every mark on it.
    fn marked() -> Score {
        let mut score = Score::new();
        score.layout = vec![4, 3];
        let mut bar = MasterBar::default();
        bar.free_time = true;
        bar.fermatas.push(Fermata {
            position: Ratio::new(1, 4).unwrap(),
            kind: FermataKind::Long,
            length: 0.5,
        });
        score.master_bars.push(bar);
        let mut staff = Staff::default();
        let mut note = Note::fretted(1, 3);
        note.effects.vibrato = Some(Vibrato::Wide);
        note.effects.ornament = Some(Ornament::InvertedTurn);
        note.effects.string_number = true;
        note.spelling = Some(Spelling { step: 1, alter: -2 });
        let mut beat = Beat {
            notes: vec![note],
            slur: true,
            hairpin: Some(Hairpin::Decrescendo),
            ottava: Some(Ottava::Bassa15),
            slash: true,
            beaming: Beaming::BreakSecondary,
            tuplet_group: true,
            barre: Some(Barre {
                fret: 5,
                half: true,
            }),
            ..Beat::default()
        };
        let fx = &mut beat.effects;
        fx.fade = Some(Fade::Swell);
        fx.bridge_vibrato = Some(Vibrato::Slight);
        fx.pedal = Some(Pedal::Up);
        fx.wah = Some(Wah::Closed);
        fx.arpeggio = Some(StrokeDirection::Up);
        fx.rasgueado = Some(Rasgueado::PeiAnapaest);
        fx.golpe = Some(Golpe::Thumb);
        fx.pick_scrape = Some(StrokeDirection::Down);
        fx.dead_slap = true;
        staff.bars.push(Bar {
            voices: vec![Voice { beats: vec![beat] }],
            simile: Some(Simile::SecondOfDouble),
            ..Bar::default()
        });
        score.tracks.push(Track {
            staves: vec![staff],
            layout: vec![2],
            chords_from: 0,
            ..Track::default()
        });
        score
    }

    #[test]
    fn every_mark_goes_through() {
        let score = marked();
        let wire = to_wire(&score);
        assert_eq!(from_wire(wire.clone()).unwrap(), score);
        // Through the wire encoding too.
        let bytes = oxiguitar_plugin_api::encode(&wire).unwrap();
        let back: w::Score = oxiguitar_plugin_api::decode(&bytes).unwrap();
        assert_eq!(from_wire(back).unwrap(), score);
    }

    #[test]
    fn what_plugins_keep_anywhere_goes_through_and_back_to_its_place() {
        let mut score = marked();
        let data = |n: u8| format!(r#"{{"n":{n}}}"#);
        score.plugins.insert("me.song".into(), data(1));
        score.master_bars[0]
            .plugins
            .insert("me.bars".into(), data(2));
        let bar = &mut score.tracks[0].staves[0].bars[0];
        bar.plugins.insert("me.bar".into(), data(3));
        let note = &mut bar.voices[0].beats[0].notes[0];
        note.plugins.insert("me.note".into(), data(4));
        let wire = to_wire(&score);
        assert_eq!(wire.plugins["me.song"], data(1));
        assert_eq!(wire.master_bars[0].plugins["me.bars"], data(2));
        let wbar = &wire.tracks[0].staves[0].bars[0];
        assert_eq!(wbar.plugins["me.bar"], data(3));
        assert_eq!(wbar.voices[0].beats[0].notes[0].plugins["me.note"], data(4));
        assert_eq!(from_wire(wire.clone()).unwrap(), score);
        // Format plugins never get it.
        let mut w = wire.clone();
        w.drop_plugin_data();
        let back = from_wire(w).unwrap();
        assert!(back.plugins.is_empty());
        assert!(back.master_bars[0].plugins.is_empty());
        let bar = &back.tracks[0].staves[0].bars[0];
        assert!(bar.plugins.is_empty());
        assert!(bar.voices[0].beats[0].notes[0].plugins.is_empty());
        // A track lists every place, and each goes back where it was.
        let kept = score.tracks[0].kept();
        let places: Vec<&[usize]> = kept.iter().map(|(at, _)| at.as_slice()).collect();
        assert_eq!(places, [&[0, 0][..], &[0, 0, 0, 0, 0][..]]);
        let mut empty = marked();
        for (at, k) in kept {
            assert!(empty.tracks[0].keep(&at, k));
        }
        assert_eq!(empty.tracks[0], score.tracks[0]);
        // A place no longer there takes nothing.
        let k = crate::Kept::default();
        for at in [
            &[9, 0][..],
            &[0, 99],
            &[0, 0, 0, 0, 99],
            &[0],
            &[0, 0, 0, 0, 0, 0],
        ] {
            assert!(!empty.tracks[0].keep(at, k.clone()), "{at:?}");
        }
    }

    #[test]
    fn what_plugins_keep_on_a_beat_goes_through() {
        let mut score = marked();
        let beat = &mut score.tracks[0].staves[0].bars[0].voices[0].beats[0];
        beat.plugins.insert("me.pedal".into(), r#"{"q":6}"#.into());
        beat.effects.marks.insert("me.pedal".into(), "wah".into());
        let wire = to_wire(&score);
        let wbeat = &wire.tracks[0].staves[0].bars[0].voices[0].beats[0];
        assert_eq!(wbeat.plugins["me.pedal"], r#"{"q":6}"#);
        assert_eq!(wbeat.effects.marks["me.pedal"], "wah");
        assert_eq!(from_wire(wire.clone()).unwrap(), score);
        // A mark longer than the engraver draws is cut; an empty one is
        // none.
        let mut long = wire.clone();
        let marks = &mut long.tracks[0].staves[0].bars[0].voices[0].beats[0]
            .effects
            .marks;
        marks.insert("me.pedal".into(), "x".repeat(w::MARK_MAX + 5));
        marks.insert("me.other".into(), "  ".into());
        let read = from_wire(long).unwrap();
        let marks = &read.tracks[0].staves[0].bars[0].voices[0].beats[0]
            .effects
            .marks;
        assert_eq!(marks.len(), 1);
        assert_eq!(marks["me.pedal"].chars().count(), w::MARK_MAX);
    }

    #[test]
    fn a_beat_with_marks_is_told_apart_from_a_plain_one() {
        let mut beat = Beat::default();
        beat.notes.push(Note::fretted(1, 0));
        beat.effects.let_ring = true;
        assert!(!beat_is_marked(&beat));
        for mark in [
            |b: &mut Beat| b.effects.wah = Some(Wah::Open),
            |b: &mut Beat| b.slur = true,
            |b: &mut Beat| {
                b.plugins.insert("me.x".into(), "{}".into());
            },
            |b: &mut Beat| {
                b.effects.marks.insert("me.x".into(), "x".into());
            },
        ] {
            let mut marked = beat.clone();
            mark(&mut marked);
            assert!(beat_is_marked(&marked));
        }
    }
}
