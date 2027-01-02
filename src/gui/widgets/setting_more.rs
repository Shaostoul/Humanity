//! WHAT A SETTING DOES, BEHIND A SMALL ? AT THE END OF ITS LINE (2027-01-01, docs/design/settings-page.md, section 7).
//! The operator of Settings as it was, a paragraph under every control: "It's a wall of text. It is very
//! overwhelming". So a setting is one line, and its words open under it when somebody presses its ? (they show over
//! the ? while the pointer rests there). Somebody who wants every word in sight has "Always" in Settings > Look and
//! language > Hints, and somebody who wants none "Never" ([`crate::gui::HintDisplay`]).

use egui::{FontId, Rect, RichText, Sense, Stroke, Ui, Vec2};
use humanity_core::i18n::{t, tf};

use super::{lively, named_rows, Hint};
use crate::gui::theme::Theme;
use crate::gui::HintDisplay;

/// How big the ? is, in points.
const SIZE: f32 = 18.0;
/// The four bars of what a setting costs: how wide they are together, and how far from the ?.
const BARS: f32 = 18.0;
const BARS_GAP: f32 = 7.0;

/// How big the place to press is: a finger's size on a phone, and there at the end of the line, under each other.
fn finger(ui: &Ui) -> f32 {
    SIZE.max(super::touch::min(ui).x)
}

/// What a row leaves free at its end for the ?, where its control would else reach the edge (a phone).
pub(crate) fn room(ui: &Ui) -> f32 {
    if super::hint::mode(ui.ctx()) == HintDisplay::Asked {
        finger(ui) + ui.spacing().item_spacing.x
    } else {
        0.0
    }
}

/// The words of a setting, `text`, after its row (`widgets::setting_hint`).
pub fn words(ui: &mut Ui, theme: &Theme, mode: HintDisplay, text: &str) {
    show(ui, theme, mode, text, None, |ui| {
        ui.label(RichText::new(text).size(theme.font_size_small).color(theme.text_secondary()));
    });
}

/// A setting's words after its row: `tip` is what the ? says while the pointer rests on it, `open` draws the whole of
/// it, `cost` how much of the computer it takes now, 0 to 4, where that is known: four small bars after the ?.
/// Call it after the control; the ? stands at the end of the row drawn last (`named_rows`), or on a line of its
/// own where that had no name.
pub fn show(ui: &mut Ui, theme: &Theme, mode: HintDisplay, tip: &str, cost: Option<u8>, open: impl FnOnce(&mut Ui)) {
    let row = named_rows::take_last(ui);
    match mode {
        // Only the air between two settings.
        HintDisplay::Off => ui.add_space(theme.spacing_sm),
        // Close under its control, and a wider gap below it, so the two read as one.
        HintDisplay::Always => {
            let spacing = ui.spacing().item_spacing.y;
            ui.spacing_mut().item_spacing.y = theme.spacing_xs;
            open(ui);
            ui.spacing_mut().item_spacing.y = spacing;
            ui.add_space(theme.spacing_md);
        }
        HintDisplay::Asked => asked(ui, theme, row, tip, cost, open),
    }
}

