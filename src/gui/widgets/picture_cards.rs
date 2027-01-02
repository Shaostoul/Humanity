//! CHOOSE BY PICTURE (2027-01-01, docs/design/ui-system.md, "Lively controls"): cards beside each other, each with a
//! picture of what it brings, its name, a line about it and, where it has one, its cost. Under the pointer the
//! picture comes a little nearer and a light follows the pointer over the card; the chosen one has the accent round
//! it and a tick in its corner. All cards are as tall as the tallest, and they are one choice to a screen reader.
//! [`press`] draws the same cards as buttons: two or three large things to do, where a page has nothing to show yet.

use egui::{Color32, CornerRadius, FontId, Id, Pos2, Rect, Sense, Shape, Stroke, Ui, Vec2};

use super::lively::{self, Picture};
use crate::gui::theme::Theme;

/// One card.
pub struct Card<'a> {
    pub picture: Picture<'a>,
    pub name: &'a str,
    /// A quieter line under its name. Empty: none.
    pub note: &'a str,
    /// What it costs or how far it goes, in a small pill on the picture: "1.2 ms". Empty: none.
    pub tag: &'a str,
    /// What it costs, in a few words, on the last line. Empty: none.
    pub cost: &'a str,
}

/// Buttons at least this wide have larger names (web: `.hos-picture-cards.large`).
const LARGE: f32 = 250.0;

/// How tall a picture is for its width.
const SHAPE: f32 = 9.0 / 16.0;

/// How many cards stand beside each other in `room`, and how wide each is: `least` or wider, and no row left with one
/// card alone when another division would share them out evenly.
pub(crate) fn across(room: f32, least: f32, gap: f32, cards: usize) -> (usize, f32) {
    let most = (((room + gap) / (least + gap)).floor().max(1.0) as usize).min(cards.max(1));
    let n = if most > 2 && cards % most == 1 { most - 1 } else { most };
    (n, ((room - gap * (n as f32 - 1.0)) / n as f32).floor().max(0.0))
}

/// Draw the cards, each `least` wide or wider and no wider than `most`. `chosen` is changed when another is pressed;
/// returns whether it was.
pub fn show(ui: &mut Ui, theme: &Theme, id_salt: impl egui::AsIdSalt, least: f32, most: f32, cards: &[Card], chosen: &mut usize) -> bool {
    let pressed = lay_out(ui, theme, id_salt, least, most, cards, Some(*chosen)).filter(|at| at != chosen);
    if let Some(at) = pressed {
        *chosen = at;
        ui.ctx().request_repaint();
    }
    pressed.is_some()
}

/// The cards with the chosen one marked: which was pressed, the chosen one too (on a phone it opens what it holds again).
pub fn pick(ui: &mut Ui, theme: &Theme, id_salt: impl egui::AsIdSalt, least: f32, most: f32, cards: &[Card], chosen: usize) -> Option<usize> {
    lay_out(ui, theme, id_salt, least, most, cards, Some(chosen))
}

/// The cards as buttons, large ones with larger names: which one was pressed.
pub fn press(ui: &mut Ui, theme: &Theme, id_salt: impl egui::AsIdSalt, least: f32, most: f32, cards: &[Card]) -> Option<usize> {
    lay_out(ui, theme, id_salt, least, most, cards, None)
}

