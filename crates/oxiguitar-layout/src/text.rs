// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors

//! How the page draws the score's own text (#367): each of the Song tab's
//! fields, and the sections of its Structure, in a face, size, colour and
//! alignment of its own, underlined or not, shown or not.
//!
//! The engraver knows faces only by [`FontId`]: picking a family, bold or
//! italic is the caller's (the app finds installed fonts and adds them to its
//! [`oxiguitar_display::FontSet`]). The defaults are the page as it was drawn
//! before #367, in the bundled text font.

use oxiguitar_display::{FontId, FontSet, Paint, Rgba};

/// A piece of the score's text the page can show.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PageField {
    /// The title, at the top.
    Title,
    /// The artist, under the subtitle.
    Artist,
    /// The subtitle, under the title.
    Subtitle,
    /// The album, under the artist.
    Album,
    /// "Words by", a credit.
    Words,
    /// "Music by", a credit.
    Music,
    /// The copyright, at the foot of the first page.
    Copyright,
    /// "Transcribed by", a credit.
    Transcriber,
    /// The notices, under the credits.
    Notices,
    /// The instructions, under the notices.
    Instructions,
    /// The section names (the Song tab's Structure) over their bars.
    Sections,
}

impl PageField {
    /// Every field, in the Song tab's order, the sections last.
    pub const ALL: [PageField; 11] = [
        PageField::Title,
        PageField::Artist,
        PageField::Subtitle,
        PageField::Album,
        PageField::Words,
        PageField::Music,
        PageField::Copyright,
        PageField::Transcriber,
        PageField::Notices,
        PageField::Instructions,
        PageField::Sections,
    ];

    /// The field's name in settings: the Song tab's field id.
    pub fn key(self) -> &'static str {
        match self {
            PageField::Title => "title",
            PageField::Artist => "artist",
            PageField::Subtitle => "subtitle",
            PageField::Album => "album",
            PageField::Words => "words",
            PageField::Music => "music",
            PageField::Copyright => "copyright",
            PageField::Transcriber => "transcriber",
            PageField::Notices => "notices",
            PageField::Instructions => "instructions",
            PageField::Sections => "sections",
        }
    }

    /// The field's label, as the Song tab shows it.
    pub fn label(self) -> &'static str {
        match self {
            PageField::Title => "Title",
            PageField::Artist => "Artist",
            PageField::Subtitle => "Subtitle",
            PageField::Album => "Album",
            PageField::Words => "Words",
            PageField::Music => "Music",
            PageField::Copyright => "Copyright",
            PageField::Transcriber => "Transcriber",
            PageField::Notices => "Notices",
            PageField::Instructions => "Instructions",
            PageField::Sections => "Sections",
        }
    }

    fn index(self) -> usize {
        PageField::ALL.iter().position(|f| *f == self).unwrap_or(0)
    }
}

/// Where a line of text sits in the room it is given.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Align {
    /// From the room's left edge.
    #[default]
    Left,
    /// In the middle of the room.
    Centre,
    /// Ending at the room's right edge.
    Right,
}

impl Align {
    /// Every alignment, in the order a picker lists them.
    pub const ALL: [Align; 3] = [Align::Left, Align::Centre, Align::Right];
}

/// How one field is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextStyle {
    /// Drawn at all.
    pub shown: bool,
    /// The face, bold and italic already chosen.
    pub font: FontId,
    /// In points. The sections' size is at the standard staff (6.4 mm,
    /// [`STANDARD_STAFF_SPACE`]); they grow and shrink with the staff, as
    /// they belong to the music.
    pub size: f32,
    /// `None`: the field's usual colour (ink; the copyright muted; a
    /// section in its bar's colour).
    pub colour: Option<Rgba>,
    /// Underlined, at the font's own underline position.
    pub underline: bool,
    /// Where each line sits in its room.
    pub align: Align,
}

impl TextStyle {
    /// The paint for this style, `usual` when no colour is set.
    pub fn paint(&self, usual: Paint) -> Paint {
        self.colour.map_or(usual, Paint::Custom)
    }
}

/// The staff space, in points, the sections' size is given at: the
/// default 6.4 mm staff of [`crate::Options`].
pub const STANDARD_STAFF_SPACE: f32 = 4.5;

/// How every field is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageText {
    styles: [TextStyle; PageField::ALL.len()],
}

impl Default for PageText {
    /// The page as drawn before #367: title, subtitle, artist and album
    /// centred in decreasing sizes, credits on the right, the copyright small
    /// and muted at the foot, sections at the bar's left; notices and
    /// instructions not shown.
    fn default() -> PageText {
        let style = |size: f32, align: Align| TextStyle {
            shown: true,
            font: FontSet::TEXT,
            size,
            colour: None,
            underline: false,
            align,
        };
        let hidden = TextStyle {
            shown: false,
            ..style(10.0, Align::Left)
        };
        let mut text = PageText {
            styles: [style(10.0, Align::Left); PageField::ALL.len()],
        };
        for (field, s) in [
            (PageField::Title, style(22.0, Align::Centre)),
            (PageField::Artist, style(13.0, Align::Centre)),
            (PageField::Subtitle, style(14.0, Align::Centre)),
            (PageField::Album, style(11.0, Align::Centre)),
            (PageField::Words, style(10.0, Align::Right)),
            (PageField::Music, style(10.0, Align::Right)),
            (PageField::Copyright, style(8.0, Align::Centre)),
            (PageField::Transcriber, style(10.0, Align::Right)),
            (PageField::Notices, hidden),
            (PageField::Instructions, hidden),
            (
                PageField::Sections,
                style(2.2 * STANDARD_STAFF_SPACE, Align::Left),
            ),
        ] {
            text.set(field, s);
        }
        text
    }
}

impl PageText {
    /// How `field` is drawn.
    pub fn get(&self, field: PageField) -> &TextStyle {
        &self.styles[field.index()]
    }

    /// Draw `field` as `style` says.
    pub fn set(&mut self, field: PageField, style: TextStyle) {
        self.styles[field.index()] = style;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_field_has_its_own_key_and_style() {
        let mut keys: Vec<&str> = PageField::ALL.iter().map(|f| f.key()).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), PageField::ALL.len());
        let mut text = PageText::default();
        let bold = TextStyle {
            font: FontId(7),
            ..*text.get(PageField::Album)
        };
        text.set(PageField::Album, bold);
        assert_eq!(text.get(PageField::Album).font, FontId(7));
        assert_eq!(text.get(PageField::Title).font, FontSet::TEXT);
    }

    #[test]
    fn the_defaults_draw_the_page_as_before() {
        let d = PageText::default();
        assert_eq!(d.get(PageField::Title).size, 22.0);
        assert_eq!(d.get(PageField::Title).align, Align::Centre);
        assert_eq!(d.get(PageField::Music).align, Align::Right);
        assert!(!d.get(PageField::Notices).shown && !d.get(PageField::Instructions).shown);
        assert_eq!(
            d.get(PageField::Copyright).paint(Paint::Muted),
            Paint::Muted
        );
        let red = Rgba::rgb(200, 0, 0);
        let coloured = TextStyle {
            colour: Some(red),
            ..*d.get(PageField::Copyright)
        };
        assert_eq!(coloured.paint(Paint::Muted), Paint::Custom(red));
    }
}
