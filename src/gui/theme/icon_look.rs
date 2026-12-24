//! How the icons are drawn (docs/design/theme-page.md, step 3). The operator, 2026-12-22: "Maybe someone
//! wants a hard black 3px border around sharp white icons. Maybe someone else wants a 9px border that
//! smoothly fades in transparency to nothingness." One look for every icon (`icons` in
//! data/gui/theme.ron), and one of its own for any icon a person gives it (`icons_own`, by its name).
//!
//! The drawing is `widgets/icons/look.rs`; the rows that change it are the Theme page's Icons part. The
//! website keeps the same values by the same names (`icon_line` for `line`; web/shared/icons.js).

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use super::ready::{color_within, within, ReadyMade};
use super::C;

/// One look. Widths and distances are in points, the same on the screen whatever the icon's size.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct IconLook {
    /// How thick the lines are, on the 48 by 48 grid the icons are drawn on.
    pub line: f32,
    /// How large, as a share of the size each place asks for.
    pub size: f32,
    /// How solid a closed shape is filled with the icon's own colour: 0 leaves the outline alone.
    pub fill: f32,
    /// Square ends and pointed corners in place of round ones.
    pub sharp: bool,
    /// Every icon in `color`, also one that changes its colour to say something.
    pub one_color: bool,
    pub color: C,
    /// The border round the lines: its width, and how much of that width fades out to nothing.
    pub border: f32,
    pub border_fade: f32,
    pub border_color: C,
    /// A glow, from the border's edge outward.
    pub glow: f32,
    pub glow_color: C,
    /// A shadow: how far to the right and down it lies (less than 0: left and up), and its soft edge.
    pub shadow_x: f32,
    pub shadow_y: f32,
    pub shadow_blur: f32,
    pub shadow_color: C,
    /// While its button is pointed at: how many times as large, and a colour of its own.
    pub hover_size: f32,
    pub hover_colored: bool,
    pub hover_color: C,
    /// While what it stands for is the one chosen (the page that is open): a colour of its own.
    pub chosen_colored: bool,
    pub chosen_color: C,
}

impl Default for IconLook {
    /// The plain line drawing the app comes with.
    fn default() -> Self {
        IconLook {
            line: 3.0,
            size: 1.0,
            fill: 0.0,
            sharp: false,
            one_color: false,
            color: (1.0, 1.0, 1.0, 1.0),
            border: 0.0,
            border_fade: 0.0,
            border_color: (0.0, 0.0, 0.0, 1.0),
            glow: 0.0,
            glow_color: (0.929, 0.549, 0.141, 1.0),
            shadow_x: 0.0,
            shadow_y: 0.0,
            shadow_blur: 0.0,
            shadow_color: (0.0, 0.0, 0.0, 1.0),
            hover_size: 1.0,
            hover_colored: false,
            hover_color: (0.929, 0.549, 0.141, 1.0),
            chosen_colored: false,
            chosen_color: (0.929, 0.549, 0.141, 1.0),
        }
    }
}

impl IconLook {
    // What each may be, for its slider and for a file written by hand alike (`sane`).
    pub const LINE: RangeInclusive<f32> = 1.0..=6.0;
    pub const SIZE: RangeInclusive<f32> = 0.5..=1.5;
    pub const SHARE: RangeInclusive<f32> = 0.0..=1.0;
    pub const BORDER: RangeInclusive<f32> = 0.0..=12.0;
    pub const GLOW: RangeInclusive<f32> = 0.0..=16.0;
    pub const SHADOW: RangeInclusive<f32> = -8.0..=8.0;
    pub const BLUR: RangeInclusive<f32> = 0.0..=12.0;
    pub const HOVER: RangeInclusive<f32> = 1.0..=1.5;

    pub fn has_border(&self) -> bool {
        self.border > 0.0 && self.border_color.3 > 0.0
    }

    pub fn has_glow(&self) -> bool {
        self.glow > 0.0 && self.glow_color.3 > 0.0
    }

    /// A shadow lies away from its icon, or is softer than it.
    pub fn has_shadow(&self) -> bool {
        (self.shadow_x != 0.0 || self.shadow_y != 0.0 || self.shadow_blur > 0.0) && self.shadow_color.3 > 0.0
    }
}

impl ReadyMade for IconLook {
    const KIND: &'static str = "icons";

    fn sane(&self) -> IconLook {
        let plain = IconLook::default();
        IconLook {
            line: within(self.line, Self::LINE, plain.line),
            size: within(self.size, Self::SIZE, plain.size),
            fill: within(self.fill, Self::SHARE, plain.fill),
            sharp: self.sharp,
            one_color: self.one_color,
            color: color_within(self.color, plain.color),
            border: within(self.border, Self::BORDER, plain.border),
            border_fade: within(self.border_fade, Self::SHARE, plain.border_fade),
            border_color: color_within(self.border_color, plain.border_color),
            glow: within(self.glow, Self::GLOW, plain.glow),
            glow_color: color_within(self.glow_color, plain.glow_color),
            shadow_x: within(self.shadow_x, Self::SHADOW, plain.shadow_x),
            shadow_y: within(self.shadow_y, Self::SHADOW, plain.shadow_y),
            shadow_blur: within(self.shadow_blur, Self::BLUR, plain.shadow_blur),
            shadow_color: color_within(self.shadow_color, plain.shadow_color),
            hover_size: within(self.hover_size, Self::HOVER, plain.hover_size),
            hover_colored: self.hover_colored,
            hover_color: color_within(self.hover_color, plain.hover_color),
            chosen_colored: self.chosen_colored,
            chosen_color: color_within(self.chosen_color, plain.chosen_color),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A VALUE WRITTEN BY HAND CANNOT TAKE THE SCREEN: each number is held in its range, and one that is
    /// no number is the plain look's.
    #[test]
    fn a_wild_value_is_held_in_its_range() {
        let wild = IconLook { border: 5000.0, line: f32::NAN, size: -3.0, shadow_x: -900.0, color: (9.0, f32::NAN, 0.5, 1.0), ..Default::default() };
        let held = wild.sane();
        assert_eq!((held.border, held.line, held.size, held.shadow_x), (12.0, 3.0, 0.5, -8.0));
        assert_eq!(held.color, (1.0, 1.0, 0.5, 1.0));
        assert_eq!(IconLook::default().sane(), IconLook::default(), "the plain look is in every range");
    }

    /// The app comes with the plain look, as its theme file says it.
    #[test]
    fn the_app_comes_with_plain_icons() {
        let shipped = crate::gui::theme::Theme::as_shipped();
        assert_eq!(shipped.icons, IconLook::default(), "data/gui/theme.ron's icons");
        assert!(shipped.icons_own.is_empty(), "and none has a look of its own");
    }
}
