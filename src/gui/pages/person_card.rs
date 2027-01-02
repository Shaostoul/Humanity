//! THE CARD OF ANOTHER PERSON IN THE WORLD (2026-12-23; docs/design/game-modes.md, section 7.6, rung G2): opened with the Use key
//! while facing somebody. It lists what this person carries, what is in their hands first, each with how it is and a button that holds
//! it out to them. engine/giving.rs does the holding out. Under that, Block and Report: the one place where somebody can be blocked
//! or reported whose name one may not know (2026-12-25, docs/design/names-in-the-world.md). Of a visitor (relay: visitors.rs) it says so, and
//! whoever looks after the server finds there: mute, send out, keep out.
//!
//! It lies where the talk card of the ship's crew lies, and closes as that does: with its button, Esc, a click beside it, or by
//! walking away.

use egui::{Pos2, RichText, ScrollArea};
use humanity_core::i18n::{t, tf};
use humanity_systems::giving::{Goods, HANDS};

use super::hud::giving::how_it_is;
use crate::gui::areas::world::{PersonCard, PutDownAsk, Source};
use crate::gui::theme::Theme;
use crate::gui::widgets::{amount_field, fling, Button};
use crate::gui::{layers, GuiState};

/// The card's width, points, and the most of the window's height its list takes.
const WIDTH: f32 = 400.0;
const LIST_SHARE: f32 = 0.5;

/// What was clicked.
enum Does {
    Give(Source),
    Block,
    Report,
    /// Of a visitor: an action of the server's registry (relay/admin/visitors.rs).
    Moderate(&'static str),
    Close,
}

/// What a moderator can do about a visitor: the action, the button, its hint.
const MODERATE: [(&str, &str, &str); 3] = [
    ("members.visitor_mute", "visitors.mute", "visitors.mute_hint"),
    ("members.visitor_send_out", "visitors.send_out", "visitors.send_out_hint"),
    ("members.visitor_keep_out", "visitors.keep_out", "visitors.keep_out_hint"),
];

/// What the server said to one of those, as a notice: whoever was sent out is gone, and the card with them.
pub(crate) fn hear(ctx: &egui::Context, state: &mut GuiState) {
    super::server_settings::admin_api::drain(state, ctx);
    for (action, ..) in MODERATE {
        if let Some((_, said)) = state.servers.admin_console.results.remove(action) {
            state.shell.pending_notices.push(said);
        }
    }
}

pub(crate) fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let Some(mut card) = state.world.giving.person.take() else { return };
    let mut does = None;
    let screen = ctx.content_rect();
    let area = layers::area(ctx, egui::Id::unique("person_card"), layers::Layer::PageFloat)
        .fixed_pos(Pos2::new(screen.center().x - WIDTH * 0.5, screen.top() + screen.height() * 0.18))
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
                ui.set_width(WIDTH);
                ui.label(RichText::new(card.person.called()).strong().color(theme.accent()));
                // A visitor can pick nothing up, so nothing is offered to hand them.
                let about = if card.person.visitor { "visitors.on_card" } else { "giving.card.intro" };
                ui.label(RichText::new(tf(about, &[("name", &card.person.called())])).size(theme.font_size_small).color(theme.text_secondary()));
                ui.separator();
                if !card.person.visitor {
                    does = list(ui, theme, state, &mut card);
                    ui.separator();
                }
                ui.horizontal(|ui| {
                    if Button::secondary(t("giving.card.close")).hint("giving.card.close_hint").show(ui, theme) {
                        does = Some(Does::Close);
                    }
                    if Button::secondary(t("chat.block")).hint("giving.card.block_hint").show(ui, theme) {
                        does = Some(Does::Block);
                    }
                    if Button::secondary(t("chat.report")).hint("giving.card.report_hint").show(ui, theme) {
                        does = Some(Does::Report);
                    }
                });
                if card.person.visitor && crate::net::roles::is_staff_role(&super::chat::viewer_role(state)) {
                    ui.separator();
                    ui.horizontal(|ui| {
                        for (action, label, hint) in MODERATE {
                            if Button::secondary(t(label)).hint(hint).show(ui, theme) {
                                does = Some(Does::Moderate(action));
                            }
                        }
                    });
                }
            });
        });
    let beside = ctx.input(|i| i.pointer.any_click()) && ctx.input(|i| i.pointer.interact_pos()).is_some_and(|p| !area.response.rect.contains(p));
    match does {
        Some(Does::Give(from)) => state.world.giving.ask = Some(PutDownAsk { from, to: Some(card.person) }),
        Some(Does::Block) => crate::engine::block::block_person(state, &card.person),
        Some(Does::Report) => crate::engine::report::open_in_world(state, &card.person),
        Some(Does::Moderate(action)) => super::server_settings::admin_api::run_action(state, action, serde_json::json!({ "who": card.person.who }), None),
        Some(Does::Close) => {}
        None if beside => {}
        None => state.world.giving.person = Some(card),
    }
}

