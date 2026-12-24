//! How the screen of the 3D game is drawn over the world (docs/design/theme-page.md, step 5): the crosshair,
//! the bars, the cards beside things, and the edge round words that stand on the world itself. `game` in
//! data/gui/theme.ron.
//!
//! What a bar says (good, low, nearly out) is in the theme's own colours for that, `success`, `warning` and
//! `danger`, so a set for color-blind eyes (eyes.rs) reaches the game as well. gui/pages/hud_look.rs draws
//! all of it, and the Theme page's sample with the same code.

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use super::ready::{color_within, within, ReadyMade};
use super::C;

/// The crosshair's shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Crosshair {
    #[default]
    Dot,
    Ring,
    Cross,
    /// A cross with a dot in the middle of it.
    CrossDot,
}

/// Lengths are in points.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct GameLook {
    pub crosshair: Crosshair,
    /// From one side of the crosshair to the other.
    pub size: f32,
    /// How thick the ring's line and the cross's arms are.
    pub thick: f32,
    /// How far from the middle a cross's arms begin.
    pub gap: f32,
    /// Its colour while it is on nothing; on something it says so in the theme's `info`.
    pub color: C,
    /// An edge round it, so it shows on a ground of its own colour. 0: none.
    pub edge: f32,
    pub edge_color: C,
    /// The health bar's size; the bars of the needs under it are three fifths as long and half as high.
    pub bar_length: f32,
    pub bar_height: f32,
    pub bar_round: f32,
    /// What a bar, a slot and the chat's lines stand on.
    pub bar_ground: C,
    /// The card beside a machine or a thing you look at.
    pub card: C,
    pub card_edge: C,
    pub card_round: f32,
    /// The edge round words that stand on the world with nothing behind them.
    pub words_edge: f32,
    pub words_edge_color: C,
}

impl Default for GameLook {
    fn default() -> Self {
        GameLook {
            crosshair: Crosshair::Dot,
            size: 6.0,
            thick: 1.5,
            gap: 4.0,
            color: (1.0, 1.0, 1.0, 0.706),
            edge: 0.0,
            edge_color: (0.0, 0.0, 0.0, 1.0),
            bar_length: 200.0,
            bar_height: 16.0,
            bar_round: 4.0,
            bar_ground: (0.0, 0.0, 0.0, 0.549),
            card: (0.0, 0.0, 0.0, 0.804),
            card_edge: (1.0, 1.0, 1.0, 0.176),
            card_round: 5.0,
            words_edge: 1.2,
            words_edge_color: (0.0, 0.0, 0.0, 0.784),
        }
    }
}

impl GameLook {
    /// Never so small that it cannot be found.
    pub const SIZE: RangeInclusive<f32> = 3.0..=48.0;
    pub const THICK: RangeInclusive<f32> = 1.0..=8.0;
    pub const GAP: RangeInclusive<f32> = 0.0..=16.0;
    pub const EDGE: RangeInclusive<f32> = 0.0..=3.0;
    pub const BAR_LENGTH: RangeInclusive<f32> = 120.0..=400.0;
    pub const BAR_HEIGHT: RangeInclusive<f32> = 8.0..=32.0;
    pub const ROUND: RangeInclusive<f32> = 0.0..=16.0;

    /// Draw the words that stand on the world by this look from now on ([`GameLook::of`]).
    pub fn set(&self, ctx: &egui::Context) {
        let look = self.sane();
        ctx.data_mut(|d| d.insert_temp(egui::Id::NULL, look));
    }

    /// The look `ctx` was given, for a place that has no theme at hand.
    pub fn of(ctx: &egui::Context) -> GameLook {
        ctx.data(|d| d.get_temp(egui::Id::NULL)).unwrap_or_default()
    }
}

impl ReadyMade for GameLook {
    const KIND: &'static str = "game";

    fn sane(&self) -> GameLook {
        let plain = GameLook::default();
        GameLook {
            crosshair: self.crosshair,
            size: within(self.size, Self::SIZE, plain.size),
            thick: within(self.thick, Self::THICK, plain.thick),
            gap: within(self.gap, Self::GAP, plain.gap),
            color: color_within(self.color, plain.color),
            edge: within(self.edge, Self::EDGE, plain.edge),
            edge_color: color_within(self.edge_color, plain.edge_color),
            bar_length: within(self.bar_length, Self::BAR_LENGTH, plain.bar_length),
            bar_height: within(self.bar_height, Self::BAR_HEIGHT, plain.bar_height),
            bar_round: within(self.bar_round, Self::ROUND, plain.bar_round),
            bar_ground: color_within(self.bar_ground, plain.bar_ground),
            card: color_within(self.card, plain.card),
            card_edge: color_within(self.card_edge, plain.card_edge),
            card_round: within(self.card_round, Self::ROUND, plain.card_round),
            words_edge: within(self.words_edge, Self::EDGE, plain.words_edge),
            words_edge_color: color_within(self.words_edge_color, plain.words_edge_color),
        }
    }
}
