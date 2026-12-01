// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! How the page draws the score's own text, as the user set it in View →
//! Settings → Viewer (#367): for each of the Song tab's fields and the
//! section names, whether it is shown, its font family, size, bold, italic,
//! underline, alignment and colour. Kept under the `page_text` key of
//! settings.json. No window code here; the faces are found by `faces.rs`.

use oxiguitar_display::Rgba;
use oxiguitar_layout::{Align, PageField, PageText};
use serde_json::{Map, Value, json};

/// The settings key.
pub(crate) const KEY: &str = "page_text";

/// The bundled text font's family: the page's text until the user picks
/// another.
pub(crate) const DEFAULT_FAMILY: &str = "Noto Sans";

/// Sizes a field can take, in points.
pub(crate) const SIZES: std::ops::RangeInclusive<i32> = 4..=96;

/// Alignments' names in settings.json, in `Align::ALL` order.
const ALIGNS: [&str; 3] = ["left", "centre", "right"];

/// The colours offered besides the field's usual one: the Bar tab's
/// swatches, so the window has one palette.
pub(crate) const SWATCHES: [Rgba; 7] = [
    Rgba::rgb(0xFF, 0x44, 0x44),
    Rgba::rgb(0xFF, 0x8C, 0x00),
    Rgba::rgb(0xFF, 0xD7, 0x00),
    Rgba::rgb(0x44, 0xCC, 0x44),
    Rgba::rgb(0x44, 0x88, 0xFF),
    Rgba::rgb(0xAA, 0x44, 0xFF),
    Rgba::rgb(0xFF, 0x44, 0xAA),
];

/// One field's style as the user set it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FieldStyle {
    pub(crate) shown: bool,
    pub(crate) family: String,
    /// In points. The dialog sets whole points; the defaults need not be
    /// (the sections' 9.9).
    pub(crate) size: f32,
    pub(crate) bold: bool,
    pub(crate) italic: bool,
    pub(crate) underline: bool,
    pub(crate) align: Align,
    /// `None`: the field's usual colour.
    pub(crate) colour: Option<Rgba>,
}

impl FieldStyle {
    /// The face this style needs: family, bold, italic.
    pub(crate) fn face(&self) -> Face {
        Face {
            family: self.family.clone(),
            bold: self.bold,
            italic: self.italic,
        }
    }

    /// The colour's place among [`SWATCHES`] counted from 1; 0 for the usual
    /// colour, -1 for a colour that is none of them (set in settings.json).
    pub(crate) fn swatch(&self) -> i32 {
        match self.colour {
            None => 0,
            Some(c) => SWATCHES
                .iter()
                .position(|s| *s == c)
                .map_or(-1, |i| i as i32 + 1),
        }
    }
}

/// A font face as the user names it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct Face {
    pub(crate) family: String,
    pub(crate) bold: bool,
    pub(crate) italic: bool,
}

/// Every field's style, in `PageField::ALL` order.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PageTextPrefs {
    fields: Vec<FieldStyle>,
}

impl Default for PageTextPrefs {
    /// The engraver's own defaults, in the bundled font.
    fn default() -> PageTextPrefs {
        let d = PageText::default();
        PageTextPrefs {
            fields: PageField::ALL
                .iter()
                .map(|f| {
                    let s = d.get(*f);
                    FieldStyle {
                        shown: s.shown,
                        family: DEFAULT_FAMILY.to_owned(),
                        size: s.size,
                        bold: false,
                        italic: false,
                        underline: s.underline,
                        align: s.align,
                        colour: s.colour,
                    }
                })
                .collect(),
        }
    }
}

/// What a change in the dialog sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Change {
    Shown(bool),
    Size(i32),
    Bold(bool),
    Italic(bool),
    Underline(bool),
    /// An index into `Align::ALL`.
    Align(usize),
    /// A swatch: 0 the usual colour, then [`SWATCHES`] from 1.
    Colour(usize),
}

impl PageTextPrefs {
    /// The style of `field`.
    pub(crate) fn get(&self, field: PageField) -> &FieldStyle {
        let i = PageField::ALL.iter().position(|f| *f == field).unwrap_or(0);
        &self.fields[i]
    }