/// What this person carries, one row for each hand that holds something and each stack of the backpack.
fn list(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, card: &mut PersonCard) -> Option<Does> {
    let mut does = None;
    let outfit = &state.player.outfit;
    let hands = HANDS.into_iter().filter(|hand| !outfit.borrowed.contains_key(*hand)).filter_map(|hand| outfit.equipped.get(hand).map(|id| (hand, id, outfit.worn.get(hand).copied().unwrap_or_default())));
    let pack = state.world.inventory_items.iter().enumerate().filter_map(|(i, s)| s.as_ref().map(|s| (i, s)));
    let mut any = false;
    // A bar with a place of its own beside the buttons: laid over their edges it could not be seen, and the list seemed to end (BUG-779).
    ui.spacing_mut().scroll = egui::style::ScrollStyle::thin();
    let high = ui.ctx().content_rect().height() * LIST_SHARE;
    fling::vertical(ui, "person_card_list", state.prefs.settings.reduce_motion, ScrollArea::vertical().max_height(high), |ui| {
        for (hand, id, (wear, quality)) in hands {
            any = true;
            let how = [Some(t("giving.card.in_hand").to_string()), how_it_is(state, id, wear, quality)];
            if row(ui, theme, name_of(state, id), how, |_| ()) {
                does = Some(Does::Give(Source::Hand(Some(hand))));
            }
        }
        for (slot, s) in pack {
            any = true;
            let mut qty = card.amounts.get(&slot).copied().unwrap_or(s.quantity).clamp(1, s.quantity.max(1));
            let how = [how_it_is(state, &s.item_id, s.wear, s.quality), None];
            let give = row(ui, theme, &s.name, how, |ui| {
                if s.quantity > 1 && amount_field(ui, &s.item_id, &mut qty, s.quantity).changed() {
                    card.amounts.insert(slot, qty);
                }
            });
            if give {
                does = Some(Does::Give(Source::Pack(Goods { item: s.item_id.clone(), qty, wear: s.wear, quality: s.quality, age_s: 0.0 })));
            }
        }
    });
    if !any {
        ui.label(RichText::new(t("giving.card.nothing")).color(theme.text_secondary()));
    }
    does
}

/// A thing's name in this game's words, or its id if this game does not know it.
fn name_of<'a>(state: &'a GuiState, id: &'a str) -> &'a str {
    state.prefs.item_registry.items.get(id).map_or(id, |i| i.name.as_str())
}

/// One thing: what it is, how it is under that, `amount`, and its button. True when that was clicked.
fn row(ui: &mut egui::Ui, theme: &Theme, name: &str, how: [Option<String>; 2], amount: impl FnOnce(&mut egui::Ui)) -> bool {
    let mut give = false;
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            give = Button::secondary(t("giving.card.give")).hint("giving.card.give_hint").show(ui, theme);
            amount(ui);
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.label(RichText::new(name).color(theme.text_primary()));
                let how: Vec<String> = how.into_iter().flatten().collect();
                if !how.is_empty() {
                    ui.label(RichText::new(how.join(t("common.list_separator"))).size(theme.font_size_small).color(theme.text_secondary()));
                }
            });
        });
    });
    give
}

#[cfg(test)]
#[path = "person_card_tests.rs"]
mod tests;
