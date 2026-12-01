// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! Fonts a display list refers to, and simple text placement.
//!
//! Upstream (krilla 0.8.2): skrifa is kept on krilla's version (0.42), so
//! the faces read here are the ones the PDF writer embeds; Slint has its
//! own, newer skrifa for its own text (Cargo.toml says more).
//!
//! OxiGuitar bundles two families, both under the SIL Open Font License 1.1
//! (see `assets/fonts/`): Bravura, the reference SMuFL music font, and Noto
//! Sans for text and tab numbers, in its four styles so the page's text can be
//! bold or italic on any system (#367). Every backend draws from the same font
//! bytes, so the screen and the PDF show the same glyph outlines; a font the
//! app adds (an installed one) is drawn the same way.
//!
//! [`FontSet::place_text`] maps characters straight to glyphs and adds up their
//! advances. That is enough for tab numbers, titles and Latin text. Kerning,
//! ligatures, right-to-left and complex scripts need a real shaper; M1 adds one
//! (`harfrust`, a pure-Rust port of HarfBuzz) behind the same function.

use std::sync::Arc;

use skrifa::{
    FontRef, GlyphId, MetadataProvider, instance::LocationRef, instance::Size, raw::TableProvider,
};

use crate::list::{GlyphRun, Paint, PlacedGlyph, Point};

/// Bravura, Steinberg's SMuFL reference music font (OFL-1.1).
pub static BRAVURA_OTF: &[u8] = include_bytes!("../../../assets/fonts/bravura/Bravura.otf");

/// Bravura's SMuFL metadata: engraving defaults, glyph boxes and anchors.
pub static BRAVURA_METADATA: &str = include_str!("../../../assets/fonts/bravura/Bravura.json");

/// Noto Sans Regular (OFL-1.1), for text and tab numbers.
pub static NOTO_SANS_REGULAR: &[u8] =
    include_bytes!("../../../assets/fonts/noto-sans/NotoSans-Regular.ttf");

/// Noto Sans Bold (OFL-1.1), for page text set in bold. The window's own
/// interface embeds the same file.
pub static NOTO_SANS_BOLD: &[u8] =
    include_bytes!("../../../assets/fonts/noto-sans/NotoSans-Bold.ttf");

/// Noto Sans Italic (OFL-1.1), for page text set in italics.
pub static NOTO_SANS_ITALIC: &[u8] =
    include_bytes!("../../../assets/fonts/noto-sans/NotoSans-Italic.ttf");

/// Noto Sans Bold Italic (OFL-1.1).
pub static NOTO_SANS_BOLD_ITALIC: &[u8] =
    include_bytes!("../../../assets/fonts/noto-sans/NotoSans-BoldItalic.ttf");

/// Noto Sans's bundled bytes for a style: regular, bold, italic or both.
pub fn noto_sans(bold: bool, italic: bool) -> &'static [u8] {
    match (bold, italic) {
        (false, false) => NOTO_SANS_REGULAR,
        (true, false) => NOTO_SANS_BOLD,
        (false, true) => NOTO_SANS_ITALIC,
        (true, true) => NOTO_SANS_BOLD_ITALIC,
    }
}

/// Index of a font in a [`FontSet`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FontId(pub u8);

/// A font file loaded into a [`FontSet`].
#[derive(Debug, Clone)]
pub struct FontData {
    name: String,
    bytes: Arc<Vec<u8>>,
    /// The face's index in a font collection (`.ttc`); 0 for a single font.
    index: u32,
    units_per_em: u16,
}

impl FontData {
    /// A short name for logs and the PDF.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The font file's bytes, shared between backends.
    pub fn bytes(&self) -> &Arc<Vec<u8>> {
        &self.bytes
    }

    /// The face's index in its file: 0 unless the file is a collection.
    pub fn index(&self) -> u32 {
        self.index
    }

    /// Font units per em, from the font's `head` table.
    pub fn units_per_em(&self) -> u16 {
        self.units_per_em
    }

    /// A parsed view of the font.
    pub fn font_ref(&self) -> FontRef<'_> {
        // Checked in `FontSet::add`; a font that parsed once parses again.
        FontRef::from_index(&self.bytes, self.index)
            .unwrap_or_else(|_| unreachable!("font was validated when added"))
    }
}

/// Why a font could not be added.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FontError {
    /// The bytes are not an OpenType or TrueType font skrifa can read.
    Unreadable(String),
    /// More than 256 fonts in one set.
    TooMany,
}

impl std::fmt::Display for FontError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FontError::Unreadable(name) => write!(f, "{name} is not a font OxiGuitar can read"),
            FontError::TooMany => write!(f, "too many fonts"),
        }
    }
}

impl std::error::Error for FontError {}

/// The fonts a display list's glyph runs refer to by [`FontId`].
#[derive(Debug, Clone, Default)]
pub struct FontSet {
    fonts: Vec<FontData>,
}