    fn get_mut(&mut self, field: PageField) -> &mut FieldStyle {
        let i = PageField::ALL.iter().position(|f| *f == field).unwrap_or(0);
        &mut self.fields[i]
    }

    /// Every field with its style, in the Song tab's order.
    pub(crate) fn iter(&self) -> impl Iterator<Item = (PageField, &FieldStyle)> {
        PageField::ALL.iter().copied().zip(self.fields.iter())
    }

    /// Applies a change to `field`: whether anything changed.
    pub(crate) fn change(&mut self, field: PageField, change: Change) -> bool {
        let before = self.get(field).clone();
        let s = self.get_mut(field);
        match change {
            Change::Shown(on) => s.shown = on,
            Change::Size(size) => s.size = size.clamp(*SIZES.start(), *SIZES.end()) as f32,
            Change::Bold(on) => s.bold = on,
            Change::Italic(on) => s.italic = on,
            Change::Underline(on) => s.underline = on,
            Change::Align(i) => s.align = Align::ALL.get(i).copied().unwrap_or(s.align),
            Change::Colour(0) => s.colour = None,
            Change::Colour(i) => s.colour = SWATCHES.get(i - 1).copied().or(s.colour),
        }
        *self.get(field) != before
    }

    /// Sets `field`'s family: whether it changed.
    pub(crate) fn set_family(&mut self, field: PageField, family: &str) -> bool {
        let s = self.get_mut(field);
        let changed = s.family != family;
        family.clone_into(&mut s.family);
        changed
    }

    /// Reads the styles from the `page_text` value; a field, or a part of
    /// one, missing or of the wrong type keeps its default.
    pub(crate) fn from_value(value: Option<&Value>) -> PageTextPrefs {
        let mut prefs = PageTextPrefs::default();
        let Some(Value::Object(map)) = value else {
            return prefs;
        };
        for field in PageField::ALL {
            let Some(Value::Object(m)) = map.get(field.key()) else {
                continue;
            };
            let s = prefs.get_mut(field);
            let flag = |k: &str, d: bool| m.get(k).and_then(Value::as_bool).unwrap_or(d);
            s.shown = flag("shown", s.shown);
            s.bold = flag("bold", s.bold);
            s.italic = flag("italic", s.italic);
            s.underline = flag("underline", s.underline);
            if let Some(family) = m.get("font").and_then(Value::as_str)
                && !family.trim().is_empty()
            {
                family.trim().clone_into(&mut s.family);
            }
            if let Some(size) = m.get("size").and_then(Value::as_f64) {
                let (lo, hi) = (*SIZES.start() as f32, *SIZES.end() as f32);
                s.size = (size as f32).clamp(lo, hi);
            }
            if let Some(i) = m
                .get("align")
                .and_then(Value::as_str)
                .and_then(|a| ALIGNS.iter().position(|x| x.eq_ignore_ascii_case(a)))
            {
                s.align = Align::ALL[i];
            }
            match m.get("colour") {
                Some(Value::Null) => s.colour = None,
                Some(Value::String(hex)) => s.colour = parse_hex(hex).or(s.colour),
                _ => {}
            }
        }
        prefs
    }

    /// The `page_text` value for these styles. Keys a later version added
    /// to `old` are kept.
    pub(crate) fn to_value(&self, old: Option<&Value>) -> Value {
        let mut map = match old {
            Some(Value::Object(m)) => m.clone(),
            _ => Map::new(),
        };
        for (field, s) in self.iter() {
            let mut m = match map.get(field.key()) {
                Some(Value::Object(m)) => m.clone(),
                _ => Map::new(),
            };
            m.insert("shown".into(), json!(s.shown));
            m.insert("font".into(), json!(s.family));
            m.insert("size".into(), json!(s.size));
            m.insert("bold".into(), json!(s.bold));
            m.insert("italic".into(), json!(s.italic));
            m.insert("underline".into(), json!(s.underline));
            let align = Align::ALL.iter().position(|a| *a == s.align).unwrap_or(0);
            m.insert("align".into(), json!(ALIGNS[align]));
            m.insert(
                "colour".into(),
                s.colour.map_or(Value::Null, |c| {
                    json!(format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b))
                }),
            );
            map.insert(field.key().into(), Value::Object(m));
        }
        Value::Object(map)
    }
}

