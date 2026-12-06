// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! Which Inspector sections are folded (#389): a click on a section's
//! heading hides its rows, as a click on a palette group's does, so long
//! tabs (Track, Bar) show only what the user works with. A section is
//! named by a stable key: a core heading's id (`heading-tempo`), or `plugin/SECTION/TITLE`
//! for a plugin's section in the Track tab. Unlike the palette's groups
//! the choice is kept in settings.json under `inspector`, since a section
//! one never uses stays unused from one session to the next. No window
//! code here.

use std::collections::BTreeSet;

use serde_json::{Map, Value, json};

use crate::effect_form::{Field, Kind};

/// The settings key.
pub(crate) const KEY: &str = "inspector";

/// The folded sections, by key.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Folds {
    folded: BTreeSet<String>,
}

impl Folds {
    /// Reads the folded sections from the `inspector` value; anything of
    /// the wrong type is left out.
    pub(crate) fn from_value(value: Option<&Value>) -> Folds {
        let folded = value
            .and_then(|v| v.get("folded"))
            .and_then(Value::as_array)
            .map(|keys| {
                keys.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        Folds { folded }
    }

    /// The `inspector` value for these folds. Keys a later version added
    /// to `old` are kept.
    pub(crate) fn to_value(&self, old: Option<&Value>) -> Value {
        let mut map = match old {
            Some(Value::Object(m)) => m.clone(),
            _ => Map::new(),
        };
        map.insert("folded".into(), json!(self.folded));
        Value::Object(map)
    }

    pub(crate) fn toggle(&mut self, key: &str) {
        if !self.folded.remove(key) {
            self.folded.insert(key.to_owned());
        }
    }

    pub(crate) fn is_folded(&self, key: &str) -> bool {
        self.folded.contains(key)
    }

    /// A tab's rows as shown: a folded heading keeps its place, marked
    /// folded (its value 1), and the rows up to the next heading are left
    /// out. Rows before the first heading are always shown.
    pub(crate) fn fold(&self, rows: Vec<Field>) -> Vec<Field> {
        let mut hiding = false;
        rows.into_iter()
            .filter_map(|mut f| {
                if f.kind == Kind::Heading {
                    hiding = !f.id.is_empty() && self.is_folded(f.id);
                    f.value = i32::from(hiding);
                    return Some(f);
                }
                (!hiding).then_some(f)
            })
            .collect()
    }
}

/// The key of a plugin's section in the Track tab.
pub(crate) fn section_key(plugin: &str, section: &str) -> String {
    format!("plugin/{plugin}/{section}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effect_form::{heading, switch};

    fn rows() -> Vec<Field> {
        vec![
            switch("first", "Before any heading", false),
            heading("time", "Time".into()),
            switch("free", "Free time", false),
            heading("tempo", "Tempo".into()),
            switch("feel", "Feel", true),
        ]
    }

    #[test]
    fn a_folded_section_keeps_its_heading_and_hides_its_rows() {
        let mut folds = Folds::default();
        assert_eq!(folds.fold(rows()), rows());
        folds.toggle("time");
        let shown: Vec<(&str, i32)> = folds.fold(rows()).iter().map(|f| (f.id, f.value)).collect();
        assert_eq!(
            shown,
            [("first", 0), ("time", 1), ("tempo", 0), ("feel", 1)]
        );
        folds.toggle("time");
        assert_eq!(folds.fold(rows()), rows());
    }

    #[test]
    fn folds_are_kept_with_the_settings_and_unknown_keys_survive() {
        let mut folds = Folds::default();
        folds.toggle("tempo");
        folds.toggle(&section_key("oxiguitar.wah", "pedal"));
        let v = folds.to_value(Some(&json!({"later": 1})));
        assert_eq!(v["later"], json!(1));
        assert_eq!(Folds::from_value(Some(&v)), folds);
        assert!(Folds::from_value(Some(&v)).is_folded("plugin/oxiguitar.wah/pedal"));
        assert_eq!(
            Folds::from_value(Some(&json!({"folded": "x"}))),
            Folds::default()
        );
        assert_eq!(Folds::from_value(None), Folds::default());
    }
}
