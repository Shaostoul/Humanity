//! THE CARD OF ANOTHER PERSON IN THE WORLD (2026-12-23; docs/design/game-modes.md, section 7.6, rung G2): opened with the Use key
//! while facing somebody. First who they are, then the four things one does with somebody: say hello, give them something, block, report.
//! It is the one place where somebody can be blocked or reported whose name one may not know (2026-12-25,
//! docs/design/names-in-the-world.md). Of a visitor (relay: visitors.rs) it says so, and whoever looks after the server finds under a
//! line: mute, send out, keep out. A visitor can pick nothing up, so nothing is offered to hand them (BUG-970).
//!
//! "Give something" turns it over: what this person carries, what is in their hands first, each with how it is and a button that holds
//! it out to them. engine/giving.rs does the holding out. (Until 2027-01-02 that list was the card, twenty rows over the very person.)
//!
//! It stands beside them, so that one sees whom it is about; where neither side has room, at the foot of the window. It closes as the
//! talk card of the ship's crew does: with its button, Esc, a click beside it, or by walking away.

use egui::{Pos2, Rect, RichText, ScrollArea, Vec2};
use humanity_core::i18n::{t, tf};
use humanity_systems::giving::{Goods, HANDS};

use super::hud::giving::how_it_is;
use crate::gui::areas::world::{PersonCard, PutDownAsk, Source, Stands};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, amount_field, fling, press_tiles, touch, Button, Hint};
use crate::gui::{layers, GuiState};

/// The card's width and the room inside its edge, points, and the most of the window's height its list takes.
const WIDTH: f32 = 400.0;
const INSIDE: f32 = 12.0;
const LIST_SHARE: f32 = 0.5;
/// How far it stays from the person and from the window's edges, points.
const AWAY: f32 = 16.0;
/// How tall and wide the picture of a person or a thing is, points.
const PICTURE: f32 = 32.0;

/// What was clicked.
enum Does {
    Hello,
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

/// Where a card of `size` stands in `window`, its top left corner: beside the person, on the side with more room, from the height of their
/// head down. At the foot of the window where neither side has room for it (a phone), and for somebody who is not in view.
fn place(window: Rect, size: Vec2, stands: Option<Stands>) -> Pos2 {
    let foot = Pos2::new(window.center().x - size.x / 2.0, window.bottom() - size.y);
    let Some(s) = stands else { return foot };
    let x = |share: f32| egui::lerp(window.x_range(), share);
    let (left, right) = (x(s.left) - AWAY - size.x, x(s.right) + AWAY);
    let (on_left, on_right) = (left - window.left(), window.right() - right - size.x);
    if on_left.max(on_right) < 0.0 {
        return foot;
    }
    let y = egui::lerp(window.y_range(), s.top).min(window.bottom() - size.y).max(window.top());
    Pos2::new(if on_right >= on_left { right } else { left }, y)
}

pub(crate) fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let Some(mut card) = state.world.giving.person.take() else { return };
    let mut does = None;
    let window = ctx.content_rect().shrink(AWAY);
    let width = WIDTH.min(window.width() - 2.0 * INSIDE);
    let id = egui::Id::unique("person_card");
    // As tall as it was a frame ago: before its first frame egui measures it without showing it.
    let size = Vec2::new(width + 2.0 * INSIDE, ctx.memory(|m| m.area_rect(id)).map_or(0.0, |r| r.height()));
    let area = layers::area(ctx, id, layers::Layer::PageFloat).fixed_pos(place(window, size, card.stands)).constrain_to(window).show(ctx, |ui| {
        egui::Frame::popup(ui.style()).inner_margin(INSIDE).show(ui, |ui| {
            ui.set_width(width);
            // As tall as it needs, whatever room is under where it stood a frame ago: it moves up by that in the next.
            ui.set_max_height(window.height());
            does = if card.choosing && !card.person.visitor { choose(ui, theme, state, &mut card) } else { person(ui, theme, state, &mut card) };
        });
    });
    if (area.response.rect.height() - size.y).abs() > 0.5 {
        ctx.request_repaint();
    }
    let beside = ctx.input(|i| i.pointer.any_click()) && ctx.input(|i| i.pointer.interact_pos()).is_some_and(|p| !area.response.rect.contains(p));
    match does {
        Some(Does::Hello) => {
            let hello = card.person.name.as_ref().map_or_else(|| t("giving.card.hello_all").to_string(), |name| tf("giving.card.hello_to", &[("name", name)]));
            super::chat::open_in_world_with(state, hello);
        }
        Some(Does::Give(from)) => state.world.giving.ask = Some(PutDownAsk { from, to: Some(card.person) }),
        Some(Does::Block) => crate::engine::block::block_person(state, &card.person),
        Some(Does::Report) => crate::engine::report::open_in_world(state, &card.person),
        Some(Does::Moderate(action)) => super::server_settings::admin_api::run_action(state, action, serde_json::json!({ "who": card.person.who }), None),
        Some(Does::Close) => {}
        None if beside => {}
        None => state.world.giving.person = Some(card),
    }
}

