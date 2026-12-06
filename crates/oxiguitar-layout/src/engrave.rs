// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! Drawing one system: staves, clefs, signatures, notes, rests, beams,
//! tablature, bar lines and the marks above the staff (NOT-1 to NOT-3).
//!
//! Marks above the staff go on lines of their own (volta brackets, chord
//! names, text, tempo, sections), each line only as tall as needed and only
//! present when the system uses it, so they never overlap the notes or one
//! another (VIEW-7).

use std::collections::{BTreeSet, HashMap};

use oxiguitar_display::{DisplayList, Item, Paint, Path, Point, Rect};
use oxiguitar_model::{
    BeatKind, Clef, Color, Direction, DirectionSign, DirectionWord, GraceKind, NoteValue, Ratio,
    Score, Tuplet,
};

use crate::draw::{G, Painter, accidental_glyph, glyphs};
use crate::effects;
use crate::grid::BarGrid;
use crate::hits::{BarHits, BeatHit, StaffHits, SystemHits};
use crate::pitch::key_signature_steps;
use crate::plan::{
    BarPlan, BeatInfo, GRACE_SCALE, Lanes, chord_name_size, grace_step, notehead, rest_glyph,
    voice_stems_up,
};
use crate::rhythm::beam_count;
use crate::system::{
    Plans, SystemSpec, TAB_GAP, View, bar_prefix, bar_suffix, track_name_size, track_names,
};
use crate::text::{Align, PageField, STANDARD_STAFF_SPACE, TextStyle};
use crate::{BarNumbers, Options};

/// Length of rhythm stems below a tab staff, in staff spaces from its
/// bottom line.
const TAB_RHYTHM: f32 = 3.0;

/// A system drawn at the origin: x from the left margin, y from its top.
pub(crate) struct DrawnSystem {
    pub(crate) list: DisplayList,
    pub(crate) height: f32,
    /// Where its staves, bars and beats are, from its origin.
    pub(crate) hits: SystemHits,
}

/// Where one bar sits in its system.
struct BarX {
    /// Index of the bar in the score.
    index: usize,
    /// The bar's left edge (the previous bar line).
    start: f32,
    /// Where the notes begin, after any signature or repeat sign.
    notes: f32,
    /// x of each column of the bar's grid.
    cols: Vec<f32>,
    /// The bar line.
    end: f32,
}

impl BarX {
    /// Where `pos` whole notes from the bar's start fall, between its
    /// columns in proportion to their onsets (as the cursor moves), and
    /// towards the bar line after the last one; `length` is the bar's.
    fn x_at(&self, grid: &BarGrid, length: Ratio, pos: f64) -> f32 {
        let onsets: Vec<f64> = grid.cols.iter().map(|c| c.onset.to_f64()).collect();
        let i = onsets.partition_point(|o| *o <= pos);
        let Some(k) = i.checked_sub(1) else {
            return self.cols.first().copied().unwrap_or(self.notes);
        };
        let (o0, x0) = (onsets[k], self.cols.get(k).copied().unwrap_or(self.notes));
        let (o1, x1) = match (onsets.get(k + 1), self.cols.get(k + 1)) {
            (Some(o), Some(x)) => (*o, *x),
            _ => (length.to_f64().max(o0), self.end),
        };
        if o1 <= o0 {
            return x0;
        }
        let t = ((pos - o0) / (o1 - o0)).clamp(0.0, 1.0) as f32;
        x0 + t * (x1 - x0)
    }

    fn x_of(&self, grid: &BarGrid, onset: Ratio) -> f32 {
        self.cols
            .get(grid.index_of(onset))
            .copied()
            .unwrap_or(self.notes)
    }
}

/// Baselines of the lines of marks above a view's top staff.
#[derive(Default)]
pub(crate) struct Lines {
    /// Fermatas.
    pub(crate) fermata: Option<f32>,
    /// Ottava lines.
    pub(crate) ottava: Option<f32>,
    /// Extended barres.
    pub(crate) barre: Option<f32>,
    ending: Option<f32>,
    chord: Option<f32>,
    text: Option<f32>,
    direction: Option<f32>,
    tempo: Option<f32>,
    marker: Option<f32>,
}

/// Where one view sits in its system.
pub(crate) struct Band {
    /// Top line of the standard staff.
    pub(crate) std_top: Option<f32>,
    /// Top line (string 1) of the tablature.
    pub(crate) tab_top: Option<f32>,
    /// Top and bottom lines of the band's staves.
    pub(crate) top: f32,
    pub(crate) bottom: f32,
    pub(crate) lines: Lines,
    /// Effect lanes, nearest the staff first.
    pub(crate) lanes: Vec<LanePos>,
    /// Baseline of the dynamics (and hairpins) under the staff.
    pub(crate) dynamics: Option<f32>,
    /// Baseline of the sustain pedal's marks, under the dynamics.
    pub(crate) pedal: Option<f32>,
    /// Baselines of the lyric lines, by line number.
    pub(crate) lyrics: Vec<f32>,
    /// Where the first lyric line's baseline is, or would be.
    lyric_first: f32,
}

/// The kinds of effect lane, nearest the staff first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lane {
    Hp,
    Bend,
    Vibrato,
    Trill,
    PalmMute,
    LetRing,
    Harmonic,
    Technique,
    Whammy,
    /// Others' drawings (plugins'), outermost.
    Drawn,
}

/// One effect lane: its kind, its top and its baseline.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LanePos {
    pub(crate) lane: Lane,
    pub(crate) top: f32,
    pub(crate) base: f32,
}

impl Band {
    pub(crate) fn lane(&self, lane: Lane) -> Option<LanePos> {
        self.lanes.iter().copied().find(|l| l.lane == lane)
    }
}

/// The lanes present in a system and their heights, in staff spaces,
/// nearest the staff first. The H/P lane leaves room under its letters for
/// the arcs over the top string's numbers.
fn lane_list(l: Lanes, tab: bool) -> Vec<(Lane, f32)> {
    [
        (Lane::Hp, tab && l.hp, 2.6),
        (Lane::Bend, tab && l.bend, 3.6),
        (Lane::Whammy, tab && l.whammy, 3.4),
        (Lane::Vibrato, l.vibrato, 1.4),
        (Lane::Trill, l.trill, 2.0),
        (Lane::PalmMute, l.palm_mute, 1.8),
        (Lane::LetRing, l.let_ring, 1.8),
        (Lane::Harmonic, l.harmonic, 1.8),
        (Lane::Technique, l.technique, 2.0),
        (Lane::Drawn, l.drawn > 0, f32::from(l.drawn) / 10.0),
    ]
    .into_iter()
    .filter(|(_, present, _)| *present)
    .map(|(lane, _, h)| (lane, h))
    .collect()
}

/// Staff geometry: y of a staff step on a standard staff whose top line is
/// at `top`.
fn step_y(top: f32, sp: f32, step: i32) -> f32 {
    top + 4.0 * sp - step as f32 * sp / 2.0
}

/// How much the section names' size, given at the standard staff, is scaled
/// for a staff space of `sp` points.
fn section_scale(sp: f32) -> f32 {
    sp / STANDARD_STAFF_SPACE
}

