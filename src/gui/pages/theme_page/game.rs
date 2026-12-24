//! The Theme page's In the game: the crosshair, the bars, the cards and the words' edge on the screen of the
//! 3D game (gui/theme/game_look.rs). The samples are drawn by the game's own code (pages/hud_look.rs), on a
//! dark, a middling and a bright world, because what reads on one may be lost on another.
//!
//! What a bar says is in the theme's own success, warning and danger: they are in Colors, and a set for
//! color-blind eyes changes them (charts.rs).

use egui::{Align2, Color32, Pos2, Rect, Sense, Vec2};
use humanity_core::i18n::{t, t_dyn};

use super::rows::{heading, Look};
use crate::gui::pages::hud::look as drawn_as;
use crate::gui::theme::game_look::{Crosshair, GameLook};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, with_hint, Button, Hint};

/// Draw the part. True when a value was changed.
pub(super) fn draw(ui: &mut egui::Ui, theme: &mut Theme) -> bool {
    let look = Look::of(theme);
    let drawn = theme.clone();
    let mut game = theme.game;
    look.card(ui, t("theme_page.game.title"), t("theme_page.game.note"), |ui| {
        look.ready_made(ui, &drawn, &mut game);
        ui.add_space(drawn.spacing_sm);
        samples(ui, &drawn);
    });
    let edge = (game.edge_color, game.words_edge_color);
    widgets::columns_or_stacked(ui, 2, 360.0, |ui, column| {
        if column == 0 {
            look.card(ui, t("theme_page.game.crosshair"), "", |ui| {
                shapes(ui, &drawn, &look, &mut game);
                with_hint(ui, "theme_page.game.size_hint", |ui| look.stepped(ui, t("theme_page.game.size"), &mut game.size, GameLook::SIZE, 1.0));
                with_hint(ui, "theme_page.game.thick_hint", |ui| look.stepped(ui, t("theme_page.game.thick"), &mut game.thick, GameLook::THICK, 0.5));
                with_hint(ui, "theme_page.game.gap_hint", |ui| look.stepped(ui, t("theme_page.game.gap"), &mut game.gap, GameLook::GAP, 1.0));
                with_hint(ui, "theme_page.game.color_hint", |ui| look.named_color(ui, t("theme_page.game.color"), &mut game.color));
                with_hint(ui, "theme_page.game.edge_hint", |ui| look.stepped(ui, t("theme_page.game.edge"), &mut game.edge, GameLook::EDGE, 0.5));
                with_hint(ui, "theme_page.game.edge_color_hint", |ui| look.named_color(ui, t("theme_page.game.edge_color"), &mut game.edge_color));
            });
        } else {
            look.card(ui, t("theme_page.game.bars"), "", |ui| {
                with_hint(ui, "theme_page.game.bar_length_hint", |ui| look.stepped(ui, t("theme_page.game.bar_length"), &mut game.bar_length, GameLook::BAR_LENGTH, 10.0));
                with_hint(ui, "theme_page.game.bar_height_hint", |ui| look.stepped(ui, t("theme_page.game.bar_height"), &mut game.bar_height, GameLook::BAR_HEIGHT, 1.0));
                with_hint(ui, "theme_page.game.bar_round_hint", |ui| look.stepped(ui, t("theme_page.game.bar_round"), &mut game.bar_round, GameLook::ROUND, 1.0));
                with_hint(ui, "theme_page.game.bar_ground_hint", |ui| look.named_color(ui, t("theme_page.game.bar_ground"), &mut game.bar_ground));
            });
            look.card(ui, t("theme_page.game.cards"), "", |ui| {
                heading(ui, &drawn, t("theme_page.game.a_card"));
                with_hint(ui, "theme_page.game.card_hint", |ui| look.named_color(ui, t("theme_page.game.card"), &mut game.card));
                with_hint(ui, "theme_page.game.card_edge_hint", |ui| look.named_color(ui, t("theme_page.game.card_edge"), &mut game.card_edge));
                with_hint(ui, "theme_page.game.card_round_hint", |ui| look.stepped(ui, t("theme_page.game.card_round"), &mut game.card_round, GameLook::ROUND, 1.0));
                ui.add_space(drawn.spacing_sm);
                heading(ui, &drawn, t("theme_page.game.words"));
                with_hint(ui, "theme_page.game.words_edge_hint", |ui| look.stepped(ui, t("theme_page.game.words_edge"), &mut game.words_edge, GameLook::EDGE, 0.2));
                with_hint(ui, "theme_page.game.words_edge_color_hint", |ui| look.named_color(ui, t("theme_page.game.words_edge_color"), &mut game.words_edge_color));
            });
        }
    });
    // A colour picked for an edge that is not there starts one, as the lines' and the icons' do.
    if game.edge_color != edge.0 && game.edge <= 0.0 {
        game.edge = 1.0;
    }
    if game.words_edge_color != edge.1 && game.words_edge <= 0.0 {
        game.words_edge = GameLook::default().words_edge;
    }
    let changed = game != theme.game;
    theme.game = game;
    changed
}