impl FontSet {
    /// The music font in [`FontSet::bundled`].
    pub const MUSIC: FontId = FontId(0);
    /// The text font in [`FontSet::bundled`].
    pub const TEXT: FontId = FontId(1);

    /// An empty set.
    pub fn new() -> Self {
        Self::default()
    }

    /// Bravura as [`FontSet::MUSIC`] and Noto Sans as [`FontSet::TEXT`].
    pub fn bundled() -> Self {
        let mut set = Self::new();
        // Both fonts are compiled in and covered by the tests below.
        let _ = set.add("Bravura", BRAVURA_OTF.to_vec());
        let _ = set.add("Noto Sans", NOTO_SANS_REGULAR.to_vec());
        set
    }

    /// Add a font file and return its id.
    pub fn add(&mut self, name: &str, bytes: Vec<u8>) -> Result<FontId, FontError> {
        self.add_face(name, Arc::new(bytes), 0)
    }

    /// Add face `index` of a font file (a collection holds several) and
    /// return its id. The bytes are shared, so faces of one file loaded
    /// separately cost one copy each only if their callers made one.
    pub fn add_face(
        &mut self,
        name: &str,
        bytes: Arc<Vec<u8>>,
        index: u32,
    ) -> Result<FontId, FontError> {
        let id = u8::try_from(self.fonts.len()).map_err(|_| FontError::TooMany)?;
        let units_per_em = {
            let font = FontRef::from_index(&bytes, index)
                .map_err(|_| FontError::Unreadable(name.to_owned()))?;
            font.head()
                .map(|h| h.units_per_em())
                .map_err(|_| FontError::Unreadable(name.to_owned()))?
        };
        self.fonts.push(FontData {
            name: name.to_owned(),
            bytes,
            index,
            units_per_em,
        });
        Ok(FontId(id))
    }

    /// The font with this id.
    pub fn get(&self, id: FontId) -> Option<&FontData> {
        self.fonts.get(usize::from(id.0))
    }

    /// Every font, in id order.
    pub fn iter(&self) -> impl Iterator<Item = (FontId, &FontData)> {
        self.fonts
            .iter()
            .enumerate()
            .filter_map(|(i, f)| Some((FontId(u8::try_from(i).ok()?), f)))
    }

    /// The glyph a character maps to, or 0 (`.notdef`) if the font lacks it.
    pub fn glyph_for(&self, font: FontId, ch: char) -> u16 {
        self.get(font)
            .and_then(|f| f.font_ref().charmap().map(ch))
            .and_then(|g| u16::try_from(g.to_u32()).ok())
            .unwrap_or(0)
    }

    /// Advance width of a glyph at `size` points.
    pub fn advance(&self, font: FontId, glyph: u16, size: f32) -> f32 {
        self.get(font)
            .and_then(|f| {
                f.font_ref()
                    .glyph_metrics(Size::new(size), LocationRef::default())
                    .advance_width(GlyphId::new(u32::from(glyph)))
            })
            .unwrap_or(0.0)
    }

    /// Place `text` on one line: one glyph per character, side by side.
    pub fn place_text(&self, font: FontId, size: f32, text: &str) -> Vec<PlacedGlyph> {
        let Some(data) = self.get(font) else {
            return Vec::new();
        };
        let f = data.font_ref();
        let charmap = f.charmap();
        let metrics = f.glyph_metrics(Size::new(size), LocationRef::default());
        let mut x = 0.0;
        text.char_indices()
            .map(|(i, ch)| {
                let gid = charmap.map(ch).unwrap_or(GlyphId::NOTDEF);
                let advance = metrics.advance_width(gid).unwrap_or(0.0);
                let glyph = PlacedGlyph {
                    id: u16::try_from(gid.to_u32()).unwrap_or(0),
                    x,
                    advance,
                    cluster: u32::try_from(i).unwrap_or(u32::MAX),
                };
                x += advance;
                glyph
            })
            .collect()
    }

    /// Width of `text` placed by [`FontSet::place_text`].
    pub fn text_width(&self, font: FontId, size: f32, text: &str) -> f32 {
        self.place_text(font, size, text)
            .last()
            .map_or(0.0, |g| g.x + g.advance)
    }

    /// Where each character of `text` starts when placed on one line by
    /// [`FontSet::place_text`], then where the text ends (one more edge than
    /// characters, the first 0), with the font's ascent and descent (positive)
    /// at `size`: what a plugin lays text out with.
    pub fn measure(&self, font: FontId, size: f32, text: &str) -> (Vec<f32>, f32, f32) {
        let glyphs = self.place_text(font, size, text);
        let mut edges: Vec<f32> = glyphs.iter().map(|g| g.x).collect();
        edges.push(glyphs.last().map_or(0.0, |g| g.x + g.advance));
        let (ascent, descent) = self.get(font).map_or((0.0, 0.0), |f| {
            let m = f
                .font_ref()
                .metrics(Size::new(size), LocationRef::default());
            (m.ascent, -m.descent)
        });
        (edges, ascent, descent)
    }

