// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! Reading a tool's options strictly: an unknown key or a value of the
//! wrong kind is an error that says why, in a sentence the caller can act
//! on (a language model reads them), never a silent default.

use serde_json::{Map, Value};

/// A tool's options, checked to hold only `keys`.
pub(crate) struct Opts<'a>(&'a Map<String, Value>);

impl<'a> Opts<'a> {
    pub(crate) fn new(map: &'a Map<String, Value>, keys: &[&str]) -> Result<Opts<'a>, String> {
        match map.keys().find(|k| !keys.contains(&k.as_str())) {
            Some(k) if keys.is_empty() => {
                Err(format!("unknown option {k:?}: this tool takes none"))
            }
            Some(k) => Err(format!(
                "unknown option {k:?}; the options are {}",
                keys.join(", ")
            )),
            None => Ok(Opts(map)),
        }
    }

    pub(crate) fn has(&self, key: &str) -> bool {
        self.0.contains_key(key)
    }

    pub(crate) fn get(&self, key: &str) -> Option<&'a Value> {
        self.0.get(key)
    }

    /// Whether any of `keys` is given.
    pub(crate) fn any(&self, keys: &[&str]) -> bool {
        keys.iter().any(|k| self.has(k))
    }

    pub(crate) fn bool(&self, key: &str) -> Result<Option<bool>, String> {
        match self.0.get(key) {
            None => Ok(None),
            Some(Value::Bool(b)) => Ok(Some(*b)),
            Some(_) => Err(format!("{key:?} is true or false")),
        }
    }

    pub(crate) fn flag(&self, key: &str, default: bool) -> Result<bool, String> {
        Ok(self.bool(key)?.unwrap_or(default))
    }

    /// A whole number from `min` to `max`.
    pub(crate) fn int(&self, key: &str, min: i64, max: i64) -> Result<Option<i64>, String> {
        match self.0.get(key) {
            None => Ok(None),
            Some(v) => int(v, min, max)
                .map(Some)
                .map_err(|why| format!("{key:?} {why}")),
        }
    }

    /// A number from `min` to `max`.
    pub(crate) fn number(&self, key: &str, min: f64, max: f64) -> Result<Option<f64>, String> {
        match self.0.get(key) {
            None => Ok(None),
            Some(v) => match v.as_f64() {
                Some(n) if (min..=max).contains(&n) => Ok(Some(n)),
                _ => Err(format!("{key:?} is a number from {min} to {max}")),
            },
        }
    }

    pub(crate) fn text(&self, key: &str) -> Result<Option<&'a str>, String> {
        match self.0.get(key) {
            None => Ok(None),
            Some(Value::String(s)) => Ok(Some(s)),
            Some(_) => Err(format!("{key:?} is text")),
        }
    }

    /// One of `choices`, by its place there.
    pub(crate) fn choice(&self, key: &str, choices: &[&str]) -> Result<Option<usize>, String> {
        match self.text(key)? {
            None => Ok(None),
            Some(s) => choices
                .iter()
                .position(|c| c.eq_ignore_ascii_case(s.trim()))
                .map(Some)
                .ok_or_else(|| format!("{key:?} is one of {}", quoted(choices))),
        }
    }
}

/// A whole number from `min` to `max`, or why not.
pub(crate) fn int(v: &Value, min: i64, max: i64) -> Result<i64, String> {
    match v.as_i64() {
        Some(n) if (min..=max).contains(&n) => Ok(n),
        _ => Err(format!("is a whole number from {min} to {max}")),
    }
}

/// `"a", "b" or "c"`.
pub(crate) fn quoted(choices: &[&str]) -> String {
    let q: Vec<String> = choices.iter().map(|c| format!("{c:?}")).collect();
    match q.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} or {last}", rest.join(", ")),
        _ => q.join(""),
    }
}