/// Draws one system.
pub(crate) fn system(
    score: &Score,
    views: &[View],
    plans: &Plans,
    spec: &SystemSpec,
    p: &Painter<'_>,
    options: &Options,
) -> DrawnSystem {
    let Options {
        ref marked,
        active_voice,
        design,
        bar_colour_global,
        bar_numbers,
        ..
    } = *options;
    let sp = p.sp;
    let tg = TAB_GAP * sp;

    // Horizontal: bars one after another after the system prefix.
    let mut bars = Vec::new();
    let mut x = spec.prefix;
    for (k, i) in (spec.first..spec.end).enumerate() {
        let pre = bar_prefix(score, p, i, k == 0);
        let extra = spec.extra.get(k).copied().unwrap_or(0.0);
        let (cols, w) = plans
            .grids
            .get(i)
            .map_or((Vec::new(), 4.0 * sp), |g| g.place(extra));
        let notes = x + pre;
        let end = notes + w + bar_suffix(score, p, i);
        bars.push(BarX {
            index: i,
            start: x,
            notes,
            cols: cols.iter().map(|c| notes + c).collect(),
            end,
        });
        x = end;
    }
    let last_bar_end = x;
    let right = x + spec.courtesy;

    // Vertical: each view's marks, staff and tablature, top to bottom.
    let range = spec.first..spec.end;
    let mbs = score.master_bars.get(range.clone()).unwrap_or_default();
    let has_endings = mbs
        .iter()
        .any(|mb| mb.alternate_endings != 0 || mb.repeat_end.is_some_and(|n| n > 2));
    let has_tempo = spec.first == 0 || mbs.iter().any(|mb| !mb.tempo_changes.is_empty());
    let sections = p.page_text.get(PageField::Sections);
    let has_marker = sections.shown && mbs.iter().any(|mb| mb.marker.is_some());
    // The sections' lane: the names' size and 1.4 staff spaces (3.6 at the
    // standard size).
    let marker_height = sections.size * section_scale(sp) + 1.4 * sp;
    let has_direction = mbs.iter().any(|mb| !mb.directions.is_empty());
    let mut bands = Vec::new();
    let mut cursor = 0.0;
    for (vi, v) in views.iter().enumerate() {
        let vplans = plans
            .bars
            .get(vi)
            .and_then(|b| b.get(range.clone()))
            .unwrap_or_default();
        let high = vplans.iter().map(|b| b.high).max().unwrap_or(8);
        let low = vplans.iter().map(|b| b.low).min().unwrap_or(0);
        let chords = vplans.iter().any(|b| b.has_chords);
        let text = vplans.iter().any(|b| b.has_text);
        let any_beat = |f: &dyn Fn(&BeatInfo) -> bool| {
            vplans
                .iter()
                .filter(|b| b.simile.is_none())
                .any(|b| b.voices.iter().flatten().any(f))
        };
        let fermatas = any_beat(&|b| b.fermata.is_some());
        let ottavas = any_beat(&|b| b.ottava.is_some());
        let barres = any_beat(&|b| b.barre.is_some());
        let first = vi == 0;
        // Tab-only views draw rhythm: voices 1 and 3 above the tab, 2 and 4
        // below, so marks above start beyond the upward stems.
        let tab_rhythm = v.show_tab && !v.show_std;
        let voices_up = tab_rhythm
            && vplans
                .iter()
                .any(|b| shown_voices(b).into_iter().any(voice_stems_up));
        let voices_down = tab_rhythm
            && vplans
                .iter()
                .any(|b| shown_voices(b).into_iter().any(|vi| !voice_stems_up(vi)));
        let lanes_used = vplans
            .iter()
            .map(|b| b.lanes)
            .fold(Lanes::default(), Lanes::or);
        let lane_kinds = lane_list(lanes_used, v.show_tab);
        let lanes_height: f32 = lane_kinds.iter().map(|(_, h)| h * sp).sum();
        let has_dynamics = any_beat(&|bt| bt.show_dynamic.is_some() || bt.hairpin.is_some());
        let has_pedal = any_beat(&|bt| bt.effects.pedal.is_some());
        let lyric_lines = vplans
            .iter()
            .flat_map(|b| b.voices.iter().flatten())
            .flat_map(|bt| bt.lyrics.iter().map(|(l, _)| l + 1))
            .max()
            .unwrap_or(0);
        // Lanes above the tab when there is one, otherwise above the staff.
        let lanes_on_top = !v.show_std || !v.show_tab;
        let mut stack = if v.show_std {
            ((high - 8).max(0) as f32) * sp / 2.0 + sp
        } else if voices_up {
            TAB_RHYTHM * sp + 2.0 * sp
        } else {
            sp
        };
        if first {
            stack = stack.max(2.5 * sp);
        }
        let lanes_from = stack;
        if lanes_on_top {
            stack += lanes_height;
        }
        // Baselines measured upwards from the top staff line.
        let mut line = |present: bool, height: f32| -> Option<f32> {
            present.then(|| {
                let base = stack + 0.6 * sp;
                stack += height;
                base
            })
        };
        let fermata = line(fermatas, 2.4 * sp);
        let ottava = line(ottavas, 2.4 * sp);
        let barre = line(barres, 2.4 * sp);
        let ending = line(first && has_endings, 2.6 * sp);
        let chord = line(chords, 2.8 * sp);
        let text = line(text, 2.4 * sp);
        let direction = line(first && has_direction, 3.2 * sp);
        let tempo = line(first && has_tempo, 3.2 * sp);
        let marker = line(first && has_marker, marker_height);
        let top = cursor + stack;
        let up = |o: Option<f32>| o.map(|d| top - d);
        let lines = Lines {
            fermata: up(fermata),
            ottava: up(ottava),
            barre: up(barre),
            ending: up(ending),
            chord: up(chord),
            text: up(text),
            direction: up(direction),
            tempo: up(tempo),
            marker: up(marker),
        };
        let below_std = ((-low).max(0) as f32) * sp / 2.0;
        let std_top = v.show_std.then_some(top);
        // Under the staff (or under the tab and its rhythm): dynamics, then
        // lyrics.
        let under_lines = |from: f32| -> (Option<f32>, Option<f32>, Vec<f32>, f32, f32) {
            let mut y = from;
            let dynamics = has_dynamics.then(|| {
                y += 2.6 * sp;
                y - 0.6 * sp
            });
            let pedal = has_pedal.then(|| {
                y += 2.4 * sp;
                y - 0.6 * sp
            });
            let first = y + 2.4 * sp - 0.5 * sp;
            let lyrics = (0..lyric_lines)
                .map(|_| {
                    y += 2.4 * sp;
                    y - 0.5 * sp
                })
                .collect();
            (dynamics, pedal, lyrics, y, first)
        };
        let std_bottom = top + 4.0 * sp + below_std;
        let (mut dynamics, mut pedal, mut lyrics, after_std, mut lyric_first) = if v.show_std {
            under_lines(std_bottom)
        } else {
            (None, None, Vec::new(), std_bottom, std_bottom)
        };
        let tab_top = v.show_tab.then_some(if v.show_std {
            after_std + 2.0 * sp + lanes_height
        } else {
            top
        });
        let strings = v.strings.max(1);
        let bottom = match tab_top {
            Some(t) => t + (strings - 1) as f32 * tg,
            None => top + 4.0 * sp,
        };
        // Effect lanes upwards from the tab, or from the top staff line.
        let mut lanes = Vec::new();
        let mut y = match tab_top {
            Some(t) if v.show_std => t,
            _ => top - lanes_from,
        };
        for (lane, h) in &lane_kinds {
            let lift = if *lane == Lane::Hp { 1.3 } else { 0.45 };
            let base = y - lift * sp;
            y -= h * sp;
            lanes.push(LanePos {
                lane: *lane,
                top: y,
                base,
            });
        }
        let mut after = if tab_top.is_some() {
            if voices_down {
                TAB_RHYTHM * sp + 2.5 * sp
            } else {
                1.5 * sp
            }
        } else {
            after_std - bottom + 1.5 * sp
        };
        if !v.show_std {
            let (d, ped, l, end, first) = under_lines(bottom + after - 1.0 * sp);
            dynamics = d;
            pedal = ped;
            lyrics = l;
            lyric_first = first;
            after = end - bottom + 1.0 * sp;
        }
        bands.push(Band {
            std_top,
            tab_top,
            top,
            bottom,
            lines,
            lanes,
            dynamics,
            pedal,
            lyrics,
            lyric_first,
        });
        cursor = bottom + after + 2.5 * sp;
    }
    let height = (cursor - 2.5 * sp).max(0.0);

    let mut list = DisplayList::new(right, height);
    // Bars that don't add up (`Options::marked`), laid under everything
    // else so the notation stays readable on them.
    for (v, band) in views.iter().zip(&bands) {
        for bx in &bars {
            if marked.contains(&(v.track, v.staff, bx.index)) {
                let top = band.std_top.or(band.tab_top).unwrap_or(band.top) - sp;
                list.push(Item::Rect {
                    rect: Rect::new(bx.start, top, bx.end - bx.start, band.bottom + sp - top),
                    paint: Paint::Warning,
                });
            }
        }
    }
    let mut hits = system_hits(score, views, plans, &bands, &bars, p, height);
    // Where each bar's time signature is drawn, for the editor.
    let mut times: HashMap<usize, (f32, f32)> = HashMap::new();
    let mut ties: HashMap<(usize, usize, u8), (f32, f32)> = HashMap::new();
    for (vi, (v, band)) in views.iter().zip(&bands).enumerate() {
        let vplans = plans.bars.get(vi);
        let plan_of = |i: usize| vplans.and_then(|b| b.get(i));
        let clef = plan_of(spec.first).map_or(Clef::Treble8vb, |b| b.clef);
        let fifths = score
            .master_bars
            .get(spec.first)
            .map_or(0, |mb| mb.key_signature.fifths);
        let ctx = Ctx {
            p,
            score,
            band,
            view: v,
            tg,
            right,
            active_voice,
        };
        // Staff lines are drawn per-bar below so they pick up the bar colour.
        ctx.clefs_and_key(&mut list, spec.indent, clef, fifths);
        // The first system's first bar is numbered only when every bar is.
        let numbered = match bar_numbers {
            BarNumbers::All => true,
            BarNumbers::FirstOfRow => spec.index > 0,
            BarNumbers::None => false,
        };
        if vi == 0 && (numbered || design) {
            let mut label = if numbered {
                (spec.first + 1).to_string()
            } else {
                String::new()
            };
            let mut paint = Paint::Muted;
            if design {
                // Design Mode: how many bars the system holds, red where
                // it couldn't hold the bars set for it.
                let bars = spec.end - spec.first;
                if !label.is_empty() {
                    label.push_str(" · ");
                }
                label.push_str(&format!(
                    "{bars} {}",
                    if bars == 1 { "bar" } else { "bars" }
                ));
                if spec.stored == Some(false) {
                    paint = Paint::Warning;
                }
            }
            p.text(
                &mut list,
                &label,
                1.6 * sp,
                spec.indent,
                band.top - 2.0 * sp,
                paint,
            );
        }
        // Every bar after the system's first, at its bar line.
        if vi == 0 && bar_numbers == BarNumbers::All {
            for bx in bars.iter().skip(1) {
                p.text(
                    &mut list,
                    &(bx.index + 1).to_string(),
                    1.6 * sp,
                    bx.start,
                    band.top - 2.0 * sp,
                    Paint::Muted,
                );
            }
        }
        // Draw staff lines once at system level so they span the full
        // system width. Bar colour is applied to bar elements below.
        ctx.staff_lines(&mut list, spec.indent, right, Paint::Ink);
        for (k, bx) in bars.iter().enumerate() {
            let Some(plan) = plan_of(bx.index) else {
                continue;
            };
            let Some(grid) = plans.grids.get(bx.index) else {
                continue;
            };
            // Resolve this bar's colour and draw bar elements.
            // mute_from converts both Ink and Custom→Muted, so custom
            // colours can be muted. Only use Paint::Custom when the user
            // explicitly selected a swatch; otherwise keep Paint::Ink so
            // the default bar colour doesn't change and golden images stay
            // aligned with the theme.
            //
            // `bar_colour_global` controls which source to read for the
            // resolved colour: when true (`SetBarColor`), read
            // `master_bar.bar_color` (all tracks); when false
            // (`SetTrackBarColor`), read `track_bar_colors` for the
            // current view's track only.
            let system_colour = Color::default();
            let has_custom = if bar_colour_global {
                score
                    .master_bars
                    .get(bx.index)
                    .is_some_and(|mb| mb.bar_color.is_some())
            } else {
                score
                    .track_bar_colors
                    .get(&v.track)
                    .is_some_and(|t| t.get(bx.index).is_some_and(|c| c.is_some()))
            };
            let resolved = if has_custom {
                if bar_colour_global {
                    score
                        .master_bars
                        .get(bx.index)
                        .and_then(|mb| mb.bar_color)
                        .unwrap_or(system_colour)
                } else {
                    score
                        .track_bar_colors
                        .get(&v.track)
                        .and_then(|t| t.get(bx.index))
                        .copied()
                        .flatten()
                        .unwrap_or(system_colour)
                }
            } else {
                system_colour
            };
            let paint = if has_custom {
                Paint::Custom(oxiguitar_display::Rgba::rgb(
                    resolved.r, resolved.g, resolved.b,
                ))
            } else {
                Paint::Ink
            };
            if let Some(range) = ctx.bar_start(&mut list, bx, k == 0, plan.clef, paint) {
                times.insert(bx.index, range);
            }
            if let Some(kind) = plan.simile {
                ctx.simile(&mut list, kind, bx, paint);
            } else {
                if let Some(top) = band.std_top {
                    ctx.std_bar(&mut list, plan, grid, bx, top, vi, &mut ties, paint);
                }
                if let Some(top) = band.tab_top {
                    ctx.tab_bar(&mut list, plan, grid, bx, top, paint);
                    if band.std_top.is_none() {
                        ctx.tab_rhythm(&mut list, plan, grid, bx, top, paint);
                    }
                }
            }
            ctx.bar_end(&mut list, bx, paint);
            ctx.marks(&mut list, plan, grid, bx, vi == 0, paint);
        }
        if spec.courtesy > 0.0 {
            let clef = plan_of(spec.end.saturating_sub(1)).map_or(Clef::Treble8vb, |b| b.clef);
            ctx.courtesy(&mut list, last_bar_end, spec.end, clef);
        }
        // Effects, once every bar of the view is placed.
        let mut marks = Vec::new();
        for bx in &bars {
            let (Some(plan), Some(grid)) = (plan_of(bx.index), plans.grids.get(bx.index)) else {
                continue;
            };
            // A simile bar shows its sign, not its music's marks.
            if plan.simile.is_some() {
                continue;
            }
            for (voice, beats) in plan.voices.iter().enumerate() {
                for b in beats {
                    let Some(onset) = b.onset else { continue };
                    if b.kind == BeatKind::Empty {
                        continue;
                    }
                    let ci = grid.index_of(onset);
                    let x = bx.cols.get(ci).copied().unwrap_or(bx.notes);
                    let next_x = bx.cols.get(ci + 1).copied().unwrap_or(bx.end);
                    marks.push(effects::Mark {
                        voice,
                        x,
                        next_x,
                        beat: b,
                    });
                }
            }
        }
        let geometry = effects::Geometry { band, tg, right };
        let mut started = Vec::new();
        effects::draw(
            p,
            &mut list,
            &marks,
            &geometry,
            &mut hits.drawn,
            &mut started,
        );
        // Others' runs: each piece of one that crosses this system.
        if let (Some(lane), Some(runs), Some(first), Some(last)) = (
            band.lane(Lane::Drawn),
            plans.runs.get(vi),
            bars.first(),
            bars.last(),
        ) {
            for r in runs {
                if r.at.bar > last.index || r.run.to_bar < first.index {
                    continue;
                }
                let x0 = if r.at.bar >= first.index {
                    // Starts here: from its box, if it was drawn.
                    match started.iter().find(|s| s.at == r.at && s.rank == r.rank) {
                        Some(s) => s.x,
                        None => continue,
                    }
                } else {
                    first.notes - 0.5 * sp
                };
                let ends = r.run.to_bar <= last.index;
                let x1 = if ends {
                    let Some(bx) = bars.iter().find(|b| b.index == r.run.to_bar) else {
                        continue;
                    };
                    match (plans.grids.get(bx.index), plan_of(bx.index)) {
                        (Some(grid), Some(plan)) => bx.x_at(grid, plan.length, r.run.to),
                        _ => bx.end,
                    }
                } else {
                    last.end
                };
                let y = lane.base - 0.5 * r.height * sp;
                crate::drawing::draw_run(p, &mut list, &r.run, (x0, x1, y), ends);
            }
        }
    }
    // The line joining every staff at the start of the system.
    if let (Some(first), Some(last)) = (bands.first(), bands.last())
        && (bands.len() > 1 || first.std_top.is_some() && first.tab_top.is_some())
    {
        p.thin_bar(&mut list, spec.indent, first.top, last.bottom);
    }
    // Grand staves: a brace before the system line, and bar lines running
    // through from the right-hand staff to the left-hand staff.
    for (i, v) in views.iter().enumerate() {
        let (Some(upper), Some(lower)) = (bands.get(i), bands.get(i + 1)) else {
            continue;
        };
        if !v.opens_grand_staff() {
            continue;
        }
        let top = upper.top;
        let bottom = lower.top + 4.0 * sp;
        let (_, below) = p.height(glyphs::BRACE);
        let natural = 4.0 * sp;
        let scale = (bottom - top) / natural;
        let w = p.width(glyphs::BRACE) * scale;
        p.glyph_scaled(
            &mut list,
            glyphs::BRACE,
            scale,
            spec.indent - 0.4 * sp - w,
            bottom - below * scale,
            Paint::Ink,
        );
        let gap_top = upper.top + 4.0 * sp;
        let gap_bottom = lower.top;
        let thick = p.ed().thick_barline_thickness * sp;
        for bx in &bars {
            let last = bx.index + 1 == score.master_bars.len();
            let repeat = score
                .master_bars
                .get(bx.index)
                .is_some_and(|mb| mb.repeat_end.is_some());
            if last || repeat {
                p.thick_bar(&mut list, bx.end - thick / 2.0, gap_top, gap_bottom);
            } else {
                p.thin_bar(&mut list, bx.end, gap_top, gap_bottom);
            }
        }
    }
    // Track names, right-aligned in the indent, centred on each track's
    // staves.
    let size = track_name_size(p);
    let room = spec.indent - sp - crate::system::brace_room(views, p);
    for (track, name) in track_names(score, views, spec.index == 0) {
        let mine: Vec<&Band> = views
            .iter()
            .zip(&bands)
            .filter(|(v, _)| v.track == track)
            .map(|(_, b)| b)
            .collect();
        let (Some(first), Some(last)) = (mine.first(), mine.last()) else {
            continue;
        };
        if name.is_empty() || room <= 0.0 {
            continue;
        }
        let label = fit_text(p, &name, size, room);
        let y = (first.top + last.bottom) / 2.0 + 0.35 * size;
        p.text_right(&mut list, &label, size, room, y, Paint::Ink);
    }
    for b in hits.staves.iter_mut().flat_map(|s| &mut s.bars) {
        b.time_signature = times.get(&b.bar).copied();
    }
    DrawnSystem { list, height, hits }
}