fn asked(ui: &mut Ui, theme: &Theme, row: Option<named_rows::NamedRow>, tip: &str, cost: Option<u8>, open: impl FnOnce(&mut Ui)) {
    let name = row.as_ref().map(|r| r.name.clone());
    let id = match &name {
        Some(name) => ui.make_persistent_id(("hos_setting_more", name)),
        None => ui.next_auto_id().with("hos_setting_more"),
    };
    let size = Vec2::splat(finger(ui));
    let place = match &row {
        // For a finger: at the edge, level with the control, which leaves it the room ([`room`]). Beside a name alone it is as ever.
        Some(row) if size.x > SIZE && row.rect.height() > size.y * 0.8 => {
            Rect::from_min_size(egui::pos2(ui.max_rect().right() - size.x, row.rect.bottom() - size.y), size)
        }
        Some(row) => {
            // Beside the row's last thing, or at the edge where the row goes up to it; level with its first line.
            let right = ui.max_rect().right() - size.x;
            let x = (row.rect.right() + theme.spacing_md).min(right);
            let y = row.rect.top() + (ui.spacing().interact_size.y.min(row.rect.height()) - size.y) / 2.0;
            Rect::from_min_size(egui::pos2(x, y), size)
        }
        None => ui.allocate_space(size).1,
    };
    // The bars go where there is room for them: on a phone a row that reaches the edge has none.
    let bars = Rect::from_min_size(place.right_top() + Vec2::new(BARS_GAP, 0.0), Vec2::new(BARS, size.y));
    let cost = cost.filter(|_| bars.right() <= ui.max_rect().right());
    let ctx = ui.ctx().clone();
    let mut is_open = ctx.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    let whole = if cost.is_some() { place.union(bars) } else { place };
    // Its tip is the setting's own words, below, under the setting's name in bold, as on the website.
    let title = name.as_deref().unwrap_or_else(|| t("settings.more.about_this"));
    let button = ui.interact(whole, id, Sense::click()).called(title); // hint-exempt: show_words below
    if button.clicked() {
        is_open = !is_open;
        ctx.data_mut(|d| d.insert_temp(id, is_open));
    }
    let said = name.map_or_else(|| t("settings.more.about_this").to_string(), |n| tf("settings.more.about", &[("setting", &n)]));
    let said = match cost {
        Some(n) => tf("settings.more.cost", &[("said", &said), ("n", &n)]),
        None => said,
    };
    button.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, is_open, &said));
    let lit = lively::eased(&ctx, theme, id.with("lit"), is_open || button.hovered() || button.has_focus());
    let ink = theme.text_muted().lerp_to_gamma(theme.accent(), lit);
    let painter = ui.painter();
    painter.circle(place.center(), SIZE / 2.0, theme.accent().gamma_multiply(0.18 * lit), Stroke::new(1.0_f32, ink));
    painter.text(place.center(), egui::Align2::CENTER_CENTER, "?", FontId::proportional(SIZE * 0.68), ink);
    if let Some(cost) = cost {
        let foot = place.center().y + SIZE * 0.36;
        for n in 0..4_u8 {
            let (x, high) = (bars.left() + 5.0 * f32::from(n), 4.0 + 3.0 * f32::from(n));
            let ink = if n < cost { theme.text_primary() } else { theme.text_muted().gamma_multiply(0.35) };
            painter.rect_filled(Rect::from_min_max(egui::pos2(x, foot - high), egui::pos2(x + 3.0, foot)), 1.0, ink);
        }
    }
    super::focus_ring(ui, theme, &button);
    if button.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if is_open {
        let inner = egui::Frame::NONE.inner_margin(egui::Margin { left: 12, right: 0, top: 2, bottom: 6 }).show(ui, open).response.rect;
        // A line in the accent ties the words to their setting.
        let edge = Rect::from_min_max(inner.min, egui::pos2(inner.left() + 2.0, inner.bottom() - 4.0));
        ui.painter().rect_filled(edge, 1.0, theme.accent().gamma_multiply(0.7));
        ui.add_space(theme.spacing_sm);
    } else {
        // Under the pointer, and while the keyboard is on it.
        super::hint::show_words(button, tip);
        ui.add_space(theme.spacing_xs);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::pages::apps::tests::texts;

    /// ONE LINE A SETTING: its words are not on the page until its ? is pressed, and then they are; with "Always" they
    /// are there from the start, with "Never" there is no ? either.
    ///
    /// Seen red 2027-01-01 with the words open from the start: "Asked" (true, true).
    #[test]
    fn the_words_of_a_setting_open_when_asked_for() {
        let theme = Theme::as_shipped();
        let (size, words_said) = (Vec2::new(900.0, 400.0), "It makes the world brighter.");
        let run = |ctx: &egui::Context, mode: HintDisplay, events: Vec<egui::Event>| {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, size)), events, ..Default::default() };
            let out = ctx.run_pass(input, |ctx| {
                super::super::hint::set_mode(ctx, mode);
                ctx.root_ui(|root| {
                    egui::CentralPanel::default().show(root, |ui| {
                        let mut on = true;
                        super::super::toggle(ui, theme, "Brighter", &mut on);
                        words(ui, theme, mode, words_said);
                    })
                });
            });
            texts(&out)
        };
        let has = |said: &[(String, Rect)], what: &str| said.iter().any(|(w, _)| w == what);
        for (mode, mark, shown) in [(HintDisplay::Always, false, true), (HintDisplay::Asked, true, false), (HintDisplay::Off, false, false)] {
            let ctx = crate::gui::headless::context();
            run(&ctx, mode, vec![]);
            let said = run(&ctx, mode, vec![]);
            assert_eq!((has(&said, "?"), has(&said, words_said)), (mark, shown), "{mode:?}");
        }
        let ctx = crate::gui::headless::context();
        run(&ctx, HintDisplay::Asked, vec![]);
        let said = run(&ctx, HintDisplay::Asked, vec![]);
        let row = said.iter().find(|(w, _)| w == "Brighter").expect("the row").1;
        let pos = said.iter().find(|(w, _)| w == "?").expect("its ?").1.center();
        assert!((pos.y - row.center().y).abs() < 8.0, "on the row's own line: {pos:?} and {row:?}");
        let press = |pressed| vec![egui::Event::PointerMoved(pos), egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() }];
        run(&ctx, HintDisplay::Asked, press(true));
        run(&ctx, HintDisplay::Asked, press(false));
        assert!(has(&run(&ctx, HintDisplay::Asked, vec![]), words_said), "a press opens them");
    }
}