/// The cards, and the one pressed this frame. `chosen` None: they are buttons, and none of them is chosen.
fn lay_out(ui: &mut Ui, theme: &Theme, id_salt: impl egui::AsIdSalt, least: f32, most: f32, cards: &[Card], chosen: Option<usize>) -> Option<usize> {
    let (name_size, note_size) = if chosen.is_some() || least < LARGE { (theme.font_size_body, theme.font_size_small) } else { (theme.font_size_heading, theme.font_size_body) };
    let base = Id::unique(("hos_picture_cards", id_salt));
    let (gap, pad) = (theme.spacing_md, theme.spacing_sm);
    let room = ui.available_width();
    let (n, width) = across(room, least, gap, cards.len());
    let width = width.min(most.max(least));
    let high = (width * SHAPE).round();
    let lay = |text: &str, size: f32, ink: Color32| ui.painter().layout(text.to_string(), FontId::proportional(size), ink, (width - 2.0 * pad).max(0.0));
    let laid: Vec<_> = cards
        .iter()
        .map(|c| {
            let small = |text: &str, ink| (!text.is_empty()).then(|| lay(text, note_size, ink));
            (lay(c.name, name_size, Color32::PLACEHOLDER), small(c.note, theme.text_secondary()), small(c.cost, theme.text_primary()))
        })
        .collect();
    let line = |g: &Option<std::sync::Arc<egui::Galley>>| g.as_ref().map_or(0.0, |g| theme.spacing_xs + g.size().y);
    let words = laid.iter().map(|(name, note, cost)| name.size().y + line(note) + line(cost)).fold(0.0, f32::max);
    let tall = (high + 2.0 * pad + words).ceil();
    let round = CornerRadius::same(theme.border_radius_lg as u8);
    let ctx = ui.ctx().clone();
    let mut pressed = None;
    for (row, side_by_side) in cards.chunks(n).enumerate() {
        let (_, place) = ui.allocate_space(Vec2::new(side_by_side.len() as f32 * (width + gap) - gap, tall));
        for (i, card) in side_by_side.iter().enumerate() {
            let at = row * n + i;
            let id = base.with(at);
            let rect = Rect::from_min_size(place.min + Vec2::new(i as f32 * (width + gap), 0.0), Vec2::new(width, tall));
            let resp = ui.interact(rect, id, Sense::click()); // hint-exempt: its name and its words are on the card
            let resp = super::hint::apply_pending(ui, resp);
            let on = chosen == Some(at);
            let said = [card.name, card.note, card.cost, card.tag].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
            resp.widget_info(|| match chosen {
                Some(_) => egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, &said),
                None => egui::WidgetInfo::labeled(egui::Role::Button, true, &said),
            });
            if resp.clicked() {
                pressed = Some(at);
            }
            let under = lively::eased(&ctx, theme, id.with("under"), resp.hovered() || resp.has_focus());
            let chose = lively::eased(&ctx, theme, id.with("chosen"), on);
            let painter = ui.painter();
            lively::glow(painter, rect, round, theme.accent(), 16.0, 0.5 * chose);
            painter.rect_filled(rect, round, theme.bg_card().lerp_to_gamma(theme.accent(), 0.10 * chose + 0.05 * under));
            let picture = Rect::from_min_size(rect.min, Vec2::new(width, high));
            card.picture.paint(painter, theme, picture, CornerRadius { sw: 0, se: 0, ..round }, 1.0 + 0.06 * under);
            if let Some(p) = ctx.pointer_hover_pos().filter(|_| resp.hovered()) {
                lively::light(painter, rect, p, width * 0.55, theme.text_strong(), 0.16 * under);
            }
            let name_at = Pos2::new(rect.left() + pad, picture.bottom() + pad);
            let (name, note, cost) = &laid[at];
            painter.galley(name_at, name.clone(), theme.text_primary().lerp_to_gamma(theme.accent(), chose));
            if let Some(note) = note {
                painter.galley(name_at + Vec2::new(0.0, name.size().y + theme.spacing_xs), note.clone(), theme.text_secondary());
            }
            // On the card's last line, so the costs of cards side by side stand side by side.
            if let Some(cost) = cost {
                painter.galley(Pos2::new(name_at.x, rect.bottom() - pad - cost.size().y), cost.clone(), theme.text_primary());
            }
            if !card.tag.is_empty() {
                let g = painter.layout_no_wrap(card.tag.to_string(), FontId::proportional(theme.font_size_small), theme.text_strong());
                let room = Vec2::new(theme.spacing_sm, 2.0);
                let pill = Rect::from_min_size(picture.left_top() + Vec2::splat(theme.spacing_sm), g.size() + 2.0 * room);
                painter.rect_filled(pill, theme.border_radius, theme.bg_primary().gamma_multiply(0.72));
                painter.galley(pill.min + room, g, theme.text_strong());
            }
            tick(painter, theme, picture.right_top() + Vec2::new(-pad - 11.0, pad + 11.0), chose);
            let edge = theme.border().lerp_to_gamma(theme.text_secondary(), under).lerp_to_gamma(theme.accent(), chose);
            painter.rect_stroke(rect, round, Stroke::new(1.0 + chose, edge), egui::StrokeKind::Inside);
            super::focus_ring(ui, theme, &resp);
            if resp.hovered() {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            }
        }
        ui.add_space((gap - ui.spacing().item_spacing.y).max(0.0));
    }
    pressed
}

/// The chosen card's tick, `how` far there: the disc grows and the tick is drawn into it.
fn tick(painter: &egui::Painter, theme: &Theme, at: Pos2, how: f32) {
    if how <= 0.02 {
        return;
    }
    painter.circle(at, 11.0 * how, theme.accent(), Stroke::new(1.5_f32, theme.bg_primary()));
    let (a, b, c) = (at + Vec2::new(-4.5, 0.5), at + Vec2::new(-1.2, 3.8), at + Vec2::new(4.8, -3.4));
    let (first, second) = ((how * 2.0).min(1.0), (how * 2.0 - 1.0).max(0.0));
    let mut way = vec![a, a + (b - a) * first];
    if second > 0.0 {
        way.push(b + (c - b) * second);
    }
    painter.add(Shape::line(way, Stroke::new(2.2_f32, theme.text_on_accent())));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The cards fill the room, and a last row of one card alone is shared out while that is possible.
    #[test]
    fn the_cards_fill_the_room_and_none_stands_alone() {
        assert_eq!(across(1000.0, 200.0, 10.0, 3), (3, 326.0));
        assert_eq!(across(1000.0, 230.0, 10.0, 5).0, 3, "three and two, not four and one");
        assert_eq!(across(1000.0, 200.0, 10.0, 8).0, 4);
        assert_eq!(across(150.0, 200.0, 10.0, 3), (1, 150.0), "a phone");
        assert_eq!(across(1000.0, 200.0, 10.0, 0).0, 1);
    }
}