    /// Where an underline goes under text at `size`: its top's distance
    /// below the baseline and its thickness, both in points, as the font's
    /// `post` table says; a twentieth of the size under it, as thick, when
    /// the font says nothing.
    pub fn underline(&self, font: FontId, size: f32) -> (f32, f32) {
        let fallback = (size / 10.0, size / 20.0);
        let Some(f) = self.get(font) else {
            return fallback;
        };
        f.font_ref()
            .metrics(Size::new(size), LocationRef::default())
            .underline
            .filter(|d| d.thickness > 0.0)
            .map_or(fallback, |d| (-d.offset, d.thickness))
    }

    /// A run of `text` starting at `origin`.
    pub fn text_run(
        &self,
        font: FontId,
        size: f32,
        origin: Point,
        text: &str,
        paint: Paint,
    ) -> GlyphRun {
        GlyphRun {
            font,
            size,
            origin,
            glyphs: self.place_text(font, size, text),
            text: text.to_owned(),
            paint,
        }
    }

    /// One SMuFL symbol from the music font. `staff_height` is four staff
    /// spaces in points, which is the music font's size by SMuFL convention.
    pub fn symbol(
        &self,
        codepoint: char,
        staff_height: f32,
        origin: Point,
        paint: Paint,
    ) -> GlyphRun {
        self.text_run(
            Self::MUSIC,
            staff_height,
            origin,
            &codepoint.to_string(),
            paint,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measuring_gives_an_edge_a_character_and_the_end() {
        let set = FontSet::bundled();
        let (edges, ascent, descent) = set.measure(FontSet::TEXT, 12.0, "ab");
        assert_eq!(edges.len(), 3);
        assert_eq!(edges[0], 0.0);
        assert!(edges[1] > 0.0 && edges[2] > edges[1]);
        assert!((edges[2] - set.text_width(FontSet::TEXT, 12.0, "ab")).abs() < 1e-4);
        assert!(ascent > 0.0 && descent > 0.0);
        assert_eq!(set.measure(FontSet::TEXT, 12.0, "").0, [0.0]);
    }

    #[test]
    fn bundled_fonts_load() {
        let set = FontSet::bundled();
        assert_eq!(set.get(FontSet::MUSIC).map(FontData::name), Some("Bravura"));
        assert_eq!(
            set.get(FontSet::TEXT).map(FontData::name),
            Some("Noto Sans")
        );
        assert_eq!(
            set.get(FontSet::MUSIC).map(FontData::units_per_em),
            Some(1000)
        );
    }

    #[test]
    fn bravura_has_smufl_glyphs() {
        let set = FontSet::bundled();
        // noteheadBlack, gClef8vb, 6stringTabClef
        for cp in ['\u{E0A4}', '\u{E052}', '\u{E06D}'] {
            assert_ne!(
                set.glyph_for(FontSet::MUSIC, cp),
                0,
                "missing U+{:04X}",
                u32::from(cp)
            );
        }
    }

    #[test]
    fn digits_are_placed_side_by_side() {
        let set = FontSet::bundled();
        let g = set.place_text(FontSet::TEXT, 10.0, "12");
        assert_eq!(g.len(), 2);
        assert!(g[1].x > 0.0 && (g[1].x - g[0].advance).abs() < 1e-4);
        assert_eq!(g[1].cluster, 1);
    }

    #[test]
    fn noto_sans_comes_in_four_styles_each_with_an_underline() {
        let mut set = FontSet::new();
        for (bold, italic) in [(false, false), (true, false), (false, true), (true, true)] {
            let id = set
                .add_face("Noto Sans", Arc::new(noto_sans(bold, italic).to_vec()), 0)
                .unwrap();
            assert_ne!(set.glyph_for(id, 'A'), 0);
            let (below, thickness) = set.underline(id, 20.0);
            assert!(below > 0.0 && below < 10.0, "under the baseline: {below}");
            assert!(thickness > 0.0 && thickness < 4.0);
        }
        let regular = set.text_width(FontId(0), 20.0, "Title");
        let bold = set.text_width(FontId(1), 20.0, "Title");
        assert!(bold > regular, "bold is wider");
    }

    #[test]
    fn a_face_past_the_files_last_is_unreadable() {
        let mut set = FontSet::new();
        assert!(matches!(
            set.add_face("Noto Sans", Arc::new(NOTO_SANS_REGULAR.to_vec()), 3),
            Err(FontError::Unreadable(_))
        ));
    }

    #[test]
    fn unreadable_font_is_an_error() {
        let mut set = FontSet::new();
        assert!(matches!(
            set.add("junk", vec![0; 16]),
            Err(FontError::Unreadable(_))
        ));
    }
}
