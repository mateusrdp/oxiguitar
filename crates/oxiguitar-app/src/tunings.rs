// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The user's own tunings (#447), kept in settings.json under `tunings`:
//! each a name and its notes from the lowest string, as the Track tab
//! writes them, `{"Open C6": "C2 A2 C3 G3 C4 E4"}`. No window code here.

use std::collections::BTreeMap;

use oxiguitar_model::Pitch;
use serde_json::{Map, Value, json};

use crate::track_form::{STRING_COUNTS, notes_text, parse_notes};

/// The settings key.
pub(crate) const KEY: &str = "tunings";

/// The saved tunings by name, each highest string first, as a staff holds
/// its own. The order of the names is the order they are listed in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Tunings(BTreeMap<String, Vec<Pitch>>);

/// A saved tuning's notes; `None` when they aren't notes for a number of
/// strings a track can have.
fn read(notes: &Value) -> Option<Vec<Pitch>> {
    let mut tuning = parse_notes(notes.as_str()?).ok()?;
    tuning.reverse();
    STRING_COUNTS.contains(&tuning.len()).then_some(tuning)
}

impl Tunings {
    /// Reads the `tunings` value, leaving out what [`read`] refuses.
    pub(crate) fn from_value(value: Option<&Value>) -> Tunings {
        let saved = value.and_then(Value::as_object).into_iter().flatten();
        Tunings(
            saved
                .filter_map(|(name, notes)| Some((name.clone(), read(notes)?)))
                .collect(),
        )
    }

    /// The `tunings` value for these. Entries of `old` that can't be read
    /// are kept: a slip in a file edited by hand must not lose the tuning.
    pub(crate) fn to_value(&self, old: Option<&Value>) -> Value {
        let unread = old.and_then(Value::as_object).into_iter().flatten();
        let mut map: Map<String, Value> = unread
            .filter(|(_, notes)| read(notes).is_none())
            .map(|(name, notes)| (name.clone(), notes.clone()))
            .collect();
        map.extend(
            self.0
                .iter()
                .map(|(name, tuning)| (name.clone(), json!(notes_text(tuning)))),
        );
        Value::Object(map)
    }

    pub(crate) fn names(&self) -> impl Iterator<Item = &str> {
        self.0.keys().map(String::as_str)
    }

    /// The tuning at `index` in [`Tunings::names`].
    pub(crate) fn get(&self, index: usize) -> Option<&[Pitch]> {
        self.0.values().nth(index).map(Vec::as_slice)
    }

    /// Where `tuning` is in [`Tunings::names`], and its name.
    pub(crate) fn find(&self, tuning: &[Pitch]) -> Option<(usize, &str)> {
        self.0
            .iter()
            .enumerate()
            .find(|(_, (_, saved))| *saved == tuning)
            .map(|(i, (name, _))| (i, name.as_str()))
    }

    /// Saves `tuning` as `name`, in place of the tuning that had the name;
    /// a tuning has one name, so this also renames it, and an empty name
    /// forgets it. Whether anything changed.
    pub(crate) fn save(&mut self, name: &str, tuning: &[Pitch]) -> bool {
        let name = name.trim();
        if tuning.is_empty() || self.find(tuning).map_or("", |(_, n)| n) == name {
            return false;
        }
        self.0.retain(|_, saved| saved != tuning);
        if !name.is_empty() {
            self.0.insert(name.to_owned(), tuning.to_vec());
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn high_first(notes: &str) -> Vec<Pitch> {
        read(&json!(notes)).unwrap()
    }

    #[test]
    fn a_tuning_is_saved_renamed_replaced_and_forgotten() {
        let (a, b) = (
            high_first("B1 A2 E3 B3 E4 D5"),
            high_first("D2 A2 D3 G3 A3 D4"),
        );
        let mut t = Tunings::default();
        assert!(t.save(" Portuguese ", &a));
        assert!(!t.save("Portuguese", &a), "the same again changes nothing");
        assert_eq!(t.find(&a), Some((0, "Portuguese")));
        assert_eq!(t.get(0), Some(a.as_slice()));
        assert!(t.save("Lisboa", &a));
        assert_eq!(t.names().collect::<Vec<_>>(), ["Lisboa"]);
        // The name now stands for other notes.
        assert!(t.save("Lisboa", &b));
        assert_eq!((t.find(&a), t.find(&b)), (None, Some((0, "Lisboa"))));
        assert!(t.save("", &b));
        assert_eq!(t, Tunings::default());
        assert!(!t.save("", &b));
        assert!(!t.save("No strings", &[]));
    }

    #[test]
    fn settings_round_trip_and_keep_what_cannot_be_read() {
        let old = json!({
            "Mine": "Eb2 Ab2 C#3",
            "Slip": "D2 H2 D3",
            "Two strings": "D2 A2",
            "Odd": 3,
        });
        let mut t = Tunings::from_value(Some(&old));
        assert_eq!(t.names().collect::<Vec<_>>(), ["Mine"]);
        assert!(t.save("New", &high_first("C2 G2 C3 G3")));
        let value = t.to_value(Some(&old));
        assert_eq!(
            value,
            json!({
                "Mine": "E♭2 A♭2 C♯3",
                "New": "C2 G2 C3 G3",
                "Slip": "D2 H2 D3",
                "Two strings": "D2 A2",
                "Odd": 3,
            })
        );
        assert_eq!(Tunings::from_value(Some(&value)), t);
        for wrong in [None, Some(&json!("nonsense"))] {
            assert_eq!(Tunings::from_value(wrong), Tunings::default());
        }
    }
}
