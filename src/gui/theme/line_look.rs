//! How the lines round boxes, panels and buttons are drawn, and the ones between them (docs/design/
//! theme-page.md, step 4): thickness, dashes, a fade and a glow. `lines` in data/gui/theme.ron. Their
//! colours are the theme's own (`border`, `border_focus`), and so is how round a corner is.
//!
//! drawing.rs draws them; the website keeps the same values by the same names (web/shared/settings.js).

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use super::ready::{color_within, within, ReadyMade};
use super::C;

/// A line's pattern.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Pattern {
    #[default]
    Solid,
    Dashed,
    Dotted,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct LineLook {
    /// How many times as thick as drawn: nearly every line is one point, so three is three points. 0: none,
    /// but the edge of a control is never thinner than the code draws it (drawing.rs).
    pub width: f32,
    pub pattern: Pattern,
    /// How much of the width fades out to nothing, from the outer edge inward.
    pub fade: f32,
    /// A glow, from the outer edge outward.
    pub glow: f32,
    pub glow_color: C,
}

impl Default for LineLook {
    fn default() -> Self {
        LineLook { width: 1.0, pattern: Pattern::Solid, fade: 0.0, glow: 0.0, glow_color: (0.929, 0.549, 0.141, 1.0) }
    }
}

impl LineLook {
    pub const WIDTH: RangeInclusive<f32> = 0.0..=6.0;
    pub const SHARE: RangeInclusive<f32> = 0.0..=1.0;
    pub const GLOW: RangeInclusive<f32> = 0.0..=16.0;

    pub fn has_glow(&self) -> bool {
        self.glow > 0.0 && self.glow_color.3 > 0.0
    }

    /// Every line is drawn as the code asks for it.
    pub fn is_plain(&self) -> bool {
        self.width == 1.0 && self.pattern == Pattern::Solid && self.fade == 0.0 && !self.has_glow()
    }
}

impl ReadyMade for LineLook {
    const KIND: &'static str = "lines";

    fn sane(&self) -> LineLook {
        let plain = LineLook::default();
        LineLook {
            width: within(self.width, Self::WIDTH, plain.width),
            pattern: self.pattern,
            fade: within(self.fade, Self::SHARE, plain.fade),
            glow: within(self.glow, Self::GLOW, plain.glow),
            glow_color: color_within(self.glow_color, plain.glow_color),
        }
    }
}