/// Where every shown staff, bar and beat of a system is, for the editor.
fn system_hits(
    score: &Score,
    views: &[View],
    plans: &Plans,
    bands: &[Band],
    bars: &[BarX],
    p: &Painter<'_>,
    height: f32,
) -> SystemHits {
    let tg = TAB_GAP * p.sp;
    let step = grace_step(p, tg);
    let mut staves = Vec::with_capacity(views.len());
    for (vi, (v, band)) in views.iter().zip(bands).enumerate() {
        let model = score
            .tracks
            .get(v.track)
            .and_then(|t| t.staves.get(v.staff));
        let mut bar_hits = Vec::with_capacity(bars.len());
        for bx in bars {
            let (Some(plan), Some(grid)) = (
                plans.bars.get(vi).and_then(|b| b.get(bx.index)),
                plans.grids.get(bx.index),
            ) else {
                continue;
            };
            let mut beats = Vec::new();
            for (voice, list) in plan.voices.iter().enumerate() {
                // A grand staff's hands may stand a rest in for a voice the
                // hand doesn't play: only beats that are the model's own
                // are named.
                let own = model
                    .and_then(|m| m.bars.get(bx.index))
                    .and_then(|b| b.voices.get(voice))
                    .is_some_and(|mv| mv.beats.len() == list.len());
                if !own {
                    continue;
                }
                let first = beats.len();
                for (beat, b) in list.iter().enumerate() {
                    let Some(onset) = b.onset else { continue };
                    let ci = grid.index_of(onset);
                    let x = bx.cols.get(ci).copied().unwrap_or(bx.notes);
                    let next = bx.cols.get(ci + 1).copied().unwrap_or(bx.end);
                    beats.push(BeatHit {
                        voice,
                        beat,
                        x,
                        width: (next - x).max(1.0),
                    });
                }
                // Grace beats sit left of their main beat.
                for (beat, b) in list.iter().enumerate() {
                    if b.onset.is_some() {
                        continue;
                    }
                    let main = beat + b.grace_rank;
                    let Some(m) = beats[first..].iter().find(|h| h.beat == main).copied() else {
                        continue;
                    };
                    beats.push(BeatHit {
                        voice,
                        beat,
                        x: m.x - b.grace_rank as f32 * step,
                        width: step,
                    });
                }
            }
            bar_hits.push(BarHits {
                bar: bx.index,
                start: bx.start,
                notes: bx.notes,
                end: bx.end,
                clef: plan.clef,
                time_signature: None,
                beats,
            });
        }
        let strings = u8::try_from(v.strings).unwrap_or(u8::MAX);
        staves.push(StaffHits {
            track: v.track,
            staff: v.staff,
            standard: band.std_top.map(|t| (t, p.sp)),
            tablature: band.tab_top.map(|t| (t, tg, strings)),
            top: band.std_top.or(band.tab_top).unwrap_or(band.top),
            bottom: band.bottom,
            lyrics: (band.lyric_first, 2.4 * p.sp),
            bars: bar_hits,
        });
    }
    SystemHits {
        sheet: 0,
        top: 0.0,
        bottom: height,
        staves,
        drawn: Vec::new(),
    }
}

/// What every drawing step of one view needs.
struct Ctx<'a> {
    p: &'a Painter<'a>,
    score: &'a Score,
    band: &'a Band,
    view: &'a View,
    tg: f32,
    /// The system's right edge: text never runs past it.
    right: f32,
    /// The editor's voice: the others are greyed out.
    active_voice: Option<usize>,
}