/// Its first face: who they are, and what one does with them.
fn person(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, card: &mut PersonCard) -> Option<Does> {
    let mut does = None;
    let called = card.person.called();
    ui.horizontal(|ui| {
        picture(ui, theme, called);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if touch::small_button(ui, t("giving.card.close")).hint("giving.card.close_hint").clicked() {
                does = Some(Does::Close);
            }
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                widgets::emoji::label(ui, RichText::new(called).size(theme.font_size_heading).color(theme.accent()));
                for line in who(theme, state, card) {
                    ui.add(egui::Label::new(RichText::new(line).size(theme.font_size_small).color(theme.text_secondary())).wrap());
                }
            });
        });
    });
    ui.add_space(theme.spacing_sm);
    let tile = |icon: &str, ink, name, tip| press_tiles::Tile { icon: icon.into(), ink, big: None, name: t(name).into(), more: String::new(), full: None, tip: t(tip).into() };
    // What each does; the one without is "Give something", which turns the card over.
    let mut all = vec![
        (tile("chat", theme.info(), "giving.card.hello", "giving.card.hello_hint"), Some(Does::Hello)),
        (tile("box", theme.success(), "giving.card.give_some", "giving.card.give_some_hint"), None),
        (tile("block", theme.text_secondary(), "chat.block", "giving.card.block_hint"), Some(Does::Block)),
        (tile("flag", theme.text_secondary(), "chat.report", "giving.card.report_hint"), Some(Does::Report)),
    ];
    // A visitor can pick nothing up, so nothing is offered to hand them.
    all.retain(|(_, does)| does.is_some() || !card.person.visitor);
    let (tiles, acts): (Vec<_>, Vec<_>) = all.into_iter().unzip();
    if let Some(act) = press_tiles::grid(ui, theme, "person_card_does", theme.font_size_body * 9.5, &tiles).and_then(|i| acts.into_iter().nth(i)) {
        card.choosing = act.is_none();
        does = act;
    }
    if card.person.visitor && crate::net::roles::is_staff_role(&super::chat::viewer_role(state)) {
        ui.separator();
        ui.label(RichText::new(t("giving.card.moderators")).size(theme.font_size_small).color(theme.text_secondary()));
        ui.horizontal_wrapped(|ui| {
            for (action, label, hint) in MODERATE {
                if Button::secondary(t(label)).hint(hint).show(ui, theme) {
                    does = Some(Does::Moderate(action));
                }
            }
        });
    }
    does
}

/// Who they are, as far as this person may know it, a line for each thing: a visitor, somebody with a role here, a friend, or somebody
/// who does not show their name.
fn who(theme: &Theme, state: &GuiState, card: &PersonCard) -> Vec<String> {
    let mut lines = Vec::new();
    if card.person.visitor {
        lines.push(tf("visitors.on_card", &[("name", &card.person.called())]));
    }
    if let Some(key) = &card.person.key {
        let role = state.chat.chat_users.iter().find(|u| u.public_key == *key).and_then(|u| widgets::role_badge::of(theme, &state.chat.chat_roles, &u.role));
        lines.extend(role.map(|r| r.words));
        if state.chat.chat_following_keys.contains(key) && state.chat.chat_followers.contains(key) {
            lines.push(t("giving.card.friend").to_string());
        }
    }
    if card.person.name.is_none() {
        lines.push(t("giving.card.nameless").to_string());
    }
    lines
}

/// The picture of a person or a thing: until there are real ones, its first letter on a colour of its own, as in the backpack.
fn picture(ui: &mut egui::Ui, theme: &Theme, name: &str) {
    let first = name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
    widgets::placeholder_tile(ui, theme, widgets::swatch_color(name), PICTURE, &first);
}

/// Its second face: something to give them.
fn choose(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, card: &mut PersonCard) -> Option<Does> {
    if touch::small_button(ui, t("onboarding.back")).hint("giving.card.back_hint").clicked() {
        card.choosing = false;
    }
    ui.add(egui::Label::new(RichText::new(tf("giving.card.intro", &[("name", &card.person.called())])).color(theme.text_primary())).wrap());
    ui.separator();
    list(ui, theme, state, card)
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
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                picture(ui, theme, name);
                let name = RichText::new(name).color(theme.text_primary());
                let how: Vec<String> = how.into_iter().flatten().collect();
                if how.is_empty() {
                    ui.add(egui::Label::new(name).truncate());
                } else {
                    ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                        ui.label(name);
                        ui.label(RichText::new(how.join(t("common.list_separator"))).size(theme.font_size_small).color(theme.text_secondary()));
                    });
                }
            });
        });
    });
    give
}

#[cfg(test)]
#[path = "person_card_tests.rs"]
mod tests;
