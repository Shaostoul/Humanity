//! THE HUD'S ATTACK CARD (alien invasions rung 2, 2026-12-22): while an attack is on, what is known of
//! it in plain words at the top of the screen, how long is left, and how much the door still stands;
//! and that nobody has to go. The alarm is always in words, light and sound together, so nobody needs
//! to hear it or to see its colour (docs/design/alien-invasions.md, section 6).
//!
//! It says what the world's own state says (`GuiState.world.attack`, engine/attacks.rs `settle`).

use egui::{CornerRadius, FontId, Painter, Pos2, Rect, Stroke, Vec2};
use humanity_core::i18n::{t, tf};
use humanity_systems::attacks::Stage;

use crate::gui::areas::world::AttackView;
use crate::gui::theme::Theme;

const WIDTH: f32 = 460.0;
/// Under the compass and the movement line, and under a notice's banner while one is up.
const TOP: f32 = 64.0;
const UNDER_A_BANNER: f32 = 140.0;
const PAD: f32 = 10.0;
/// The door's bar.
const BAR_H: f32 = 6.0;

/// The card's lines: its title, what is happening, and what a person may do about it.
pub(crate) fn lines(a: &AttackView) -> [String; 3] {
    let who = |key: &'static str| tf(key, &[("who", &a.who), ("n", &a.about), ("place", &a.place), ("wants", &a.wants), ("percent", &((a.door * 100.0).ceil() as u32))]);
    let what = match a.stage {
        Stage::Warning => tf("attack.card_warning", &[("sign", &a.sign), ("time", &time_left(a.left_s))]),
        Stage::Approach => who("attack.card_approach"),
        Stage::Breach => who("attack.card_breach"),
        Stage::Inside => who("attack.card_inside"),
        Stage::Retreat => who("attack.card_retreat"),
    };
    let title = if a.stage == Stage::Warning { "attack.title_warning" } else { "attack.title" };
    [tf(title, &[("place", &a.place)]), what, t("attack.card_choice").to_string()]
}

/// Minutes while there is more than one, then seconds.
pub(crate) fn time_left(s: f32) -> String {
    if s > 90.0 {
        tf("attack.minutes", &[("n", &((s / 60.0).round() as u32))])
    } else {
        tf("attack.seconds", &[("n", &(s.max(0.0).ceil() as u32))])
    }
}

/// Paint it, centred at the top. `banner` says a notice's banner is up above it.
pub(crate) fn paint(painter: &Painter, theme: &Theme, screen: Rect, a: &AttackView, banner: bool) {
    let edge = if a.stage == Stage::Warning { theme.warning() } else { theme.danger() };
    let width = WIDTH.min(screen.width() - 32.0).max(120.0);
    let inner = width - PAD * 2.0;
    let [title, what, choice] = lines(a);
    let galleys = [
        (painter.layout(title, FontId::proportional(theme.font_size_body), edge, inner), edge),
        (painter.layout(what, FontId::proportional(theme.font_size_small), theme.text_primary(), inner), theme.text_primary()),
        (painter.layout(choice, FontId::proportional(theme.font_size_small), theme.text_secondary(), inner), theme.text_secondary()),
    ];
    let bar = a.stage == Stage::Breach;
    let text_h: f32 = galleys.iter().map(|(g, _)| g.size().y + 2.0).sum();
    let height = text_h + PAD * 2.0 + if bar { BAR_H + 6.0 } else { 0.0 };
    let top = screen.top() + if banner { UNDER_A_BANNER } else { TOP };
    let card = Rect::from_min_size(Pos2::new(screen.center().x - width * 0.5, top), Vec2::new(width, height));
    painter.rect(card, CornerRadius::same(theme.border_radius as u8), theme.bg_card(), Stroke::new(1.5_f32, edge), egui::StrokeKind::Inside);
    let (x, mut y) = (card.left() + PAD, card.top() + PAD);
    for (i, (g, color)) in galleys.into_iter().enumerate() {
        let h = g.size().y + 2.0;
        painter.galley(Pos2::new(x, y), g, color);
        y += h;
        if bar && i == 1 {
            let whole = Rect::from_min_size(Pos2::new(x, y + 2.0), Vec2::new(inner, BAR_H));
            painter.rect_filled(whole, CornerRadius::same(3), theme.bg_primary());
            painter.rect_filled(Rect::from_min_size(whole.min, Vec2::new(inner * a.door, BAR_H)), CornerRadius::same(3), edge);
            y += BAR_H + 6.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(stage: Stage, left_s: f32) -> AttackView {
        AttackView {
            stage,
            left_s,
            place: "the mall's goods door".into(),
            sign: "Something is moving.".into(),
            wants: "after food".into(),
            who: "Hive Drone".into(),
            about: 3,
            door: 0.415,
        }
    }

    /// THE CARD SAYS WHAT IS KNOWN, at every step: where, how long or how many, how the door stands,
    /// and that nobody has to go. No key is left unsaid and no slot unfilled.
    ///
    /// RED 2026-12-22 with `percent` left out of what fills the words: "still stands at {{percent}}%".
    #[test]
    fn the_card_says_what_is_known_at_every_step() {
        let said = |stage, left| lines(&view(stage, left)).join(" | ");
        assert!(said(Stage::Warning, 312.0).contains("5 min"), "{}", said(Stage::Warning, 312.0));
        assert!(said(Stage::Warning, 41.2).contains("42 s"), "{}", said(Stage::Warning, 41.2));
        assert!(said(Stage::Breach, 10.0).contains("42%"), "{}", said(Stage::Breach, 10.0));
        for stage in [Stage::Warning, Stage::Approach, Stage::Breach, Stage::Inside, Stage::Retreat] {
            let s = said(stage, 10.0);
            assert!(s.contains("goods door"), "{s}");
            assert!(!s.contains('{') && !s.contains("attack."), "a word or a slot is missing: {s}");
            assert_eq!(s.contains("Hive Drone"), stage != Stage::Warning, "who they are is known once they are out: {s}");
        }
    }
}
