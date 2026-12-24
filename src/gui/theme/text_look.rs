//! How the words are drawn, all of them (docs/design/theme-page.md, step 4): the font and its weight, the
//! room between letters and between lines, a border and a shadow. `text` in data/gui/theme.ron.
//!
//! The room is laid out by vendor/epaint's `TextSpacing`; the font is gui/fonts/mod.rs `choose`; the border
//! and the shadow are drawn by drawing.rs. The website keeps the same values by the same names
//! (web/shared/settings.js).

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use super::ready::{color_within, within, ReadyMade};
use super::C;

/// One look. Widths and distances are in points, the same on the screen whatever the words' size.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct TextLook {
    /// A font installed on this computer, by its name; empty for the one the app comes with (Noto Sans).
    /// The app's own stands behind it for every letter it lacks.
    pub font: String,
    /// How heavy, 100 to 900 as fonts count it; the nearest the font has.
    pub weight: f32,
    /// Extra room between letters, as a share of the font's size. The room between words always rises with
    /// it (docs/design/typography.md, rule 6): one value moves both.
    pub letters: f32,
    /// Extra room between two lines of one text, as a share of a line's height.
    pub lines: f32,
    pub border: f32,
    pub border_color: C,
    /// How far to the right and down the shadow lies (less than 0: left and up), and its soft edge. Soft
    /// and right behind the words, it is a glow.
    pub shadow_x: f32,
    pub shadow_y: f32,
    pub shadow_blur: f32,
    pub shadow_color: C,
}

impl Default for TextLook {
    fn default() -> Self {
        TextLook {
            font: String::new(),
            weight: 400.0,
            letters: 0.0,
            lines: 0.0,
            border: 0.0,
            border_color: (0.0, 0.0, 0.0, 1.0),
            shadow_x: 0.0,
            shadow_y: 0.0,
            shadow_blur: 0.0,
            shadow_color: (0.0, 0.0, 0.0, 1.0),
        }
    }
}

impl TextLook {
    pub const WEIGHT: RangeInclusive<f32> = 100.0..=900.0;
    pub const LETTERS: RangeInclusive<f32> = 0.0..=0.2;
    pub const LINES: RangeInclusive<f32> = 0.0..=1.0;
    pub const BORDER: RangeInclusive<f32> = 0.0..=3.0;
    /// How far the border's colour has to be from a word's to be drawn round it: red, green and blue added up, each
    /// 0 to 1 (web/shared/settings.js has the same).
    pub const BORDER_APART: f32 = 0.45;
    pub const SHADOW: RangeInclusive<f32> = -6.0..=6.0;
    pub const BLUR: RangeInclusive<f32> = 0.0..=8.0;

    /// How much the room between words rises with the room between letters: the two shares of WCAG 1.4.12,
    /// 0.16 and 0.12 of the font's size.
    pub const WORDS_PER_LETTER: f32 = 4.0 / 3.0;

    pub fn has_border(&self) -> bool {
        self.border > 0.0 && self.border_color.3 > 0.0
    }

    pub fn has_shadow(&self) -> bool {
        (self.shadow_x != 0.0 || self.shadow_y != 0.0 || self.shadow_blur > 0.0) && self.shadow_color.3 > 0.0
    }

    /// The extra room, as the text engine takes it.
    pub fn spacing(&self) -> egui::epaint::text::TextSpacing {
        egui::epaint::text::TextSpacing { letters: self.letters, words: self.letters * Self::WORDS_PER_LETTER, lines: self.lines }
    }
}

impl ReadyMade for TextLook {
    const KIND: &'static str = "text";

    fn sane(&self) -> TextLook {
        let plain = TextLook::default();
        TextLook {
            font: self.font.trim().to_string(),
            weight: within(self.weight, Self::WEIGHT, plain.weight),
            letters: within(self.letters, Self::LETTERS, plain.letters),
            lines: within(self.lines, Self::LINES, plain.lines),
            border: within(self.border, Self::BORDER, plain.border),
            border_color: color_within(self.border_color, plain.border_color),
            shadow_x: within(self.shadow_x, Self::SHADOW, plain.shadow_x),
            shadow_y: within(self.shadow_y, Self::SHADOW, plain.shadow_y),
            shadow_blur: within(self.shadow_blur, Self::BLUR, plain.shadow_blur),
            shadow_color: color_within(self.shadow_color, plain.shadow_color),
        }
    }
}
