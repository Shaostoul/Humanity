//! THE SHIP'S STORES (docs/design/ship-stores.md): the window a home's stores hatch opens (its walk-up card, pages/hud.rs) and
//! a crew member who hands things out (gui/talk/card.rs). Take what you need; give back what you do not. There is no money in the
//! game, so nothing in it has a price.
//!
//! What is kept is data/ship/stores.ron (humanity_systems::stores). This page reads GuiState and leaves what was pressed in
//! `state.acting`; engine/frame_settles.rs carries it out, and its answer stands under the window's sentence.

use std::cell::RefCell;

use egui::{Align2, RichText, ScrollArea};
use humanity_core::i18n::{t, tf};
use humanity_systems::inventory::ItemRegistry;

use crate::gui::theme::Theme;
use crate::gui::widgets::window_fit::Fitted as _;
use crate::gui::widgets::{self, fling, Hint};
use crate::gui::GuiState;

/// One shelf as the window lists it: a kind of thing, and each item's id and name, A to Z.
#[derive(Debug, Clone, PartialEq)]
pub struct Shelf {
    pub kind: String,
    pub items: Vec<(String, String)>,
}

/// The stores' shelves with the names the items have; an id the game does not know is left out, and so is a shelf left empty.
pub fn shelves(stores: &humanity_systems::stores::Stores, items: &ItemRegistry) -> Vec<Shelf> {
    let mut out: Vec<Shelf> = stores
        .shelves
        .iter()
        .map(|s| {
            let mut on: Vec<(String, String)> = s.items.iter().filter_map(|id| Some((id.clone(), items.items.get(id)?.name.clone()))).collect();
            on.sort_by(|a, b| a.1.cmp(&b.1));
            Shelf { kind: s.id.clone(), items: on }
        })
        .filter(|s| !s.items.is_empty())
        .collect();
    out.sort_by_key(|s| crate::gui::names::kind(&s.kind));
    out
}

thread_local! {
    /// false = Take, true = Give back.
    static GIVING: RefCell<bool> = const { RefCell::new(false) };
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    if !state.acting.stores_open {
        return;
    }
    let mut open = true;
    let mut giving = GIVING.with(|g| *g.borrow());
    // A full-screen popup over the world (gui/layers.rs): a click beside it, Back and Escape close it.
    let shade = crate::gui::layers::shade(ctx, egui::Id::unique("Ship's stores"), crate::gui::layers::Close::Any, Theme::c32(&theme.bg_modal));
    if shade.wants_close() {
        close(state);
        return;
    }
    let window = crate::gui::layers::window(ctx, egui::Id::unique("Ship's stores"), t("ship_stores.title"), crate::gui::layers::Layer::PopupWindow)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .fixed_size(egui::Vec2::new(460.0, 420.0))
        .frame(egui::Frame::window(&ctx.global_style()).fill(theme.bg_card()))
        .open(&mut open)
        .show_fitted(ctx, |ui| {
            ui.label(RichText::new(t("ship_stores.about")).size(theme.font_size_small).color(theme.text_muted()));
            if let Some(s) = state.acting.stores_cart_s {
                ui.label(RichText::new(tf("ship_stores.by_cart", &[("time", &humanity_systems::parcels::minutes(s))])).size(theme.font_size_small).color(theme.text_secondary()));
            }
            if !state.acting.stores_status.is_empty() {
                ui.label(RichText::new(&state.acting.stores_status).size(theme.font_size_small).color(theme.text_secondary()));
            }
            ui.add_space(theme.spacing_xs);
            ui.horizontal(|ui| {
                if ui.selectable_label(!giving, t("ship_stores.take")).hint("ship_stores.take_hint").clicked() {
                    giving = false;
                }
                if ui.selectable_label(giving, t("ship_stores.give_back")).hint("ship_stores.give_back_hint").clicked() {
                    giving = true;
                }
            });
            ui.separator();
            if giving {
                give(ui, theme, state);
            } else {
                take(ui, theme, state);
            }
        });
    if let Some(w) = window {
        crate::gui::layers::seat(ctx, &shade, w.response.layer_id);
    }
    GIVING.with(|g| *g.borrow_mut() = giving);
    if !open {
        close(state);
    }
}

fn close(state: &mut GuiState) {
    state.acting.stores_open = false;
    state.acting.stores_status.clear();
}

