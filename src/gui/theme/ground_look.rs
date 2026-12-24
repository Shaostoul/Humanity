//! What lies behind the pages (docs/design/theme-page.md, step 5): a pattern or a picture under the panels,
//! a tint over it, and how solid the boxes on it are. `ground` in data/gui/theme.ron; ground.rs draws it.
//! The website keeps the same values by the same names (web/shared/settings.js).

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use super::ready::{color_within, within, ReadyMade};
use super::C;

/// One look. The panels' own colour is the theme's (`bg_panel` and the rest), under all of this.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct GroundLook {
    /// A file of `data/gui/backgrounds/`; empty for none. An SVG is a pattern, laid tile by tile; any other
    /// is a picture that covers the window.
    pub file: String,
    /// A pattern's colour, unless its file names colours of its own.
    pub color: C,
    /// A pattern's size: a share of the size its file has.
    pub size: f32,
    /// How much of the pattern or picture shows.
    pub strength: f32,
    /// A colour laid over it; how solid that is, is the tint's strength.
    pub tint: C,
    /// How solid the boxes on it are. The words in them are always solid. Half, since 2026-12-24 (the operator:
    /// "Can we do something to soften the harsh black boxes under text?"); the website's sky counts as a picture.
    pub boxes: f32,
}

impl Default for GroundLook {
    fn default() -> Self {
        GroundLook { file: String::new(), color: (1.0, 1.0, 1.0, 1.0), size: 1.0, strength: 0.15, tint: (0.0, 0.0, 0.0, 0.0), boxes: 0.5 }
    }
}

impl GroundLook {
    pub const SIZE: RangeInclusive<f32> = 0.5..=6.0;
    pub const STRENGTH: RangeInclusive<f32> = 0.05..=1.0;
    pub const BOXES: RangeInclusive<f32> = 0.3..=1.0;

    /// Nothing behind the pages but the panels' own colour.
    pub fn is_plain(&self) -> bool {
        self.file.is_empty() && self.tint.3 <= 0.0
    }

    /// Whether `file` is a pattern and no picture.
    pub fn is_pattern(file: &str) -> bool {
        file.to_ascii_lowercase().ends_with(".svg")
    }
}

/// A file's name and nothing that leads out of its folder.
fn a_name(file: &str) -> bool {
    !file.contains(['/', '\\', ':']) && !file.starts_with('.') && file.len() <= 200 && !file.chars().any(char::is_control)
}

/// Its `KIND` is no file of ready-made looks: those are the patterns and pictures themselves.
impl ReadyMade for GroundLook {
    const KIND: &'static str = "ground";

    fn sane(&self) -> GroundLook {
        let plain = GroundLook::default();
        GroundLook {
            file: if a_name(self.file.trim()) { self.file.trim().to_string() } else { String::new() },
            color: color_within(self.color, plain.color),
            size: within(self.size, Self::SIZE, plain.size),
            strength: within(self.strength, Self::STRENGTH, plain.strength),
            tint: color_within(self.tint, plain.tint),
            boxes: within(self.boxes, Self::BOXES, plain.boxes),
        }
    }
}
