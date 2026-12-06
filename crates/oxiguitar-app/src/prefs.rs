// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The settings that last from one session to the next, kept
//! under the `view` key of settings.json: the View menu's and, since #339,
//! the Settings dialog's. They are things a user sets once (Mateus, 18 Oct
//! 2026), so the app remembers them. No window code here.

use oxiguitar_layout::{BarNumbers, Layout, Paper, TimeSymbols};
use serde_json::{Map, Value, json};

/// The settings key.
pub(crate) const KEY: &str = "view";

/// Names in settings.json, in `Layout::ALL` and `Paper::ALL` order.
const LAYOUTS: [&str; 4] = ["page", "vertical", "horizontal", "parchment"];
const PAPERS: [&str; 2] = ["a4", "letter"];
/// In `BarNumbers::ALL` order.
const BAR_NUMBERS: [&str; 3] = ["all", "first_of_row", "none"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ViewPrefs {
    /// The window's own colours as the user picked them in View → Dark
    /// Interface; `None` until then, and the window follows the desktop's
    /// light or dark setting, light when it says nothing (Mateus, 27 Oct
    /// 2026, for the AppImage catalog, replacing "dark by default").
    pub(crate) dark_interface: Option<bool>,
    /// Light notation on a dark page; off by default, so the page is white.
    pub(crate) dark_page: bool,
    /// Dynamics on the page; off by default, as they clutter it (Mateus,
    /// 20 Oct 2026).
    pub(crate) dynamics: bool,
    pub(crate) layout: Layout,
    pub(crate) paper: Paper,
    /// Score zoom factor (0.25–4.0); persisted as a raw f32.
    pub(crate) score_zoom: f32,
    /// Interface zoom factor (snaps to UI_ZOOMS steps); persisted as a raw
    /// f32. Both default to 1.0 so the user's zoom is remembered across
    /// restarts (Mateus, 31 Oct 2026).
    pub(crate) ui_zoom: f32,
    /// Play a 1-beat preview after each note edit (#246); on by default.
    pub(crate) play_engraved_beat: bool,
    /// Settings → the player's count-in and metronome at the start of a
    /// session (#339); the Player tab's buttons still change them for the
    /// session only. Both off by default.
    pub(crate) count_in: bool,
    pub(crate) metronome: bool,
    /// Settings → Viewer → Show bar numbers (#378).
    pub(crate) bar_numbers: BarNumbers,
    /// Settings → Viewer → Time signature symbols, for the score (the
    /// staff) and the tablature each (#380); both off by default. Kept as
    /// `{"staff": bool, "tab": bool}`.
    pub(crate) time_symbols: TimeSymbols,
    /// Settings → Viewer → Distinguish hammer-ons and pull-offs (#387);
    /// off by default.
    pub(crate) hp_letters: bool,
}

// f32 doesn't implement Eq (NaN != NaN), but our zoom values are never NaN.
impl Eq for ViewPrefs {}

impl Default for ViewPrefs {
    fn default() -> ViewPrefs {
        ViewPrefs {
            dark_interface: None,
            dark_page: false,
            dynamics: false,
            layout: Layout::Page,
            paper: Paper::A4,
            score_zoom: 1.0,
            ui_zoom: 1.0,
            play_engraved_beat: true,
            count_in: false,
            metronome: false,
            bar_numbers: BarNumbers::default(),
            time_symbols: TimeSymbols::default(),
            hp_letters: false,
        }
    }
}

impl ViewPrefs {
    /// Reads the preferences from the `view` value; anything missing or of
    /// the wrong type keeps its default.
    pub(crate) fn from_value(value: Option<&Value>) -> ViewPrefs {
        let d = ViewPrefs::default();
        let Some(Value::Object(map)) = value else {
            return d;
        };
        let flag = |k: &str, default: bool| map.get(k).and_then(Value::as_bool).unwrap_or(default);
        let pick = |k: &str, names: &[&str]| {
            map.get(k)
                .and_then(Value::as_str)
                .and_then(|n| names.iter().position(|x| x.eq_ignore_ascii_case(n)))
        };
        ViewPrefs {
            dark_interface: map.get("dark_interface").and_then(Value::as_bool),
            dark_page: flag("dark_page", d.dark_page),
            dynamics: flag("dynamics", d.dynamics),
            layout: pick("layout", &LAYOUTS)
                .and_then(|i| Layout::ALL.get(i).copied())
                .unwrap_or(d.layout),
            paper: pick("paper", &PAPERS)
                .and_then(|i| Paper::ALL.get(i).copied())
                .unwrap_or(d.paper),
            score_zoom: map
                .get("score_zoom")
                .and_then(Value::as_f64)
                .map(|v| v as f32)
                .unwrap_or(d.score_zoom),
            ui_zoom: map
                .get("ui_zoom")
                .and_then(Value::as_f64)
                .map(|v| v as f32)
                .unwrap_or(d.ui_zoom),
            play_engraved_beat: flag("play_engraved_beat", d.play_engraved_beat),
            count_in: flag("count_in", d.count_in),
            metronome: flag("metronome", d.metronome),
            bar_numbers: pick("bar_numbers", &BAR_NUMBERS)
                .and_then(|i| BarNumbers::ALL.get(i).copied())
                .unwrap_or(d.bar_numbers),
            time_symbols: {
                let symbols = map.get("time_symbols");
                let on = |k: &str| symbols.and_then(|v| v.get(k)).and_then(Value::as_bool);
                TimeSymbols {
                    staff: on("staff").unwrap_or(d.time_symbols.staff),
                    tab: on("tab").unwrap_or(d.time_symbols.tab),
                }
            },
            hp_letters: flag("hp_letters", d.hp_letters),
        }
    }

    /// The `view` value for these preferences. Keys a later version added
    /// to `old` are kept.
    pub(crate) fn to_value(self, old: Option<&Value>) -> Value {
        let mut map = match old {
            Some(Value::Object(m)) => m.clone(),
            _ => Map::new(),
        };
        let name = |all: &[&'static str], i: Option<usize>| all.get(i.unwrap_or(0)).copied();
        match self.dark_interface {
            Some(dark) => map.insert("dark_interface".into(), json!(dark)),
            None => map.remove("dark_interface"),
        };
        map.insert("dark_page".into(), json!(self.dark_page));
        map.insert("dynamics".into(), json!(self.dynamics));
        map.insert(
            "layout".into(),
            json!(name(
                &LAYOUTS,
                Layout::ALL.iter().position(|l| *l == self.layout)
            )),
        );
        map.insert(
            "paper".into(),
            json!(name(
                &PAPERS,
                Paper::ALL.iter().position(|p| *p == self.paper)
            )),
        );
        map.insert("score_zoom".into(), json!(self.score_zoom));
        map.insert("ui_zoom".into(), json!(self.ui_zoom));
        map.insert("play_engraved_beat".into(), json!(self.play_engraved_beat));
        map.insert("count_in".into(), json!(self.count_in));
        map.insert("metronome".into(), json!(self.metronome));
        map.insert(
            "bar_numbers".into(),
            json!(name(
                &BAR_NUMBERS,
                BarNumbers::ALL.iter().position(|b| *b == self.bar_numbers)
            )),
        );
        map.insert(
            "time_symbols".into(),
            json!({"staff": self.time_symbols.staff, "tab": self.time_symbols.tab}),
        );
        map.insert("hp_letters".into(), json!(self.hp_letters));
        Value::Object(map)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_follow_the_desktop_with_a_white_page() {
        let d = ViewPrefs::from_value(None);
        assert!(d.dark_interface.is_none() && !d.dark_page && !d.dynamics);
        assert_eq!(ViewPrefs::from_value(Some(&json!("nonsense"))), d);
        assert_eq!(d.score_zoom, 1.0);
        assert_eq!(d.ui_zoom, 1.0);
        assert_eq!(d.bar_numbers, BarNumbers::FirstOfRow);
        assert_eq!(d.time_symbols, TimeSymbols::default());
    }

    #[test]
    fn a_session_starts_without_count_in_or_metronome_until_settings_say_so() {
        let d = ViewPrefs::from_value(None);
        assert!(!d.count_in && !d.metronome);
        let on = ViewPrefs::from_value(Some(&json!({"count_in": true, "metronome": true})));
        assert!(on.count_in && on.metronome);
        assert_eq!(on.to_value(None)["metronome"], json!(true));
    }

    #[test]
    fn round_trip_keeps_unknown_keys() {
        let p = ViewPrefs {
            dark_interface: Some(false),
            dark_page: true,
            dynamics: true,
            layout: Layout::Horizontal,
            paper: Paper::Letter,
            score_zoom: 2.0,
            ui_zoom: 1.25,
            play_engraved_beat: true,
            count_in: true,
            metronome: true,
            bar_numbers: BarNumbers::All,
            time_symbols: TimeSymbols {
                staff: false,
                tab: true,
            },
            hp_letters: true,
        };
        let v = p.to_value(Some(&json!({"later": 3})));
        assert_eq!(v["hp_letters"], json!(true));
        assert_eq!(v["layout"], json!("horizontal"));
        assert_eq!(v["bar_numbers"], json!("all"));
        assert_eq!(v["time_symbols"], json!({"staff": false, "tab": true}));
        assert_eq!(v["paper"], json!("letter"));
        assert_eq!(v["later"], json!(3));
        assert_eq!(v["score_zoom"], json!(2.0));
        assert_eq!(v["ui_zoom"], json!(1.25));
        assert_eq!(ViewPrefs::from_value(Some(&v)), p);
    }

    #[test]
    fn following_the_desktop_writes_no_choice() {
        let p = ViewPrefs::default();
        let v = p.to_value(Some(&json!({"dark_interface": true})));
        assert!(v.get("dark_interface").is_none());
        assert_eq!(ViewPrefs::from_value(Some(&v)).dark_interface, None);
        let dark = ViewPrefs {
            dark_interface: Some(true),
            ..p
        };
        assert_eq!(dark.to_value(None)["dark_interface"], json!(true));
    }

    #[test]
    fn wrong_values_keep_their_defaults() {
        let p = ViewPrefs::from_value(Some(
            &json!({"dark_page": "yes", "layout": "sideways", "paper": "Letter", "score_zoom": "fast", "ui_zoom": true}),
        ));
        assert!(!p.dark_page);
        assert_eq!(p.layout, Layout::Page);
        assert_eq!(p.paper, Paper::Letter);
        assert_eq!(p.score_zoom, 1.0);
        assert_eq!(p.ui_zoom, 1.0);
    }
}
