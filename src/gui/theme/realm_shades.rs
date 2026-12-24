//! The three shades of each of the four corners (docs/design/navigation-redesign.md 13.26, 2026-12-22).
//! The operator: "We could have the backgrounds be shaded differently. The corner triangle with the main
//! icon is the brightest, then the date area is darker, then the vertical area is darker. That way it's
//! not just black?"
//!
//! They are theme values (`data/gui/theme.ron`: `realm_life_bright`, `realm_life`, `realm_life_deep`, and
//! so for the other three), so anyone may change them; whatever they are changed to, each step is still
//! seen to be darker than the one before ([`RealmShades::in_order`]) and what is written on them can be
//! read ([`Theme::realm_ink_on`], [`Theme::realm_quiet_on`]). The website makes the same of the same
//! values when its theme.css is written (web/shared/theme-values.js, in step with this file).

use egui::Color32;

use super::Theme;

/// One corner's three shades, each darker than the one before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RealmShades {
    /// The triangle in the very corner, its main icon on it.
    pub bright: Color32,
    /// The slanted piece beside the corner (the clock, the door into the world, the chat button), and the
    /// corner's own colour everywhere else: its edge, the page on screen's button, the tint, the headings.
    pub middle: Color32,
    /// The corner's word; its column of icons stands a step darker still ([`Self::column`]).
    pub deep: Color32,
}

impl RealmShades {
    /// The least one shade stands off the next (WCAG's contrast ratio): seen as a step at a glance.
    pub const STEP: f32 = 1.8;

    /// THE FADE ALONG THE TOP BAR (13.29, 2026-12-23, the operator: "We should have this fade with red like
    /// the yellow of the top right corner"): how far toward black each band goes that stands right of the
    /// clock, which is the middle shade itself: Back, Forward, then the page's tabs ([`Self::tab`]) down to
    /// the last one's.
    pub const BACK: f32 = 0.2;
    pub const FORWARD: f32 = 0.4;
    pub const LAST: f32 = 0.8;

    /// The middle shade `by` of the way to black.
    pub fn faded(&self, by: f32) -> Color32 {
        self.middle.lerp_to_gamma(Color32::BLACK, by)
    }

    /// How far tab `k` of `n` is faded (from 0): a step like the arrows' past the one before, a smaller one
    /// where many tabs share what is left.
    pub fn tab(k: usize, n: usize) -> f32 {
        let step = (Self::FORWARD - Self::BACK).min((Self::LAST - Self::FORWARD) / n.max(1) as f32);
        Self::FORWARD + step * (k + 1) as f32
    }

    /// How far toward black the column of icons goes from its corner's word (13.30, 2026-12-23, the operator:
    /// "I feel like the vertical section should be darker than the life button red"): a step as plain as the
    /// one from Back to Forward.
    pub const COLUMN: f32 = 0.4;

    /// The column of icons: the word's shade [`Self::COLUMN`] of the way to black.
    pub fn column(&self) -> Color32 {
        self.deep.lerp_to_gamma(Color32::BLACK, Self::COLUMN)
    }

    /// The three as chosen, moved no more than it takes to keep them in order: the bright one toward
    /// white, the deep one toward black, and a middle with no room above or below it toward the other end.
    pub fn in_order(bright: Color32, middle: Color32, deep: Color32) -> Self {
        let over = |a: Color32, b: Color32| Theme::contrast(a, b) >= Self::STEP && Theme::luminance(a) > Theme::luminance(b);
        let middle = toward(middle, Color32::BLACK, |c| over(Color32::WHITE, c));
        let middle = toward(middle, Color32::WHITE, |c| over(c, Color32::BLACK));
        Self {
            bright: toward(bright, Color32::WHITE, |c| over(c, middle)),
            middle,
            deep: toward(deep, Color32::BLACK, |c| over(middle, c)),
        }
    }

    /// A button in the column, or the corner's word, under the pointer or holding the keyboard: halfway
    /// from the word's shade to the open page's, so it is plainly lit and never outshines that one.
    pub fn under(&self) -> Color32 {
        self.deep.lerp_to_gamma(self.middle, 0.5)
    }
}

/// `c`, a twentieth at a time toward `end` until it `fits`; `end` itself when nothing before it does.
fn toward(c: Color32, end: Color32, fits: impl Fn(Color32) -> bool) -> Color32 {
    (0..20).map(|k| c.lerp_to_gamma(end, k as f32 / 20.0)).find(|&c| fits(c)).unwrap_or(end)
}

/// What a line of words about one of the corners' buttons is drawn in (13.34, 2026-12-24, the operator:
/// "Color code the tooltips to its button."): the button's own ground as it is drawn at that moment, the
/// line's edge, and the inks that read on the ground, a name's and a quieter one for what the button does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tint {
    pub ground: Color32,
    pub edge: Color32,
    pub ink: Color32,
    pub quiet: Color32,
}

/// What words need to be read, and a name at rest, how far it is mixed into its ground.
const READS: f32 = 4.5;
const QUIET: f32 = 0.25;

impl Theme {
    pub fn realm_life(&self) -> RealmShades { Self::shades(&self.realm_life_bright, &self.realm_life, &self.realm_life_deep) }
    pub fn realm_system(&self) -> RealmShades { Self::shades(&self.realm_system_bright, &self.realm_system, &self.realm_system_deep) }
    pub fn realm_play(&self) -> RealmShades { Self::shades(&self.realm_play_bright, &self.realm_play, &self.realm_play_deep) }
    pub fn realm_society(&self) -> RealmShades { Self::shades(&self.realm_society_bright, &self.realm_society, &self.realm_society_deep) }

    fn shades(bright: &super::C, middle: &super::C, deep: &super::C) -> RealmShades {
        RealmShades::in_order(Self::c32(bright), Self::c32(middle), Self::c32(deep))
    }

    /// The ink on a corner's shade: the theme's `realm_ink` (white: "Let's do white text on all text by
    /// default", 13.12) where it reads there, else black or white, whichever does.
    pub fn realm_ink_on(&self, fill: Color32) -> Color32 {
        let ink = Self::c32(&self.realm_ink);
        if Self::contrast(ink, fill) >= READS { ink } else { Self::ink_on(fill) }
    }

    /// The colours of a line about a button that stands on `ground` ([`Tint`]), edged in `edge`.
    pub fn tint(&self, ground: Color32, edge: Color32) -> Tint {
        Tint { ground, edge, ink: self.realm_ink_on(ground), quiet: self.realm_quiet_on(ground) }
    }

    /// The two darker yellows beside the WIP badge (13.28, 2026-12-23, the operator: "a darker yellow
    /// background" for the language button, "an even dark yellow background while there's a new
    /// notification" for the bell): the theme's `warning`, taken down one step, then another, so
    /// whatever yellow is chosen the three stay in his order.
    pub fn warning_steps(&self) -> [Color32; 2] {
        let below = |c: Color32| toward(c, Color32::BLACK, |d| Self::contrast(c, d) >= RealmShades::STEP);
        let dark = below(self.warning());
        [dark, below(dark)]
    }

    /// The ink of an icon and a name at rest there: [`Self::realm_ink_on`], stepped back a quarter of the
    /// way into the ground, and no further than it still reads.
    pub fn realm_quiet_on(&self, fill: Color32) -> Color32 {
        let ink = self.realm_ink_on(fill);
        toward(ink.lerp_to_gamma(fill, QUIET), ink, |c| Self::contrast(c, fill) >= READS)
    }
}

#[cfg(test)]
#[path = "realm_shades_tests.rs"]
mod tests;
