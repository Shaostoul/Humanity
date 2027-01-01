//! WHAT YOU ARE ARMED AND ARMORED WITH, at the foot of Avatar's Equipment (2026-12-31, docs/design/top-menu-and-game-pages.md
//! section 13; the operator, 2026-12-29: "I guess armory is part of avatar"): what your clothes and armor keep off you, the weapons
//! and the ammunition in your backpack, and your saved sets (crates/humanity-systems/src/saved_sets.rs). A part with nothing to
//! show is not there, but for the sets, which say how the first one is made.

use egui::{RichText, Ui};
use humanity_core::i18n::{labelled, list_and, t, t_dyn, tf};
use humanity_systems::equipment::EquipmentDef;
use humanity_systems::giving::NotOn;
use humanity_systems::inventory::ItemDef;
use humanity_systems::saved_sets::{self, SavedSet};

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Button, ButtonSize, Hint};
use crate::gui::GuiState;

/// The kinds of harm, as the armor says them, each with the key of its words (and "_hint").
const HARMS: [(&str, &str); 5] = [
    ("kinetic", "things.field.armor_kinetic"),
    ("thermal", "things.field.armor_thermal"),
    ("energy", "things.field.armor_energy"),
    ("chemical", "things.field.armor_chemical"),
    ("radiation", "things.field.armor_radiation"),
];

pub(crate) fn draw(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    protection(ui, theme, state);
    weapons(ui, theme, state);
    ammunition(ui, theme, state);
    sets(ui, theme, state);
}

fn heading(ui: &mut Ui, theme: &Theme, words: &str) -> egui::Response {
    ui.add_space(theme.spacing_sm);
    ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_body).strong().color(theme.text_primary())).wrap())
}

fn small(ui: &mut Ui, theme: &Theme, words: &str) {
    ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(theme.text_secondary())).wrap());
}

/// An item's name, or its id when the game has no such item any more.
fn name(state: &GuiState, id: &str) -> String {
    state.prefs.item_registry.items.get(id).map_or_else(|| id.to_string(), |d| d.name.clone())
}

fn protection(ui: &mut Ui, theme: &Theme, state: &GuiState) {
    let kept_off = state.prefs.equipment.armor_from_worn(state.player.outfit.equipped.values().map(String::as_str));
    let some: Vec<_> = HARMS.iter().filter_map(|(harm, key)| kept_off.get(*harm).map(|part| (*key, (part * 100.0).round()))).filter(|(_, p)| *p >= 1.0).collect();
    if some.is_empty() {
        return;
    }
    heading(ui, theme, t("avatar.gear.protects")).hint("avatar.gear.protects_hint");
    for (key, percent) in some {
        small(ui, theme, &labelled(t_dyn(key), &format!("{percent:.0}%")));
    }
}

/// What the backpack holds of `wanted`, once each with how many, by name.
fn carried<'a>(state: &'a GuiState, wanted: impl Fn(&ItemDef) -> bool) -> Vec<(&'a ItemDef, u32)> {
    let mut all: Vec<(&ItemDef, u32)> = Vec::new();
    for slot in state.world.inventory_items.iter().flatten() {
        let Some(def) = state.prefs.item_registry.items.get(&slot.item_id).filter(|d| wanted(d)) else { continue };
        match all.iter_mut().find(|(d, _)| d.id == def.id) {
            Some((_, many)) => *many += slot.quantity,
            None => all.push((def, slot.quantity)),
        }
    }
    all.sort_by(|a, b| a.0.name.cmp(&b.0.name));
    all
}

/// What is a weapon and can be taken in a hand.
fn weapon<'a>(state: &'a GuiState, item: &ItemDef) -> Option<&'a EquipmentDef> {
    let held = |d: &&EquipmentDef| humanity_systems::giving::HANDS.contains(&d.slot.as_str());
    state.prefs.equipment.get(&item.id).filter(|_| item.category == "weapon").filter(held)
}

fn weapons(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    let all: Vec<(String, String, Option<String>)> = carried(state, |d| weapon(state, d).is_some())
        .into_iter()
        .filter_map(|(item, _)| {
            let w = weapon(state, item)?;
            let harm = (w.damage > 0.0).then(|| tf("avatar.gear.weapon", &[("damage", &w.damage.round()), ("reach", &w.range_m)]));
            Some((item.id.clone(), item.name.clone(), harm))
        })
        .collect();
    if all.is_empty() {
        return;
    }
    heading(ui, theme, t("avatar.gear.weapons")).hint("avatar.gear.weapons_hint");
    for (id, name, harm) in all {
        ui.horizontal_wrapped(|ui| {
            if Button::secondary(t("avatar.gear.hold")).size(ButtonSize::Small).hint("avatar.gear.hold_hint").show(ui, theme) {
                state.acting.pending_equip = Some(id);
            }
            ui.label(RichText::new(name).size(theme.font_size_body).color(theme.text_primary()));
            if let Some(harm) = harm {
                ui.label(RichText::new(harm).size(theme.font_size_small).color(theme.text_secondary()));
            }
        });
    }
}

