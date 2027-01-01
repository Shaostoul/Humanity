//! What the game's screen is made of, drawn by the theme's look for it (gui/theme/game_look.rs): the
//! crosshair, a bar, a card's ground, and words with an edge round them. The Theme page's In the game shows
//! its sample with these same functions, so what a person sees there is what the game draws.

use egui::{Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2};

use crate::gui::theme::game_look::{Crosshair, GameLook};
use crate::gui::theme::ready::ReadyMade;
use crate::gui::theme::Theme;

/// The crosshair in the middle of the view, at `center`; in `aimed`'s colour while it is on something.
pub(crate) fn crosshair(painter: &Painter, look: &GameLook, center: Pos2, aimed: Option<Color32>) {
    let look = look.sane();
    let half = look.size / 2.0;
    let draw = |grow: f32, color: Color32| {
        let dot = |radius: f32| painter.circle_filled(center, radius + grow, color);
        let arms = || {
            let begin = look.gap.min(half - 1.0).max(0.0);
            for way in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
                let across = Vec2::new(way.y, way.x).abs() * (look.thick / 2.0);
                let arm = Rect::from_two_pos(center + way * begin - across, center + way * half + across);
                painter.rect_filled(arm.expand(grow), CornerRadius::ZERO, color);
            }
        };
        match look.crosshair {
            Crosshair::Dot => {
                dot(half);
            }
            Crosshair::Ring => {
                let thick = look.thick.min(half);
                painter.circle_stroke(center, half - thick / 2.0, Stroke::new(thick + grow * 2.0, color));
            }
            Crosshair::Cross => arms(),
            Crosshair::CrossDot => {
                arms();
                dot((look.thick * 0.75).max(1.0));
            }
        }
    };
    if look.edge > 0.0 && look.edge_color.3 > 0.0 {
        draw(look.edge, Theme::c32(&look.edge_color));
    }
    draw(0.0, aimed.unwrap_or_else(|| Theme::c32(&look.color)));
}

/// A bar in `rect`, filled to `share` of it in `color`.
pub(crate) fn bar(painter: &Painter, look: &GameLook, rect: Rect, share: f32, color: Color32) {
    let round = CornerRadius::same(look.bar_round.min(rect.height() / 2.0) as u8);
    painter.rect_filled(rect, round, Theme::c32(&look.bar_ground));
    painter.rect_filled(Rect::from_min_size(rect.min, Vec2::new(rect.width() * share.clamp(0.0, 1.0), rect.height())), round, color);
}

/// The look the needs' bars have, under the health bar: three fifths as long and half as high.
pub(crate) fn need(look: &GameLook) -> GameLook {
    let look = look.sane();
    GameLook { bar_length: look.bar_length * 0.6, bar_height: look.bar_height * 0.5, bar_round: look.bar_round * 0.75, ..look }
}

/// What the chat's lines stand on: the bars' ground, a little clearer, being so much larger.
pub(crate) fn feed_ground(look: &GameLook) -> Color32 {
    let (red, green, blue, solid) = look.bar_ground;
    Theme::c32(&(red, green, blue, solid * 0.857))
}

/// The health bar with its number in it, its top left corner at `at`; where it ends below. Never past two
/// fifths of the `window`, so it leaves the top's middle to the compass on a small one. The number has the
/// edge of the words on the world: the bar behind it can be any colour, a pale one too.
pub(crate) fn health(painter: &Painter, theme: &Theme, at: Pos2, now: f32, most: f32, window: f32) -> f32 {
    let look = theme.game.sane();
    let share = if most > 0.0 { (now / most).clamp(0.0, 1.0) } else { 0.0 };
    let color = if share > 0.5 { theme.success() } else if share > 0.25 { theme.warning() } else { theme.danger() };
    let rect = Rect::from_min_size(at, Vec2::new(look.bar_length.min(window * 0.4), look.bar_height));
    bar(painter, &look, rect, share, color);
    words(painter, rect.center(), Align2::CENTER_CENTER, &format!("{now:.0}/{most:.0}"), 11.0, Color32::WHITE);
    rect.bottom()
}

/// The ground and the edge of a card; one opened (`pinned`) is more solid, with the accent round it.
pub(crate) fn card(painter: &Painter, theme: &Theme, rect: Rect, pinned: bool) {
    let look = theme.game.sane();
    let (red, green, blue, solid) = look.card;
    let solid = if pinned { solid + (1.0 - solid) * 0.46 } else { solid };
    let edge = if pinned { theme.accent() } else { Theme::c32(&look.card_edge) };
    let round = CornerRadius::same(look.card_round as u8);
    painter.rect_filled(rect, round, Theme::c32(&(red, green, blue, solid)));
    painter.rect_stroke(rect, round, Stroke::new(1.0_f32, edge), StrokeKind::Outside);
}

/// Where the edge round words is stamped, in every direction, and its ink; none when the look has none.
pub(crate) fn edge(look: &GameLook) -> (impl Iterator<Item = Vec2> + use<>, Color32) {
    let (wide, ink) = (look.words_edge, Theme::c32(&look.words_edge_color));
    let ways = [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)];
    let some = wide > 0.0 && ink.a() > 0;
    (ways.into_iter().filter(move |_| some).map(move |(x, y)| Vec2::new(x as f32, y as f32) * wide), ink)
}

/// Words that stand on the world, with the look's edge round them so they read over any part of it.
pub(crate) fn words(painter: &Painter, pos: Pos2, anchor: Align2, text: &str, size: f32, color: Color32) {
    let font = FontId::proportional(size);
    let (ways, ink) = edge(&GameLook::of(painter.ctx()));
    for way in ways {
        painter.text(pos + way, anchor, text, font.clone(), ink);
    }
    painter.text(pos, anchor, text, font, color);
}

/// [`words`] on as many lines as `wide` points ask for, the lowest standing on `foot` (its bottom left).
/// Says how tall they are, points.
pub(crate) fn words_up(painter: &Painter, foot: Pos2, text: &str, size: f32, color: Color32, wide: f32) -> f32 {
    let (ways, ink) = edge(&GameLook::of(painter.ctx()));
    let lines = |c: Color32| painter.layout(text.to_string(), FontId::proportional(size), c, wide);
    let (body, under) = (lines(color), lines(ink));
    let tall = body.size().y;
    let at = foot - Vec2::new(0.0, tall);
    for way in ways {
        painter.galley(at + way, under.clone(), ink);
    }
    painter.galley(at, body, color);
    tall
}

#[cfg(test)]
#[path = "hud_look_tests.rs"]
mod tests;
