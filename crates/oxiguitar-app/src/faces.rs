// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! The font faces the page's text is drawn in (#367): the bundled Noto Sans
//! in its four styles, or any font installed on the system, found with
//! fontdb (which reads the system's font folders and fontconfig's own list on
//! Linux, without loading any font until one is asked for). No window code.
//!
//! The system's fonts are listed only when first needed (the Settings
//! dialog asks for the families, or a style names a family that isn't
//! bundled), on the worker's thread, so starting the app never waits for it.
//! The engraver's font set holds only the faces the current styles use: when
//! they change, the set is made again, so trying fonts out doesn't fill it.

use std::sync::Arc;

use oxiguitar_display::fonts::noto_sans;
use oxiguitar_display::{FontId, FontSet};
use oxiguitar_layout::{PageText, TextStyle};

use crate::page_text::{DEFAULT_FAMILY, Face, PageTextPrefs};

#[derive(Default)]
pub(crate) struct Faces {
    /// The system's fonts, once listed.
    system: Option<fontdb::Database>,
    /// The faces added to the font set after the bundled ones.
    added: Vec<(Face, FontId)>,
}

impl Faces {
    /// Faces found in `db` instead of the system's fonts (tests).
    #[cfg(test)]
    fn with_database(db: fontdb::Database) -> Faces {
        Faces {
            system: Some(db),
            added: Vec::new(),
        }
    }

    fn system(&mut self) -> &fontdb::Database {
        self.system.get_or_insert_with(|| {
            let mut db = fontdb::Database::new();
            db.load_system_fonts();
            db
        })
    }

    /// Every family the page can use, sorted, the bundled one among them.
    pub(crate) fn families(&mut self) -> Vec<String> {
        let mut families: Vec<String> = self
            .system()
            .faces()
            .filter_map(|f| f.families.first().map(|(name, _)| name.clone()))
            .collect();
        families.push(DEFAULT_FAMILY.to_owned());
        families.sort_unstable_by_key(|f| f.to_lowercase());
        families.dedup();
        families
    }

    /// How the engraver draws the page's text for `prefs`, with every face
    /// they name in `fonts`. A family that can't be found or read is drawn
    /// in Noto Sans, in the same style.
    pub(crate) fn page_text(&mut self, fonts: &mut FontSet, prefs: &PageTextPrefs) -> PageText {
        let mut wanted: Vec<Face> = prefs
            .iter()
            .map(|(_, s)| s.face())
            .filter(|f| !is_bundled_regular(f))
            .collect();
        wanted.sort_unstable();
        wanted.dedup();
        if self.added.iter().map(|(f, _)| f).ne(wanted.iter()) {
            *fonts = FontSet::bundled();
            self.added.clear();
            for face in wanted {
                let (name, bytes, index) = self.load(&face);
                let id = fonts
                    .add_face(&name, bytes, index)
                    .or_else(|_| fallback(fonts, &face));
                if let Ok(id) = id {
                    self.added.push((face, id));
                }
            }
        }
        let mut text = PageText::default();
        for (field, s) in prefs.iter() {
            let face = s.face();
            let font = self
                .added
                .iter()
                .find(|(f, _)| *f == face)
                .map_or(FontSet::TEXT, |(_, id)| *id);
            text.set(
                field,
                TextStyle {
                    shown: s.shown,
                    font,
                    size: s.size,
                    colour: s.colour,
                    underline: s.underline,
                    align: s.align,
                },
            );
        }
        text
    }

    /// The bytes of `face`: an installed font of its family, nearest in
    /// weight and slant, else the bundled Noto Sans in its style.
    fn load(&mut self, face: &Face) -> (String, Arc<Vec<u8>>, u32) {
        if !face.family.eq_ignore_ascii_case(DEFAULT_FAMILY) {
            let db = self.system();
            let query = fontdb::Query {
                families: &[fontdb::Family::Name(&face.family)],
                weight: if face.bold {
                    fontdb::Weight::BOLD
                } else {
                    fontdb::Weight::NORMAL
                },
                stretch: fontdb::Stretch::Normal,
                style: if face.italic {
                    fontdb::Style::Italic
                } else {
                    fontdb::Style::Normal
                },
            };
            let found = db.query(&query).and_then(|id| {
                db.with_face_data(id, |data, index| (Arc::new(data.to_vec()), index))
            });
            if let Some((bytes, index)) = found {
                return (face.family.clone(), bytes, index);
            }
        }
        (
            DEFAULT_FAMILY.to_owned(),
            Arc::new(noto_sans(face.bold, face.italic).to_vec()),
            0,
        )
    }
}

/// The bundled text font as it is in every font set.
fn is_bundled_regular(face: &Face) -> bool {
    face.family.eq_ignore_ascii_case(DEFAULT_FAMILY) && !face.bold && !face.italic
}

/// Noto Sans in `face`'s style, for an installed font that can't be read.
fn fallback(
    fonts: &mut FontSet,
    face: &Face,
) -> Result<FontId, oxiguitar_display::fonts::FontError> {
    let bytes = Arc::new(noto_sans(face.bold, face.italic).to_vec());
    fonts.add_face(DEFAULT_FAMILY, bytes, 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page_text::Change;
    use oxiguitar_layout::PageField;

    fn bravura_only() -> Faces {
        let mut db = fontdb::Database::new();
        db.load_font_data(oxiguitar_display::fonts::BRAVURA_OTF.to_vec());
        Faces::with_database(db)
    }

    #[test]
    fn the_defaults_need_no_face_of_their_own() {
        let mut faces = bravura_only();
        let mut fonts = FontSet::bundled();
        let text = faces.page_text(&mut fonts, &PageTextPrefs::default());
        assert_eq!(fonts.iter().count(), 2);
        assert_eq!(text, PageText::default());
    }

    #[test]
    fn bundled_styles_installed_families_and_missing_ones() {
        let mut faces = bravura_only();
        let mut fonts = FontSet::bundled();
        let mut prefs = PageTextPrefs::default();
        prefs.change(PageField::Title, Change::Bold(true));
        prefs.change(PageField::Artist, Change::Bold(true));
        prefs.set_family(PageField::Album, "Bravura");
        prefs.set_family(PageField::Words, "No Such Family");
        prefs.change(PageField::Words, Change::Italic(true));
        let text = faces.page_text(&mut fonts, &prefs);
        let name = |field| {
            let id = text.get(field).font;
            fonts.get(id).map(|f| f.name().to_owned())
        };
        assert_eq!(
            text.get(PageField::Title).font,
            text.get(PageField::Artist).font
        );
        assert_ne!(text.get(PageField::Title).font, FontSet::TEXT);
        assert_eq!(name(PageField::Album).as_deref(), Some("Bravura"));
        assert_eq!(name(PageField::Words).as_deref(), Some(DEFAULT_FAMILY));
        assert_ne!(text.get(PageField::Words).font, FontSet::TEXT, "italic");
        assert_eq!(fonts.iter().count(), 5, "three faces added once each");

        // Back to the defaults: the set holds the bundled fonts alone again.
        let text = faces.page_text(&mut fonts, &PageTextPrefs::default());
        assert_eq!(fonts.iter().count(), 2);
        assert_eq!(text.get(PageField::Title).font, FontSet::TEXT);
    }

    #[test]
    fn families_include_the_bundled_one_sorted() {
        let mut faces = bravura_only();
        assert_eq!(faces.families(), ["Bravura", DEFAULT_FAMILY]);
    }
}