fn ammunition(ui: &mut Ui, theme: &Theme, state: &GuiState) {
    let all = carried(state, |d| d.subcategory == "ammo");
    if all.is_empty() {
        return;
    }
    heading(ui, theme, t("avatar.gear.ammo")).hint("avatar.gear.ammo_hint");
    for (item, many) in all {
        small(ui, theme, &labelled(&item.name, &many.to_string()));
    }
}

/// What a press on a set does.
enum Press {
    Wear(SavedSet),
    Forget(String),
    Keep(SavedSet),
}

fn sets(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    heading(ui, theme, t("avatar.gear.sets")).hint("avatar.gear.sets_hint");
    if state.player.saved_sets.is_empty() {
        small(ui, theme, t("avatar.gear.sets_none"));
    }
    let mut press = None;
    for set in &state.player.saved_sets {
        let on = set.is_on(&state.player.outfit);
        ui.add_space(theme.spacing_xs);
        ui.horizontal_wrapped(|ui| {
            if on {
                widgets::cards::status_badge(ui, theme, t("avatar.gear.on"), theme.success());
            } else if Button::secondary(t("avatar.gear.wear")).size(ButtonSize::Small).hint("avatar.gear.wear_hint").show(ui, theme) {
                press = Some(Press::Wear(set.clone()));
            }
            ui.label(RichText::new(&set.name).size(theme.font_size_body).color(theme.text_primary()));
            if Button::ghost(t("avatar.gear.forget")).size(ButtonSize::Small).hint("avatar.gear.forget_hint").show(ui, theme) {
                press = Some(Press::Forget(set.name.clone()));
            }
        });
        small(ui, theme, &set.wears.values().map(|id| name(state, id)).collect::<Vec<_>>().join(t("common.list_separator")));
    }

    // The name is typed here and kept nowhere else until it is saved.
    let typed = egui::Id::unique("avatar_gear_set_name");
    let mut words = ui.data(|m| m.get_temp::<String>(typed)).unwrap_or_default();
    ui.add_space(theme.spacing_xs);
    ui.horizontal_wrapped(|ui| {
        let wide = theme.font_size_body * 12.0;
        // On a phone a finger tall and kept above the keyboard.
        crate::gui::visible_area::add_kept(ui, egui::TextEdit::singleline(&mut words).desired_width(wide).char_limit(saved_sets::NAME_LONG).hint_text(t("avatar.gear.name"))).hint("avatar.gear.name_hint");
        let now = SavedSet::of(&words, &state.player.outfit, |id| state.prefs.equipment.get(id).is_some());
        if Button::secondary(t("common.save")).size(ButtonSize::Small).disabled(now.is_none()).hint("avatar.gear.save_hint").show(ui, theme) {
            press = now.map(Press::Keep);
        }
    });
    match press {
        Some(Press::Wear(set)) => state.acting.pending_wear_set = Some(set),
        Some(Press::Forget(name)) => {
            state.player.saved_sets.retain(|s| s.name != name);
            state.prefs.settings_dirty = true;
        }
        Some(Press::Keep(set)) => {
            if saved_sets::keep(&mut state.player.saved_sets, set) {
                state.prefs.settings_dirty = true;
                words.clear();
            } else {
                state.acting.equip_status = t("avatar.gear.full").to_string();
            }
        }
        None => {}
    }
    ui.data_mut(|m| m.insert_temp(typed, words));
}

/// What is said once a set went on: its name, and what stayed off and why.
pub(crate) fn went_on(state: &GuiState, set: &str, off: &[(String, Option<NotOn>)]) -> String {
    if off.is_empty() {
        return tf("avatar.gear.all_on", &[("set", &set)]);
    }
    let things = list_and(&off.iter().map(|(id, _)| name(state, id)).collect::<Vec<_>>());
    if off.iter().any(|(_, why)| matches!(why, Some(NotOn::NoRoom | NotOn::NoRoomOther))) {
        return tf("avatar.gear.no_room", &[("set", &set), ("things", &things)]);
    }
    tf("avatar.gear.some_on", &[("set", &set), ("things", &things)])
}

#[cfg(test)]
#[path = "gear_tests.rs"]
mod tests;