impl Ctx<'_> {
    fn sp(&self) -> f32 {
        self.p.sp
    }

    /// Greys out what voice `voice` drew from item `start` on, unless it is
    /// the editor's voice.
    fn dim(&self, list: &mut DisplayList, voice: usize, start: usize) {
        if self.active_voice.is_some_and(|a| a != voice) {
            list.mute_from(start);
        }
    }

    fn line_t(&self) -> f32 {
        self.p.ed().staff_line_thickness * self.sp()
    }

    fn tab_bottom(&self, top: f32) -> f32 {
        top + (self.view.strings.max(1) - 1) as f32 * self.tg
    }

    /// Staves as (top, bottom, kind): standard notation and/or tablature.
    fn staves(&self) -> Vec<(f32, f32, bool)> {
        let mut v = Vec::new();
        if let Some(t) = self.band.std_top {
            v.push((t, t + 4.0 * self.sp(), true));
        }
        if let Some(t) = self.band.tab_top {
            v.push((t, self.tab_bottom(t), false));
        }
        v
    }

    fn staff_lines(&self, list: &mut DisplayList, left: f32, right: f32, paint: Paint) {
        let sp = self.sp();
        let t = self.line_t();
        if let Some(top) = self.band.std_top {
            for i in 0..5 {
                self.p
                    .hline_with(list, left, right, top + i as f32 * sp, t, paint);
            }
        }
        if let Some(top) = self.band.tab_top {
            for i in 0..self.view.strings {
                self.p
                    .hline_with(list, left, right, top + i as f32 * self.tg, t, paint);
            }
        }
    }

    fn clefs_and_key(&self, list: &mut DisplayList, left: f32, clef: Clef, fifths: i8) {
        let p = self.p;
        let sp = self.sp();
        let x = left + 0.6 * sp;
        if let Some(top) = self.band.std_top {
            let (g, step) = clef_glyph(clef);
            p.glyph(list, g, x, step_y(top, sp, step), Paint::Ink);
            let mut kx =
                x + p.width(glyphs::G_CLEF_8VB).max(p.width(glyphs::TAB_CLEF_6)) + 0.8 * sp;
            for (step, alter) in key_signature_steps_for(fifths, clef) {
                let g = accidental_glyph(alter);
                p.glyph(list, g, kx, step_y(top, sp, step), Paint::Ink);
                kx += p.width(g) + 0.15 * sp;
            }
        }
        if let Some(top) = self.band.tab_top {
            let g = if self.view.strings == 4 {
                glyphs::TAB_CLEF_4
            } else {
                glyphs::TAB_CLEF_6
            };
            let (above, below) = p.height(g);
            let glyph_h = (above + below).max(sp);
            let want = (self.view.strings.max(2) - 1) as f32 * self.tg * 0.8;
            let scale = (want / glyph_h).clamp(0.3, 3.0);
            let mid = (top + self.tab_bottom(top)) / 2.0;
            let y = mid + (above - below) / 2.0 * scale;
            p.glyph_scaled(list, g, scale, x, y, Paint::Ink);
        }
    }

    /// What opens a bar before its notes. At the start of a system: time
    /// signature, then start-repeat sign (the system prefix shows clef and
    /// key). Elsewhere: start-repeat sign, key change, time signature.
    /// Returns where the time signature is, left to right, if it is drawn.
    fn bar_start(
        &self,
        list: &mut DisplayList,
        bx: &BarX,
        first_in_system: bool,
        clef: Clef,
        paint: Paint,
    ) -> Option<(f32, f32)> {
        let p = self.p;
        let sp = self.sp();
        let mb = self.score.master_bars.get(bx.index)?;
        let mut time = None;
        let previous = bx
            .index
            .checked_sub(1)
            .and_then(|j| self.score.master_bars.get(j));
        let mut x = bx.start;
        if !first_in_system && mb.repeat_start {
            x = self.repeat_start(list, x);
        }
        if !first_in_system {
            x += 0.6 * sp;
        }
        if !first_in_system
            && let Some(prev) = previous
            && prev.key_signature.fifths != mb.key_signature.fifths
        {
            let (old, new) = (prev.key_signature.fifths, mb.key_signature.fifths);
            if let Some(top) = self.band.std_top {
                let mut kx = x;
                let naturals = cancelled_steps(old, new, clef);
                for step in &naturals {
                    p.glyph(list, glyphs::NATURAL, kx, step_y(top, sp, *step), paint);
                    kx += p.width(glyphs::NATURAL) + 0.15 * sp;
                }
                if !naturals.is_empty() {
                    kx += 0.4 * sp;
                }
                for (step, alter) in key_signature_steps_for(new, clef) {
                    let g = accidental_glyph(alter);
                    p.glyph(list, g, kx, step_y(top, sp, step), paint);
                    kx += p.width(g) + 0.15 * sp;
                }
            }
            x += p.key_change_width(old, new) + sp;
        }
        let ts = mb.time_signature;
        if previous.is_none_or(|prev| prev.time_signature != ts) {
            let w = p.time_width(ts.numerator, ts.denominator);
            let cx = x + w / 2.0;
            if let Some(top) = self.band.std_top {
                p.time_signature(
                    list,
                    ts.numerator,
                    ts.denominator,
                    cx,
                    (step_y(top, sp, 6), step_y(top, sp, 2)),
                    false,
                );
            }
            if let Some(top) = self.band.tab_top {
                let h = self.tab_bottom(top) - top;
                p.time_signature(
                    list,
                    ts.numerator,
                    ts.denominator,
                    cx,
                    (top + 0.27 * h, top + 0.73 * h),
                    true,
                );
            }
            time = Some((x, x + w));
            x += w + sp;
        }
        if first_in_system && mb.repeat_start {
            self.repeat_start(list, x);
        }
        time
    }

    /// Courtesy signatures after a system's last bar line at `x`: the key
    /// and time signatures bar `next` (the next system's first) changes to.
    fn courtesy(&self, list: &mut DisplayList, x: f32, next: usize, clef: Clef) {
        let p = self.p;
        let sp = self.sp();
        let (Some(prev), Some(mb)) = (
            next.checked_sub(1)
                .and_then(|i| self.score.master_bars.get(i)),
            self.score.master_bars.get(next),
        ) else {
            return;
        };
        let mut x = x + 0.6 * sp;
        let (old, new) = (prev.key_signature.fifths, mb.key_signature.fifths);
        if old != new {
            if let Some(top) = self.band.std_top {
                let mut kx = x;
                let naturals = cancelled_steps(old, new, clef);
                for step in &naturals {
                    p.glyph(
                        list,
                        glyphs::NATURAL,
                        kx,
                        step_y(top, sp, *step),
                        Paint::Ink,
                    );
                    kx += p.width(glyphs::NATURAL) + 0.15 * sp;
                }
                if !naturals.is_empty() {
                    kx += 0.4 * sp;
                }
                for (step, alter) in key_signature_steps_for(new, clef) {
                    let g = accidental_glyph(alter);
                    p.glyph(list, g, kx, step_y(top, sp, step), Paint::Ink);
                    kx += p.width(g) + 0.15 * sp;
                }
            }
            x += p.key_change_width(old, new) + sp;
        }
        let ts = mb.time_signature;
        if prev.time_signature != ts {
            let w = p.time_width(ts.numerator, ts.denominator);
            let cx = x + w / 2.0;
            if let Some(top) = self.band.std_top {
                p.time_signature(
                    list,
                    ts.numerator,
                    ts.denominator,
                    cx,
                    (step_y(top, sp, 6), step_y(top, sp, 2)),
                    false,
                );
            }
            if let Some(top) = self.band.tab_top {
                let h = self.tab_bottom(top) - top;
                p.time_signature(
                    list,
                    ts.numerator,
                    ts.denominator,
                    cx,
                    (top + 0.27 * h, top + 0.73 * h),
                    true,
                );
            }
        }
    }

    /// A start-repeat sign whose thick line begins at `x`; returns its right
    /// edge.
    fn repeat_start(&self, list: &mut DisplayList, x: f32) -> f32 {
        let p = self.p;
        let sp = self.sp();
        let thick = p.ed().thick_barline_thickness * sp;
        let thin_x = x + thick / 2.0 + p.thin_thick_step();
        for (top, bottom, std) in self.staves() {
            p.thick_bar(list, x + thick / 2.0, top, bottom);
            p.thin_bar(list, thin_x, top, bottom);
            self.repeat_dots(list, thin_x + 0.35 * sp, top, bottom, std);
        }
        thin_x + 0.35 * sp + p.width(glyphs::REPEAT_DOT)
    }

    fn repeat_dots(&self, list: &mut DisplayList, x: f32, top: f32, bottom: f32, std: bool) {
        let sp = self.sp();
        let ys = if std {
            [step_y(top, sp, 5), step_y(top, sp, 3)]
        } else {
            let mid = (top + bottom) / 2.0;
            let off = if self.view.strings.is_multiple_of(2) {
                self.tg
            } else {
                self.tg / 2.0
            };
            [mid - off, mid + off]
        };
        for y in ys {
            self.p.glyph(list, glyphs::REPEAT_DOT, x, y, Paint::Ink);
        }
    }

    fn repeat_dots_with(
        &self,
        list: &mut DisplayList,
        x: f32,
        top: f32,
        bottom: f32,
        std: bool,
        paint: Paint,
    ) {
        let sp = self.sp();
        let ys = if std {
            [step_y(top, sp, 5), step_y(top, sp, 3)]
        } else {
            let mid = (top + bottom) / 2.0;
            let off = if self.view.strings.is_multiple_of(2) {
                self.tg
            } else {
                self.tg / 2.0
            };
            [mid - off, mid + off]
        };
        for y in ys {
            self.p.glyph(list, glyphs::REPEAT_DOT, x, y, paint);
        }
    }

    /// The bar line closing a bar: plain, double, final or end-repeat.
    fn bar_end(&self, list: &mut DisplayList, bx: &BarX, paint: Paint) {
        let p = self.p;
        let sp = self.sp();
        let Some(mb) = self.score.master_bars.get(bx.index) else {
            return;
        };
        let last = bx.index + 1 == self.score.master_bars.len();
        let thick = p.ed().thick_barline_thickness * sp;
        for (top, bottom, std) in self.staves() {
            let x = bx.end;
            if mb.repeat_end.is_some() || last {
                p.thick_bar_with(list, x - thick / 2.0, top, bottom, paint);
                let thin_x = x - thick / 2.0 - p.thin_thick_step();
                p.thin_bar_with(list, thin_x, top, bottom, paint);
                if mb.repeat_end.is_some() {
                    let dot = p.width(glyphs::REPEAT_DOT);
                    self.repeat_dots_with(list, thin_x - 0.35 * sp - dot, top, bottom, std, paint);
                }
            } else if mb.double_bar {
                p.thin_bar_with(list, x, top, bottom, paint);
                p.thin_bar_with(list, x - 0.5 * sp, top, bottom, paint);
            } else {
                p.thin_bar_with(list, x, top, bottom, paint);
            }
        }
    }

    /// A simile sign in place of a bar's music: one bar's in its middle,
    /// two bars' across the bar line between them.
    fn simile(
        &self,
        list: &mut DisplayList,
        kind: oxiguitar_model::Simile,
        bx: &BarX,
        paint: Paint,
    ) {
        use oxiguitar_model::Simile;
        let p = self.p;
        let sp = self.sp();
        let (g, cx) = match kind {
            Simile::Simple => (glyphs::REPEAT_1_BAR, (bx.notes + bx.end) / 2.0),
            Simile::FirstOfDouble => (glyphs::REPEAT_2_BARS, bx.end),
            Simile::SecondOfDouble => return,
        };
        let w = p.width(g);
        let (above, below) = p.height(g);
        for (top, bottom, _) in self.staves() {
            let mid = (top + bottom) / 2.0;
            let y = mid + (above - below) / 2.0;
            p.glyph(list, g, cx - w / 2.0, y, paint);
        }
        let _ = sp;
    }

    /// Notes, rests, beams and ties of one bar on the standard staff.
    #[allow(clippy::too_many_arguments)]
    fn std_bar(
        &self,
        list: &mut DisplayList,
        plan: &BarPlan,
        grid: &BarGrid,
        bx: &BarX,
        top: f32,
        view_index: usize,
        ties: &mut HashMap<(usize, usize, u8), (f32, f32)>,
        paint: Paint,
    ) {
        let p = self.p;
        let sp = self.sp();
        let y = |step: i32| step_y(top, sp, step);
        let filled: Vec<usize> = plan
            .voices
            .iter()
            .enumerate()
            .filter(|(_, v)| v.iter().any(|b| b.kind != BeatKind::Empty))
            .map(|(i, _)| i)
            .collect();
        let multi = filled.len() > 1;
        let hw = p.width(glyphs::NOTEHEAD_BLACK);
        let stem_t = p.ed().stem_thickness * sp;

        for (vi, beats) in plan.voices.iter().enumerate() {
            let start = list.len();
            let groups = plan.groups.get(vi).map_or(&[][..], Vec::as_slice);
            let xs: Vec<Option<f32>> = beats
                .iter()
                .map(|b| b.onset.map(|o| bx.x_of(grid, o)))
                .collect();
            // Stems: where they join the notes and where they end.
            let mut stems: Vec<Option<Stem>> = beats
                .iter()
                .zip(&xs)
                .map(|(b, x)| {
                    let x = (*x)?;
                    self.stem_base(b, x, top)
                })
                .collect();
            for g in groups {
                self.beam_group(list, beats, g, &mut stems, top, paint);
            }
            for (i, b) in beats.iter().enumerate() {
                let Some(cx) = xs.get(i).copied().flatten() else {
                    continue;
                };
                match b.kind {
                    BeatKind::Empty => {}
                    BeatKind::Rest => {
                        let whole_bar = beats.iter().filter(|b| b.onset.is_some()).count() == 1;
                        let cx = if whole_bar && b.value <= NoteValue::Whole {
                            (bx.notes + bx.end) / 2.0
                        } else {
                            cx
                        };
                        let g = rest_glyph(b.value);
                        let mut step = if b.value <= NoteValue::Whole { 6 } else { 4 };
                        if multi {
                            step += if voice_stems_up(vi) { 4 } else { -4 };
                        }
                        let w = p.width(g);
                        p.glyph(list, g, cx - w / 2.0, y(step), paint);
                        for d in 0..b.dots {
                            let dx = cx + w / 2.0 + 0.3 * sp + f32::from(d) * 0.5 * sp;
                            p.glyph(list, glyphs::AUGMENTATION_DOT, dx, y(step | 1), paint);
                        }
                    }
                    BeatKind::Notes => {
                        let stem = stems.get(i).copied().flatten();
                        self.chord(list, b, cx, top, stem, (view_index, vi), ties, paint);
                        if let Some(s) = stem {
                            p.vline_with(list, s.x, s.base, s.tip, stem_t, paint);
                            if let Some(g) = tremolo_glyph(b) {
                                let w = p.width(g);
                                let mid = s.base + (s.tip - s.base) * 0.55;
                                p.glyph(list, g, s.x - w / 2.0 + 0.6 * sp, mid, paint);
                            }
                            let beams = beam_count(b.value);
                            if b.group.is_none() && beams > 0 {
                                let flags = if s.up {
                                    &glyphs::FLAGS_UP
                                } else {
                                    &glyphs::FLAGS_DOWN
                                };
                                if let Some(f) = flags.get(beams.min(4) - 1) {
                                    p.glyph(list, *f, s.x - stem_t / 2.0, s.tip, paint);
                                }
                            }
                        }
                    }
                }
            }
            self.tuplets(list, beats, &xs, &stems, top, hw, paint);
            self.std_graces(list, beats, &xs, top, paint);
            self.dim(list, vi, start);
        }
    }

    /// Grace notes on the staff: small notes with stems up before their
    /// main note, slashed when played before the beat, slurred to it.
    fn std_graces(
        &self,
        list: &mut DisplayList,
        beats: &[BeatInfo],
        xs: &[Option<f32>],
        top: f32,
        paint: Paint,
    ) {
        let p = self.p;
        let sp = self.sp();
        let y = |step: i32| step_y(top, sp, step);
        let scale = GRACE_SCALE;
        let step = grace_step(p, self.tg);
        let hw = p.width(glyphs::NOTEHEAD_BLACK);
        let ed = p.ed();
        for (i, b) in beats.iter().enumerate() {
            if b.grace.is_none() || b.notes.is_empty() {
                continue;
            }
            let Some(main_x) = xs.get(i + b.grace_rank).copied().flatten() else {
                continue;
            };
            let main = beats.get(i + b.grace_rank);
            let main_left = hw / 2.0
                + if main.is_some_and(|m| m.notes.iter().any(|n| n.accidental.is_some())) {
                    p.width(glyphs::SHARP) + 0.2 * sp
                } else {
                    0.0
                };
            let gx = main_x - main_left - 0.3 * sp - (b.grace_rank as f32 - 0.5) * step;
            let head = notehead(b.value.max(NoteValue::Quarter), false);
            let w = p.width(head) * scale;
            let left = gx - w / 2.0;
            for n in &b.notes {
                let ny = y(n.step);
                let ext = ed.leger_line_extension * sp * scale;
                let mut l = -2;
                while l >= n.step {
                    p.hline_with(
                        list,
                        left - ext,
                        left + w + ext,
                        y(l),
                        ed.leger_line_thickness * sp,
                        paint,
                    );
                    l -= 2;
                }
                let mut l = 10;
                while l <= n.step {
                    p.hline_with(
                        list,
                        left - ext,
                        left + w + ext,
                        y(l),
                        ed.leger_line_thickness * sp,
                        paint,
                    );
                    l += 2;
                }
                p.glyph_scaled(list, head, scale, left, ny, paint);
                if let Some(alter) = n.accidental {
                    let g = accidental_glyph(alter);
                    let aw = p.width(g) * scale;
                    p.glyph_scaled(list, g, scale, left - 0.15 * sp - aw, ny, paint);
                }
            }
            let (Some(low), Some(high)) = (b.notes.first(), b.notes.last()) else {
                continue;
            };
            let (ax, ay) = p.anchor(head, "stemUpSE", [1.18, 0.168]);
            let t = ed.stem_thickness * sp * scale;
            let sx = left + ax * scale - t / 2.0;
            let tip = y(high.step) - 2.5 * sp;
            p.vline_with(list, sx, y(low.step) + ay * scale, tip, t, paint);
            let beams = beam_count(b.value).clamp(1, 4);
            if let Some(f) = glyphs::FLAGS_UP.get(beams - 1) {
                p.glyph_scaled(list, *f, scale, sx - t / 2.0, tip, paint);
            }
            if b.grace == Some(GraceKind::BeforeBeat) {
                p.line_between(
                    list,
                    Point::new(sx - 0.45 * sp, tip + 1.4 * sp),
                    Point::new(sx + 0.8 * sp, tip + 0.5 * sp),
                    0.1 * sp,
                );
            }
            // Slur from the first grace note to the main note.
            if b.grace_rank == main.map_or(0, |m| m.graces_before) {
                let sy = y(low.step) + 0.7 * sp;
                let to = main_x - hw / 2.0;
                if to > gx {
                    p.slur(list, Point::new(gx, sy), Point::new(to, sy), 0.5 * sp);
                }
            }
        }
    }

    /// Where a beat's stem starts and its unbeamed length, or `None` for
    /// beats without a stem.
    fn stem_base(&self, b: &BeatInfo, cx: f32, top: f32) -> Option<Stem> {
        let p = self.p;
        let sp = self.sp();
        if b.kind != BeatKind::Notes || b.value <= NoteValue::Whole {
            return None;
        }
        let (first, last) = (b.notes.first()?, b.notes.last()?);
        let head = notehead(b.value, false);
        let left = cx - p.width(head) / 2.0;
        let t = p.ed().stem_thickness * sp;
        let beams = beam_count(b.value);
        let length = 3.5 * sp + beams.saturating_sub(2) as f32 * 0.75 * sp;
        let middle = step_y(top, sp, 4);
        if b.up {
            let (ax, ay) = p.anchor(head, "stemUpSE", [1.18, 0.168]);
            let far = step_y(top, sp, last.step);
            Some(Stem {
                x: left + ax - t / 2.0,
                base: step_y(top, sp, first.step) + ay,
                tip: (far - length).min(middle),
                far,
                up: true,
            })
        } else {
            let (ax, ay) = p.anchor(head, "stemDownNW", [0.0, -0.168]);
            let far = step_y(top, sp, first.step);
            Some(Stem {
                x: left + ax + t / 2.0,
                base: step_y(top, sp, last.step) + ay,
                tip: (far + length).max(middle),
                far,
                up: false,
            })
        }
    }

    /// Draws the beams of one group and moves its stems' tips onto them.
    fn beam_group(
        &self,
        list: &mut DisplayList,
        beats: &[BeatInfo],
        members: &[usize],
        stems: &mut [Option<Stem>],
        top: f32,
        paint: Paint,
    ) {
        let p = self.p;
        let sp = self.sp();
        let ms: Vec<(usize, Stem, usize)> = members
            .iter()
            .filter_map(|&i| {
                let s = stems.get(i).copied().flatten()?;
                let b = beats.get(i)?;
                Some((i, s, beam_count(b.value)))
            })
            .collect();
        // Break Secondary Beaming: past the first beam, a run ends at a
        // beat that breaks it.
        let breaks_after = |j: usize| {
            ms.get(j)
                .and_then(|m| beats.get(m.0))
                .is_some_and(|b| b.beaming == oxiguitar_model::Beaming::BreakSecondary)
        };
        let (Some(first), Some(last)) = (ms.first(), ms.last()) else {
            return;
        };
        if ms.len() < 2 {
            return;
        }
        let up = first.1.up;
        let levels = ms.iter().map(|m| m.2).max().unwrap_or(1).max(1);
        let x0 = first.1.x;
        let span = (last.1.x - x0).max(f32::EPSILON);
        let rise = (last.1.far - first.1.far).clamp(-sp, sp);
        let slope = rise / span;
        let min_len = 3.0 * sp + (levels - 1) as f32 * 0.75 * sp;
        let middle = step_y(top, sp, 4);
        let a = if up {
            ms.iter()
                .map(|(_, s, _)| (s.far - min_len).min(middle) - slope * (s.x - x0))
                .fold(f32::INFINITY, f32::min)
        } else {
            ms.iter()
                .map(|(_, s, _)| (s.far + min_len).max(middle) - slope * (s.x - x0))
                .fold(f32::NEG_INFINITY, f32::max)
        };
        let line = |x: f32| a + slope * (x - x0);
        for (i, s, _) in &ms {
            if let Some(Some(st)) = stems.get_mut(*i) {
                st.tip = line(s.x);
                st.up = up;
            }
        }
        let h = p.ed().beam_thickness * sp;
        let step = h + 0.25 * sp;
        let t = p.ed().stem_thickness * sp;
        let centre = |x: f32, level: usize| {
            let off = h / 2.0 + level as f32 * step;
            if up { line(x) + off } else { line(x) - off }
        };
        let hook = p.width(glyphs::NOTEHEAD_BLACK);
        for level in 0..levels {
            let mut k = 0;
            while k < ms.len() {
                let has = |j: usize| ms.get(j).is_some_and(|m| m.2 > level);
                if !has(k) {
                    k += 1;
                    continue;
                }
                let start = k;
                while has(k + 1) && !(level > 0 && breaks_after(k)) {
                    k += 1;
                }
                let (xa, xb) = match (ms.get(start), ms.get(k)) {
                    (Some(a), Some(b)) if start < k => (a.1.x - t / 2.0, b.1.x + t / 2.0),
                    // A lone note after a secondary break: its hook points
                    // on, into its own group.
                    (Some(a), _) if level > 0 && start > 0 && breaks_after(start - 1) => {
                        (a.1.x - t / 2.0, a.1.x + hook)
                    }
                    (Some(a), _) if start + 1 == ms.len() => (a.1.x - hook, a.1.x + t / 2.0),
                    (Some(a), _) => (a.1.x - t / 2.0, a.1.x + hook),
                    _ => break,
                };
                p.beam_with(list, xa, centre(xa, level), xb, centre(xb, level), paint);
                k += 1;
            }
        }
    }

    /// The notes of one beat: heads, ledger lines, accidentals, dots, ties.
    #[allow(clippy::too_many_arguments)]
    fn chord(
        &self,
        list: &mut DisplayList,
        b: &BeatInfo,
        cx: f32,
        top: f32,
        stem: Option<Stem>,
        voice: (usize, usize),
        ties: &mut HashMap<(usize, usize, u8), (f32, f32)>,
        paint: Paint,
    ) {
        let p = self.p;
        let sp = self.sp();
        let y = |step: i32| step_y(top, sp, step);
        let base_head = notehead(b.value, false);
        let hw = p.width(base_head);
        let left = cx - hw / 2.0;
        let shifted_left = b.notes.iter().any(|n| n.shifted) && !b.up;
        let shifted_right = b.notes.iter().any(|n| n.shifted) && b.up;
        let ed = p.ed();
        let ext = ed.leger_line_extension * sp;
        let lt = ed.leger_line_thickness * sp;
        let up = stem.map_or(b.up, |s| s.up);
        let count = b.notes.len();
        for (k, n) in b.notes.iter().enumerate() {
            let head = if b.slash {
                slash_head(b.value)
            } else if n.diamond {
                diamond_head(b.value)
            } else {
                notehead(b.value, n.dead)
            };
            let w = p.width(head);
            let hx = if n.shifted {
                if b.up {
                    left + hw - ed.stem_thickness * sp
                } else {
                    left - hw + ed.stem_thickness * sp
                }
            } else {
                left
            };
            let ny = y(n.step);
            // Ledger lines from the staff out to the note.
            let mut l = -2;
            while l >= n.step {
                p.hline_with(list, hx - ext, hx + w + ext, y(l), lt, paint);
                l -= 2;
            }
            let mut l = 10;
            while l <= n.step {
                p.hline_with(list, hx - ext, hx + w + ext, y(l), lt, paint);
                l += 2;
            }
            p.glyph(list, head, hx, ny, paint);
            if n.ghost {
                let lw = p.width(glyphs::PAREN_LEFT);
                p.glyph(list, glyphs::PAREN_LEFT, hx - lw - 0.05 * sp, ny, paint);
                p.glyph(list, glyphs::PAREN_RIGHT, hx + w + 0.2 * sp, ny, paint);
            }
            if let Some(alter) = n.accidental {
                let g = accidental_glyph(alter);
                let column_w = p.width(glyphs::SHARP) + 0.15 * sp;
                let edge = if shifted_left { left - hw } else { left };
                let paren = if n.ghost {
                    p.width(glyphs::PAREN_LEFT)
                } else {
                    0.0
                };
                let ax =
                    edge - 0.2 * sp - paren - n.accidental_column as f32 * column_w - p.width(g);
                p.glyph(list, g, ax, ny, paint);
            }
            if b.dots > 0 {
                let edge = if shifted_right {
                    left + 2.0 * hw
                } else {
                    left + hw
                };
                let dot_step = if n.step % 2 == 0 { n.step + 1 } else { n.step };
                for d in 0..b.dots {
                    let dx = edge + 0.35 * sp + f32::from(d) * 0.5 * sp;
                    p.glyph(list, glyphs::AUGMENTATION_DOT, dx, y(dot_step), paint);
                }
            }
            // Ties: from the same pitch's last note in this voice.
            if let Some(pitch) = n.pitch {
                let key = (voice.0, voice.1, pitch.0);
                if n.tie {
                    let above = if count == 1 { !up } else { k * 2 >= count };
                    let dir = if above { -1.0 } else { 1.0 };
                    let ty = ny + dir * 0.6 * sp;
                    let from = ties
                        .get(&key)
                        .map_or(hx - 2.0 * sp, |(x, _)| *x + 0.15 * sp);
                    let to = hx - 0.15 * sp;
                    if to > from {
                        let height = dir * (0.35 * sp + 0.04 * (to - from)).min(1.2 * sp);
                        p.tie_with(
                            list,
                            Point::new(from, ty),
                            Point::new(to, ty),
                            height,
                            paint,
                        );
                    }
                }
                ties.insert(key, (hx + w, ny));
            }
        }
    }

    /// Tuplet numbers (and brackets where no single beam shows the group).
    #[allow(clippy::too_many_arguments)]
    fn tuplets(
        &self,
        list: &mut DisplayList,
        beats: &[BeatInfo],
        xs: &[Option<f32>],
        stems: &[Option<Stem>],
        top: f32,
        hw: f32,
        paint: Paint,
    ) {
        let inner = tuplet_groups_at(beats, 1);
        for (range, t) in tuplet_groups(beats) {
            // An outer tuplet with tuplets inside goes beyond theirs.
            let nested = inner
                .iter()
                .any(|(r, _)| r.start >= range.start && r.end <= range.end);
            let lift = if nested { 2.2 * self.sp() } else { 0.0 };
            self.tuplet_mark(list, beats, xs, stems, range, t, top, hw, lift, paint);
        }
        for (range, t) in inner {
            self.tuplet_mark(list, beats, xs, stems, range, t, top, hw, 0.0, paint);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn tuplet_mark(
        &self,
        list: &mut DisplayList,
        beats: &[BeatInfo],
        xs: &[Option<f32>],
        stems: &[Option<Stem>],
        range: std::ops::Range<usize>,
        t: Tuplet,
        top: f32,
        hw: f32,
        lift: f32,
        paint: Paint,
    ) {
        let p = self.p;
        let sp = self.sp();
        let members: Vec<usize> = range.clone().collect();
        let (Some(&a), Some(&b)) = (members.first(), members.last()) else {
            return;
        };
        let (Some(xa), Some(xb)) = (xs.get(a).copied().flatten(), xs.get(b).copied().flatten())
        else {
            return;
        };
        let up = beats.get(a).is_none_or(|x| x.up);
        // The outermost point of the group on the stem side.
        let mut edge = if up { top } else { top + 4.0 * sp };
        for &m in &members {
            if let Some(s) = stems.get(m).copied().flatten() {
                edge = if up { edge.min(s.tip) } else { edge.max(s.tip) };
            }
            if let Some(bi) = beats.get(m) {
                for n in &bi.notes {
                    let ny = step_y(top, sp, n.step);
                    edge = if up {
                        edge.min(ny - sp)
                    } else {
                        edge.max(ny + sp)
                    };
                }
            }
        }
        let beamed = {
            let g = beats.get(a).and_then(|x| x.group);
            g.is_some()
                && members
                    .iter()
                    .all(|&m| beats.get(m).is_some_and(|x| x.group == g))
        };
        let digits = tuplet_label(t);
        let w: f32 = digits.iter().map(|g| p.width(*g)).sum();
        let (above, below) = digits.first().map_or((sp, 0.0), |g| p.height(*g));
        let cx = (xa + xb) / 2.0;
        let base = if up {
            edge - 0.4 * sp - below - lift
        } else {
            edge + 0.4 * sp + above + lift
        };
        let mut x = cx - w / 2.0;
        for g in &digits {
            p.glyph(list, *g, x, base, paint);
            x += p.width(*g);
        }
        if (!beamed || lift > 0.0) && a != b {
            let by = base - (above - below) / 2.0;
            let hook = if up { 0.6 * sp } else { -0.6 * sp };
            let l = xa - hw / 2.0;
            let r = xb + hw / 2.0;
            let gap = w / 2.0 + 0.3 * sp;
            let t = 0.16 * sp;
            let path = Path::new()
                .move_to(l, by + hook)
                .line_to(l, by)
                .line_to(cx - gap, by);
            list.stroke(path, t, paint);
            let path = Path::new()
                .move_to(cx + gap, by)
                .line_to(r, by)
                .line_to(r, by + hook);
            list.stroke(path, t, paint);
        }
    }

    /// Rhythm on the tablature when standard notation is hidden (VIEW-2),
    /// for every voice shown: stems by voice number as on the staff
    /// (voices 1 and 3 above the tab, pointing up; voices 2 and 4 below,
    /// pointing down), flat beams or flags at their ends, dots, tuplet
    /// numbers, and rests inside the staff.
    fn tab_rhythm(
        &self,
        list: &mut DisplayList,
        plan: &BarPlan,
        grid: &BarGrid,
        bx: &BarX,
        top: f32,
        paint: Paint,
    ) {
        for vi in shown_voices(plan) {
            let Some(beats) = plan.voices.get(vi) else {
                continue;
            };
            let groups = plan.groups.get(vi).map_or(&[][..], Vec::as_slice);
            let start = list.len();
            self.tab_voice(
                list,
                beats,
                groups,
                grid,
                bx,
                top,
                voice_stems_up(vi),
                paint,
            );
            self.dim(list, vi, start);
        }
    }

    /// One voice of [`Ctx::tab_rhythm`], with its stems up or down.
    #[allow(clippy::too_many_arguments)]
    fn tab_voice(
        &self,
        list: &mut DisplayList,
        beats: &[BeatInfo],
        groups: &[Vec<usize>],
        grid: &BarGrid,
        bx: &BarX,
        top: f32,
        up: bool,
        _paint: Paint,
    ) {
        let p = self.p;
        let sp = self.sp();
        let bottom = self.tab_bottom(top);
        // The stem tips; away from the tab is `dir`.
        let (tip, dir) = if up {
            (top - TAB_RHYTHM * sp, -1.0)
        } else {
            (bottom + TAB_RHYTHM * sp, 1.0)
        };
        let t = p.ed().stem_thickness * sp;
        let string_y = |s: u8| top + f32::from(s.saturating_sub(1)) * self.tg;
        let xs: Vec<Option<f32>> = beats
            .iter()
            .map(|b| b.onset.map(|o| bx.x_of(grid, o)))
            .collect();
        for (b, x) in beats.iter().zip(&xs) {
            let Some(x) = *x else { continue };
            match b.kind {
                BeatKind::Notes => {
                    if b.value >= NoteValue::Half {
                        // From just beyond the outermost fret number on the
                        // stem's side; half notes get a short stem.
                        let strings = b
                            .notes
                            .iter()
                            .filter_map(|n| n.tab.as_ref().map(|(s, _)| *s));
                        let from = if b.value == NoteValue::Half {
                            tip - dir * 1.5 * sp
                        } else if up {
                            strings.min().map_or(top, string_y) - 0.6 * self.tg
                        } else {
                            strings.max().map_or(bottom, string_y) + 0.6 * self.tg
                        };
                        p.vline(list, x, from, tip, t);
                        let beams = beam_count(b.value);
                        let flags = if up {
                            &glyphs::FLAGS_UP
                        } else {
                            &glyphs::FLAGS_DOWN
                        };
                        if b.group.is_none()
                            && beams > 0
                            && let Some(f) = flags.get(beams.min(4) - 1)
                        {
                            p.glyph(list, *f, x - t / 2.0, tip, Paint::Ink);
                        }
                    }
                    for d in 0..b.dots {
                        let dx = x + 0.5 * sp + f32::from(d) * 0.5 * sp;
                        let dy = tip - dir * 1.0 * sp;
                        p.glyph(list, glyphs::AUGMENTATION_DOT, dx, dy, Paint::Ink);
                    }
                }
                BeatKind::Rest => {
                    // In the voice's rhythm area, clear of the fret
                    // numbers, a little smaller than on the staff.
                    let scale = 0.8;
                    let g = rest_glyph(b.value);
                    let w = p.width(g) * scale;
                    let edge = if up { top } else { bottom };
                    let centre = edge + dir * 0.55 * TAB_RHYTHM * sp;
                    let y = match b.value {
                        NoteValue::DoubleWhole | NoteValue::Whole => centre - 0.25 * sp,
                        NoteValue::Half => centre + 0.25 * sp,
                        _ => centre,
                    };
                    p.glyph_scaled(list, g, scale, x - w / 2.0, y, Paint::Ink);
                    for d in 0..b.dots {
                        let dx = x + w / 2.0 + 0.3 * sp + f32::from(d) * 0.5 * sp;
                        p.glyph(
                            list,
                            glyphs::AUGMENTATION_DOT,
                            dx,
                            centre - 0.5 * sp,
                            Paint::Ink,
                        );
                    }
                }
                BeatKind::Empty => {}
            }
        }
        // Flat beams at the stem ends, secondary beams towards the tab.
        let h = p.ed().beam_thickness * sp;
        let step = h + 0.25 * sp;
        let hook = p.width(glyphs::NOTEHEAD_BLACK);
        for g in groups {
            let ms: Vec<(f32, usize)> = g
                .iter()
                .filter_map(|&i| {
                    Some((
                        xs.get(i).copied().flatten()?,
                        beam_count(beats.get(i)?.value),
                    ))
                })
                .collect();
            let levels = ms.iter().map(|m| m.1).max().unwrap_or(0);
            for level in 0..levels {
                let y = tip - dir * (h / 2.0 + level as f32 * step);
                let mut k = 0;
                while k < ms.len() {
                    let has = |j: usize| ms.get(j).is_some_and(|m| m.1 > level);
                    if !has(k) {
                        k += 1;
                        continue;
                    }
                    let start = k;
                    while has(k + 1) {
                        k += 1;
                    }
                    let (xa, xb) = match (ms.get(start), ms.get(k)) {
                        (Some(a), Some(b)) if start < k => (a.0 - t / 2.0, b.0 + t / 2.0),
                        (Some(a), _) if start + 1 == ms.len() => (a.0 - hook, a.0 + t / 2.0),
                        (Some(a), _) => (a.0 - t / 2.0, a.0 + hook),
                        _ => break,
                    };
                    p.beam(list, xa, y, xb, y);
                    k += 1;
                }
            }
        }
        // Tuplet numbers beyond the beams.
        for (range, tuplet) in tuplet_groups(beats) {
            let (Some(xa), Some(xb)) = (
                xs.get(range.start).copied().flatten(),
                range
                    .end
                    .checked_sub(1)
                    .and_then(|e| xs.get(e).copied().flatten()),
            ) else {
                continue;
            };
            let digits = tuplet_label(tuplet);
            let w: f32 = digits.iter().map(|g| p.width(*g)).sum();
            let (above, below) = digits.first().map_or((sp, 0.0), |g| p.height(*g));
            let base = if up {
                tip - 0.4 * sp - below
            } else {
                tip + 0.4 * sp + above
            };
            let mut x = (xa + xb) / 2.0 - w / 2.0;
            for g in &digits {
                p.glyph(list, *g, x, base, Paint::Ink);
                x += p.width(*g);
            }
        }
    }

    /// Fret numbers on the tablature.
    fn tab_bar(
        &self,
        list: &mut DisplayList,
        plan: &BarPlan,
        grid: &BarGrid,
        bx: &BarX,
        top: f32,
        paint: Paint,
    ) {
        let step = grace_step(self.p, self.tg);
        let sp = self.sp();
        for (vi, beats) in plan.voices.iter().enumerate() {
            let start = list.len();
            // Grace notes: small numbers before their main note.
            for (i, b) in beats.iter().enumerate() {
                if b.grace.is_none() {
                    continue;
                }
                let Some(main) = beats.get(i + b.grace_rank) else {
                    continue;
                };
                let Some(onset) = main.onset else { continue };
                let main_half = main
                    .notes
                    .iter()
                    .filter_map(|n| n.tab.as_ref())
                    .map(|(_, l)| self.p.tab_number_width(self.tg, l) / 2.0)
                    .fold(0.0, f32::max);
                let gx = bx.x_of(grid, onset)
                    - main_half
                    - 0.2 * sp
                    - (b.grace_rank as f32 - 0.5) * step;
                for n in &b.notes {
                    if let Some((string, label)) = &n.tab {
                        let y = top + f32::from(string.saturating_sub(1)) * self.tg;
                        self.p
                            .tab_number_with(list, gx, y, self.tg * GRACE_SCALE, label, paint);
                    }
                }
            }
            for b in beats {
                let Some(onset) = b.onset else { continue };
                if b.kind != BeatKind::Notes {
                    continue;
                }
                let cx = bx.x_of(grid, onset);
                for n in &b.notes {
                    if let Some((string, label)) = &n.tab {
                        let y = top + f32::from(string.saturating_sub(1)) * self.tg;
                        self.p.tab_number_with(list, cx, y, self.tg, label, paint);
                    }
                }
            }
            self.dim(list, vi, start);
        }
    }

    /// Navigation marks over a bar: segno and coda signs at its start,
    /// Fine, the jumps ("Da" and a segno, "D.C.") and "Al" and a coda
    /// ending at its end.
    fn directions(
        &self,
        list: &mut DisplayList,
        directions: &[Direction],
        bx: &BarX,
        base: f32,
        paint: Paint,
    ) {
        let p = self.p;
        let sp = self.sp();
        let sign_height = 2.4 * sp;
        // Each sign scaled to the same height, its bottom on the baseline.
        let scale = |g: G| {
            let (up, down) = p.height(g);
            sign_height / (up + down).max(f32::EPSILON)
        };
        let sign_width = |g: G| p.width(g) * scale(g);
        let sign = |list: &mut DisplayList, g: G, x: f32| -> f32 {
            let k = scale(g);
            p.glyph_scaled(list, g, k, x, base - p.height(g).1 * k, paint);
            sign_width(g)
        };
        let size = 1.9 * sp;
        // Clear of the bar lines, so a jump ending one bar and a sign
        // starting the next read as two marks.
        let gap = 0.7 * sp;
        let mut left = bx.start + gap;
        let mut right = bx.end - gap;
        // Each direction reads as `Direction::reading` says, the same as
        // the Bar tab (#353): signs alone at the bar's start, words with
        // their signs ending at its end.
        let glyph_of = |sign: DirectionSign| match sign {
            DirectionSign::Segno => glyphs::SEGNO,
            DirectionSign::Coda => glyphs::CODA,
            DirectionSign::DoubleCoda => glyphs::CODA_SQUARE,
        };
        let word_space = 0.4 * sp;
        let width_of = |word: &DirectionWord| match *word {
            DirectionWord::Text(t) => p.text_width(t, size),
            DirectionWord::Sign(g) => sign_width(glyph_of(g)),
        };
        for &d in directions {
            let words = d.reading();
            if d.is_sign() {
                for w in words {
                    if let DirectionWord::Sign(g) = *w {
                        left += sign(list, glyph_of(g), left) + 0.2 * sp;
                    }
                }
                left += 0.4 * sp;
                continue;
            }
            let total: f32 = words.iter().map(width_of).sum::<f32>()
                + word_space * words.len().saturating_sub(1) as f32;
            let x = right - total;
            let mut cx = x;
            for w in words {
                cx += match *w {
                    DirectionWord::Text(t) => p.text(list, t, size, cx, base, paint),
                    DirectionWord::Sign(g) => sign(list, glyph_of(g), cx),
                } + word_space;
            }
            right = x - sp;
        }
    }

    /// Chord names and text over the beats; on the top view, also sections,
    /// tempo and volta brackets.
    fn marks(
        &self,
        list: &mut DisplayList,
        plan: &BarPlan,
        grid: &BarGrid,
        bx: &BarX,
        top_view: bool,
        paint: Paint,
    ) {
        let p = self.p;
        let sp = self.sp();
        let lines = &self.band.lines;
        let hw = p.width(glyphs::NOTEHEAD_BLACK);
        let mut text_right = f32::NEG_INFINITY;
        let mut fermatas: Vec<f32> = Vec::new();
        for beats in &plan.voices {
            for b in beats {
                let Some(onset) = b.onset else { continue };
                let x = bx.x_of(grid, onset) - hw / 2.0;
                if let (Some(kind), Some(base)) = (b.fermata, lines.fermata)
                    && !fermatas.iter().any(|f| (f - x).abs() < 0.1)
                {
                    let g = match kind {
                        oxiguitar_model::FermataKind::Short => glyphs::FERMATA_SHORT,
                        oxiguitar_model::FermataKind::Medium => glyphs::FERMATA,
                        oxiguitar_model::FermataKind::Long => glyphs::FERMATA_LONG,
                    };
                    let w = p.width(g);
                    p.glyph(list, g, x + hw / 2.0 - w / 2.0, base, paint);
                    fermatas.push(x);
                }
                if let (Some(name), Some(base)) = (&b.chord, lines.chord) {
                    p.text(list, name, chord_name_size(sp), x, base, paint);
                }
                // Cross-referenced chords rendered at bar level (after beat loop)
                // at their source onset positions, not stacked at the target beat.
                if let (false, Some(base)) = (b.text.is_empty(), lines.text) {
                    let size = 1.8 * sp;
                    let w = p.text_width(&b.text, size);
                    let x = x.max(text_right + 0.4 * sp).min(self.right - w).max(0.0);
                    text_right = x + p.text(list, &b.text, size, x, base, paint);
                }
            }
        }
        // Cross-referenced chords: render at bar level using source onset
        // to position each chord at the correct column in the merged grid.
        if let Some(base) = lines.chord {
            let dark_green = Paint::Custom(oxiguitar_display::Rgba {
                r: 0,
                g: 100,
                b: 0,
                a: 255,
            });
            let chord_size = chord_name_size(sp);
            // Collect unique cross-chords: deduplicate by (source_onset, name).
            let mut unique: BTreeSet<(Option<oxiguitar_model::Ratio>, &str)> = BTreeSet::new();
            for beats in &plan.voices {
                for b in beats {
                    for (onset, name) in &b.cross_chords {
                        unique.insert((*onset, name.as_str()));
                    }
                }
            }
            // Render each unique chord at its source onset position.
            // Compute x as a fraction of the bar width, since the source
            // track's grid may not be merged into the target's grid
            // (different system calls).
            let bar_width = (bx.end - bx.notes).max(0.001);
            let mut last_x: Option<f32> = None;
            let mut last_y: f32 = 0.0;
            for (onset, name) in unique {
                let x = match onset {
                    Some(o) => bx.notes + o.to_f64() as f32 * bar_width,
                    None => bx.notes,
                };
                // Stack vertically if too close to the previous chord.
                let y = if let Some(lx) = last_x {
                    if (x - lx).abs() < 0.5 * sp {
                        last_y + chord_size + 0.3 * sp
                    } else {
                        chord_size
                    }
                } else {
                    chord_size
                };
                p.text(list, name, chord_size, x, base - y, dark_green);
                last_x = Some(x);
                last_y = y;
            }
        }
        if !top_view {
            return;
        }
        let Some(mb) = self.score.master_bars.get(bx.index) else {
            return;
        };
        if let (Some(m), Some(base)) = (&mb.marker, lines.marker) {
            let style = p.page_text.get(PageField::Sections);
            let scale = section_scale(sp);
            let size = style.size * scale;
            let paint = style.paint(paint);
            // The letter's box and the name, as one piece placed in the bar
            // by the style's alignment; only the name is underlined.
            let pad = 0.35 * sp;
            let letter_w = p.styled_width(&m.letter, style, scale);
            let boxed = if m.letter.is_empty() {
                0.0
            } else {
                letter_w + 2.0 * pad + 0.5 * sp
            };
            let whole = boxed + p.styled_width(&m.text, style, scale);
            let (left, right) = (bx.start + 0.2 * sp, bx.end - 0.2 * sp);
            let mut x = match style.align {
                Align::Left => left,
                Align::Centre => (left + right - whole) / 2.0,
                Align::Right => right - whole,
            }
            .max(left);
            // Each part drawn from where it starts; `paint` is already the
            // style's colour or the bar's.
            let piece = TextStyle {
                align: Align::Left,
                ..*style
            };
            let at = |x: f32| (x, f32::INFINITY);
            if !m.letter.is_empty() {
                let w = letter_w;
                let rect = Rect::new(
                    x,
                    base - 0.75 * size - pad,
                    w + 2.0 * pad,
                    0.75 * size + 2.0 * pad,
                );
                let path = Path::new()
                    .move_to(rect.x, rect.y)
                    .line_to(rect.right(), rect.y)
                    .line_to(rect.right(), rect.bottom())
                    .line_to(rect.x, rect.bottom())
                    .close();
                list.stroke(path, 0.12 * sp, paint);
                let letter = TextStyle {
                    underline: false,
                    ..piece
                };
                p.styled(list, &m.letter, &letter, at(x + pad), base, (scale, paint));
                x = rect.right() + 0.5 * sp;
            }
            if !m.text.is_empty() {
                p.styled(list, &m.text, &piece, at(x), base, (scale, paint));
            }
        }
        if let Some(base) = lines.direction {
            self.directions(list, &mb.directions, bx, base, paint);
        }
        if let Some(base) = lines.tempo {
            let mut marks: Vec<(Ratio, f64)> = mb
                .tempo_changes
                .iter()
                .map(|t| (t.position, t.bpm))
                .collect();
            if bx.index == 0 && !marks.iter().any(|(pos, _)| pos.is_zero()) {
                marks.insert(0, (Ratio::ZERO, self.score.initial_tempo));
            }
            // Only real changes are shown, and a mark that would run into
            // the one before it in the bar is left out.
            let mut current = (bx.index > 0).then(|| tempo_before(self.score, bx.index));
            let mut free_from = f32::NEG_INFINITY;
            for (pos, bpm) in marks {
                if !(bpm.is_finite() && bpm > 0.0)
                    || current.is_some_and(|c| c.round() == bpm.round())
                {
                    continue;
                }
                let x = if pos.is_zero() {
                    bx.notes
                } else {
                    bx.x_of(grid, pos) - hw / 2.0
                };
                if x < free_from {
                    continue;
                }
                let scale = 0.7;
                p.glyph_scaled(list, glyphs::NOTE_QUARTER_UP, scale, x, base, Paint::Ink);
                let w = p.width(glyphs::NOTE_QUARTER_UP) * scale;
                let label = format!(" = {}", bpm.round());
                let size = 1.9 * sp;
                p.text(list, &label, size, x + w, base, Paint::Ink);
                free_from = x + w + p.text_width(&label, size) + sp;
                current = Some(bpm);
            }
        }
        if let Some(base) = lines.ending {
            let line_y = base - 1.6 * sp;
            let t = 0.12 * sp;
            let hook = 1.5 * sp;
            let mask = mb.alternate_endings;
            if mask != 0 {
                let previous = bx
                    .index
                    .checked_sub(1)
                    .and_then(|j| self.score.master_bars.get(j))
                    .map(|m| m.alternate_endings);
                let next = self
                    .score
                    .master_bars
                    .get(bx.index + 1)
                    .map(|m| m.alternate_endings);
                let starts = previous != Some(mask) || bx.cols.is_empty();
                let x0 = bx.start + 0.3 * sp;
                let x1 = bx.end - 0.3 * sp;
                if starts {
                    p.vline(list, x0, line_y, line_y + hook, t);
                    let label: Vec<String> = (0..16)
                        .filter(|k| mask & (1 << k) != 0)
                        .map(|k| format!("{}.", k + 1))
                        .collect();
                    p.text(
                        list,
                        &label.join(" "),
                        1.7 * sp,
                        x0 + 0.4 * sp,
                        line_y + 1.5 * sp,
                        Paint::Ink,
                    );
                }
                p.hline(list, if starts { x0 } else { bx.start }, x1, line_y, t);
                if next != Some(mask) && mb.repeat_end.is_some() {
                    p.vline(list, x1, line_y, line_y + hook, t);
                }
            }
            if let Some(n) = mb.repeat_end.filter(|n| *n > 2) {
                p.text_right(list, &format!("×{n}"), 1.7 * sp, bx.end, base, Paint::Ink);
            }
        }
    }
}

/// A stem: its x, where it joins the notes, where it ends, the y of the
/// note furthest along it, and its direction.
#[derive(Clone, Copy, Debug)]
struct Stem {
    x: f32,
    base: f32,
    tip: f32,
    far: f32,
    up: bool,
}

/// A diamond notehead for a natural harmonic.
/// A slash notehead for a note value (slash notation).
fn slash_head(value: NoteValue) -> G {
    match value {
        NoteValue::DoubleWhole | NoteValue::Whole => glyphs::NOTEHEAD_SLASH_WHOLE,
        NoteValue::Half => glyphs::NOTEHEAD_SLASH_HALF,
        _ => glyphs::NOTEHEAD_SLASH,
    }
}

fn diamond_head(value: NoteValue) -> G {
    match value {
        NoteValue::DoubleWhole | NoteValue::Whole => glyphs::NOTEHEAD_DIAMOND_WHOLE,
        NoteValue::Half => glyphs::NOTEHEAD_DIAMOND_HALF,
        _ => glyphs::NOTEHEAD_DIAMOND_BLACK,
    }
}

/// Tremolo-picking strokes for a beat: one for eighths, two for sixteenths,
/// three for shorter.
fn tremolo_glyph(b: &BeatInfo) -> Option<G> {
    let value = b
        .effects
        .tremolo_picking
        .or_else(|| b.notes.iter().find_map(|n| n.effects.tremolo_picking))?;
    let strokes: usize = match value {
        NoteValue::DoubleWhole | NoteValue::Whole | NoteValue::Half | NoteValue::Quarter => 0,
        NoteValue::Eighth => 1,
        NoteValue::Sixteenth => 2,
        _ => 3,
    };
    strokes
        .checked_sub(1)
        .and_then(|i| glyphs::TREMOLO.get(i))
        .copied()
}

/// The voices of a bar that have something to draw, by index.
fn shown_voices(plan: &BarPlan) -> Vec<usize> {
    plan.voices
        .iter()
        .enumerate()
        .filter(|(_, v)| v.iter().any(|b| b.kind != BeatKind::Empty))
        .map(|(i, _)| i)
        .collect()
}

/// `text`, shortened with an ellipsis if it is wider than `room` points.
fn fit_text(p: &Painter<'_>, text: &str, size: f32, room: f32) -> String {
    if p.text_width(text, size) <= room {
        return text.to_owned();
    }
    let mut chars: Vec<char> = text.chars().collect();
    while !chars.is_empty() {
        chars.pop();
        let candidate: String = chars.iter().collect::<String>().trim_end().to_owned() + "…";
        if p.text_width(&candidate, size) <= room {
            return candidate;
        }
    }
    String::new()
}

/// The glyphs of a tuplet's mark: its number of notes ("3") when it takes
/// the usual time, the full ratio ("5:3") otherwise, so any grouping reads
/// unambiguously.
fn tuplet_label(t: Tuplet) -> Vec<G> {
    let digits = |n: u8| -> Vec<G> {
        n.to_string()
            .chars()
            .filter_map(|c| c.to_digit(10))
            .map(glyphs::tuplet_digit)
            .collect()
    };
    let mut out = digits(t.notes);
    if !usual_tuplet(t) {
        out.push(glyphs::TUPLET_COLON);
        out.extend(digits(t.in_time_of));
    }
    out
}

/// Whether a tuplet takes the time readers assume from its number alone:
/// the power of two just below it (3:2, 5:4, 6:4, 7:4, 9:8 … 15:8), or 3
/// for duplets and quadruplets (2:3, 4:3).
fn usual_tuplet(t: Tuplet) -> bool {
    let n = u32::from(t.notes);
    let m = u32::from(t.in_time_of);
    match n {
        0 | 1 => true,
        2 | 4 => m == 3,
        _ => m.is_power_of_two() && m < n && n < 2 * m,
    }
}

/// Consecutive beats that form one tuplet: they share the ratio and add up
/// to its number of notes of the shortest value among them. Force Groups
/// (a beat's `tuplet_group`) joins the equal tuplets that follow it into
/// its group, up to the next beat that starts a group of its own.
fn tuplet_groups(beats: &[BeatInfo]) -> Vec<(std::ops::Range<usize>, Tuplet)> {
    let mut out: Vec<(std::ops::Range<usize>, Tuplet)> = Vec::new();
    for (range, t) in tuplet_groups_at(beats, 0) {
        let joins = out.last().is_some_and(|(prev, pt)| {
            *pt == t
                && prev.end == range.start
                && beats.get(prev.start).is_some_and(|b| b.tuplet_group)
                && !beats.get(range.start).is_some_and(|b| b.tuplet_group)
        });
        match out.last_mut() {
            Some((prev, _)) if joins => prev.end = range.end,
            _ => out.push((range, t)),
        }
    }
    out
}

/// The tuplet groups of the tuplets at `level` (0 the outermost, 1 one
/// nested in it).
fn tuplet_groups_at(beats: &[BeatInfo], level: usize) -> Vec<(std::ops::Range<usize>, Tuplet)> {
    let at = |b: &BeatInfo| b.tuplets.get(level).copied();
    let mut out = Vec::new();
    let mut i = 0;
    while i < beats.len() {
        let Some(t) = beats.get(i).and_then(|b| b.onset.and(at(b))) else {
            i += 1;
            continue;
        };
        let start = i;
        let mut written = Ratio::ZERO;
        let mut shortest = NoteValue::DoubleWhole;
        while let Some(b) = beats.get(i) {
            if at(b) != Some(t) || b.onset.is_none() {
                break;
            }
            written = written + dotted(b.value, b.dots);
            shortest = shortest.max(b.value);
            i += 1;
            let full = shortest
                .length()
                .checked_mul(Ratio::from_integer(i64::from(t.notes)))
                .unwrap_or(Ratio::ZERO);
            if written >= full {
                break;
            }
        }
        out.push((start..i, t));
    }
    out
}

/// The written length of a note value with its dots.
fn dotted(value: NoteValue, dots: u8) -> Ratio {
    let base = value.length();
    let mut total = base;
    let mut add = base;
    for _ in 0..dots.min(4) {
        add = add
            .checked_div(Ratio::from_integer(2))
            .unwrap_or(Ratio::ZERO);
        total = total + add;
    }
    total
}

/// The clef glyph and the staff step of its reference line.
fn clef_glyph(clef: Clef) -> (G, i32) {
    match clef {
        Clef::Treble => (glyphs::G_CLEF, 2),
        Clef::Treble8vb => (glyphs::G_CLEF_8VB, 2),
        Clef::Bass => (glyphs::F_CLEF, 6),
        Clef::Bass8vb => (glyphs::F_CLEF_8VB, 6),
        Clef::Alto => (glyphs::C_CLEF, 4),
        Clef::Tenor => (glyphs::C_CLEF, 6),
        Clef::Neutral => (glyphs::PERCUSSION_CLEF, 4),
    }
}

/// Staff steps of the naturals that cancel the old key's accidentals when
/// the key changes from `old` to `new` fifths.
fn cancelled_steps(old: i8, new: i8, clef: Clef) -> Vec<i32> {
    let kept = if old.signum() == new.signum() {
        usize::from(new.unsigned_abs())
    } else {
        0
    };
    key_signature_steps_for(old, clef)
        .into_iter()
        .skip(kept)
        .map(|(step, _)| step)
        .collect()
}

fn key_signature_steps_for(fifths: i8, clef: Clef) -> Vec<(i32, i8)> {
    if clef == Clef::Neutral {
        return Vec::new();
    }
    key_signature_steps(
        oxiguitar_model::KeySignature {
            fifths,
            mode: oxiguitar_model::KeyMode::Major,
        },
        clef,
    )
}

/// The tempo in force when bar `index` starts.
fn tempo_before(score: &Score, index: usize) -> f64 {
    score
        .master_bars
        .iter()
        .take(index)
        .rev()
        .flat_map(|mb| mb.tempo_changes.iter().rev())
        .map(|t| t.bpm)
        .find(|b| b.is_finite() && *b > 0.0)
        .unwrap_or(score.initial_tempo)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tuplets_show_a_ratio_only_when_unusual() {
        let t = |notes, in_time_of| Tuplet { notes, in_time_of };
        for usual in [
            t(3, 2),
            t(5, 4),
            t(6, 4),
            t(7, 4),
            t(9, 8),
            t(13, 8),
            t(2, 3),
            t(4, 3),
        ] {
            assert!(usual_tuplet(usual), "{usual:?}");
            assert_eq!(tuplet_label(usual).len(), usual.notes.to_string().len());
        }
        for unusual in [t(5, 3), t(3, 4), t(6, 8), t(7, 6), t(4, 2), t(11, 4)] {
            assert!(!usual_tuplet(unusual), "{unusual:?}");
        }
        let label = tuplet_label(t(10, 7));
        assert_eq!(label.len(), 4); // 1 0 : 7
        assert_eq!(label.get(2), Some(&glyphs::TUPLET_COLON));
    }

    #[test]
    fn dotted_lengths() {
        let r = |n, d| Ratio::new(n, d).unwrap_or(Ratio::ZERO);
        assert_eq!(dotted(NoteValue::Quarter, 0), r(1, 4));
        assert_eq!(dotted(NoteValue::Quarter, 1), r(3, 8));
        assert_eq!(dotted(NoteValue::Quarter, 2), r(7, 16));
    }
}