/// A button for each shape of the crosshair.
fn shapes(ui: &mut egui::Ui, theme: &Theme, look: &Look, game: &mut GameLook) {
    look.named(ui, t("theme_page.game.shape"), Sense::hover(), |ui| {
        ui.horizontal_wrapped(|ui| {
            for (shape, id) in [(Crosshair::Dot, "dot"), (Crosshair::Ring, "ring"), (Crosshair::Cross, "cross"), (Crosshair::CrossDot, "cross_dot")] {
                if Button::secondary(t_dyn(&format!("theme_page.game.shapes.{id}"))).hint("theme_page.game.shape_hint").active(game.crosshair == shape).show(ui, theme) {
                    game.crosshair = shape;
                    // One shape's right size is lost in another: a dot of 6 points is a cross of nothing.
                    let least = match shape {
                        Crosshair::Dot => 3.0,
                        Crosshair::Ring => 12.0,
                        Crosshair::Cross | Crosshair::CrossDot => 16.0,
                    };
                    game.size = if shape == Crosshair::Dot { game.size.min(10.0) } else { game.size.max(least) };
                }
            }
        });
    });
}

/// Three worlds, dark, middling and bright, with all of it on each.
fn samples(ui: &mut egui::Ui, theme: &Theme) {
    const WORLDS: [(&str, u8); 3] = [("theme_page.game.at_night", 14), ("theme_page.game.on_rock", 118), ("theme_page.game.in_snow", 232)];
    widgets::columns_or_stacked(ui, 3, 300.0, |ui, column| {
        let (words, grey) = WORLDS[column.min(2)];
        let size = Vec2::new(ui.available_width().min(460.0), 210.0);
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, t_dyn(words)));
        response.hint("theme_page.game.sample_hint");
        if ui.is_rect_visible(rect) {
            world(&ui.painter().with_clip_rect(rect.intersect(ui.clip_rect())), theme, rect, t_dyn(words), Color32::from_gray(grey));
        }
    });
}

/// The game's screen in small, on a world of one colour.
fn world(painter: &egui::Painter, theme: &Theme, rect: Rect, name: &str, ground: Color32) {
    painter.rect_filled(rect, theme.border_radius, ground);
    let at = |x: f32, y: f32| rect.min + Vec2::new(x, y);
    // Full, low and nearly out, as the health and two needs would be.
    let under = drawn_as::health(painter, theme, at(10.0, 10.0), 86.0, 100.0, rect.width() * 2.0);
    let need = drawn_as::need(&theme.game);
    let mut y = under + 8.0;
    for (words, share, color) in [("hud.vital.food", 0.4, theme.warning()), ("hud.vital.water", 0.12, theme.danger())] {
        drawn_as::words(painter, Pos2::new(rect.left() + 10.0, y), Align2::LEFT_TOP, t_dyn(words), 11.0, theme.text_secondary());
        drawn_as::bar(painter, &need, Rect::from_min_size(Pos2::new(rect.left() + 60.0, y + 3.0), Vec2::new(need.bar_length, need.bar_height)), share, color);
        y += (need.bar_height + 6.0).max(14.0);
    }
    drawn_as::crosshair(painter, &theme.game, rect.center() + Vec2::new(0.0, 18.0), None);
    let card = Rect::from_min_size(Pos2::new(rect.left() + 10.0, rect.bottom() - 54.0), Vec2::new(150.0, 44.0));
    drawn_as::card(painter, theme, card, false);
    painter.text(card.min + Vec2::new(7.0, 6.0), Align2::LEFT_TOP, t("theme_page.game.sample_card"), egui::FontId::proportional(13.0), Color32::WHITE);
    painter.text(card.min + Vec2::new(7.0, 24.0), Align2::LEFT_TOP, t("theme_page.game.sample_line"), egui::FontId::proportional(11.0), theme.text_secondary());
    drawn_as::words(painter, rect.right_bottom() - Vec2::new(10.0, 10.0), Align2::RIGHT_BOTTOM, name, 12.0, Color32::WHITE);
}