/// The families the dialog lists: the installed ones (empty until the
/// worker has listed them), the bundled one, and any the styles name, so a
/// family that is no longer installed still shows what a field asks for.
pub(crate) fn families(prefs: &PageTextPrefs, installed: &[String]) -> Vec<String> {
    let mut all: Vec<String> = installed.to_vec();
    all.push(DEFAULT_FAMILY.to_owned());
    all.extend(prefs.iter().map(|(_, s)| s.family.clone()));
    all.sort_unstable_by_key(|f| f.to_lowercase());
    all.dedup();
    all
}

/// `#rrggbb` as a colour.
fn parse_hex(hex: &str) -> Option<Rgba> {
    let digits = hex.trim().strip_prefix('#')?;
    if digits.len() != 6 {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(digits.get(i..i + 2)?, 16).ok();
    Some(Rgba::rgb(byte(0)?, byte(2)?, byte(4)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_the_engraver_s_in_noto_sans() {
        let d = PageTextPrefs::from_value(None);
        let title = d.get(PageField::Title);
        assert_eq!(title.family, DEFAULT_FAMILY);
        assert_eq!((title.size, title.align), (22.0, Align::Centre));
        assert!(!d.get(PageField::Notices).shown);
        assert!((d.get(PageField::Sections).size - 9.9).abs() < 1e-4);
        assert_eq!(PageTextPrefs::from_value(Some(&json!("nonsense"))), d);
    }

    #[test]
    fn round_trip_keeps_unknown_keys() {
        let mut p = PageTextPrefs::default();
        assert!(p.change(PageField::Title, Change::Bold(true)));
        assert!(p.change(PageField::Title, Change::Colour(2)));
        assert!(p.change(PageField::Notices, Change::Shown(true)));
        assert!(p.change(PageField::Music, Change::Align(0)));
        assert!(p.set_family(PageField::Artist, "DejaVu Serif"));
        assert!(!p.set_family(PageField::Artist, "DejaVu Serif"));
        let v = p.to_value(Some(&json!({"later": 1, "title": {"later": 2}})));
        assert_eq!(v["title"]["colour"], json!("#ff8c00"));
        assert_eq!(v["title"]["later"], json!(2));
        assert_eq!(v["later"], json!(1));
        assert_eq!(v["music"]["align"], json!("left"));
        assert_eq!(PageTextPrefs::from_value(Some(&v)), p);
        assert_eq!(p.get(PageField::Title).swatch(), 2);
    }

    #[test]
    fn wrong_values_keep_their_defaults() {
        let p = PageTextPrefs::from_value(Some(&json!({
            "title": {"size": "big", "align": "middle", "colour": "red", "font": " ", "bold": 1},
            "album": {"size": 500, "colour": "#0a0B0c", "align": "Right"},
        })));
        let d = PageTextPrefs::default();
        assert_eq!(p.get(PageField::Title), d.get(PageField::Title));
        let album = p.get(PageField::Album);
        assert_eq!(album.size, *SIZES.end() as f32);
        assert_eq!(album.colour, Some(Rgba::rgb(10, 11, 12)));
        assert_eq!(album.swatch(), -1, "not one of the swatches");
        assert_eq!(album.align, Align::Right);
    }

    #[test]
    fn the_dialog_lists_every_family_a_field_names() {
        let mut p = PageTextPrefs::default();
        assert_eq!(families(&p, &[]), [DEFAULT_FAMILY]);
        p.set_family(PageField::Title, "Gone Font");
        let installed = [
            "Zeta".to_owned(),
            "alpha".to_owned(),
            "Noto Sans".to_owned(),
        ];
        assert_eq!(
            families(&p, &installed),
            ["alpha", "Gone Font", DEFAULT_FAMILY, "Zeta"]
        );
    }

    #[test]
    fn sizes_stay_in_range() {
        let mut p = PageTextPrefs::default();
        p.change(PageField::Title, Change::Size(1));
        assert_eq!(p.get(PageField::Title).size, *SIZES.start() as f32);
        assert!(!p.change(PageField::Title, Change::Size(0)));
    }
}