/// A row: what it is, and the amounts to take or give, the largest at the right. The amount pressed, if one was.
fn row(ui: &mut egui::Ui, theme: &Theme, name: &str, id: &str, amounts: &[u32], word: &'static str, hint: &'static str) -> Option<u32> {
    let mut pressed = None;
    ui.horizontal(|ui| {
        ui.label(RichText::new(name).size(theme.font_size_body).color(theme.text_primary()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            for n in amounts {
                let words = tf(word, &[("n", &humanity_core::amount::amount(id, *n))]);
                if widgets::Button::secondary(&words).size(widgets::ButtonSize::Small).hint(hint).show(ui, theme) {
                    pressed = Some(*n);
                }
            }
        });
    });
    pressed
}

fn take(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let mut pressed = None;
    fling::vertical(ui, "stores_take", state.prefs.settings.reduce_motion, ScrollArea::vertical(), |ui| {
        if state.acting.stores_shelves.is_empty() {
            ui.label(RichText::new(t("ship_stores.empty")).color(theme.text_muted()));
        }
        for shelf in &state.acting.stores_shelves {
            ui.add_space(theme.spacing_xs);
            ui.label(RichText::new(crate::gui::names::kind(&shelf.kind)).size(theme.font_size_small).strong().color(theme.text_muted()));
            for (id, name) in &shelf.items {
                // One, or for a material a kilogram, ten and a hundred.
                let one = humanity_core::amount::whole_unit(id);
                let amounts: &[u32] = if one == 1 { &[1] } else { &[100 * one, 10 * one, one] };
                if let Some(n) = row(ui, theme, name, id, amounts, "ship_stores.take_some", "ship_stores.take_some_hint") {
                    pressed = Some((id.clone(), n));
                }
            }
        }
    });
    if pressed.is_some() {
        state.acting.pending_stores_take = pressed;
    }
}

fn give(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let (mut from_pack, mut from_home) = (None, None);
    // All of it, and one or a round tenth of a pile of material.
    let amounts = |id: &str, have: u32| {
        let some = humanity_core::amount::step(id, have);
        if some == have { vec![have] } else { vec![have, some] }
    };
    fling::vertical(ui, "stores_give", state.prefs.settings.reduce_motion, ScrollArea::vertical(), |ui| {
        // The materials in home storage, which leave by the freight door (aboard, at home).
        let mut at_home: Vec<(&String, u32)> = if state.homes.home_storage_here {
            state.homes.home_stock.iter().map(|(id, n)| (id, *n)).filter(|(id, n)| *n > 0 && humanity_core::amount::in_grams(id)).collect()
        } else {
            Vec::new()
        };
        at_home.sort();
        if at_home.is_empty() && state.world.inventory_items.iter().flatten().next().is_none() {
            ui.label(RichText::new(t("ship_stores.nothing_to_give")).color(theme.text_muted()));
        }
        for it in state.world.inventory_items.iter().flatten() {
            // Food's grade byte is a dish's state, never a craft grade (cooking rung 1).
            let grade = humanity_systems::cooking::craft_grade(&it.item_id, it.quality);
            let name = state.world_dev.quality_levels.name(grade).map_or(it.name.clone(), |g| humanity_core::i18n::aside(&it.name, g));
            let name = format!("{name} {}", humanity_core::amount::badge(&it.item_id, it.quantity)); // i18n-exempt: the amount after the name
            if let Some(n) = row(ui, theme, &name, &it.item_id, &amounts(&it.item_id, it.quantity), "ship_stores.give_some", "ship_stores.give_some_hint") {
                from_pack = Some((it.item_id.clone(), n, it.quality));
            }
        }
        if !at_home.is_empty() {
            ui.add_space(theme.spacing_sm);
            ui.label(RichText::new(t("ship_stores.from_home")).size(theme.font_size_small).color(theme.text_muted()));
        }
        for (id, have) in at_home {
            let kept = state.acting.stores_shelves.iter().flat_map(|s| &s.items).find(|(i, _)| i == id).map(|(_, name)| name.clone());
            let name = format!("{} {}", kept.unwrap_or_else(|| crate::gui::names::readable(id)), humanity_core::amount::badge(id, have)); // i18n-exempt: the amount after the name
            if let Some(n) = row(ui, theme, &name, id, &amounts(id, have), "ship_stores.give_some", "ship_stores.give_some_hint") {
                from_home = Some((id.clone(), n));
            }
        }
    });
    if from_pack.is_some() {
        state.acting.pending_stores_give = from_pack;
    }
    if from_home.is_some() {
        state.acting.pending_stores_give_home = from_home;
    }
}
