//! The inventory's sections (2026-12-19, docs/design/top-menu-and-game-pages.md sections 7, 8 and
//! 10): what you carry and wear and the fleet on the Avatar page (its layout file,
//! `data/gui/avatar.ron`, pages/avatar/layout.rs, says which column each stands in), and your
//! home's storage, the garden, the mining drones and the vehicles in Your home's Your things (since
//! 2026-12-20; `data/gui/your_home.ron`'s `things`). Each section is a function below [`section`]
//! (`status_section`, `places_section` drawn once for You and once for Your home, and the rest);
//! the page that draws them calls [`before`] ahead of its panel and [`after`] once it is drawn.

use egui::{Color32, Frame, RichText, CornerRadius, Stroke, Vec2};
use crate::gui::{GardenArea, GuiAsteroid, GuiDrone, GuiState};
use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::widgets::Hint;
use humanity_core::i18n::{t, t_dyn, tf, tn};
use std::cell::RefCell;


// Equipment slot definitions are loaded from `data/inventory/equipment_slots.json`
// into `GuiState.equipment_slots` at startup (see `lib.rs`). The equipped Vec is
// populated lazily on the first draw where slots are available.

/// Page-local state for the inventory.
struct InventoryPageState {
    /// Equipped items (slot_name -> item name or empty).
    equipped: Vec<(String, Option<String>)>,
    // The carried weight and volume are NOT page state (BUG-136): this page
    // kept its own, a fixed 50 kg limit and sums made once on the first draw,
    // so a backpack never raised the limit and nothing picked up later moved
    // the tiles. Both now read `GuiState.world.carry`, the inventory system's own
    // numbers published each frame by `engine::carry_load`.
}

impl Default for InventoryPageState {
    fn default() -> Self {
        Self {
            // Populated from gui_state.equipment_slots on first draw.
            equipped: Vec::new(),
        }
    }
}

fn with_state<R>(f: impl FnOnce(&mut InventoryPageState) -> R) -> R {
    thread_local! {
        static STATE: RefCell<InventoryPageState> = RefCell::new(InventoryPageState::default());
    }
    STATE.with(|s| f(&mut s.borrow_mut()))
}

/// Get a color based on item category.
fn category_color(category: &str) -> Color32 {
    match category {
        "clothing" => Color32::from_rgb(100, 140, 200),
        "tool" => Color32::from_rgb(180, 150, 80), // theme-exempt: categorical item-badge hue (gold), not a design token
        "weapon" => Color32::from_rgb(200, 80, 80), // theme-exempt: categorical item-badge hue (red), not a design token
        "furniture" => Color32::from_rgb(140, 120, 100), // theme-exempt: categorical item-badge hue (brown), not a design token
        "food" => Color32::from_rgb(80, 180, 80), // theme-exempt: categorical item-badge hue (green), not a design token
        "material" => Color32::from_rgb(160, 160, 140), // theme-exempt: categorical item-badge hue (warm grey), not a design token
        "machine" => Color32::from_rgb(140, 140, 180), // theme-exempt: categorical item-badge hue (blue-grey), not a design token
        "vehicle" => Color32::from_rgb(180, 100, 180), // theme-exempt: categorical item-badge hue (purple), not a design token
        _ => Color32::from_rgb(120, 120, 120), // theme-exempt: categorical item-badge fallback hue for unknown data-defined categories
    }
}

/// Tonnes of rock as people say them: "850 kg", "4,200 t", "2.2 million t".
fn rock_words(tonnes: f64) -> String {
    if tonnes < 1e6 {
        humanity_core::amount::mass_words(tonnes * 1e6)
    } else {
        tf("inventory.rock_million_t", &[("n", &format!("{:.1}", tonnes / 1e6))])
    }
}

/// What one load of an asteroid's rock comes apart into at the refinery: a bar for each product that
/// is a real share of it, and the traces in one line under them.
fn load_table(ui: &mut egui::Ui, theme: &Theme, items: &humanity_systems::inventory::ItemRegistry, ast: &GuiAsteroid) {
    let grams = |id: &str, n: f64| if humanity_core::amount::in_grams(id) { n } else { 0.0 };
    let most = ast.load_makes.iter().map(|(id, n)| grams(id, *n)).fold(1.0, f64::max);
    let name = |id: &str| crate::gui::names::item(items, id);
    let (shares, traces): (Vec<_>, Vec<_>) = ast.load_makes.iter().partition(|(id, n)| grams(id, *n) >= 100.0 || (grams(id, *n) == 0.0 && *n >= 0.01));
    for (id, n) in shares {
        ui.horizontal(|ui| {
            widgets::row_cell(ui, theme.cell_name_width, |ui| {
                ui.label(RichText::new(name(id)).size(theme.font_size_small).color(theme.text_primary()));
            });
            widgets::row_cell(ui, 70.0, |ui| {
                ui.label(RichText::new(humanity_core::amount::badge_part(id, *n)).size(theme.font_size_small).color(theme.text_secondary()));
            });
            let share = grams(id, *n) / most;
            if share > 0.0 {
                let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width().max(20.0), 8.0), egui::Sense::hover());
                let fill = egui::Rect::from_min_size(r.min, Vec2::new((r.width() * share as f32).max(1.0), r.height()));
                ui.painter().rect_filled(fill, CornerRadius::same(2), theme.accent());
            }
        });
    }
    if !traces.is_empty() {
        let list: Vec<String> = traces.iter().map(|(id, n)| tf("crafting.item_count", &[("item", &name(id)), ("n", &humanity_core::amount::badge_part(id, *n))])).collect();
        ui.add(egui::Label::new(RichText::new(tf("inventory.load_traces", &[("list", &list.join(t("common.list_separator")))])).size(theme.font_size_small).color(theme.text_muted())).wrap());
    }
}

/// One status card: its name and its number on one line, a thin bar under them (2026-11-11: the
/// cards were tall, a heading-sized number over a chunky bar; now two short rows hold all eight).
fn vital_tile(ui: &mut egui::Ui, theme: &Theme, name: &str, value: &str, frac: f32, color: Color32) {
    Frame::NONE
        .fill(theme.bg_card())
        .corner_radius(CornerRadius::same(theme.border_radius as u8))
        .stroke(Stroke::new(1.0_f32, theme.border()))
        .inner_margin(Vec2::new(8.0, 4.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(name).size(theme.font_size_small).color(theme.text_muted()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(value).size(theme.font_size_body).strong().color(color));
                });
            });
            let w = ui.available_width();
            let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 4.0), egui::Sense::hover());
            let r = CornerRadius::same(2);
            ui.painter().rect_filled(rect, r, theme.bg_secondary());
            let fill_w = w * frac.clamp(0.0, 1.0);
            if fill_w > 0.0 {
                ui.painter().rect_filled(egui::Rect::from_min_size(rect.min, Vec2::new(fill_w, 4.0)), r, color);
            }
        });
}

/// What is in a slot was borrowed from somebody who is down, or this person's own is with somebody else (engine/lending.rs).
#[derive(Clone, Copy, PartialEq)]
enum Loan {
    Borrowed,
    Lent,
}

/// One equipment slot (2026-11-11, "equipment slots readable"): a card with the slot's name over
/// the worn thing's name, or Empty, edged in the accent when something is worn, with `picture` left of them: the worn
/// thing's, or, faint, what goes there. A click on a filled slot takes it off (the caller does), and its hint says so.
fn equip_slot(ui: &mut egui::Ui, theme: &Theme, slot: &str, worn: Option<&str>, loan: Option<Loan>, picture: Option<crate::gui::item_pictures::Shown<'_>>) -> egui::Response {
    let stroke = if worn.is_some() { Stroke::new(1.5_f32, theme.accent()) } else { Stroke::new(1.0_f32, theme.border()) };
    let inner = Frame::NONE
        .fill(theme.bg_card())
        .corner_radius(CornerRadius::same(theme.border_radius as u8))
        .stroke(stroke)
        .inner_margin(Vec2::new(6.0, 4.0))
        .show(ui, |ui| {
            ui.set_width(EQUIP_SLOT_W - 12.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = theme.spacing_sm;
                ui.scope(|ui| {
                    if worn.is_none() {
                        ui.multiply_opacity(EMPTY_SLOT_OPACITY);
                    }
                    widgets::thing_tile::in_line(ui, theme, EQUIP_PICTURE, picture);
                });
                // Stacked, whatever the row around it lays out: the slot's name over what is worn.
                ui.vertical(|ui| {
                    let name = match loan {
                        Some(Loan::Borrowed) => tf("giving.loan.slot_borrowed", &[("slot", &slot)]),
                        Some(Loan::Lent) => tf("giving.loan.slot_lent", &[("slot", &slot)]),
                        None => slot.to_string(),
                    };
                    ui.add(egui::Label::new(RichText::new(name).size(theme.font_size_small).color(theme.text_muted())).truncate());
                    match worn {
                        Some(name) => ui.add(egui::Label::new(RichText::new(name).size(theme.font_size_small).color(theme.text_primary()).strong()).truncate()),
                        None => ui.label(RichText::new(t("inventory.slot_empty")).size(theme.font_size_small).color(theme.text_muted())),
                    };
                });
            });
        });
    let resp = inner.response.interact(egui::Sense::click());
    if loan == Some(Loan::Lent) {
        resp.hint("giving.loan.slot_lent_hint")
    } else if worn.is_some() {
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        resp.hint(if loan.is_some() { "giving.loan.slot_borrowed_hint" } else { "inventory.slot_unequip_hint" })
    } else {
        resp.hint("inventory.slot_empty_hint")
    }
}

// GardenArea + the loader moved to gui/mod.rs (loaded via the resolved data_dir in
// lib.rs and stored on GuiState.garden_areas), so the overview works regardless of the
// process CWD -- the page reads state.garden_areas (review fix, v0.504).

/// One grow area as a TILE: a colour swatch + name, the count (×N), and the per-unit
/// food output. A grid of these is the at-a-glance "whole garden" overview. The whole
/// tile is clickable (returns true) to open its per-medium edit modal.
fn garden_area_tile(ui: &mut egui::Ui, theme: &Theme, a: &GardenArea) -> bool {
    let inner = Frame::NONE
        .fill(theme.bg_card())
        .corner_radius(CornerRadius::same(theme.border_radius_lg as u8))
        .stroke(Stroke::new(1.0_f32, theme.border()))
        .inner_margin(Vec2::new(10.0, 8.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
                ui.painter().circle_filled(r.center(), 5.0, widgets::swatch_color(&a.machine_id));
                // Wraps in a narrow tile rather than running past it (a label in a row does not
                // wrap unless told to).
                ui.add(
                    egui::Label::new(
                        RichText::new(&a.label)
                            .strong()
                            .color(theme.text_primary())
                            .size(theme.font_size_small),
                    )
                    .wrap(),
                );
            });
            ui.label(
                RichText::new(format!("×{}", a.count))
                    .size(theme.font_size_heading)
                    .strong()
                    .color(theme.accent()),
            );
            if !a.food.is_empty() {
                ui.label(
                    RichText::new(&a.food)
                        .size(theme.font_size_small)
                        .color(theme.text_secondary()),
                );
            }
            ui.label(RichText::new(t("common.edit")).size(theme.font_size_small).color(theme.accent()));
        });
    let resp = inner.response.interact(egui::Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

/// In-memory edit config for one grow area (until garden persistence lands). The modal
/// reads + writes this, keyed by machine id. Slider/toggle values are keyed by the
/// control's `key` from the grow-media registry, so a new control needs no field here.
#[derive(Clone, Default)]
struct GardenEditConfig {
    values: std::collections::HashMap<String, f32>,
    toggles: std::collections::HashMap<String, bool>,
    crop: String,
}

#[derive(Default)]
struct GardenEditState {
    /// machine id of the grow area whose edit modal is open.
    open: Option<String>,
    configs: std::collections::HashMap<String, GardenEditConfig>,
}

fn with_garden_edit<R>(f: impl FnOnce(&mut GardenEditState) -> R) -> R {
    thread_local! {
        static S: RefCell<GardenEditState> = RefCell::new(GardenEditState::default());
    }
    S.with(|s| f(&mut s.borrow_mut()))
}

/// Publish the garden edit modal's water + nutrient sliders into `state.garden_irrigation`
/// and `state.garden_nutrient` so the FarmingSystem can act on them (lib.rs bridges both
/// fields into the DataStore each frame). The garden areas are keyed by machine TYPE
/// ("aeroponic_tower"), but crops carry a `tower_id` ("nutrition"); for a medium that
/// grows towers (`show_slots`), its one slider value applies to every tower variety, so
/// we fan each value out across all `tower_configs` ids. Non-tower media (soil bed,
/// field) have no `tower_id` crops yet, so they don't contribute. Recomputed each frame.
fn snapshot_garden_sim(state: &mut GuiState) {
    let mut irr: std::collections::HashMap<String, f32> = std::collections::HashMap::new();
    let mut nut: std::collections::HashMap<String, f32> = std::collections::HashMap::new();
    // Every placed machine by type, so a slider set for a TYPE also reaches
    // crops tagged with one of its physical machines (the showcase garden,
    // 2026-09-25; the sliders never reached those crops before).
    let instances: Vec<(String, String)> = state
        .homes.home_machines
        .as_ref()
        .map(|h| h.all_instances().into_iter().map(|i| (i.id, i.machine)).collect())
        .unwrap_or_default();
    with_garden_edit(|s| {
        for (machine_id, cfg) in &s.configs {
            let grows_towers = state
                .homes.grow_media
                .iter()
                .find(|m| m.matches(machine_id))
                .map_or(false, |m| m.show_slots);
            // The physical machines of this type (showcase-tagged crops).
            for (inst_id, ty) in &instances {
                if ty == machine_id {
                    if let Some(w) = cfg.values.get("water").copied() {
                        irr.insert(inst_id.clone(), w);
                    }
                    if let Some(n) = cfg.values.get("nutrient").copied() {
                        nut.insert(inst_id.clone(), n);
                    }
                }
            }
            if !grows_towers {
                // Beds/trays/fields (v0.738): their crops carry the MACHINE id
                // as their grow-area tag (in tower_id), so the modal's sliders
                // apply directly under that key — per-bed irrigation for free.
                if let Some(w) = cfg.values.get("water").copied() {
                    irr.insert(machine_id.clone(), w);
                }
                if let Some(n) = cfg.values.get("nutrient").copied() {
                    nut.insert(machine_id.clone(), n);
                }
                continue;
            }
            let water = cfg.values.get("water").copied();
            let nutrient = cfg.values.get("nutrient").copied();
            for tc in &state.build.tower_configs {
                if let Some(w) = water {
                    irr.insert(tc.id.clone(), w);
                }
                if let Some(n) = nutrient {
                    nut.insert(tc.id.clone(), n);
                }
            }
        }
    });
    state.homes.garden_irrigation = irr;
    state.homes.garden_nutrient = nut;
}

/// Test hook: open the garden edit modal for a machine id, so the snapshot harness
/// can render the modal (which is otherwise opened by a click).
#[cfg(test)]
pub(crate) fn test_open_garden_edit(machine_id: &str) {
    with_garden_edit(|s| s.open = Some(machine_id.to_string()));
}

/// Test hook: close the modal, so a non-modal snapshot isn't polluted by a prior
/// modal snapshot's leftover thread_local open state (tests share a thread).
#[cfg(test)]
pub(crate) fn test_close_garden_edit() {
    with_garden_edit(|s| s.open = None);
}

/// The per-medium edit modal for the open grow area. Each medium gets controls
/// tailored to how it grows. Called at ctx level (after the inventory panel closes).
fn garden_edit_modal(ctx: &egui::Context, theme: &Theme, state: &GuiState) {
    let Some(machine_id) = with_garden_edit(|s| s.open.clone()) else {
        return;
    };
    let Some(area) = state.homes.garden_areas.iter().find(|a| a.machine_id == machine_id).cloned() else {
        with_garden_edit(|s| s.open = None);
        return;
    };
    let medium = state.homes.grow_media.iter().find(|m| m.matches(&machine_id)).cloned();
    // A real modal: egui::Modal dims the inventory behind it and closes on a
    // backdrop click or Escape, so it reads as a focused popup, not a floating window.
    let modal = egui::Modal::new(egui::Id::unique(("garden_edit", &machine_id)))
        .frame(egui::Frame::window(&ctx.global_style()).fill(theme.bg_card()))
        .show(ctx, |ui| {
            ui.set_min_width(460.0);
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(12.0), egui::Sense::hover());
                ui.painter().circle_filled(r.center(), 6.0, widgets::swatch_color(&machine_id));
                ui.label(RichText::new(&area.label).size(theme.font_size_heading).strong().color(theme.text_primary()));
                ui.label(RichText::new(format!("×{}", area.count)).color(theme.accent()).strong());
            });
            if !area.food.is_empty() {
                ui.label(RichText::new(tf("inventory.garden_output", &[("food", &area.food)])).color(theme.text_secondary()).size(theme.font_size_small));
            }
            if area.size != (0.0, 0.0, 0.0) {
                ui.label(
                    RichText::new(tf(
                        "inventory.garden_footprint",
                        &[("x", &format!("{:.1}", area.size.0)), ("y", &format!("{:.1}", area.size.1)), ("z", &format!("{:.1}", area.size.2))],
                    ))
                        .color(theme.text_muted())
                        .size(theme.font_size_small),
                );
            }
            ui.separator();
            garden_medium_editor(ui, theme, &machine_id, medium.as_ref(), state);
            ui.add_space(theme.spacing_sm);
            if widgets::primary_button(ui, theme, t("chat.modals.done")) {
                with_garden_edit(|s| s.open = None);
            }
        });
    if modal.should_close() {
        with_garden_edit(|s| s.open = None);
    }
}

/// Medium-specific controls for the edit modal, rendered from the grow-media registry
/// (data/garden/grow_media.ron) — so adding a plot-type is a data edit, not code.
fn garden_medium_editor(
    ui: &mut egui::Ui,
    theme: &Theme,
    machine_id: &str,
    medium: Option<&humanity_systems::grow_machines::GrowMedium>,
    state: &GuiState,
) {
    let Some(medium) = medium else {
        ui.label(
            RichText::new(t("inventory.garden_no_controls"))
                .size(theme.font_size_small)
                .color(theme.text_muted()),
        );
        return;
    };
    let mut cfg = with_garden_edit(|s| s.configs.entry(machine_id.to_string()).or_default().clone());
    ui.label(RichText::new(&medium.label).strong().color(theme.text_secondary()));
    if !medium.note.is_empty() {
        ui.label(RichText::new(&medium.note).size(theme.font_size_small).color(theme.text_muted()));
    }
    ui.add_space(theme.spacing_xs);
    // An aeroponic tower also lists its planted slots (data flag: show_slots).
    if medium.show_slots {
        let cfg_id = machine_id.strip_prefix("aeroponic_tower_").unwrap_or("");
        if let Some(tc) = state.build.tower_configs.iter().find(|t| t.id == cfg_id) {
            ui.label(RichText::new(tn("inventory.garden_slots_planted", tc.slots as i64, &[])).color(theme.text_primary()).size(theme.font_size_small));
            egui::ScrollArea::vertical().id_salt("ga_slots").max_height(150.0).show(ui, |ui| {
                for p in &tc.plantings {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("{}x", p.slots)).color(theme.accent()).size(theme.font_size_small));
                        ui.label(RichText::new(crate::gui::names::plant(&state.prefs.plant_names, &p.plant)).color(theme.text_primary()).size(theme.font_size_small));
                        if !p.role.is_empty() {
                            ui.label(RichText::new(&p.role).color(theme.text_muted()).size(theme.font_size_small));
                        }
                    });
                }
            });
            ui.add_space(theme.spacing_xs);
        }
    }
    // The data-driven controls (sliders/crop field/toggles, keyed by the registry).
    for control in &medium.controls {
        match control {
            humanity_systems::grow_machines::GrowControl::Slider { key, label } => {
                let v = cfg.values.entry(key.clone()).or_insert(0.5);
                widgets::labeled_slider(ui, theme, label, v, 0.0..=1.0);
            }
            humanity_systems::grow_machines::GrowControl::Crop { label, hint } => {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(label).color(theme.text_secondary()).size(theme.font_size_small));
                    ui.add(egui::TextEdit::singleline(&mut cfg.crop).desired_width(220.0).hint_text(hint.as_str()));
                });
            }
            humanity_systems::grow_machines::GrowControl::Toggle { key, label } => {
                let t = cfg.toggles.entry(key.clone()).or_insert(true);
                widgets::toggle(ui, theme, label, t);
            }
        }
    }
    with_garden_edit(|s| {
        s.configs.insert(machine_id.to_string(), cfg);
    });
}

// An item's details come from the game's own item registry (`GuiState.prefs.item_registry`, the
// DataStore's "item_registry" as the last load or reload built it), 2026-12-11. Until then this page
// read items.csv itself, once a run, by splitting lines on commas: an edit never reached the card
// and a description holding a comma (quoted in the CSV) cut its row short.

/// Colour for a place/entity node by its `kind` — drives the tree swatches so the
/// structure is scannable ("what is where"). All theme tokens, no literals.
fn kind_color(theme: &Theme, kind: &str) -> egui::Color32 {
    match kind {
        "person" => theme.success(),
        "vehicle" => theme.warning(),
        "building" | "property" => theme.accent(),
        "planet" | "region" | "locale" => theme.info(),
        "item" => theme.text_muted(),
        // rooms, floors, packs, duffels, bags, pouches, generic containers
        _ => theme.text_secondary(),
    }
}

/// Fixed tile width for the nested-container inventory so a row of tiles stays even.
/// An equipment slot's width: room for "Right hand" and a short item name.
const EQUIP_SLOT_W: f32 = 148.0;
/// The picture in a slot, points square, and how much of it is seen where nothing is worn: what goes there, not a thing you have.
const EQUIP_PICTURE: f32 = 36.0;
const EMPTY_SLOT_OPACITY: f32 = 0.35;
/// An item tile's width (tightened 2026-11-11 from 96: a 40-point picture, its name, its count). Its words
/// have 82 of it, so that "Destornillador" (76, and more once each letter is put on a whole pixel) stays unbroken.
const ITEM_TILE_W: f32 = 86.0;
/// The least width of a garden grow-area tile and of a mining asteroid card, points: as many stand
/// side by side as fit (four tiles and three cards at most). Room for a name like "Mushroom rack"
/// and its food line without running past the tile.
const AREA_TILE_LEAST: f32 = 150.0;
const ASTEROID_CARD_LEAST: f32 = 170.0;

/// How many cards `card_w` wide (its gap included) fit on one row here: an item tile, an
/// equipment slot, a garden slot. Every row of framed cards on this page is chunked by hand,
/// because a framed card never wraps inside `horizontal_wrapped`: a Frame is laid out where the row
/// has got to and then placed there, whatever room is left (v0.687, and on 2026-12-19 the
/// Equipment row: its last two slots sat past the You column, hidden under Your home).
///
/// The width is what is left of THIS Ui, which is its column since Inventory stands in columns
/// (2026-12-19), and never more than the window from here to its right edge (the v0.687 bound,
/// from when the place tree's Ui was as wide as its content). Chunked by the window alone, Your
/// home's rows ran across The fleet's and Crafting's columns at 2560 wide, painting over them and
/// taking their clicks: a vertical ScrollArea does not clip sideways.
fn cards_per_row(ui: &egui::Ui, card_w: f32, least: usize) -> usize {
    let on_screen = ui.ctx().content_rect().right() - ui.min_rect().left() - 24.0;
    let w = ui.available_width().min(on_screen);
    ((w / card_w).floor() as usize).max(least)
}

/// Selected placed-pool item (by index into `state.placed_items`) for the inspect +
/// "Move to" card — the spatial-inventory counterpart to `state.selected_slot` (which
/// tracks the live backpack selection).
fn with_placed_sel<R>(f: impl FnOnce(&mut Option<usize>) -> R) -> R {
    thread_local! {
        static S: RefCell<Option<usize>> = RefCell::new(None);
    }
    S.with(|s| f(&mut s.borrow_mut()))
}

/// One clickable item tile: a stable-colored swatch (the item's initial as a glyph),
/// the name in three lines at most, and a quantity badge. `selected` draws the accent outline.
/// Returns true when clicked.
/// What an inventory tile drag is carrying (v0.736 drag & drop): a live backpack
/// slot or a placed-pool entry. Dropped onto a container HEADER row to transfer —
/// same three mechanisms as the right-click menu, one gesture instead of two.
#[derive(Clone, Copy, PartialEq)]
enum InvDragPayload {
    /// Live backpack slot index.
    Slot(usize),
    /// Placed-pool (organize layer) index.
    Placed(usize),
}

/// Returns the tile's Response so callers can read `.clicked()` AND attach a
/// right-click context menu (v0.736: "Stash to" at the cursor — the transfer
/// action stays where the eyes are, no scroll to the detail card).
fn item_tile(
    ui: &mut egui::Ui,
    theme: &Theme,
    items: &humanity_systems::inventory::ItemRegistry,
    name: &str,
    item_id: &str,
    qty: u32,
    selected: bool,
) -> egui::Response {
    let stroke = if selected {
        Stroke::new(2.0_f32, theme.accent())
    } else {
        Stroke::new(1.0_f32, theme.border())
    };
    let inner = Frame::NONE
        .fill(theme.bg_card())
        .corner_radius(CornerRadius::same(theme.border_radius_lg as u8))
        .stroke(stroke)
        .inner_margin(Vec2::new(2.0, 4.0))
        .show(ui, |ui| {
            ui.set_width(ITEM_TILE_W - 4.0);
            ui.vertical_centered(|ui| {
                item_picture(ui, theme, items, item_id, name, 40.0);
                ui.add_space(1.0);
                // Three lines before "...": in one, six kinds of seeds all read "Semillas de..." in Spanish,
                // where the word that tells them apart comes last (2026-12-25).
                widgets::cards::clamped(ui, theme, name, theme.font_size_small, theme.text_primary(), 3);
                if qty > 1 {
                    ui.label(
                        RichText::new(humanity_core::amount::badge(item_id, qty))
                            .size(theme.font_size_small)
                            .color(theme.text_muted()),
                    );
                }
            });
        });
    // click_and_drag: click selects (as before), drag carries the tile to a
    // container header (v0.736 drag & drop). A click is a press+release without
    // movement, so selection is unaffected by the added drag sense.
    let resp = inner.response.interact(egui::Sense::click_and_drag());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// An item's picture on its tile, the ground in its category's color (`gui/item_pictures.rs`).
fn item_picture(ui: &mut egui::Ui, theme: &Theme, items: &humanity_systems::inventory::ItemRegistry, item_id: &str, name: &str, size: f32) {
    let pictures = crate::gui::item_pictures::Pictures::now(ui.ctx());
    let kind = items.items.get(item_id).map_or(item_id, |d| d.category.as_str());
    widgets::thing_tile::thing_tile(ui, theme, size, kind, name, pictures.item(items, item_id));
}

/// A plant's picture on its tile, by its id, else by its name.
fn plant_picture(ui: &mut egui::Ui, theme: &Theme, plant_id: &str, name: &str, size: f32) {
    let pictures = crate::gui::item_pictures::Pictures::now(ui.ctx());
    let plant = if plant_id.is_empty() { name } else { plant_id };
    widgets::thing_tile::thing_tile(ui, theme, size, plant, name, pictures.plant(plant));
}

/// Floating "Moving Nx Name" label at the pointer while a tile drag is in flight,
/// plus the grabbing cursor — the drag's visual feedback (v0.736).
fn drag_feedback(ui: &egui::Ui, theme: &Theme, item_id: &str, name: &str, qty: u32) {
    ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    let text = if qty > 1 { tf("inventory.moving_many", &[("n", &humanity_core::amount::badge(item_id, qty)), ("name", &name)]) } else { tf("inventory.moving_one", &[("name", &name)]) };
    egui::Tooltip::always_open(ui.ctx().clone(), ui.layer_id(), egui::Id::unique("inv_drag_feedback"), egui::PopupAnchor::Pointer)
        .gap(12.0)
        .show(|ui| {
            ui.label(RichText::new(text).size(theme.font_size_small).color(theme.text_primary()));
        });
}

/// Clicks the nested-container renderer recorded this frame: a live backpack tile (by
/// slot) or a placed-pool item tile (by index). Applied to selection after the render.
/// v0.736 adds the right-click transfer actions (operator field report 2: the
/// tile-then-scroll-then-dropdown round trip was "a bad design" — the menu now opens
/// AT the tile, so the eyes never leave it).
#[derive(Default)]
struct PlacesOut {
    clicked_slot: Option<usize>,
    clicked_placed: Option<usize>,
    /// Right-click "Stash to": live backpack slot index -> target container path.
    stash_slot: Option<(usize, String)>,
    /// Right-click "Move to": placed-pool index -> new container path.
    move_placed: Option<(usize, String)>,
    /// Right-click "Take to backpack": placed-pool index to pull into the live inventory.
    take_placed: Option<usize>,
}

/// Recursively render one container (a [`crate::gui::Place`]) as a card: a clickable
/// header (kind dot + label/location, toggles open), a wrap-grid of its item TILES,
/// then its child containers nested inside — the spatial inventory (person -> shirt ->
/// pocket -> wallet, operator 2026-06-22). Live backpack items come from `inv` at the
/// `kind:"backpack"` node; every other container shows the `placed` pool entries tagged
/// with its path. Clicks land in `out`; open state persists in egui memory by `path`.
#[allow(clippy::too_many_arguments)]
fn draw_container(
    ui: &mut egui::Ui,
    theme: &Theme,
    items: &humanity_systems::inventory::ItemRegistry,
    place: &crate::gui::Place,
    inv: &[Option<crate::gui::GuiItemSlot>],
    placed: &[humanity_systems::inventory::placed::PlacedItem],
    path: &str,
    sel_slot: Option<usize>,
    sel_placed: Option<usize>,
    containers: &[(String, String)],
    // The name of the place the person chose (`where_you_live`), "" when they chose none.
    your_place: &str,
    out: &mut PlacesOut,
) {
    let depth = path.matches('/').count();
    let dot = kind_color(theme, &place.kind);
    let mut title = place.label.clone();
    let loc = if place.where_you_live { your_place } else { place.location.as_deref().unwrap_or_default() };
    if !loc.is_empty() {
        title = format!("{title}  ({loc})");
    }
    // Counts for the header, so a COLLAPSED container still tells you what is inside.
    // Non-backpack item counts come from the placed pool (tagged by this path).
    let is_backpack = place.kind == "backpack";
    let item_count = if is_backpack {
        inv.iter().filter(|s| s.is_some()).count()
    } else {
        placed.iter().filter(|pi| pi.container == path).count()
    };
    let sub_count = place.children.iter().filter(|c| c.kind != "item").count();
    let mut hint_parts: Vec<String> = Vec::new();
    if item_count > 0 {
        hint_parts.push(tn("inventory.items_count", item_count as i64, &[]));
    }
    if sub_count > 0 {
        hint_parts.push(tn("inventory.containers_count", sub_count as i64, &[]));
    }
    let hint = hint_parts.join(t("common.list_separator"));

    let open_id = egui::Id::unique(("place_open", path));
    let mut open = ui.data_mut(|d| d.get_temp::<bool>(open_id).unwrap_or(depth < 2));

    widgets::card(ui, theme, |ui| {
        // Header: open triangle (a SHAPE, never a tofu glyph) + kind dot + label +
        // contents count. The WHOLE row toggles open (the trailing allocate claims the
        // remaining width so the click target is the full row, not just the label). Wrapped since
        // the columns (2026-12-19): a column is about 320 points, and a home with a long place name and
        // its "3 items, 4 containers" on one line ran past it, under the next column.
        let header = ui.horizontal_wrapped(|ui| {
            let (tri, _) = ui.allocate_exact_size(Vec2::splat(12.0), egui::Sense::hover());
            if open {
                widgets::icons::paint_triangle_down(ui.painter(), tri, theme.text_muted());
            } else {
                widgets::icons::paint_triangle_right(ui.painter(), tri, theme.text_muted());
            }
            let (dotr, _) = ui.allocate_exact_size(Vec2::splat(12.0), egui::Sense::hover());
            ui.painter().circle_filled(dotr.center(), 5.0, dot);
            // Both labels are NON-selectable: this row is a control (the whole
            // row toggles the container), not prose. A selectable label
            // starts egui's text-selection drag on press, which shows the
            // I-beam (CursorIcon::Text) for the press and release frames
            // and overrides the row's own PointingHand set below; the
            // screens rig reads the cursor of exactly that release frame as
            // its proof the click landed on the header row. Proven per frame
            // headlessly, 2026-09-17: with selectable labels the sequence
            // was hover PointingHand, press Text, release Text, then
            // PointingHand; with these non-selectable it is hover
            // PointingHand, press Default (egui does not count a widget as
            // hovered while the button is held on it), release PointingHand.
            ui.add(
                egui::Label::new(
                    RichText::new(&title).strong().color(theme.text_primary()).size(theme.font_size_body),
                )
                .selectable(false),
            );
            if !hint.is_empty() {
                ui.add(
                    egui::Label::new(
                        RichText::new(format!("· {hint}")).size(theme.font_size_small).color(theme.text_muted()),
                    )
                    .selectable(false),
                );
            }
            ui.allocate_space(egui::vec2(ui.available_width().max(0.0), 1.0));
        });
        // Re-interact the header row with a STABLE per-path Id so the click is reliably
        // attributed to this header across frames (an auto-generated Id is sequence-
        // dependent; a stable one also lets the headless interaction harness drive it).
        let row = ui.interact(
            header.response.rect,
            egui::Id::unique(("place_header", path)),
            egui::Sense::click(),
        );
        #[cfg(test)]
        RECORDED_HEADER_RECTS.with(|r| {
            r.borrow_mut().insert(path.to_string(), row.rect);
        });
        if row.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if row.clicked() {
            open = !open;
            #[cfg(test)]
            RECORDED_HEADER_CLICKS.with(|r| {
                r.borrow_mut().insert(path.to_string());
            });
        }
        // v0.736 drag & drop: every container header is a DROP TARGET. A backpack
        // tile dropped here stashes into this container; a placed tile dropped here
        // moves here — or comes back to the live backpack when this IS the backpack
        // node. Highlight while a payload hovers so the target reads at a glance.
        if row.dnd_hover_payload::<InvDragPayload>().is_some() {
            ui.painter().rect_stroke(
                row.rect.expand(2.0),
                egui::CornerRadius::same(theme.border_radius as u8),
                Stroke::new(2.0_f32, theme.accent()),
                egui::StrokeKind::Outside,
            );
        }
        if let Some(payload) = row.dnd_release_payload::<InvDragPayload>() {
            match *payload {
                InvDragPayload::Slot(i) => {
                    // Dropping a live-backpack stack onto the backpack itself is a no-op.
                    if !is_backpack {
                        out.stash_slot = Some((i, path.to_string()));
                    }
                }
                InvDragPayload::Placed(idx) => {
                    if is_backpack {
                        out.take_placed = Some(idx);
                    } else {
                        out.move_placed = Some((idx, path.to_string()));
                    }
                }
            }
        }
        if open {
            // Direct contents render as item TILES: the live backpack stack (at the
            // kind:"backpack" node) OR the placed-pool items tagged with this path.
            let here: Vec<usize> = if is_backpack {
                Vec::new()
            } else {
                placed
                    .iter()
                    .enumerate()
                    .filter(|(_, pi)| pi.container == path)
                    .map(|(i, _)| i)
                    .collect()
            };
            let has_tiles = (is_backpack && inv.iter().any(|s| s.is_some())) || !here.is_empty();
            if has_tiles {
                ui.add_space(theme.spacing_xs);
                // The tops line up: a tile is as tall as its name needs.
                // MANUAL row chunking (v0.687), by what is left of this column and on screen: a
                // 36-item backpack once rendered one endless row off the right edge with no way to
                // reach the tail (operator field report 2026-07-04). cards_per_row says why.
                let per_row = cards_per_row(ui, ITEM_TILE_W + 8.0, 1);
                if is_backpack {
                    let occupied: Vec<usize> = inv
                        .iter()
                        .enumerate()
                        .filter_map(|(i, s)| s.as_ref().map(|_| i))
                        .collect();
                    for row in occupied.chunks(per_row) {
                        ui.horizontal_top(|ui| {
                            for &i in row {
                                if let Some(it) = &inv[i] {
                                    let resp = item_tile(ui, theme, items, &it.name, &it.item_id, it.quantity, sel_slot == Some(i));
                                    if resp.clicked() {
                                        out.clicked_slot = Some(i);
                                    }
                                    // Drag the tile onto a container header to stash it
                                    // there (v0.736 drag & drop).
                                    if resp.drag_started() {
                                        egui::DragAndDrop::set_payload(ui.ctx(), InvDragPayload::Slot(i));
                                    }
                                    if resp.dragged() {
                                        drag_feedback(ui, theme, &it.item_id, &it.name, it.quantity);
                                    }
                                    // Right-click = transfer AT the tile: stash the whole
                                    // stack into any container without scrolling to the
                                    // detail card (operator field report 2026-07-06).
                                    if !containers.is_empty() {
                                        resp.context_menu(|ui| {
                                            ui.label(
                                                RichText::new(t("inventory.stash_to"))
                                                    .size(theme.font_size_small)
                                                    .color(theme.text_muted()),
                                            );
                                            for (p, label) in containers {
                                                if ui.button(label.as_str()).clicked() {
                                                    out.stash_slot = Some((i, p.clone()));
                                                }
                                            }
                                        });
                                    }
                                }
                            }
                        });
                    }
                } else {
                    for row in here.chunks(per_row) {
                        ui.horizontal_top(|ui| {
                            for &idx in row {
                                let pi = &placed[idx];
                                let sel = sel_placed == Some(idx);
                                let resp = item_tile(ui, theme, items, &pi.name, &pi.key, pi.qty, sel);
                                if resp.clicked() {
                                    out.clicked_placed = Some(idx);
                                }
                                // Drag onto another container header to move it; onto
                                // the backpack header to take it (v0.736 drag & drop).
                                if resp.drag_started() {
                                    egui::DragAndDrop::set_payload(ui.ctx(), InvDragPayload::Placed(idx));
                                }
                                if resp.dragged() {
                                    drag_feedback(ui, theme, &pi.key, &pi.name, pi.qty);
                                }
                                // Right-click on a stored item: pull it back into the
                                // backpack or shift it to another container, in place.
                                resp.context_menu(|ui| {
                                    if ui.button(t("inventory.take_to_backpack")).clicked() {
                                        out.take_placed = Some(idx);
                                    }
                                    let others =
                                        containers.iter().filter(|(p, _)| *p != pi.container);
                                    let mut any = false;
                                    for (p, label) in others {
                                        if !any {
                                            ui.separator();
                                            ui.label(
                                                RichText::new(t("inventory.move_to"))
                                                    .size(theme.font_size_small)
                                                    .color(theme.text_muted()),
                                            );
                                            any = true;
                                        }
                                        if ui.button(label.as_str()).clicked() {
                                            out.move_placed = Some((idx, p.clone()));
                                        }
                                    }
                                });
                            }
                        });
                    }
                }
            }
            // Sub-containers (everything that is NOT a leaf item) nest as their own cards.
            for (i, child) in place.children.iter().enumerate() {
                if child.kind == "item" {
                    continue;
                }
                ui.add_space(theme.spacing_xs);
                draw_container(ui, theme, items, child, inv, placed, &format!("{path}/{i}"), sel_slot, sel_placed, containers, your_place, out);
            }
        }
    });
    ui.data_mut(|d| d.insert_temp(open_id, open));
}

/// Quick-action outputs from the inline item card. The card only borrows an item
/// SNAPSHOT (so it can't touch GuiState mid-render), so it records what the player
/// asked for here and the caller applies it to GuiState after the tree renders.
#[derive(Default)]
struct ItemCardActions {
    eat: Option<String>,
    drink: Option<String>,
    /// Medical item id the player clicked Use on (BUG-162): what it does is its
    /// row in data/medical/treatments.ron, applied by the food system.
    use_item: Option<String>,
    plant: Option<String>,
    /// Vehicle KIT item id to deploy into the world (economy Phase 2 Stage 1).
    deploy: Option<String>,
    equip: bool,
    drop: bool,
}

/// The EXPAND-IN-PLACE card for one inventory item (operator 2026-06-08: "click an
/// item row to expand in place — picture/3d + full details over rows — instead of a
/// popup/top detail"). Rendered under the selected row by the places/backpack tree's
/// inline renderer: its picture (`item_picture`) + category badge + description + quick actions + a details grid. Records
/// the chosen action into `acts`; the caller bridges it into GuiState.
fn draw_item_card(
    ui: &mut egui::Ui,
    theme: &Theme,
    item: &crate::gui::GuiItemSlot,
    acts: Option<&mut ItemCardActions>,
    quality_levels: &humanity_systems::crafting::quality::QualityLevels,
    items: &humanity_systems::inventory::ItemRegistry,
) {
    let details = items.items.get(&item.item_id);
    ui.add_space(theme.spacing_xs);
    let start = ui.cursor().min;
    ui.horizontal_top(|ui| {
        item_picture(ui, theme, items, &item.item_id, &item.name, 64.0);
        ui.add_space(theme.spacing_sm);
        ui.vertical(|ui| {
            ui.label(
                RichText::new(&item.name)
                    .size(theme.font_size_heading)
                    .strong()
                    .color(theme.accent()),
            );
            if let Some(d) = &details {
                // Category badge.
                egui::Frame::NONE
                    .fill(category_color(&d.category))
                    .corner_radius(CornerRadius::same(3))
                    .inner_margin(Vec2::new(6.0, 2.0))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(crate::gui::names::kind(&d.category))
                                .size(theme.font_size_small)
                                .color(Color32::WHITE),
                        );
                    });
            }
        });
    });
    if let Some(d) = &details {
        if !d.description.is_empty() {
            ui.add_space(theme.spacing_xs);
            ui.label(
                RichText::new(&d.description)
                    .color(theme.text_secondary())
                    .size(theme.font_size_small),
            );
        }
    }
    // What can be done with it, right under its name and before its facts (2027-01-01: the second of the
    // first tasks asks for Eat, which stood under nine facts, below the edge of a 1440-point screen):
    // Eat (food) / Drink (liquid) / Plant (seed) / Use, then Equip +
    // Drop. Only shown for items in the LIVE backpack (acts = Some); a seeded item in
    // some other container is inspect-only (acts = None) until item transfer lands.
    if let Some(acts) = acts {
        ui.add_space(theme.spacing_sm);
        item_actions(ui, theme, item, details, acts);
    }
    // The whole card is in sight when the item is clicked: its name, its words and its buttons first.
    let top = egui::Rect::from_min_max(start, ui.cursor().min.max(start + Vec2::new(1.0, 1.0)));
    if card_is_new(ui, &item.item_id) {
        ui.scroll_to_rect(top, None);
    }
    ui.add_space(theme.spacing_xs);
    // Details grid.
    widgets::card(ui, theme, |ui| {
        widgets::detail_row(ui, theme, "ID", &item.item_id); // i18n-exempt: "ID" in every language
        widgets::detail_row(ui, theme, t("market.publish.quantity"), &humanity_core::amount::amount(&item.item_id, item.quantity));
        if let Some(d) = &details {
            widgets::detail_row(ui, theme, t("market.form_category"), &crate::gui::names::kind(&d.category));
            widgets::detail_row(ui, theme, t("inventory.card_subcategory"), &crate::gui::names::kind(&d.subcategory));
            widgets::detail_row(ui, theme, t("inventory.weight"), &format!("{:.2} kg", d.mass_kg)); // i18n-exempt: a unit
            if d.volume_l > 0.0 {
                // Storage volume (v0.726, material-storage Stage A).
                widgets::detail_row(ui, theme, t("inventory.volume"), &format!("{:.2} L", d.volume_l));
            }
            widgets::detail_row(ui, theme, t("inventory.card_stack_size"), &d.max_stack.to_string());
            widgets::detail_row(ui, theme, t("inventory.card_material"), &crate::gui::names::kind(&d.base_material));
            if !d.made.is_empty() {
                widgets::detail_row(ui, theme, t("made_how.label"), humanity_core::i18n::t_dyn(&d.made));
            }
            if d.durability > 0 {
                // Tools wear one use per craft and break at 0; the grade sets
                // how many uses a tool has (2026-09-26).
                let full = quality_levels.durability(d.durability, item.quality);
                let left = full.saturating_sub(item.wear);
                widgets::detail_row(ui, theme, t("inventory.card_uses_left"), &tf("inventory.card_uses_left_of", &[("left", &left), ("full", &full)]));
            }
            // Food's grade byte is a hand-cooked dish's state, not a craft grade (cooking rung 1).
            if let Some(grade) = quality_levels.name(humanity_systems::cooking::craft_grade(&item.item_id, item.quality)) {
                widgets::detail_row(ui, theme, t("inventory.card_quality"), grade);
            }
            if let Some(words) = crate::gui::pages::cooking_panel::dish_words(&item.item_id, item.quality) {
                widgets::detail_row(ui, theme, t("cooking.card_cooked"), &words);
            }
            // A preserved food's state (preserving rung 1): never a safe-looking botulism jar.
            if let Some((words, risky)) = crate::gui::pages::preserving_panel::state_words(&item.item_id, item.quality) {
                let shown = if risky { humanity_core::i18n::sentences(&[&words, t("preserving.state_botulism_more")]) } else { words };
                widgets::detail_row(ui, theme, t("preserving.card_preserved"), &shown);
            }
        }
    });
}

/// Whether the item card for `id` has only just opened: true on its first few frames (the layout
/// settles over them), false while it stays open and when another card of the same item stays.
fn card_is_new(ui: &egui::Ui, id: &str) -> bool {
    /// The item, the pass its card opened on, and the last pass it was drawn on.
    #[derive(Clone)]
    struct Shown(String, u64, u64);
    let now = ui.ctx().cumulative_pass_nr();
    let key = egui::Id::unique("inventory_item_card_shown");
    ui.data_mut(|d| {
        let was = d.get_temp::<Shown>(key).filter(|w| w.0 == id && now <= w.2 + 1);
        let since = was.map_or(now, |w| w.1);
        d.insert_temp(key, Shown(id.to_string(), since, now));
        now < since + 3
    })
}

/// The buttons of an item in the live backpack: Eat, Drink, Plant, Use or Deploy (by what it is),
/// then Equip and Drop.
fn item_actions(
    ui: &mut egui::Ui,
    theme: &Theme,
    item: &crate::gui::GuiItemSlot,
    details: Option<&humanity_systems::inventory::ItemDef>,
    acts: &mut ItemCardActions,
) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        // What is eaten or drunk comes from the food data, the same source
        // the food system uses (2026-09-26); it used to be guessed from the
        // id and offered Drink on the water pump and empty bottles.
        let kind = humanity_systems::food::consume_kinds().get(&item.item_id).copied();
        let is_drink = kind == Some(true);
        let is_food = kind == Some(false);
        let is_seed = details.as_ref().map(|d| d.subcategory == "seed").unwrap_or(false)
            || item.item_id.starts_with("seed_");
        // A vehicle KIT (category vehicle / subcategory kit) deploys into the world
        // as a real Vehicle entity. The button is the trigger; VehicleSystem is the
        // authority (registry lookup + survival consume happen there).
        let is_vehicle_kit = details
            .as_ref()
            .map(|d| d.category == "vehicle" && d.subcategory == "kit")
            .unwrap_or(false);
        if is_vehicle_kit {
            if widgets::compact_button(ui, theme, t("inventory.act_deploy"), widgets::ButtonVariant::Primary) {
                acts.deploy = Some(item.item_id.clone());
            }
        } else if is_drink {
            if widgets::compact_button(ui, theme, t("inventory.act_drink"), widgets::ButtonVariant::Primary) {
                acts.drink = Some(item.item_id.clone());
            }
        } else if is_food {
            if widgets::compact_button(ui, theme, t("inventory.act_eat"), widgets::ButtonVariant::Primary) {
                acts.eat = Some(item.item_id.clone());
            }
        } else if is_seed {
            if widgets::compact_button(ui, theme, t("inventory.act_plant"), widgets::ButtonVariant::Primary) {
                acts.plant = Some(item.item_id.clone());
            }
        } else if humanity_systems::treatment::has_use(&item.item_id) {
            // Use (BUG-162): offered only for an item with a row in
            // data/medical/treatments.ron, which says what it does. It used
            // to show on every other item and discard its click.
            if widgets::compact_button(ui, theme, t("inventory.act_use"), widgets::ButtonVariant::Primary) {
                acts.use_item = Some(item.item_id.clone());
            }
        }
        if widgets::compact_button(ui, theme, t("inventory.act_equip"), widgets::ButtonVariant::Secondary) {
            acts.equip = true;
        }
        if widgets::compact_button(ui, theme, t("inventory.act_drop"), widgets::ButtonVariant::Secondary) {
            acts.drop = true;
        }
    });
}

/// One asteroid as a clickable CARD: swatch by class + name, its kind of rock and size, how much is
/// left and how far it is, and a "Mine" hint. Returns true when clicked (to open its mining modal).
fn asteroid_card(ui: &mut egui::Ui, theme: &Theme, ast: &GuiAsteroid) -> bool {
    let inner = Frame::NONE
        .fill(theme.bg_card())
        .corner_radius(CornerRadius::same(theme.border_radius_lg as u8))
        .stroke(Stroke::new(1.0_f32, theme.border()))
        .inner_margin(Vec2::new(10.0, 8.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
                ui.painter().circle_filled(r.center(), 5.0, widgets::swatch_color(&ast.class));
                ui.add(egui::Label::new(RichText::new(&ast.name).strong().color(theme.text_primary()).size(theme.font_size_small)).wrap());
            });
            ui.label(
                RichText::new(tf("inventory.asteroid_kind", &[("kind", &t_dyn(&ast.words)), ("across", &format!("{:.0}", ast.diameter_m))]))
                    .size(theme.font_size_small)
                    .color(theme.text_muted()),
            );
            ui.label(
                RichText::new(tf("inventory.asteroid_left", &[("left", &rock_words(ast.rock_t)), ("km", &format!("{:.0}", ast.distance))]))
                    .size(theme.font_size_small)
                    .color(theme.text_secondary()),
            );
            ui.label(RichText::new(t("inventory.asteroid_mine")).size(theme.font_size_small).color(theme.accent()));
        });
    let resp = inner.response.interact(egui::Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

/// Which asteroid's mining modal is open.
#[derive(Default)]
struct MiningEditState {
    open: Option<String>,
}

fn with_mining_edit<R>(f: impl FnOnce(&mut MiningEditState) -> R) -> R {
    thread_local! {
        static S: RefCell<MiningEditState> = RefCell::new(MiningEditState::default());
    }
    S.with(|s| f(&mut s.borrow_mut()))
}

#[cfg(test)]
pub(crate) fn test_open_mining_edit(asteroid_id: &str) {
    with_mining_edit(|m| m.open = Some(asteroid_id.to_string()));
}

#[cfg(test)]
pub(crate) fn test_close_mining_edit() {
    with_mining_edit(|m| m.open = None);
}

/// Test hook: select a placed-pool item by index, so the snapshot harness can render
/// the inspect + "Move to" transfer card (otherwise opened by a click).
#[cfg(test)]
pub(crate) fn test_select_placed(idx: usize) {
    with_placed_sel(|s| *s = Some(idx));
}

/// Test hook: clear the placed selection so a later snapshot on the shared thread is
/// not polluted by a leftover selection.
#[cfg(test)]
pub(crate) fn test_clear_placed() {
    with_placed_sel(|s| *s = None);
}

#[cfg(test)]
thread_local! {
    /// Container-header rects recorded during a draw, keyed by container path, so the
    /// headless INTERACTION harness can locate a header to click (egui has no
    /// query-widget-by-content API; we record the rect at layout time).
    static RECORDED_HEADER_RECTS: RefCell<std::collections::HashMap<String, egui::Rect>> =
        RefCell::new(std::collections::HashMap::new());
    /// Paths whose header registered a click on the most recent draw (debug/assert hook).
    static RECORDED_HEADER_CLICKS: RefCell<std::collections::HashSet<String>> =
        RefCell::new(std::collections::HashSet::new());
}

/// Test hook: did the container header at `path` register a click on the last draw?
#[cfg(test)]
pub(crate) fn test_header_was_clicked(path: &str) -> bool {
    RECORDED_HEADER_CLICKS.with(|r| r.borrow().contains(path))
}

/// Test hook: every container path whose header has registered a click on this thread, sorted,
/// so a test can say WHICH header took a click that missed its target (BUG-412).
#[cfg(test)]
pub(crate) fn test_clicked_headers() -> Vec<String> {
    let mut v: Vec<String> = RECORDED_HEADER_CLICKS.with(|r| r.borrow().iter().cloned().collect());
    v.sort();
    v
}

/// Test hook: the recorded clickable rect of the container header at `path` (the
/// inventory renderer's path scheme, e.g. "1" for the second top-level place). `None`
/// if that container was not laid out this frame (collapsed ancestor / scrolled off).
#[cfg(test)]
pub(crate) fn test_recorded_header_rect(path: &str) -> Option<egui::Rect> {
    RECORDED_HEADER_RECTS.with(|r| r.borrow().get(path).copied())
}

/// Test hook: clear recorded header rects before a fresh interaction run.
#[cfg(test)]
pub(crate) fn test_clear_recorded_rects() {
    RECORDED_HEADER_RECTS.with(|r| r.borrow_mut().clear());
}

/// Test hook: render just the mining map (the snapshot harness can't reliably reach
/// it deep in the inventory due to shared egui collapse state).
#[cfg(test)]
pub(crate) fn draw_mining_map_for_test(
    ui: &mut egui::Ui,
    theme: &Theme,
    asteroids: &[GuiAsteroid],
    drones: &[GuiDrone],
) {
    draw_mining_map(ui, theme, asteroids, drones);
}

/// The per-asteroid mining modal: how much rock is there, what a load of it comes apart into at the
/// refinery, and Launch to send the drone for one.
fn mining_modal(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let Some(ast_id) = with_mining_edit(|m| m.open.clone()) else {
        return;
    };
    let Some(ast) = state.homes.asteroids.iter().find(|a| a.id == ast_id).cloned() else {
        with_mining_edit(|m| m.open = None);
        return;
    };
    let drone_active = state.homes.drone_active;
    let mut launch = false;
    let mut cancel = false;
    let modal = egui::Modal::new(egui::Id::unique(("mining_edit", &ast_id)))
        .frame(egui::Frame::window(&ctx.global_style()).fill(theme.bg_card()))
        .show(ctx, |ui| {
            ui.set_min_width(440.0);
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(12.0), egui::Sense::hover());
                ui.painter().circle_filled(r.center(), 6.0, widgets::swatch_color(&ast.class));
                ui.label(RichText::new(&ast.name).size(theme.font_size_heading).strong().color(theme.text_primary()));
            });
            ui.label(
                RichText::new(tf("inventory.asteroid_kind", &[("kind", &t_dyn(&ast.words)), ("across", &format!("{:.0}", ast.diameter_m))]))
                    .color(theme.text_secondary())
                    .size(theme.font_size_small),
            );
            ui.label(
                RichText::new(tf("inventory.asteroid_left", &[("left", &rock_words(ast.rock_t)), ("km", &format!("{:.0}", ast.distance))]))
                    .color(theme.text_secondary())
                    .size(theme.font_size_small),
            );
            ui.separator();
            ui.label(
                RichText::new(tf("inventory.load_brings", &[("load", &humanity_core::amount::mass_words(f64::from(ast.load_g)))]))
                    .color(theme.text_primary())
                    .size(theme.font_size_small),
            );
            load_table(ui, theme, &state.prefs.item_registry, &ast);
            ui.add_space(theme.spacing_sm);
            // Standing order (economy automation, v0.663): with this checked, the
            // drone re-launches the same trip automatically after every delivery
            // until the asteroid runs out or the box is unchecked.
            ui.checkbox(
                &mut state.homes.auto_mine_enabled,
                RichText::new(t("inventory.keep_mining"))
                    .size(theme.font_size_small)
                    .color(theme.text_secondary()),
            );
            ui.add_space(theme.spacing_xs);
            // Its running costs (first-hour audit S5): a drone due for its service
            // cannot be launched, and one without a trip's charge says when it can.
            let worn = state.homes.drone_readout.as_ref().is_some_and(|r| r.wear_trips >= r.service_trips && r.service_trips > 0.0);
            ui.horizontal(|ui| {
                ui.add_enabled_ui(!drone_active && !worn, |ui| {
                    if widgets::primary_button(ui, theme, t("inventory.launch_drone")) {
                        launch = true;
                    }
                });
                if widgets::secondary_button(ui, theme, t("common.cancel")) {
                    cancel = true;
                }
                if drone_active {
                    ui.label(RichText::new(t("inventory.drone_already_out")).size(theme.font_size_small).color(theme.text_muted()));
                }
            });
            if let Some(r) = state.homes.drone_readout.as_ref().filter(|_| !drone_active) {
                let note = if worn {
                    Some(t("inventory.drone_service_due").to_string())
                } else if r.pack_wh < r.trip_wh - 1e-3 {
                    let when = r.ready_in_s.map(humanity_systems::mining::duration_words);
                    Some(match (r.realistic, when) {
                        (false, Some(w)) => tf("inventory.drone_charging_in", &[("when", &w)]),
                        (false, None) => t("inventory.drone_charging").to_string(),
                        (true, Some(w)) => tf("inventory.drone_charging_keep", &[("when", &w)]),
                        (true, None) => t("inventory.drone_no_power").to_string(),
                    })
                } else {
                    None
                };
                if let Some(note) = note {
                    ui.label(RichText::new(note).size(theme.font_size_small).color(theme.text_muted()));
                }
            }
        });
    if launch {
        // Through the one judge (companion play rung 2, engine/home_acts.rs), with Keep mining as
        // the box reads; the trip is remembered so ticking the box later keeps mining it.
        state.homes.last_drone_order = Some(ast_id.clone());
        let act = humanity_systems::home_actions::Act::DroneTrip { target: ast_id, keep: state.homes.auto_mine_enabled };
        state.homes.home_acts.send(crate::gui::home_acts::Surface::Mining, act, None);
    }
    if launch || cancel || modal.should_close() {
        with_mining_edit(|m| m.open = None);
    }
}

/// The Mining section's drone rows: the active drone (one per player) as an
/// aligned EXPANDABLE row (v0.414): Stage | status | progress bar in the title
/// row; expand for the rock on board. Its own
/// function so the row is tested without the whole page.
///
/// While Keep mining is on the row carries a Stop button (first-hour audit
/// 2026-10-04, Friction 5): the drone then relaunches after every delivery,
/// so it is never home, the asteroid cards above ignore clicks while a drone
/// is out, and the Keep mining box lived only in the asteroid's window, which
/// only Maps could open. Stop turns Keep mining off (the main loop clears the
/// standing order); the trip in the air still brings its rock home.
///
/// Its running costs (first-hour audit S5, 2026-10-12, systems::mining): with
/// the drone's data loaded, the docked drone has a row too, with the energy a
/// trip takes from the home, its battery, the wear left before its service
/// and what the service takes, a Repair button, and why it cannot take off
/// when it cannot; a drone in flight shows the same three under its row.
pub(crate) fn draw_drone_rows(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, tree_force: Option<bool>) {
    // The judge's last refusal of a Launch or Keep mining from here (companion play rung 2).
    crate::gui::home_acts::draw_refusal(ui, theme, state, crate::gui::home_acts::Surface::Mining);
    if state.homes.drones.is_empty() {
        draw_docked_drone(ui, theme, state);
        draw_share(ui, theme, state);
        return;
    }
    let keep_mining = state.homes.auto_mine_enabled;
    let mut stop = false;
    for (di, drone) in state.homes.drones.iter().enumerate() {
        let km = format!("{:.0}", drone.distance);
        let status = match drone.phase.as_str() {
            "Outbound" => tf("inventory.drone_row_outbound", &[("km", &km)]),
            "Mining" => tf("inventory.drone_row_mining", &[("km", &km)]),
            "Returning" => tf("inventory.drone_row_returning", &[("km", &km)]),
            _ => tf("inventory.drone_row_delivering", &[("km", &km)]),
        };
        let target_name = state
            .homes.asteroids
            .iter()
            .find(|a| a.id == drone.target)
            .map(|a| a.name.clone())
            .unwrap_or_else(|| drone.target.clone());
        widgets::expandable_row(
            ui,
            ("mining_drone", di),
            false,
            tree_force,
            |ui| {
                ui.label(RichText::new(tf("inventory.drone_to", &[("name", &target_name)])).size(theme.font_size_small).strong().color(theme.text_primary()));
                ui.label(RichText::new(status).size(theme.font_size_small).color(theme.text_secondary()));
                ui.add(egui::ProgressBar::new(drone.phase_progress.clamp(0.0, 1.0)).fill(theme.accent()).desired_width(theme.status_bar_width).desired_height(theme.status_bar_height));
                if keep_mining && widgets::compact_button(ui, theme, t("your_home.keep_mining_stop"), widgets::ButtonVariant::Secondary) {
                    stop = true;
                }
            },
            |ui| {
                ui.horizontal(|ui| {
                    widgets::row_cell(ui, theme.cell_name_width, |ui| {
                        ui.label(RichText::new(t("inventory.drone_cargo")).size(theme.font_size_small).color(theme.text_muted()));
                    });
                    ui.label(RichText::new(tf("inventory.drone_cargo_rock", &[("n", &humanity_core::amount::mass_words(f64::from(drone.cargo_total)))])).size(theme.font_size_small).color(theme.text_secondary()));
                });
            },
        );
        // What happens when this trip is home, said under the row.
        let next = if keep_mining {
            t("inventory.drone_next_again")
        } else {
            t("inventory.drone_next_docks")
        };
        ui.label(RichText::new(next).size(theme.font_size_small).color(theme.text_muted()));
        if let Some(r) = &state.homes.drone_readout {
            drone_cost_rows(ui, theme, r);
        }
    }
    draw_share(ui, theme, state);
    if stop {
        state.homes.auto_mine_enabled = false;
    }
}

/// The drone's running costs, as rows: the energy a trip takes, the wear left before
/// its service and what the service takes (first-hour audit S5).
fn drone_cost_rows(ui: &mut egui::Ui, theme: &Theme, r: &humanity_systems::mining::DroneReadout) {
    use humanity_systems::mining::kwh;
    widgets::detail_row(ui, theme, t("inventory.drone_each_trip"), &tf("inventory.drone_trip_power", &[("kwh", &kwh(r.trip_wh))]));
    widgets::detail_row(
        ui,
        theme,
        t("inventory.drone_wear_left"),
        &tn("inventory.drone_wear_trips", r.trips_left as i64, &[("pct", &format!("{:.0}", r.wear_left() * 100.0))]),
    );
    let parts: Vec<String> = r
        .service_parts
        .iter()
        .map(|p| tf("inventory.drone_service_part", &[("need", &humanity_core::amount::badge(&p.id, p.need)), ("name", &p.name), ("have", &humanity_core::amount::amount(&p.id, p.have))]))
        .collect();
    widgets::detail_row(ui, theme, t("inventory.drone_service_takes"), &parts.join(t("common.list_separator")));
}

/// Which craft flies, where the file has more than one (data/mining/drones.ron): a button for each, and
/// for one the home has not built yet what brings it into service. Returns what was asked.
fn draw_craft(ui: &mut egui::Ui, theme: &Theme, r: &humanity_systems::mining::DroneReadout) -> Option<humanity_systems::mining::DroneRequest> {
    use humanity_systems::mining::DroneRequest;
    let mut req = None;
    if r.craft.len() > 1 {
        ui.horizontal_wrapped(|ui| {
            for c in &r.craft {
                let pressed = match (c.flies, c.owned, c.built) {
                    (true, ..) => widgets::Button::primary(&c.name).hint("mining.craft.fly_hint").show(ui, theme),
                    (_, true, _) => widgets::Button::secondary(&c.name).hint("mining.craft.fly_hint").show(ui, theme),
                    (_, _, true) => widgets::Button::secondary(&c.name).hint("mining.craft.new_hint").show(ui, theme),
                    _ => widgets::Button::secondary(&c.name).hint("mining.craft.build_hint").show(ui, theme),
                };
                if pressed && !c.flies {
                    req = Some(DroneRequest::Fly(c.id.clone()));
                }
            }
        });
    }
    if let Some(about) = &r.about {
        ui.label(RichText::new(about).size(theme.font_size_small).color(theme.text_secondary()));
    }
    req
}

/// The home's share of the ship's hauler (`systems::hauler`): which rock it asks for, and when the next load
/// comes. Nothing without the hauler's data.
fn draw_share(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    use humanity_systems::mining::DroneRequest;
    let Some(s) = state.homes.drone_readout.as_ref().and_then(|r| r.share.clone()) else { return };
    ui.add_space(theme.spacing_sm);
    ui.label(RichText::new(t("mining.share.title")).size(theme.font_size_small).strong().color(theme.text_primary()));
    let style = |chosen: bool| if chosen { widgets::ButtonVariant::Primary } else { widgets::ButtonVariant::Secondary };
    let mut picked = None;
    ui.horizontal_wrapped(|ui| {
        for (id, name, chosen) in &s.kinds {
            if widgets::Button::new(name).variant(style(*chosen)).hint("mining.share.rock_hint").show(ui, theme) && !chosen {
                picked = Some(DroneRequest::Share(Some(id.clone())));
            }
        }
        let none = s.kinds.iter().all(|(_, _, c)| !c);
        if widgets::Button::new(t("mining.share.none")).variant(style(none)).hint("mining.share.none_hint").show(ui, theme) && !none {
            picked = Some(DroneRequest::Share(None));
        }
    });
    if picked.is_some() {
        state.acting.pending_drone_request = picked;
    }
    ui.add(egui::Label::new(RichText::new(&s.line).size(theme.font_size_small).color(theme.text_muted())).wrap());
}

/// The docked drone's row (first-hour audit S5): its battery and what the dock is
/// doing, the energy a trip takes, its wear, what its service takes, Repair, and a
/// Launch waiting for the battery with its Cancel. Nothing without the drone's data.
fn draw_docked_drone(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    use humanity_systems::mining::{kwh, DroneRequest};
    let Some(r) = state.homes.drone_readout.clone() else { return };
    let mut req: Option<DroneRequest> = draw_craft(ui, theme, &r);
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t("inventory.drone_at_dock")).size(theme.font_size_small).strong().color(theme.text_primary()));
        ui.label(
            RichText::new(tf("inventory.drone_battery", &[("have", &kwh(r.pack_wh)), ("full", &kwh(r.pack_capacity_wh))]))
                .size(theme.font_size_small)
                .color(theme.text_secondary()),
        );
        let fill = if r.pack_capacity_wh > 0.0 { (r.pack_wh / r.pack_capacity_wh).clamp(0.0, 1.0) } else { 0.0 };
        ui.add(egui::ProgressBar::new(fill).fill(theme.accent()).desired_width(theme.status_bar_width).desired_height(theme.status_bar_height));
        if r.wear_trips > 0.0 {
            ui.add_enabled_ui(r.can_service, |ui| {
                if widgets::compact_button(ui, theme, t("inventory.drone_repair"), widgets::ButtonVariant::Secondary) {
                    req = Some(DroneRequest::Repair);
                }
            });
        }
        if r.held_target.is_some() && widgets::compact_button(ui, theme, t("inventory.drone_cancel_launch"), widgets::ButtonVariant::Secondary) {
            req = Some(DroneRequest::CancelHeld);
        }
    });
    ui.label(RichText::new(&r.power_line).size(theme.font_size_small).color(theme.text_muted()));
    if let Some(target) = &r.held_target {
        ui.label(
            RichText::new(tf("inventory.drone_waiting", &[("target", &target)]))
                .size(theme.font_size_small)
                .color(theme.text_secondary()),
        );
    }
    if let Some(why) = &r.blocked {
        ui.label(RichText::new(why).size(theme.font_size_small).color(theme.warning()));
    }
    drone_cost_rows(ui, theme, &r);
    if r.wear_trips > 0.0 && !r.can_service {
        ui.label(
            RichText::new(t("inventory.drone_repair_note"))
                .size(theme.font_size_small)
                .color(theme.text_muted()),
        );
    }
    if req.is_some() {
        state.acting.pending_drone_request = req;
    }
}

/// When the drone ends Keep mining by itself (a trip came back empty, or its
/// asteroid is gone: `systems::mining`), the box is unticked to match, so the
/// next trip is not quietly a standing order again. `store_has_order`: the
/// standing order is still set after this frame's systems tick. The drone
/// ended it exactly when the box is ticked and was last frame too, a trip has
/// been launched (ticking the box re-arms the order from that trip, so a box
/// ticked with one in hand always has an order), and the order is gone. A box
/// ticked before any launch waits for the launch. Called by the main loop
/// after the systems tick.
pub(crate) fn sync_keep_mining(state: &mut GuiState, store_has_order: bool) {
    if state.homes.auto_mine_enabled && state.homes.prev_auto_mine_enabled && !store_has_order && state.homes.last_drone_order.is_some() {
        state.homes.auto_mine_enabled = false;
        state.homes.prev_auto_mine_enabled = false;
    }
}

/// A drone's phase (`DronePhase`'s own name, as frame_mirrors_world.rs copies it) as the word the
/// mining map shows.
fn drone_phase_word(phase: &str) -> String {
    match phase {
        "Outbound" => t("inventory.drone_phase_outbound").to_string(),
        "Mining" => t("inventory.drone_phase_mining").to_string(),
        "Returning" => t("inventory.drone_phase_returning").to_string(),
        other => other.to_lowercase(),
    }
}

/// A small top-down MINING MAP: home at the centre, each asteroid a dot at its (x, z)
/// position (labelled with name + distance), and the active drone a dot travelling
/// along the line to its target — so you can watch the drone go off to mine and come
/// back. All colours are theme tokens / data-seeded swatches.
fn draw_mining_map(ui: &mut egui::Ui, theme: &Theme, asteroids: &[GuiAsteroid], drones: &[GuiDrone]) {
    let h = 200.0;
    let w = ui.available_width().min(560.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), egui::Sense::hover());
    // Cut to the map: in a narrow column a label near its edge would otherwise run on into the
    // next column (the column's scroll area does not cut sideways).
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, CornerRadius::same(6), theme.bg_card());
    painter.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0_f32, theme.border()), egui::StrokeKind::Inside);
    let center = rect.center();
    let max_d = asteroids.iter().map(|a| a.distance).fold(1.0f32, f32::max);
    let margin = 48.0;
    let scale = ((rect.width().min(rect.height()) / 2.0 - margin) / max_d).max(0.01);
    let proj = |p: [f32; 3]| egui::pos2(center.x + p[0] * scale, center.y + p[2] * scale);
    let font = egui::FontId::proportional(theme.font_size_small);
    // Active routes first (under the dots): home -> the drone's target asteroid, drawn
    // in accent so the journey reads at a glance (the operator wanted to SEE the drone
    // going off to mine).
    for d in drones {
        if let Some(ta) = asteroids.iter().find(|a| a.id == d.target) {
            painter.line_segment([center, proj(ta.position)], Stroke::new(1.5_f32, theme.accent()));
        }
    }
    // Asteroids (labels to the right of their dot, or to its left where the right has no room).
    for a in asteroids {
        let sp = proj(a.position);
        painter.circle_filled(sp, 4.0, widgets::swatch_color(&a.class));
        let label = painter.layout_no_wrap(format!("{} · {:.0}km", a.name, a.distance), font.clone(), theme.text_secondary()); // i18n-exempt: its name and its distance in km
        let size = label.size();
        let x = if sp.x + 8.0 + size.x <= rect.right() - 4.0 { sp.x + 8.0 } else { sp.x - 8.0 - size.x };
        painter.galley(egui::pos2(x, sp.y - size.y / 2.0), label, theme.text_secondary());
    }
    // Home at the centre. Label sits to the LEFT so it never collides with an outbound
    // drone (which heads right toward the asteroids).
    painter.circle_filled(center, 5.0, theme.accent());
    painter.text(center + Vec2::new(-8.0, 0.0), egui::Align2::RIGHT_CENTER, t("home.title"), font.clone(), theme.text_muted());
    // The drone(s), mid-journey. Skip drawing when parked at home (the Home dot already
    // marks that spot); otherwise label ABOVE the dot with its phase + cargo so its
    // status reads without overlapping the home or asteroid labels.
    for d in drones {
        let dp = proj(d.pos);
        if dp.distance(center) < 4.0 {
            continue;
        }
        painter.circle_filled(dp, 4.0, theme.warning());
        let label = if d.cargo_total > 0 {
            tf("inventory.map_drone_ore", &[("phase", &drone_phase_word(&d.phase)), ("n", &humanity_core::amount::mass_words(f64::from(d.cargo_total)))])
        } else {
            tf("inventory.map_drone", &[("phase", &drone_phase_word(&d.phase))])
        };
        painter.text(dp + Vec2::new(0.0, -8.0), egui::Align2::CENTER_BOTTOM, label, font.clone(), theme.warning());
    }
}

/// What the Garden section's buttons asked for this frame, applied to GuiState after the panel
/// closes (the section only reads GuiState while it draws). Moved out of `draw`'s locals
/// 2026-10-31 with the section itself.
#[derive(Default)]
pub(crate) struct GardenActions {
    water_crop: Option<u64>,
    harvest_crop: Option<u64>,
    /// Plant a whole tower (v0.386): (tower id, plant ids) to spawn as crops.
    plant_tower: Option<(String, Vec<String>)>,
    /// Plant a bed/tray/field grow area (v0.738 grain loop): (machine id, plant id, unit count).
    plant_bed: Option<(String, String, u32)>,
    /// Bulk harvest (v0.739): every mature crop's bits from a group's "Harvest N ready" button.
    harvest_many: Option<Vec<u64>>,
    pest_control: Option<(String, String)>,
    /// Hoe / Mulch (farming::weeds).
    weed: Option<(String, String)>,
    /// Soil pH amendment (farming::soil_ph): (area, amendment id).
    soil_ph: Option<(String, String)>,
    /// Hand-pollinate an area, or introduce a colony in a hive (farming::pollination).
    pollinate: Option<humanity_systems::farming::pollination::Request>,
    /// Clear a ripe picked plant from its plot (farming::picking).
    clear_crop: Option<u64>,
    fertilize_crop: Option<u64>,
}

/// The Garden section's body, under its collapsible title (moved out of `draw` 2026-10-31, so a
/// headless test can draw it alone in a scroll area of its own: inventory_garden_tests.rs).
/// Numbered SLOT tiles per tower, bed or field; click a slot to expand its card. (Its "Dev:" seed
/// and grow buttons moved to the Cheats page on 2026-12-11: Stock seeds and Grow all.)
pub(crate) fn draw_garden_section(
    ui: &mut egui::Ui,
    theme: &Theme,
    state: &GuiState,
    tree_force: Option<bool>,
    tree_default_open: bool,
    act: &mut GardenActions,
) {
    // The section's own draw (cpu.garden.page, 2026-10-30): measured on a wall screen.
    let _garden_draw = humanity_core::frame_costs::stage("cpu.garden.page");
    // Grow-area overview: EVERY growing machine in the home's garden
    // (towers, beds, racks, tanks, fields) and how many of each, as tiles,
    // so the section shows the whole garden at a glance, not just the two
    // plantable tower designs. Data-driven from data/machines/home.ron.
    let areas = state.homes.garden_areas.clone();
    if !areas.is_empty() {
        let total: u32 = areas.iter().map(|a| a.count).sum();
        // The Home page's food total, computed from the crops (one figure, one source).
        let grown = state.homes.home_machines.as_ref().map_or(0.0, |h| h.grown_kcal_per_day());
        ui.label(
            RichText::new(tf("inventory.garden_total", &[("areas", &total), ("kinds", &areas.len()), ("kcal", &format!("{grown:.0}"))]))
                .size(theme.font_size_small)
                .color(theme.text_muted()),
        );
        // The home's own air and its loops (2026-09-26, ship life
        // support): the air the whole garden breathes into, and the
        // day's carbon, oxygen and water between it and the tanks.
        for (line, level) in &state.homes.garden_pests.home_air {
            let col = match level { 2 => theme.danger(), 1 => theme.warning(), _ => theme.text_secondary() };
            ui.label(RichText::new(line).size(theme.font_size_small).color(col));
        }
        ui.add_space(theme.spacing_xs);
        // As many tiles across as fit at AREA_TILE_LEAST points each, four at most: a card of Your
        // home's Your things on a 1280 window holds two, his TV's four. A fixed four in a column about 400
        // points wide made 90-point tiles whose names ran into the next column (2026-12-19).
        let gcols = cards_per_row(ui, AREA_TILE_LEAST, 1).min(4);
        ui.columns(gcols, |cols| {
            for (i, a) in areas.iter().enumerate() {
                let c = &mut cols[i % gcols];
                if garden_area_tile(c, theme, a) {
                    let mid = a.machine_id.clone();
                    with_garden_edit(|s| s.open = Some(mid));
                }
                c.add_space(theme.spacing_sm);
            }
        });
        ui.add_space(theme.spacing_sm);
        ui.label(
            RichText::new(t("inventory.garden_tower_designs"))
                .strong()
                .color(theme.text_secondary()),
        );
        ui.add_space(theme.spacing_xs);
    }
    // Garden as an aligned TABLE grouped by tower (operator 2026-06-08:
    // rows/columns spreadsheet design, not a tree+detail). One collapsible
    // group per tower (a Plant button in its body), each a compact egui::Grid
    // with fixed columns; the growth bar is capped at theme.status_bar_width.
    // Seed-planted crops fall under "Other crops".
    if state.build.tower_configs.is_empty() && state.homes.crops.is_empty() {
        ui.label(
            RichText::new(t("inventory.garden_none"))
                .color(theme.text_muted()),
        );
    } else {
        // Group order: one per configured tower, then "Other crops" if any
        // seed-planted (tower-less) crops exist.
        let mut groups: Vec<(Option<String>, String)> = state
            .build.tower_configs
            .iter()
            .map(|t| (Some(t.id.clone()), t.name.clone()))
            .collect();
        // Non-tower grow areas (beds, trays, fields — v0.738 grain
        // loop) get their own groups: crops planted there carry the
        // MACHINE id as their grow-area tag, so the same filter works.
        for a in &state.homes.garden_areas {
            if a.machine_id.starts_with("aeroponic_tower") {
                continue;
            }
            groups.push((Some(a.machine_id.clone()), a.label.clone()));
        }
        // Every crop sorted into its group in ONE pass (2026-10-30, sim-frame-cost.md S1b): each
        // group used to walk every crop, 91 groups times 1,981 crops a frame in the showcase.
        // With the small fast hasher, and a crop next to one of its own group's (the usual order:
        // a tower's crops are planted together) joins it without hashing at all (2026-10-31: this
        // pass runs for every crop every frame, on screen or not).
        let mut by_group: std::collections::HashMap<Option<&str>, Vec<&crate::gui::GuiCrop>, widgets::offscreen::KeyBuild> =
            std::collections::HashMap::default();
        {
            let mut run: Vec<&crate::gui::GuiCrop> = Vec::new();
            let mut run_tid: Option<&str> = None;
            for c in &state.homes.crops {
                let tid = c.tower_id.as_deref();
                if !run.is_empty() && tid != run_tid {
                    by_group.entry(run_tid).or_default().append(&mut run);
                }
                run_tid = tid;
                run.push(c);
            }
            if !run.is_empty() {
                by_group.entry(run_tid).or_default().append(&mut run);
            }
        }
        // Crops planted into a specific machine (the showcase
        // garden: "ntower_3", "grain_field_1") get one group per
        // machine (2026-09-25; they were invisible before).
        {
            let known: Vec<String> = groups.iter().filter_map(|(g, _)| g.clone()).collect();
            // Crops' areas, each once (the groups above hold every crop's area; 2026-10-31, this
            // list held one entry per crop and sorted them all every frame), and an emptied bed
            // that still carries weeds or mulch (farming::weeds), so it can be hoed before sowing.
            let mut crop_areas: Vec<&str> = by_group
                .keys()
                .filter_map(|k| *k)
                .chain(state.homes.garden_pests.weeds.iter().map(|w| w.area.as_str()))
                // And an emptied bed with a row cover still on, so it can come off.
                .chain(state.homes.garden_pests.covers.iter().map(|c| c.area.as_str()))
                .collect();
            crop_areas.sort_unstable();
            crop_areas.dedup();
            let type_of: std::collections::HashMap<String, String> = state
                .homes.home_machines
                .as_ref()
                .map(|h| machine_types_of(h, &crop_areas))
                .unwrap_or_default();
            for (id, title) in crate::gui::machine_crop_groups(&crop_areas, &known, &type_of, &state.homes.garden_areas) {
                groups.push((Some(id), title));
            }
        }
        if by_group.contains_key(&None) {
            groups.push((None, t("inventory.garden_other_crops").to_string()));
        }
        // Each grow area's rows, looked up by area once a frame (2026-10-31): every group searched
        // every list, and copied what it found, every frame. The first row for an area wins, as
        // the search did.
        let pests_by_area = rows_by_area(&state.homes.garden_pests.areas, |a| a.area.as_str());
        let pollinate_by_area = rows_by_area(&state.homes.garden_pests.pollinate_areas, |a| a.area.as_str());
        let air_by_area = rows_by_area(&state.homes.garden_pests.air, |a| a.0.as_str());
        let weeds_by_area = rows_by_area(&state.homes.garden_pests.weeds, |w| w.area.as_str());
        let covers_by_area = rows_by_area(&state.homes.garden_pests.covers, |c| c.area.as_str());
        let ph_amendments = &state.homes.garden_pests.ph_amendments;
        // Each crop's wait and water in words (farming::outlook, 2026-10-12), read from the
        // one map by entity (it was copied per group, every crop's outlook every frame).
        let outlook_here = &state.homes.garden_pests.outlook;
        // ── LAY OUT ONLY WHAT IS ON SCREEN (2026-10-31, gui/widgets/offscreen.rs) ──
        // The section laid out every slot tile of every open group on every draw: about 2,000
        // tiles in the showcase (cpu.garden.page, 5.4 to 6.5 ms a draw), and a farm five times the
        // size would have cost five times as much to look at. Now a group, or a row of tiles in an
        // open group, that lies wholly outside the view takes the space it took the last time it
        // was laid out instead of being laid out again, so the scroll bar and everything below
        // stay exactly where they were. Each remembered size is kept under a key of everything
        // that decides it, worked out below every frame: a changed word on a tile, a group opened
        // or closed, a different width, text size or font lays it out again the same frame. With
        // the Dev page's "Turn off all reuse" nothing is skipped and nothing is remembered.
        //
        // The part of every key the whole section shares: its text sizes and spacing, the screen
        // width and the section's own width, which the tile grid and the title rows wrap by (in
        // Play the column's width also follows the layout, not the screen alone).
        let section_key = widgets::offscreen::style_key(
            ui,
            &[theme.font_size_small, theme.font_size_body, theme.font_size_heading],
            &[theme.spacing_xs, theme.spacing_sm, theme.compact_button_height, ui.ctx().content_rect().width(), ui.available_width()],
        );
        // And the language the section's words are in: the same line wraps differently in another.
        let section_key = {
            use std::hash::Hasher;
            let mut h = widgets::offscreen::KeyHasher::default();
            h.write_u64(section_key);
            h.write(humanity_core::i18n::language().as_bytes());
            h.finish()
        };
        // Each slot tile's key, and the crop in each slot of a tower or bed, for the group being
        // drawn (kept between groups so they are allocated once a frame, not once a group).
        let mut slot_keys: Vec<u64> = Vec::new();
        let mut slot_crops: Vec<Option<&crate::gui::GuiCrop>> = Vec::new();
        for (gi, (tid, title)) in groups.iter().enumerate() {
            // The group's crops, borrowed (2026-10-31: the list was copied for every group every frame).
            let crops: &[&crate::gui::GuiCrop] = by_group.get(&tid.as_deref()).map_or(&[], |v| v.as_slice());
            // The group's counts in ONE pass over its crops (2026-10-31): mature; ready to pick for
            // the bulk harvest (v0.739: mature and not dead, their entity bits gathered when its
            // button is clicked); picked plants between picks (farming::picking: bearing, not
            // ready, so counted apart); and the pH range of its soil units for the Lime / Sulfur
            // row (none for towers, which hold theirs): how many, lowest, highest.
            let (mut ready, mut ready_n, mut bearing) = (0usize, 0usize, 0usize);
            let (mut ph_units, mut ph_lo, mut ph_hi) = (0usize, f32::INFINITY, f32::NEG_INFINITY);
            for c in crops {
                ready += c.mature as usize;
                ready_n += (c.mature && !c.dead) as usize;
                bearing += (!c.dead && !c.mature && c.picking.bearing_next_in.is_some()) as usize;
                if let Some(ph) = c.ph.filter(|_| !c.dead && !c.ph_held && c.tower_slot.is_some()) {
                    ph_units += 1;
                    ph_lo = ph_lo.min(ph);
                    ph_hi = ph_hi.max(ph);
                }
            }
            // The tower's CONFIG (None for the "Other crops" group, which
            // holds loose seed-planted crops with no fixed-slot design).
            let cfg = tid
                .as_ref()
                .and_then(|id| state.build.tower_configs.iter().find(|t| &t.id == id));
            // Bed/tray/field group data (v0.738 grain loop): the grow
            // area's crop (edit-modal Crop field if typed, else the
            // medium's default_crop) and its unit count. None for tower
            // groups, "Other crops", and media with no plantable crop.
            let bed: Option<(String, String, u32)> = if cfg.is_none() {
                tid.as_ref().and_then(|mid| {
                    state
                        .homes.garden_areas
                        .iter()
                        .find(|a| &a.machine_id == mid)
                        .and_then(|a| {
                            let typed = with_garden_edit(|s| {
                                s.configs
                                    .get(mid)
                                    .map(|c| c.crop.trim().to_lowercase())
                            })
                            .filter(|c| !c.is_empty());
                            let crop = typed.or_else(|| {
                                state
                                    .homes.grow_media
                                    .iter()
                                    .find(|m| m.matches(mid))
                                    .and_then(|m| m.default_crop.clone())
                            });
                            // One crop per plot of every machine (grow_media `plots`).
                            let plots = state.homes.grow_media.iter().find(|m| m.matches(mid)).map_or(1, |m| m.plots.max(1));
                            crop.map(|c| (mid.clone(), c, a.count.max(1) * plots))
                        })
                })
            } else {
                None
            };
            // How many slots the design plans: one per planting slot, counted EXACTLY as the
            // farming handler assigns tower_slot, or one per UNIT of a bed, all the same crop
            // (v0.738), so unplanted units still render. Each slot's (plant id, role, note) is
            // read by index when it is drawn (`garden_slot_spec`; 2026-10-31, this was a list of
            // three copied Strings per slot, built for every group every frame).
            let planned_slots: usize = match (&bed, cfg) {
                (Some((_, _, count)), _) => *count as usize,
                (None, Some(t)) => t.plantings.iter().map(|p| p.slots.max(1) as usize).sum(),
                (None, None) => 0,
            };
            // Slot rows to render: the design's planned slots for a real
            // tower or bed, else one row per loose crop ("Other crops").
            let by_slot = cfg.is_some() || bed.is_some();
            let slot_count = if by_slot { planned_slots } else { crops.len() };
            // The title row's counts and subtitle, worded only when the row is drawn (2026-10-31:
            // they were formatted for every group every frame, on screen or not; the group's key
            // hashes the numbers and names they are made from).
            let count_txt = || {
                if slot_count == 0 {
                    t("inventory.garden_no_slots").to_string()
                } else if crops.is_empty() {
                    tn("inventory.garden_slots_unplanted", slot_count as i64, &[])
                } else if bearing > 0 {
                    // Picked plants between picks (farming::picking): bearing,
                    // not ready, so counted apart from the ready ones.
                    tn("inventory.garden_slots_bearing", slot_count as i64, &[("ready", &ready), ("crops", &crops.len()), ("bearing", &bearing)])
                } else {
                    tn("inventory.garden_slots_ready", slot_count as i64, &[("ready", &ready), ("crops", &crops.len())])
                }
            };
            // Make/model/version subtitle for the tower title row (operator
            // 2026-06-08: "aeroponic tower make model version"). Data-driven.
            let subtitle = || {
                cfg.map(|t| {
                    let mut parts: Vec<String> = Vec::new();
                    if !t.make.is_empty() {
                        parts.push(t.make.clone());
                    }
                    if !t.model.is_empty() {
                        parts.push(t.model.clone());
                    }
                    if !t.version.is_empty() {
                        parts.push(format!("v{}", t.version));
                    }
                    parts.join(" ")
                })
                .unwrap_or_default()
            };
            let planted_label = if crops.is_empty() { t("inventory.garden_plant_tower") } else { t("inventory.garden_plant_again") };
            let area_tag: &str = tid.as_deref().unwrap_or("");
            let pests_here = pests_by_area.get(area_tag).copied();
            let pollinate_here = pollinate_by_area.get(area_tag).copied();
            let air_here = air_by_area.get(area_tag).copied();
            let weeds_here = weeds_by_area.get(area_tag).copied();
            let cover_here = covers_by_area.get(area_tag).copied();

            // ── Skip this group while it is off screen (see LAY OUT ONLY WHAT IS ON SCREEN). ──
            // Its open state (Collapse all / Expand all applied) and the slot whose card is open,
            // read the way the row itself reads them, before deciding.
            let grp_id = ui.make_persistent_id(("garden_grp", gi));
            let memo_id = grp_id.with("offscreen");
            let sel_id = egui::Id::unique(("garden_sel_slot", gi));
            let sel_before: Option<usize> = ui.data_mut(|d| d.get_temp::<Option<usize>>(sel_id)).flatten();
            let mut grp_state =
                egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), grp_id, tree_default_open);
            if let Some(open) = tree_force {
                grp_state.set_open(open);
            }
            let open = grp_state.is_open();
            let mut openness = grp_state.openness(ui.ctx());
            if openness > 0.0
                && openness < 1.0
                && widgets::offscreen::enabled()
                && ui.available_rect_before_wrap().top() > ui.clip_rect().bottom()
            {
                // Opening or closing wholly below the view (Collapse all, Expand all): nobody can
                // see the animation, so finish it now, and the group is laid out once, settled,
                // instead of once a frame while it animates.
                ui.ctx().animate_bool_with_time(grp_id, open, 0.0);
                openness = grp_state.openness(ui.ctx());
            }
            let settled = openness <= 0.0 || openness >= 1.0;
            // The crop in each slot, and each slot tile's key, when the group's body is drawn.
            slot_crops.clear();
            slot_keys.clear();
            if openness > 0.0 {
                if by_slot {
                    // The FIRST crop in each slot, as the tiles always showed.
                    slot_crops.resize(slot_count, None);
                    for c in crops {
                        if let Some(cell) = c.tower_slot.and_then(|t| slot_crops.get_mut(t as usize)) {
                            if cell.is_none() {
                                *cell = Some(*c);
                            }
                        }
                    }
                }
                for s in 0..slot_count {
                    let crop = if by_slot { slot_crops[s] } else { crops.get(s).copied() };
                    slot_keys.push(slot_tile_key(crop, outlook_here));
                }
            }
            // The group's key: everything that decides its size. None (never skipped, never
            // remembered) while it opens or closes, or while one of its slots' cards is open.
            let key = (settled && sel_before.is_none()).then(|| {
                use std::hash::Hasher;
                let mut h = widgets::offscreen::KeyHasher::default();
                h.write_u64(section_key);
                h.write(title.as_bytes());
                h.write(area_tag.as_bytes());
                // The title row: what its words are made from (`count_txt`, `subtitle`), and its
                // buttons (a button stands taller than words).
                for n in [slot_count, crops.len(), ready, bearing] {
                    h.write_usize(n);
                }
                if let Some(t) = cfg {
                    h.write(t.make.as_bytes());
                    h.write(t.model.as_bytes());
                    h.write(t.version.as_bytes());
                }
                h.write_u8(cfg.is_some() as u8);
                match &bed {
                    Some((_, crop, count)) => {
                        h.write(crop.as_bytes());
                        h.write_u32(*count);
                    }
                    None => h.write_u8(0),
                }
                h.write_u8((ready_n > 0) as u8);
                // Its body drawn or not (settled, so fully open or fully closed).
                let body_shown = openness >= 1.0;
                h.write_u8(body_shown as u8);
                if body_shown {
                    hash_area_lines(
                        &mut h,
                        (ph_units > 0).then_some((ph_lo, ph_hi)),
                        ph_amendments,
                        pollinate_here,
                        air_here,
                        weeds_here,
                        cover_here,
                        pests_here,
                    );
                    h.write_usize(slot_count);
                    for k in &slot_keys {
                        h.write_u64(*k);
                    }
                }
                h.finish()
            });
            if let Some(k) = key {
                if widgets::offscreen::skip_if_unseen(ui, memo_id, k) {
                    // Not drawn, but a Collapse all / Expand all still reaches it.
                    if tree_force.is_some() {
                        grp_state.store(ui.ctx());
                    }
                    continue;
                }
            }
            // Drawn. A click in it that changes its size this frame (its triangle, a slot tile
            // opening a card) means what was measured is not what the key describes: forgotten.
            let mut sel_changed = false;
            widgets::offscreen::measure(ui, memo_id, key, |ui| widgets::expandable_row_id(
                ui,
                grp_id,
                tree_default_open,
                tree_force,
                |ui| { ui.horizontal_wrapped(|ui| {
                    // Tower title row: name + make/model/version + ready
                    // count + the Plant button (widgets in the title row). It wraps: in Play's
                    // narrower columns the words and buttons are wider than the row (2026-12-19).
                    let (count_txt, subtitle) = (count_txt(), subtitle());
                    ui.label(RichText::new(title).strong().color(theme.accent()));
                    if !subtitle.is_empty() {
                        ui.label(RichText::new(format!("· {subtitle}")).size(theme.font_size_small).color(theme.text_muted()));
                    }
                    ui.label(RichText::new(format!("· {count_txt}")).size(theme.font_size_small).color(theme.text_secondary()));
                    if let Some(t) = cfg {
                        if widgets::compact_button(ui, theme, planted_label, widgets::ButtonVariant::Secondary) {
                            // The tower's plant ids, one per slot, gathered on the click.
                            let ids: Vec<String> = t
                                .plantings
                                .iter()
                                .flat_map(|p| std::iter::repeat(p.plant.clone()).take(p.slots.max(1) as usize))
                                .collect();
                            act.plant_tower = Some((t.id.clone(), ids));
                        }
                    }
                    // Bed/tray/field Plant button (v0.738 grain loop):
                    // sows the area's crop into every empty unit.
                    if let Some((mid, crop, count)) = &bed {
                        let label = tf("inventory.garden_plant_crop", &[("crop", crop), ("n", count)]);
                        if widgets::compact_button(ui, theme, &label, widgets::ButtonVariant::Secondary) {
                            act.plant_bed =
                                Some((mid.clone(), crop.clone(), *count));
                        }
                    }
                    // Bulk harvest (v0.739): the whole ready set in one
                    // click, no per-slot clicking.
                    if ready_n > 0 {
                        let label = tf("inventory.garden_harvest_ready", &[("n", &ready_n)]);
                        if widgets::compact_button(ui, theme, &label, widgets::ButtonVariant::Primary) {
                            act.harvest_many =
                                Some(crops.iter().filter(|c| c.mature && !c.dead).map(|c| c.entity_bits).collect());
                        }
                    }
                }); },
                |ui| {
                    // KEEP IN STEP: every line drawn here above the slot tiles is hashed by
                    // `hash_area_lines` for the group's offscreen key (its words decide its height).
                    // Soil pH here (2026-09-26, farming::soil_ph): the
                    // range over its units, and one button per amendment.
                    if ph_units > 0 && !ph_amendments.is_empty() {
                        let (lo, hi) = (ph_lo, ph_hi);
                        ui.horizontal_wrapped(|ui| {
                            let range = if hi - lo < 0.05 { tf("inventory.garden_soil_ph", &[("ph", &format!("{lo:.1}"))]) } else { tf("inventory.garden_soil_ph_range", &[("lo", &format!("{lo:.1}")), ("hi", &format!("{hi:.1}"))]) };
                            ui.label(RichText::new(range).size(theme.font_size_small).color(theme.text_secondary()));
                            for (id, label) in ph_amendments {
                                if widgets::compact_button(ui, theme, label, widgets::ButtonVariant::Secondary) {
                                    act.soil_ph = Some((area_tag.to_string(), id.clone()));
                                }
                            }
                        });
                    }
                    // Flowers waiting for a pollinator (2026-09-26,
                    // farming::pollination): indoors only a hand, bees or
                    // a device do it. Then the hives reaching this area,
                    // each with its colony and, when it has no working
                    // one, the button that introduces a bought colony.
                    if let Some(p) = &pollinate_here {
                        if !p.waiting.is_empty() {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(RichText::new(&p.waiting).size(theme.font_size_small).color(theme.warning()));
                                if widgets::compact_button(ui, theme, t("inventory.garden_hand_pollinate"), widgets::ButtonVariant::Secondary) {
                                    act.pollinate = Some(humanity_systems::farming::pollination::Request::Hand(area_tag.to_string()));
                                }
                            });
                        }
                        for h in &p.hives {
                            ui.horizontal_wrapped(|ui| {
                                let col = if h.needs_colony { theme.warning() } else { theme.text_secondary() };
                                ui.label(RichText::new(&h.line).size(theme.font_size_small).color(col));
                                if h.needs_colony && widgets::compact_button(ui, theme, t("inventory.garden_introduce_colony"), widgets::ButtonVariant::Secondary) {
                                    act.pollinate = Some(humanity_systems::farming::pollination::Request::Colony(h.id.clone()));
                                }
                            });
                        }
                    }
                    // The air here (2026-09-26, farming::humidity): its
                    // humidity and what the room's exhaust fans are
                    // doing, warmer as it nears the diseases' line.
                    if let Some((_, line, level)) = &air_here {
                        let col = match level { 2 => theme.danger(), 1 => theme.warning(), _ => theme.text_secondary() };
                        ui.label(RichText::new(line).size(theme.font_size_small).color(col));
                    }
                    // Weeds in this soil (2026-09-26, farming::weeds): cover, mulch,
                    // seed bank, and the controls in the order growers are taught.
                    if let Some(w) = &weeds_here {
                        ui.horizontal_wrapped(|ui| {
                            let col = if w.level >= 0.3 { theme.danger() } else if w.noticed { theme.warning() } else { theme.text_secondary() };
                            ui.label(RichText::new(&w.line).size(theme.font_size_small).color(col));
                            for (cid, cname, _note) in &w.controls {
                                if widgets::compact_button(ui, theme, cname, widgets::ButtonVariant::Secondary) {
                                    act.weed = Some((w.area.clone(), cid.clone()));
                                }
                            }
                        });
                    }
                    // Row cover here (2026-09-27, farming::pests): on or off,
                    // warned when a crop that needs bees flowers under it.
                    if let Some(cv) = &cover_here {
                        ui.horizontal_wrapped(|ui| {
                            let col = if cv.warn { theme.warning() } else { theme.text_secondary() };
                            ui.label(RichText::new(&cv.line).size(theme.font_size_small).color(col));
                            for (cid, cname, _note) in &cv.controls {
                                if widgets::compact_button(ui, theme, cname, widgets::ButtonVariant::Secondary) {
                                    act.pest_control = Some((cv.area.clone(), cid.clone()));
                                }
                            }
                        });
                    }
                    // Pests and diseases here (2026-09-26, farming::pests):
                    // each with its level and its controls, gentlest first (IPM).
                    if let Some(ap) = &pests_here {
                        for (name, level, controls) in &ap.pests {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    RichText::new(format!("{name} {:.0}%", level * 100.0))
                                        .size(theme.font_size_small)
                                        .color(if *level >= 0.3 { theme.danger() } else { theme.warning() }),
                                );
                                for (cid, cname, _note) in controls {
                                    if widgets::compact_button(ui, theme, cname, widgets::ButtonVariant::Secondary) {
                                        act.pest_control = Some((ap.area.clone(), cid.clone()));
                                    }
                                }
                            });
                        }
                        for (rname, days) in &ap.releases {
                            ui.label(
                                RichText::new(tf("inventory.garden_release_left", &[("name", rname), ("days", &format!("{days:.0}"))]))
                                    .size(theme.font_size_small)
                                    .color(theme.text_secondary()),
                            );
                        }
                    }
                    if slot_count == 0 {
                        ui.label(
                            RichText::new(t("inventory.garden_nothing_growing"))
                                .size(theme.font_size_small)
                                .color(theme.text_muted()),
                        );
                        return;
                    }
                    // SLOT TILE GRID (v0.739, operator field report 2:
                    // "scroll this list of slots and expand each one
                    // individually is tedious"). Every slot is a compact
                    // status tile; clicking one opens a SINGLE detail
                    // card below the grid. Replaces one expandable row
                    // per slot.
                    let mut sel: Option<usize> = ui
                        .data_mut(|d| d.get_temp::<Option<usize>>(sel_id))
                        .flatten();
                    // Chunked by what is left of this column and on screen, as the backpack's
                    // tiles are (cards_per_row says why).
                    const SLOT_TILE_W: f32 = 68.0;
                    let per_row = cards_per_row(ui, SLOT_TILE_W + 6.0, 2);
                    // Per-slot resolve, shared by the tiles and the card.
                    let slot_data = |s: usize| {
                        let spec = garden_slot_spec(&bed, cfg, s);
                        // The first crop in the slot, found once for the group above.
                        let crop: Option<&crate::gui::GuiCrop> = if by_slot {
                            slot_crops.get(s).copied().flatten()
                        } else {
                            crops.get(s).copied()
                        };
                        let plant_id = spec
                            .map(|sp| sp.0.to_string())
                            .or_else(|| crop.map(|c| c.name.clone()))
                            .unwrap_or_default();
                        let name = crop.map(|c| c.name.clone()).unwrap_or_else(|| {
                            if plant_id.is_empty() {
                                tf("inventory.garden_slot", &[("n", &(s + 1))])
                            } else {
                                // Not grown yet: no GuiCrop to read a name from.
                                crate::gui::names::plant(&state.prefs.plant_names, &plant_id)
                            }
                        });
                        (spec, crop, plant_id, name)
                    };
                    for r in 0..slot_count.div_ceil(per_row) {
                        let (first, end) = (r * per_row, ((r + 1) * per_row).min(slot_count));
                        // The row's key (see LAY OUT ONLY WHAT IS ON SCREEN): its tiles' own keys,
                        // how many tiles share a row, and which one is selected (its border is
                        // wider). A row wholly off screen takes its remembered height instead.
                        let row_key = slot_keys.get(first..end).map(|keys| {
                            use std::hash::Hasher;
                            let mut h = widgets::offscreen::KeyHasher::default();
                            h.write_u64(section_key);
                            h.write_usize(per_row);
                            for k in keys {
                                h.write_u64(*k);
                            }
                            h.write_usize(sel.filter(|s| (first..end).contains(s)).map_or(0, |s| s - first + 1));
                            h.finish()
                        });
                        widgets::offscreen::show(ui, grp_id.with(("row", r)), row_key, |ui| ui.horizontal(|ui| {
                            for s in first..end {
                                // The headless test counts the tiles laid out (inventory_garden_tests.rs).
                                #[cfg(test)]
                                garden_tests::note_tile(gi, s);
                                let (_, crop, plant_id, name) = slot_data(s);
                                // "ready" only when there is something to harvest;
                                // a picked plant between picks reads "bearing" and
                                // when its next pick comes (farming::picking).
                                let (status, scol) = match crop {
                                    Some(c) => {
                                        let word = humanity_systems::farming::picking::stage_word(c.dead, c.mature, &c.stage, &c.picking, false);
                                        let col = if c.dead { theme.danger() } else if c.mature { theme.accent() } else { theme.text_secondary() };
                                        (word, col)
                                    }
                                    None => (t("inventory.garden_slot_planned").to_string(), theme.text_muted()),
                                };
                                let selected = sel == Some(s);
                                let stroke = if selected {
                                    Stroke::new(2.0_f32, theme.accent())
                                } else {
                                    Stroke::new(1.0_f32, theme.border())
                                };
                                let inner = Frame::NONE
                                    .fill(theme.bg_card())
                                    .corner_radius(CornerRadius::same(theme.border_radius_lg as u8))
                                    .stroke(stroke)
                                    .inner_margin(Vec2::new(5.0, 5.0))
                                    .show(ui, |ui| {
                                        ui.set_width(SLOT_TILE_W - 10.0);
                                        ui.vertical_centered(|ui| {
                                            plant_picture(ui, theme, &plant_id, &name, 34.0);
                                            ui.label(
                                                RichText::new(status)
                                                    .size(theme.font_size_small)
                                                    .color(scol),
                                            );
                                            if let Some(c) = crop {
                                                ui.add(
                                                    egui::ProgressBar::new(c.progress.clamp(0.0, 1.0))
                                                        .fill(theme.accent())
                                                        .desired_width(SLOT_TILE_W - 16.0)
                                                        .desired_height(4.0),
                                                );
                                                // Its wait in real time, or that it needs water
                                                // (farming::outlook, 2026-10-12).
                                                if let Some(o) = outlook_here.get(&c.entity_bits).filter(|o| !o.tile.is_empty()) {
                                                    let col = if o.thirsty { theme.warning() } else { theme.text_muted() };
                                                    ui.label(RichText::new(&o.tile).size(theme.font_size_small).color(col));
                                                }
                                            }
                                        });
                                    });
                                // A plant between picks: the tile's short "next 1.5d"
                                // in full on hover.
                                let hover = match crop.filter(|c| !c.dead && !c.mature && c.picking.bearing_next_in.is_some()) {
                                    Some(c) => tf("inventory.garden_slot_stage", &[("n", &(s + 1)), ("name", &name), ("stage", &humanity_systems::farming::picking::stage_word(false, false, &c.stage, &c.picking, true))]),
                                    None => match crop.and_then(|c| outlook_here.get(&c.entity_bits)).filter(|o| !o.grown && !o.ripens.is_empty()) {
                                        // Its wait in full (farming::outlook, 2026-10-12).
                                        Some(o) => tf("inventory.garden_slot_ripe_in", &[("n", &(s + 1)), ("name", &name), ("when", &o.ripens)]),
                                        None => tf("inventory.garden_slot_name", &[("n", &(s + 1)), ("name", &name)]),
                                    },
                                };
                                let resp = inner
                                    .response
                                    .interact(egui::Sense::click())
                                    .on_hover_text(hover);
                                if resp.hovered() {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                }
                                if resp.clicked() {
                                    sel = if selected { None } else { Some(s) };
                                }
                            }
                        }));
                    }
                    ui.data_mut(|d| d.insert_temp(sel_id, sel));
                    sel_changed = sel != sel_before;
                    // THE CARD — one for the selected slot: colored tile +
                    // name + role + planting note + live details/actions.
                    if let Some(s) = sel.filter(|s| *s < slot_count) {
                        let (spec, crop, plant_id, name) = slot_data(s);
                        let role = spec.map(|sp| sp.1.to_string()).unwrap_or_default();
                        let note = spec.map(|sp| sp.2.to_string()).unwrap_or_default();
                        ui.add_space(theme.spacing_xs);
                        ui.horizontal_top(|ui| {
                            plant_picture(ui, theme, &plant_id, &name, 72.0);
                            ui.add_space(theme.spacing_sm);
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(tf("inventory.garden_name_slot", &[("n", &(s + 1)), ("name", &name)]))
                                        .size(theme.font_size_heading)
                                        .strong()
                                        .color(theme.accent()),
                                );
                                if !role.is_empty() {
                                    ui.label(
                                        RichText::new(&role)
                                            .size(theme.font_size_small)
                                            .italics()
                                            .color(theme.text_muted()),
                                    );
                                }
                                if !note.is_empty() {
                                    ui.label(
                                        RichText::new(&note)
                                            .color(theme.text_secondary()),
                                    );
                                }
                                ui.add_space(theme.spacing_xs);
                                match crop {
                                    Some(c) => {
                                        egui::Grid::new(("slot_card", gi, s))
                                            .spacing([10.0, 2.0])
                                            .show(ui, |ui| {
                                                let stat =
                                                    |ui: &mut egui::Ui,
                                                     k: &str,
                                                     v: String| {
                                                        ui.label(
                                                            RichText::new(k)
                                                                .size(theme.font_size_small)
                                                                .color(theme.text_muted()),
                                                        );
                                                        ui.label(
                                                            RichText::new(v)
                                                                .size(theme.font_size_small)
                                                                .color(theme.text_secondary()),
                                                        );
                                                        ui.end_row();
                                                    };
                                                let stage = humanity_systems::farming::picking::stage_word(c.dead, c.mature, &c.stage, &c.picking, true);
                                                stat(ui, t("inventory.crop_stage"), stage);
                                                stat(ui, t("inventory.crop_plants"), c.plants.to_string());
                                                stat(ui, t("inventory.crop_growth"), format!("{:.0}%", c.progress * 100.0));
                                                // Its wait and its water in plain words (2026-10-12,
                                                // first-hour audit F11, farming::outlook).
                                                if let Some(o) = outlook_here.get(&c.entity_bits) {
                                                    if !o.ripens.is_empty() && !o.grown {
                                                        stat(ui, t("inventory.crop_ripe_in"), o.ripens.clone());
                                                    }
                                                    if !o.water.is_empty() {
                                                        ui.label(RichText::new(t("inventory.crop_water")).size(theme.font_size_small).color(theme.text_muted()));
                                                        let col = if o.thirsty { theme.warning() } else { theme.text_secondary() };
                                                        ui.label(RichText::new(&o.water).size(theme.font_size_small).color(col));
                                                        ui.end_row();
                                                    }
                                                }
                                                // Grams in the unit against the season's need (2026-09-26).
                                                stat(ui, t("inventory.crop_soil_npk"), format!("{:.1} · {:.1} · {:.1} g", c.soil[0], c.soil[1], c.soil[2]));
                                                stat(ui, t("inventory.crop_season_needs"), format!("{:.1} · {:.1} · {:.1} g", c.need[0], c.need[1], c.need[2]));
                                                if let Some(n) = &c.short_of {
                                                    stat(ui, t("inventory.crop_short_of"), n.clone());
                                                }
                                                // What each kg of this harvest takes out of the soil.
                                                stat(ui, t("inventory.crop_each_kg"), format!("{:.1} · {:.1} · {:.1} g", c.n, c.p, c.k));
                                                stat(ui, t("inventory.crop_light"), c.light.clone());
                                                if !c.light_need.is_empty() {
                                                    stat(ui, t("inventory.crop_light_need"), c.light_need.clone());
                                                }
                                                // A field crop out of its season, and when it grows again (farming::season_word).
                                                if !c.season.is_empty() {
                                                    stat(ui, t("inventory.crop_season"), c.season.clone());
                                                }
                                                // The unit's pH against the crop's window (farming::soil_ph).
                                                if let Some(ph) = c.ph {
                                                    let (k, v) = if c.ph_held {
                                                        (t("inventory.crop_solution_ph"), tf("inventory.crop_ph_held", &[("ph", &format!("{ph:.1}"))]))
                                                    } else {
                                                        (
                                                            t("gameplay.soil_ph"),
                                                            tf(
                                                                "inventory.crop_ph_best",
                                                                &[("ph", &format!("{ph:.1}")), ("lo", &format!("{:.1}", c.ph_window[0])), ("hi", &format!("{:.1}", c.ph_window[1]))],
                                                            ),
                                                        )
                                                    };
                                                    stat(ui, k, v);
                                                    if c.ph_cap < 99.5 {
                                                        stat(ui, t("inventory.crop_ph_cap"), format!("{:.0}%", c.ph_cap));
                                                    }
                                                }
                                                if !c.pollination.is_empty() {
                                                    stat(ui, t("gameplay.pollination"), c.pollination.clone());
                                                }
                                                // Picked over a season (farming::picking).
                                                if !c.picking.is_empty() {
                                                    stat(ui, t("gameplay.picking"), c.picking.card.clone());
                                                }
                                                // The air it grows in against its window (farming::humidity).
                                                if !c.humidity.is_empty() {
                                                    stat(ui, t("your_home.humidity"), c.humidity.clone());
                                                }
                                                if !c.weeds.is_empty() {
                                                    stat(ui, t("inventory.crop_weeds"), c.weeds.clone()); // farming::weeds
                                                }
                                                stat(ui, t("inventory.crop_water_day"), format!("{:.1} L", c.water_per_day));
                                                stat(ui, t("inventory.crop_temp_window"), format!("{:.0}-{:.0} °C", c.temp_min, c.temp_max));
                                                stat(ui, t("inventory.crop_reservoir"), format!("{:.0}%", c.water * 100.0));
                                                stat(ui, t("inventory.health"), format!("{:.0}%", c.health));
                                                // What the harvest will be scaled by (2026-09-26).
                                                stat(ui, t("inventory.crop_season_health"), format!("{:.0}%", c.season_health * 100.0));
                                                // What the harvest basket keeps toward the next whole
                                                // item of its produce (2026-11-21, farming/basket.rs).
                                                if !c.kept.is_empty() {
                                                    ui.label(
                                                        RichText::new(t("inventory.garden_kept_label"))
                                                            .size(theme.font_size_small)
                                                            .color(theme.text_muted()),
                                                    )
                                                    .hint("inventory.garden_kept_hint");
                                                    ui.label(
                                                        RichText::new(&c.kept)
                                                            .size(theme.font_size_small)
                                                            .color(theme.text_secondary()),
                                                    )
                                                    .hint("inventory.garden_kept_hint");
                                                    ui.end_row();
                                                }
                                            });
                                        ui.add_space(theme.spacing_xs);
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 4.0;
                                            if c.mature && widgets::compact_button(ui, theme, t("inventory.act_harvest"), widgets::ButtonVariant::Primary) {
                                                act.harvest_crop = Some(c.entity_bits);
                                            }
                                            if !c.dead && widgets::compact_button(ui, theme, t("inventory.act_water"), widgets::ButtonVariant::Secondary) {
                                                act.water_crop = Some(c.entity_bits);
                                            }
                                            if !c.dead && widgets::compact_button(ui, theme, t("inventory.act_fertilize"), widgets::ButtonVariant::Secondary) {
                                                act.fertilize_crop = Some(c.entity_bits);
                                            }
                                            // A ripe picked plant can be pulled early to free its plot.
                                            if !c.dead && c.progress >= 1.0 && !c.picking.is_empty() && widgets::compact_button(ui, theme, t("inventory.act_clear"), widgets::ButtonVariant::Secondary) {
                                                act.clear_crop = Some(c.entity_bits);
                                            }
                                        });
                                    }
                                    None => {
                                        ui.label(
                                            RichText::new(t("inventory.garden_slot_empty"))
                                                .size(theme.font_size_small)
                                                .color(theme.text_muted()),
                                        );
                                    }
                                }
                            });
                        });
                        ui.add_space(theme.spacing_xs);
                    }
                },
            ));
            let opened_or_closed = egui::collapsing_header::CollapsingState::load(ui.ctx(), grp_id)
                .is_some_and(|s| s.is_open() != open);
            if sel_changed || opened_or_closed {
                widgets::offscreen::forget(ui, memo_id);
            }
        }
    }
}

/// One planned slot's (plant id, role, note) for the Garden section, by index (2026-10-31): a bed
/// plans one slot per unit, all its crop; a tower design one per planting slot, counted EXACTLY as
/// the farming handler assigns `tower_slot` (`slots.max(1)` each, in order). None past the plan,
/// and for a group with neither ("Other crops", a machine group).
fn garden_slot_spec<'a>(
    bed: &'a Option<(String, String, u32)>,
    cfg: Option<&'a crate::gui::TowerConfig>,
    s: usize,
) -> Option<(&'a str, &'a str, &'a str)> {
    if let Some((_, crop, count)) = bed {
        return (s < *count as usize).then_some((crop.as_str(), "", ""));
    }
    let mut first = 0usize;
    for p in &cfg?.plantings {
        let n = p.slots.max(1) as usize;
        if s < first + n {
            return Some((p.plant.as_str(), p.role.as_str(), p.note.as_str()));
        }
        first += n;
    }
    None
}

/// A slot tile's key for skipping it off screen (2026-10-31, gui/widgets/offscreen.rs): what
/// decides its height. A tile is a fixed width, so its height is its lines: the word under its
/// square (one line, or two for a plant between picks, "bearing / next 1.5d", or more where a long
/// growth stage wraps), the growth bar when a crop is in the slot, and the line under the bar when
/// its outlook has one ("needs water", "45 days"). KEEP IN STEP with the tile drawn in
/// `draw_garden_section`: a line added there and not hashed here keeps a stale height.
fn slot_tile_key(
    crop: Option<&crate::gui::GuiCrop>,
    outlook: &std::collections::HashMap<u64, humanity_systems::farming::outlook::CropOutlook, widgets::offscreen::KeyBuild>,
) -> u64 {
    use std::hash::Hasher;
    match crop {
        None => {
            let mut h = widgets::offscreen::KeyHasher::default();
            h.write_u8(0);
            h.finish()
        }
        // Worked out with the row (engine/garden_mirror.rs, 2026-10-31): the row is built again
        // whenever anything it shows changes, and its key with it.
        Some(c) if c.tile_key != 0 => c.tile_key,
        Some(c) => crop_tile_key(c, outlook.get(&c.entity_bits).map_or("", |o| o.tile.as_str())),
    }
}

/// A crop's slot tile key (`slot_tile_key`), from its row and its outlook's tile line: the Garden
/// page's data works it out when it builds the row (`GuiCrop::tile_key`, 2026-10-31), and the page
/// for a row made by hand. Never 0, which means "not worked out".
pub(crate) fn crop_tile_key(c: &crate::gui::GuiCrop, outlook_tile: &str) -> u64 {
    use std::hash::Hasher;
    let mut h = widgets::offscreen::KeyHasher::default();
    h.write_u8(1);
    // The very word the tile prints, hashed without building it.
    let _ = humanity_systems::farming::picking::write_stage_word(&mut h, c.dead, c.mature, &c.stage, &c.picking, false);
    if outlook_tile.is_empty() {
        h.write_u8(0);
    } else {
        h.write(outlook_tile.as_bytes());
    }
    h.finish().max(1)
}

/// The lines above a group's slot tiles, hashed for the group's offscreen key (2026-10-31): each
/// wraps at the panel's width, so its words decide the group's height. Each is hashed as it is
/// printed (the pH to one decimal, a pest's level to a whole percent, a release's days whole), so
/// a number creeping between frames re-lays the group out only when what it shows changes. KEEP IN
/// STEP with the lines `draw_garden_section` draws in a group's body.
#[allow(clippy::too_many_arguments)]
fn hash_area_lines(
    h: &mut widgets::offscreen::KeyHasher,
    ph: Option<(f32, f32)>,
    ph_amendments: &[(String, String)],
    pollinate: Option<&humanity_systems::farming::pollination::AreaRow>,
    air: Option<&(String, String, u8)>,
    weeds: Option<&humanity_systems::farming::weeds::WeedAreaRow>,
    cover: Option<&humanity_systems::farming::pests::CoverRow>,
    pests: Option<&crate::gui::GuiAreaPests>,
) {
    use std::fmt::Write as _;
    use std::hash::Hasher;
    // A marker per line, so two different sets of lines never run together into one.
    match ph.filter(|_| !ph_amendments.is_empty()) {
        Some((lo, hi)) => {
            h.write_u8(1);
            let _ = write!(h, "{lo:.1} {hi:.1} {}", hi - lo < 0.05);
            for (_, label) in ph_amendments {
                h.write(label.as_bytes());
            }
        }
        None => h.write_u8(0),
    }
    match pollinate {
        Some(p) => {
            h.write_u8(2);
            h.write(p.waiting.as_bytes());
            for hive in &p.hives {
                h.write(hive.line.as_bytes());
                h.write_u8(hive.needs_colony as u8);
            }
        }
        None => h.write_u8(0),
    }
    match air {
        Some((_, line, _)) => {
            h.write_u8(3);
            h.write(line.as_bytes());
        }
        None => h.write_u8(0),
    }
    match weeds {
        Some(w) => {
            h.write_u8(4);
            h.write(w.line.as_bytes());
            for (_, name, _) in &w.controls {
                h.write(name.as_bytes());
            }
        }
        None => h.write_u8(0),
    }
    match cover {
        Some(cv) => {
            h.write_u8(5);
            h.write(cv.line.as_bytes());
            for (_, name, _) in &cv.controls {
                h.write(name.as_bytes());
            }
        }
        None => h.write_u8(0),
    }
    match pests {
        Some(ap) => {
            h.write_u8(6);
            for (name, level, controls) in &ap.pests {
                let _ = write!(h, "{name} {:.0}", level * 100.0);
                for (_, cname, _) in controls {
                    h.write(cname.as_bytes());
                }
            }
            for (rname, days) in &ap.releases {
                let _ = write!(h, "{rname} {days:.0}");
            }
        }
        None => h.write_u8(0),
    }
}

/// The rows of one of the Garden's per-area lists by area, the first row for an area winning (as a
/// search from the front finds it). Built once a frame (2026-10-31) in place of a search per group.
fn rows_by_area<'a, T>(
    rows: &'a [T],
    area: impl Fn(&'a T) -> &'a str,
) -> std::collections::HashMap<&'a str, &'a T, widgets::offscreen::KeyBuild> {
    let mut by_area = std::collections::HashMap::with_capacity_and_hasher(rows.len(), Default::default());
    for row in rows {
        by_area.entry(area(row)).or_insert(row);
    }
    by_area
}

/// The machine type of each placed machine named in `ids`, the way `MachineHome::all_instances`
/// names them (each array cell "<prefix>_<n>"), and as its map would hold them (a later entry
/// with the same id wins), without copying every machine in the home: the Garden section built
/// that whole list every frame just to title its groups (2026-10-31).
/// (Your home titles its grow areas through this too, the way the Garden does: pages/your_home.rs.)
pub(crate) fn machine_types_of(home: &humanity_ship::machines::MachineHome, ids: &[&str]) -> std::collections::HashMap<String, String> {
    let wanted: std::collections::HashSet<&str> = ids.iter().copied().collect();
    let mut out = std::collections::HashMap::new();
    for inst in &home.instances {
        if wanted.contains(inst.id.as_str()) {
            out.insert(inst.id.clone(), inst.machine.clone());
        }
    }
    for arr in &home.arrays {
        let cells = arr.rows as usize * arr.cols as usize;
        for id in ids {
            let cell = id
                .strip_prefix(arr.id_prefix.as_str())
                .and_then(|rest| rest.strip_prefix('_'))
                .and_then(|n| n.parse::<usize>().ok().filter(|i| i.to_string() == n));
            if cell.is_some_and(|i| i < cells) {
                out.insert(id.to_string(), arr.machine.clone());
            }
        }
    }
    // A screen wall's cells (in-world screens rung 3): a handful of screens, each named
    // "<prefix>_<page>", only those the wall really made (a page it refused makes none).
    if !home.screen_walls.is_empty() {
        for cell in humanity_ship::machines::screen_walls::expand(&home.screen_walls, &home.instances, &home.catalog).0 {
            if wanted.contains(cell.id.as_str()) {
                out.insert(cell.id, cell.machine);
            }
        }
    }
    out
}

/// What Play does before it draws the inventory's sections (pages/avatar.rs): the equipment slots
/// filled from `data/inventory/equipment_slots.json`, and the asteroid's mining window the Maps
/// page asked for.
pub(crate) fn before(state: &mut GuiState) {
    // Populate equipped slots from the loaded
    // `data/inventory/equipment_slots.json` (lazily: guards against the GUI
    // rendering before lib.rs has wired the loaded data into GuiState).
    with_state(|ps| {
        if ps.equipped.is_empty() && !state.prefs.equipment_slots.is_empty() {
            ps.equipped = state.prefs.equipment_slots.iter()
                .map(|(id, _)| (id.clone(), None))
                .collect();
        }
    });
    // Maps page jump (unified map slice 2): open the clicked asteroid's mining modal as the page
    // draws.
    if let Some(ast_id) = state.acting.pending_open_mining_modal.take() {
        with_mining_edit(|m| m.open = Some(ast_id));
    }
}

/// What the sections asked for this frame (the item card's quick actions, the garden's, Summon
/// and Follow, a short rest, composting), applied to GuiState once Play's panel is drawn (the card
/// only borrows an inventory snapshot, never GuiState mid-render); then the windows a section opens
/// (a grow area's, an asteroid's), drawn over the page.
pub(crate) fn after(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, acts: Acts) {
    // Apply the inline item card's quick action (set under the selected item row,
    // inside the panel) to GuiState now that the panel — and the snapshot-borrowing
    // card closure — are done. Drop puts it down in the world; Equip fills the first free
    // equipment slot; Eat/Drink/Plant bridge into the Food/Farming systems.
    if acts.item.drop {
        if let Some(idx) = state.acting.selected_slot {
            // The whole stack is put down in front of the person, for anybody to have (engine/giving.rs).
            if let Some(Some(i)) = state.world.inventory_items.get(idx) {
                let goods = humanity_systems::giving::Goods { item: i.item_id.clone(), qty: i.quantity, wear: i.wear, quality: i.quality, age_s: 0.0 };
                state.world.giving.ask = Some(crate::gui::areas::world::PutDownAsk { from: crate::gui::areas::world::Source::Pack(goods), to: None });
                state.acting.selected_slot = None;
            }
        }
    }
    if acts.item.equip {
        // v0.750 (ladder rung 8): equipping is REAL — the frame bridge
        // validates the item's slot against equipment.csv, MOVES it out of
        // the pack into the ECS Outfit, and swaps back anything worn there.
        if let Some(idx) = state.acting.selected_slot {
            if let Some(Some(item)) = state.world.inventory_items.get(idx) {
                state.acting.pending_equip = Some(item.item_id.clone());
            }
        }
    }
    if let Some(item_id) = acts.item.eat {
        state.acting.pending_consume_item = Some(item_id);
    }
    if let Some(item_id) = acts.item.drink {
        state.acting.pending_drink_item = Some(item_id);
    }
    if let Some(item_id) = acts.item.use_item {
        state.acting.pending_use_item = Some(item_id);
    }
    if let Some(seed_id) = acts.item.plant {
        state.acting.pending_plant_seed = Some(seed_id);
    }
    if let Some(kit_id) = acts.item.deploy {
        state.acting.pending_deploy_kit = Some(kit_id);
    }
    if let Some(bits) = acts.summon_vehicle {
        state.acting.pending_summon_vehicle = Some(bits);
    }
    if let Some(bits) = acts.follow_vehicle {
        state.acting.pending_follow_vehicle = Some(bits);
    }

    // Apply the Garden actions (set inside the central panel) to GuiState; the main
    // loop bridges these into FarmingSystem's command channels before the next tick.
    if let Some(ids) = acts.garden.plant_tower {
        state.acting.pending_plant_tower = Some(ids);
    }
    if let Some(req) = acts.garden.plant_bed {
        state.acting.pending_plant_bed = Some(req);
    }
    if let Some(bits) = acts.garden.water_crop {
        state.acting.pending_water_crop = Some(bits);
    }
    if let Some(bits) = acts.garden.harvest_crop {
        state.acting.pending_harvest_crop = Some(bits);
    }
    if let Some(bits) = acts.garden.harvest_many {
        state.acting.pending_harvest_many = bits;
    }
    if let Some(c) = acts.garden.pest_control {
        state.homes.garden_pests.pending = Some(c);
    }
    if let Some(c) = acts.garden.weed {
        state.homes.garden_pests.weed_pending = Some(c);
    }
    if let Some(c) = acts.garden.soil_ph {
        state.homes.garden_pests.ph_pending = Some(c);
    }
    if let Some(req) = acts.garden.pollinate {
        state.homes.garden_pests.pollinate_pending = Some(req);
    }
    if let Some(bits) = acts.garden.clear_crop {
        state.homes.garden_pests.clear_pending = Some(bits);
    }
    // (The drone is launched in the per-asteroid mining modal, which
    // sends the trip to the one judge, `GuiState.homes.home_acts`, companion play rung 2.)
    // Bridge the Short rest button to FoodSystem (a ten-minute nap).
    if acts.rest {
        state.acting.pending_rest = true;
    }
    // Bridge Compost (FoodSystem) + Fertilize (FarmingSystem).
    if acts.compost {
        state.acting.pending_compost = true;
    }
    if let Some(bits) = acts.garden.fertilize_crop {
        state.acting.pending_fertilize_crop = Some(bits);
    }

    // Per-medium grow-area edit modal — shown at ctx level (a floating window) when
    // a Garden tile was clicked. Rendered after the panel so it overlays everything.
    garden_edit_modal(ctx, theme, state);
    // Publish this frame's water + nutrient sliders to the sim (after the modal edits).
    snapshot_garden_sim(state);
    // Per-asteroid mining modal (clicked a Mining card) — also at ctx level.
    mining_modal(ctx, theme, state);
}

// (garden_tree_nodes + crop_leaf removed in v0.402 — the garden is an aligned
// TABLE now, not a tree, so the tree-node builders are no longer needed.)

// detail_row moved to crate::gui::widgets::detail_row

#[cfg(test)]
#[path = "inventory_card_tests.rs"]
mod card_tests;

#[cfg(test)]
#[path = "inventory_garden_tests.rs"]
mod garden_tests;

/// How many Garden slot tiles were laid out since the last call (test builds only): the Garden
/// snapshot prints it per frame, so its log shows the rows off screen were skipped.
#[cfg(test)]
pub(crate) fn test_take_tiles_laid_out() -> usize {
    garden_tests::take_tiles().0
}

#[cfg(test)]
mod drone_row_tests {
    use super::*;
    use crate::gui::screen_surface::find_text_in_shapes;

    fn ctx_and_theme() -> (egui::Context, Theme) {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        (ctx, theme)
    }

    /// One headless frame of the drone rows in a plain panel, with `events`.
    fn frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
        let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1000.0, 400.0));
        let input = egui::RawInput { screen_rect: Some(screen), events, ..Default::default() };
        ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw_drone_rows(ui, theme, state, None)));
        })
    }

    fn click(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, text: &str) {
        let out = frame(ctx, theme, state, Vec::new());
        let pos = find_text_in_shapes(&out.shapes, text).unwrap_or_else(|| panic!("{text} is drawn")).rect.center();
        let m = egui::Modifiers::default();
        frame(ctx, theme, state, vec![egui::Event::PointerMoved(pos)]);
        frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
        frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
    }

    fn flying(state: &mut GuiState) {
        state.homes.asteroids = vec![GuiAsteroid {
            id: "m12".into(),
            name: "Asteroid M-12".into(),
            class: "M".into(),
            words: "mining.rock.metallic".into(),
            diameter_m: 100.0,
            rock_t: 2.21e6,
            load_g: 85_000,
            load_makes: vec![("iron_beads_g".into(), 77_010.0)],
            position: [60.0, 12.0, -30.0],
            distance: 68.1,
        }];
        state.homes.drones = vec![GuiDrone {
            phase: "Outbound".into(),
            cargo_total: 0,
            phase_progress: 0.4,
            target: "m12".into(),
            distance: 68.1,
            pos: [24.0, 4.8, -12.0],
        }];
    }

    /// THE DRONE'S ROW HAS A STOP BUTTON while Keep mining is on (first-hour
    /// audit 2026-10-04, Friction 5): with a standing order the drone is
    /// never home, the asteroid cards ignore clicks while a drone is out, and
    /// the Keep mining box was reachable only through Maps. Stop turns Keep
    /// mining off (the main loop then clears the standing order), the trip in
    /// the air still brings its rock home, and the row says so. Without Keep
    /// mining there is nothing to stop and no button.
    ///
    /// Seen red 2026-10-04 on the code before the button: "Stop is drawn".
    #[test]
    fn the_drone_row_stops_keep_mining() {
        let (ctx, theme) = ctx_and_theme();
        let mut gs = GuiState::default();
        flying(&mut gs);
        gs.homes.auto_mine_enabled = true;
        gs.homes.prev_auto_mine_enabled = true;
        click(&ctx, &theme, &mut gs, "Stop");
        assert!(!gs.homes.auto_mine_enabled, "Stop turns Keep mining off");
        let out = frame(&ctx, &theme, &mut gs, Vec::new());
        assert!(find_text_in_shapes(&out.shapes, "Stop").is_none(), "nothing left to stop");
        assert!(find_text_in_shapes(&out.shapes, "brings this load home").is_some(), "the row says the trip in the air still comes home");
    }

    /// THE DOCKED DRONE HAS A ROW WITH ITS RUNNING COSTS (first-hour audit S5,
    /// 2026-10-12): the energy a trip takes from the home, its battery and why
    /// it cannot take off, the wear left before its service and what the
    /// service takes, and a Repair button that hands the request on. Without
    /// the drone's data (it flies free) there is no such row.
    ///
    /// Seen red 2026-10-12 with `draw_docked_drone` returning at once: "the
    /// energy a trip takes is drawn".
    #[test]
    fn the_docked_drone_row_shows_its_costs_and_repairs() {
        use humanity_systems::mining::{Craft, DroneReadout, DroneRequest, ServicePart};
        let (ctx, theme) = ctx_and_theme();
        let mut gs = GuiState::default();
        let out = frame(&ctx, &theme, &mut gs, Vec::new());
        assert!(find_text_in_shapes(&out.shapes, "Drone at its dock").is_none(), "no data, no row");
        gs.homes.drone_readout = Some(DroneReadout {
            realistic: true,
            docked: true,
            trip_wh: 4264.0,
            pack_wh: 1200.0,
            pack_capacity_wh: 4264.0,
            ready_in_s: None,
            power_line: "Not charging: the home has no power to spare.".into(),
            wear_trips: 37.0,
            service_trips: 100.0,
            trips_left: 63,
            service_parts: vec![
                ServicePart { id: "carbon_fiber_sheet_0".into(), name: "Carbon Fiber Sheet".into(), need: 2, have: 3 },
                ServicePart { id: "rubber_pellets_g".into(), name: "Rubber Pellets".into(), need: 1000, have: 1000 },
            ],
            can_service: true,
            held_target: None,
            blocked: Some("It holds 1.2 kWh of the 4.3 kWh a trip needs.".into()),
            craft: vec![
                Craft { id: "drone".into(), name: "Drone".into(), flies: true, owned: true, built: false },
                Craft { id: "tug".into(), name: "Mining tug".into(), flies: false, owned: false, built: true },
            ],
            about: None,
            share: Some(humanity_systems::hauler::Shown {
                kinds: vec![("stony".into(), "Stony rock".into(), false), ("metallic".into(), "Metallic rock".into(), true)],
                line: "10 t of Metallic rock is yours on every load.".into(),
            }),
        });
        let out = frame(&ctx, &theme, &mut gs, Vec::new());
        for text in [
            "4.3 kWh from the home's power",
            "charge 1.2 kWh of 4.3 kWh",
            "Not charging: the home has no power to spare",
            "It holds 1.2 kWh",
            "63%: 63 trips to its next service",
            "Carbon Fiber Sheet x2 (you have 3), Rubber Pellets 1 kg (you have 1 kg)",
        ] {
            assert!(find_text_in_shapes(&out.shapes, text).is_some(), "the energy a trip takes is drawn: {text}");
        }
        click(&ctx, &theme, &mut gs, "Repair");
        assert_eq!(gs.acting.pending_drone_request, Some(DroneRequest::Repair), "Repair is handed on");
        click(&ctx, &theme, &mut gs, "Mining tug");
        assert_eq!(gs.acting.pending_drone_request, Some(DroneRequest::Fly("tug".into())), "and so is which craft flies");
        assert!(find_text_in_shapes(&out.shapes, "10 t of Metallic rock is yours").is_some(), "the share of the ship's hauler is drawn");
        for (press, rock) in [("Stony rock", Some("stony".to_string())), ("No share", None)] {
            click(&ctx, &theme, &mut gs, press);
            assert_eq!(gs.acting.pending_drone_request, Some(DroneRequest::Share(rock)), "{press} asks for it");
        }
    }

    /// The box follows an order the drone ended by itself (an empty trip, or
    /// its asteroid gone), and only that: a box ticked before any launch, or
    /// one whose order is still set, stays ticked.
    ///
    /// Seen red 2026-10-04 with `sync_keep_mining` doing nothing: "the box is
    /// unticked when the drone ended the order".
    #[test]
    fn keep_mining_unticks_when_the_drone_ends_the_order() {
        let order = Some("m12".to_string());
        let mut gs = GuiState::default();
        gs.homes.auto_mine_enabled = true;
        gs.homes.prev_auto_mine_enabled = true;
        gs.homes.last_drone_order = order.clone();
        sync_keep_mining(&mut gs, true);
        assert!(gs.homes.auto_mine_enabled, "an order still set keeps the box ticked");
        sync_keep_mining(&mut gs, false);
        assert!(!gs.homes.auto_mine_enabled && !gs.homes.prev_auto_mine_enabled, "the box is unticked when the drone ended the order");

        let mut fresh = GuiState::default();
        fresh.homes.auto_mine_enabled = true;
        fresh.homes.prev_auto_mine_enabled = true;
        sync_keep_mining(&mut fresh, false);
        assert!(fresh.homes.auto_mine_enabled, "ticked before any launch: it waits for the launch");

        let mut ticked_now = GuiState::default();
        ticked_now.homes.auto_mine_enabled = true;
        ticked_now.homes.prev_auto_mine_enabled = false;
        ticked_now.homes.last_drone_order = order;
        sync_keep_mining(&mut ticked_now, false);
        assert!(ticked_now.homes.auto_mine_enabled, "ticked this frame: the main loop re-arms it");
    }
}


/// What the sections asked for this frame, applied once the panel is drawn: the item card and the
/// garden read snapshots, never GuiState in the middle of drawing.
#[derive(Default)]
pub(crate) struct Acts {
    item: ItemCardActions,
    garden: GardenActions,
    summon_vehicle: Option<u64>,
    follow_vehicle: Option<u64>,
    rest: bool,
    compost: bool,
}

/// The page's Collapse all, Expand all and Start collapsed, for every section and tree.
#[derive(Clone, Copy)]
pub(crate) struct Trees {
    /// Every section and tree shut (false) or open (true) this frame, when a button asked.
    pub force: Option<bool>,
    /// Whether a tree opens unfolded (Start collapsed off).
    pub default_open: bool,
}

/// Which side of the place tree a section shows (top-menu-and-game-pages.md section 8).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Side {
    /// The people, and what they carry: the You column.
    You,
    /// Every other place: the home's rooms, containers and built chests.
    Home,
}

impl Side {
    /// Whether the top-level place `p` stands on this side: You holds the people (kind "person"),
    /// Your home every other place.
    pub(crate) fn holds(self, p: &crate::gui::Place) -> bool {
        (p.kind == "person") == (self == Side::You)
    }

    /// The section's id, for its open or closed state.
    fn id(self) -> &'static str {
        match self {
            Side::You => "pack",
            Side::Home => "storage",
        }
    }

    /// The side of the top-level place a path starts at (`crate::gui::place_path`'s first part),
    /// Your home for a path no place starts.
    pub(crate) fn of_path(places: &[crate::gui::Place], path: &str) -> Side {
        let root = path.split('/').next().unwrap_or("");
        match places.iter().enumerate().find(|(i, p)| crate::gui::place_path(*i, p) == root) {
            Some((_, p)) if Side::You.holds(p) => Side::You,
            _ => Side::Home,
        }
    }

    /// The side that holds the backpack (the place marked kind "backpack"), You when no place does.
    pub(crate) fn of_backpack(places: &[crate::gui::Place]) -> Side {
        fn has(p: &crate::gui::Place) -> bool {
            p.kind == "backpack" || p.children.iter().any(has)
        }
        match places.iter().find(|p| has(p)) {
            Some(p) if !Side::You.holds(p) => Side::Home,
            _ => Side::You,
        }
    }
}

/// One of the inventory's sections by its id in Avatar's layout file (pages/avatar/layout.rs
/// `SECTIONS`) or Your home's `things` (pages/your_home/layout.rs `THINGS`), with the space under
/// it. False for an id that is not one of these (Avatar draws its own quests).
pub(crate) fn section(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, id: &str, trees: Trees, acts: &mut Acts) -> bool {
    let drawn = match id {
        "status" => {
            status_section(ui, theme, state, trees.force, acts);
            true
        }
        "equipment" => {
            equipment_section(ui, theme, state, trees.force);
            true
        }
        "pack" => {
            places_section(ui, theme, state, trees.force, Side::You, acts);
            true
        }
        "storage" => {
            places_section(ui, theme, state, trees.force, Side::Home, acts);
            true
        }
        "garden" => {
            garden_section(ui, theme, state, trees.force, trees.default_open, acts);
            true
        }
        "mining" => {
            mining_section(ui, theme, state, trees.force);
            true
        }
        // A vehicles section with no vehicles draws nothing, and no space under it.
        "vehicles" => vehicles_section(ui, theme, state, trees.force, acts),
        "fleet" => {
            fleet_section(ui, theme, state, trees.force);
            true
        }
        _ => return false,
    };
    if drawn {
        ui.add_space(theme.spacing_sm);
    }
    true
}

/// Status: your body and what you carry, as tiles (health, food, water, energy, air, waste, weight,
/// volume), the body's temperature, a short rest and composting, effects and care.
fn status_section(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, tree_force: Option<bool>, acts: &mut Acts) {
    // ── Status (collapsible) — the live player vitals. Body renders only
    //    when the section is open; closes just before the Equipment divider. ──
    crate::gui::widgets::tint_section::frame(ui, theme, crate::gui::widgets::tint_section::Tint::Red, |ui| {
    if widgets::section_disclosure(ui, theme, ("inv_sec", "status"), t("inventory.status"), tree_force) { // i18n-exempt: "status" is the section's id

    // Live player vitals as a GRID OF TILES (name + value + a chunky
    // colour-by-level bar) instead of thin text rows — using the width and
    // reading at a glance. Weight is always shown; the survival vitals when
    // the ECS has synced them (satiation_max > 0).
    // The inventory system's own numbers (BUG-136): the limit is the
    // pack's plus what is worn, scaled by the gravity where you stand.
    let carry = state.world.carry;
    let weight_frac = carry.fraction();
    let weight_color = if carry.overloaded || weight_frac > 0.9 {
        theme.danger()
    } else if weight_frac > 0.7 {
        theme.warning()
    } else {
        theme.accent()
    };
    let color_for = |frac: f32| {
        if frac < 0.25 {
            theme.danger()
        } else if frac < 0.5 {
            theme.warning()
        } else {
            theme.accent()
        }
    };

    // (label, value, fraction 0..1, colour) for each tile.
    let mut tiles: Vec<(&str, String, f32, Color32)> = Vec::new();
    tiles.push((
        t("inventory.weight"),
        carry.tile_value(),
        weight_frac,
        weight_color,
    ));
    // Volume tile (v0.726, material-storage Stage A): "the real limit
    // of a container is its volume" — shown beside weight. Same
    // fills-up-is-bad colouring as weight.
    let (carry_vol, max_vol) = (carry.input.volume_l, carry.input.volume_capacity_l);
    let vol_frac = if max_vol > 0.0 { (carry_vol / max_vol).clamp(0.0, 1.0) } else { 0.0 };
    let vol_color = if vol_frac > 0.9 {
        theme.danger()
    } else if vol_frac > 0.7 {
        theme.warning()
    } else {
        theme.accent()
    };
    tiles.push((
        t("inventory.volume"),
        format!("{:.1} / {:.0} L", carry_vol, max_vol),
        vol_frac,
        vol_color,
    ));
    let effects = state.world.vitals.effects.clone();
    let has_vitals = state.world.vitals.satiation_max > 0.0;
    if has_vitals {
        let v = &state.world.vitals;
        let sat_frac = (v.satiation / v.satiation_max).clamp(0.0, 1.0);
        let hyd_frac = (v.hydration / v.hydration_max.max(1.0)).clamp(0.0, 1.0);
        let energy_frac = (v.energy / v.energy_max.max(1.0)).clamp(0.0, 1.0);
        let oxy_frac = (v.oxygen / v.oxygen_max.max(1.0)).clamp(0.0, 1.0);
        let waste_frac = (v.waste / v.waste_max.max(1.0)).clamp(0.0, 1.0);
        // High waste is BAD — inverted colour vs the other vitals.
        let waste_col = if waste_frac > 0.75 {
            theme.danger()
        } else if waste_frac > 0.5 {
            theme.warning()
        } else {
            theme.text_secondary()
        };
        // Health leads the grid (v0.687, operator field report: the HUD
        // shows a health bar but the inventory Status section did not).
        let hp_frac = (state.world.player_health / state.world.player_health_max.max(1.0)).clamp(0.0, 1.0);
        tiles.push((t("inventory.health"), format!("{:.0} / {:.0}", state.world.player_health, state.world.player_health_max), hp_frac, color_for(hp_frac)));
        tiles.push((t("inventory.satiation"), format!("{:.0} / {:.0}", v.satiation, v.satiation_max), sat_frac, color_for(sat_frac)));
        tiles.push((t("inventory.hydration"), format!("{:.0} / {:.0}", v.hydration, v.hydration_max), hyd_frac, color_for(hyd_frac)));
        tiles.push((t("inventory.energy"), format!("{:.0} / {:.0}", v.energy, v.energy_max), energy_frac, color_for(energy_frac)));
        tiles.push((t("inventory.oxygen"), format!("{:.0} / {:.0}", v.oxygen, v.oxygen_max), oxy_frac, color_for(oxy_frac)));
        tiles.push((t("inventory.waste"), format!("{:.0} / {:.0}", v.waste, v.waste_max), waste_frac, waste_col));
    }

    ui.add_space(theme.spacing_xs);
    // A grid of compact cards (2026-11-11, the operator: "Tighten it up"): as many across
    // as fit at about fourteen letters each, up to four, so eight vitals take two short
    // rows rather than three tall ones. Read-only, so they go straight into the columns.
    // One across where only one fits (a phone held upright, where two ran a value off the
    // screen once the page stood in columns, 2026-12-19).
    let cols_n = ((ui.available_width() / (theme.font_size_body * 14.0)).floor() as usize).clamp(1, 4);
    for row in tiles.chunks(cols_n) {
        ui.columns(cols_n, |cols| {
            for (i, (name, value, frac, color)) in row.iter().enumerate() {
                vital_tile(&mut cols[i], theme, name, value, *frac, *color);
            }
        });
        ui.add_space(theme.spacing_xs);
    }
    // Where the Weight tile's limit comes from and, when it matters,
    // why the player is slow or cannot jump (BUG-136).
    ui.label(
        RichText::new(carry.tile_note())
            .size(theme.font_size_small)
            .color(if carry.overloaded { theme.warning() } else { theme.text_muted() }),
    );

    if has_vitals {
        // The vitals are on screen (2026-10-04): the opening's first
        // step, "check your vitals", is done by looking here.
        state.on_screen("vitals");
        // Body temperature + seal status as a readout line under the grid.
        let temp = state.world.vitals.body_temp_c;
        use humanity_systems::body_heat::{HEAT_EXHAUSTION_C, HYPOTHERMIA_C};
        let temp_col = if temp < HYPOTHERMIA_C || temp > HEAT_EXHAUSTION_C {
            theme.danger()
        } else if temp < 36.0 || temp > 38.0 {
            theme.warning()
        } else {
            theme.accent()
        };
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(t("inventory.body_temp")).color(theme.text_secondary()).size(theme.font_size_small));
            ui.label(
                RichText::new(format!("{:.1}°C", temp))
                    .color(temp_col)
                    .size(theme.font_size_small)
                    .strong(),
            );
            widgets::row_gap(ui, theme.spacing_md);
            // Outside is not airless on Earth: the Air bar says
            // whether there is air, this only says where you are.
            if state.world.vitals.sealed {
                ui.label(RichText::new(t("inventory.sealed")).size(theme.font_size_small).color(theme.accent()));
            } else if state.world.vitals.sheltered {
                // Under a built roof on enough walls (2026-09-27): out
                // of the wind and rain, at the outside temperature.
                ui.label(RichText::new(t("inventory.sheltered")).size(theme.font_size_small).color(theme.accent()));
            } else {
                ui.label(RichText::new(t("inventory.outside")).size(theme.font_size_small).color(theme.warning()));
            }
        });
    }

    // Survival actions.
    ui.add_space(theme.spacing_sm);
    ui.horizontal_wrapped(|ui| {
        // A ten-minute nap (2026-09-27, systems::sleep::short_rest);
        // a night in a built bed is what restores energy.
        if widgets::Button::secondary(t("inventory.short_rest")).hint("inventory.short_rest_hint").show(ui, theme) {
            acts.rest = true;
        }
        // Compost also draws off the stored urine as fertilizer (2026-09-26).
        if widgets::Button::secondary(t("inventory.compost")).hint("inventory.compost_hint").show(ui, theme) {
            acts.compost = true;
        }
    });
    if !effects.is_empty() {
        ui.add_space(theme.spacing_xs);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(t("inventory.effects")).color(theme.text_secondary()));
            for (name, remaining) in &effects {
                // An illness lasts a day or two (BUG-162): hours, not
                // thousands of minutes.
                let label = if *remaining >= 2.0 * 3600.0 {
                    format!("{} ({:.0}h)", name, remaining / 3600.0)
                } else if *remaining >= 60.0 {
                    format!("{} ({:.0}m)", name, remaining / 60.0)
                } else {
                    format!("{} ({:.0}s)", name, remaining)
                };
                // Whole on the next line rather than broken into three in what is left of this one.
                let words = ui.fonts_mut(|f| f.layout_no_wrap(label.clone(), egui::FontId::proportional(theme.font_size_small), theme.text_primary())).size().x;
                widgets::wrap_before(ui, words + 12.0);
                egui::Frame::NONE
                    .fill(theme.bg_secondary())
                    .corner_radius(CornerRadius::same(3))
                    .inner_margin(Vec2::new(6.0, 2.0))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(label)
                                .size(theme.font_size_small)
                                .color(theme.text_primary()),
                        );
                    });
            }
        });
    }
    // Each wound and illness in plain words: how it passes and what
    // helps (2026-10-12, first-hour audit S8, systems::wounds).
    for c in &state.world.vitals.care {
        let color = match c.severity {
            0 => theme.text_secondary(),
            1 => theme.warning(),
            _ => theme.danger(),
        };
        ui.label(RichText::new(humanity_core::i18n::labelled(&c.name, &c.line)).size(theme.font_size_small).color(color));
    }
    // A medbay's treatment, while an illness it treats is on you (2026-11-21, botulism).
    super::medbay::draw(ui, theme);

    } // ── end Status ──
    });
}

/// The fleet: what it holds and what you used from it and gave it (fleet_ledger.rs).
fn fleet_section(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, tree_force: Option<bool>) {
    // ── The fleet (2026-10-04): what you used from the ship's fleet and gave it, in the
    //    red or the black, and taking a meal or giving at a fleet store (fleet_ledger.rs).
    crate::gui::widgets::tint_section::frame(ui, theme, crate::gui::widgets::tint_section::Tint::Blue, |ui| {
    if widgets::section_disclosure(ui, theme, ("inv_sec", "fleet"), t("inventory.fleet"), tree_force) { // i18n-exempt: "fleet" is the section's id
        super::fleet_ledger::draw_section(ui, theme, state);
    }
    });
}

/// Equipment: what you wear, a slot each; a click on a worn piece takes it off into your pack.
fn equipment_section(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, tree_force: Option<bool>) {
    // ── Equipment (collapsible) — closes before the You & places divider ──
    crate::gui::widgets::tint_section::frame(ui, theme, crate::gui::widgets::tint_section::Tint::Yellow, |ui| {
    if widgets::section_disclosure(ui, theme, ("inv_sec", "equipment"), t("inventory.equipment"), tree_force) { // i18n-exempt: "equipment" is the section's id
    ui.add_space(theme.spacing_xs);

    // v0.750 (ladder rung 8): slots render the REAL worn state — the
    // ECS Outfit component mirrored into state.outfit — instead of a
    // page-local placeholder Vec. Click a filled slot to unequip
    // (the item returns to your pack). Equipping happens from an
    // item card's Equip button and MOVES the item out of the pack.
    if !state.acting.equip_status.is_empty() {
        ui.label(
            RichText::new(&state.acting.equip_status)
                .size(theme.font_size_small)
                .color(theme.text_secondary()),
        );
        ui.add_space(theme.spacing_xs);
    }
    let slots = state.prefs.equipment_slots.clone();
    // In rows of even length (eight slots in a column that fits five stand four and four), chunked
    // by hand: cards_per_row says why.
    let fit = cards_per_row(ui, EQUIP_SLOT_W + ui.spacing().item_spacing.x, 1);
    let per_row = slots.len().div_ceil(slots.len().div_ceil(fit).max(1)).max(1);
    let pictures = crate::gui::item_pictures::Pictures::now(ui.ctx());
    for row in slots.chunks(per_row) {
        // From the top: in a centered row each card, as it grows past the row's first height, stood lower than the one before.
        ui.horizontal_top(|ui| {
            for (slot_id, label) in row {
                let worn: Option<String> = state.player.outfit.equipped.get(slot_id).filter(|id| *id != humanity_core::cosmetics::NOTHING).cloned();
                let lent = state.player.outfit.lent.iter().find(|l| worn.is_none() && l.slot == *slot_id).map(|l| l.thing.0.clone());
                let loan = lent.as_ref().map(|_| Loan::Lent).or_else(|| state.player.outfit.borrowed.contains_key(slot_id).then_some(Loan::Borrowed));
                let display = worn.as_ref().or(lent.as_ref()).map(|id| state.prefs.item_registry.items.get(id).map(|d| d.name.clone()).unwrap_or_else(|| id.clone()));
                let picture = match worn.as_ref().or(lent.as_ref()) {
                    Some(id) => pictures.item(&state.prefs.item_registry, id),
                    None => pictures.slot(slot_id),
                };
                if equip_slot(ui, theme, label, display.as_deref(), loan, picture).clicked() && worn.is_some() {
                    state.acting.pending_unequip = Some(slot_id.clone());
                }
            }
        });
    }
    super::avatar::gear::draw(ui, theme, state);

    } // ── end Equipment ──
    });
}

/// One side of the place tree: You (the people, and the backpack they carry) or Your home (every
/// other place: the home's rooms, containers and built chests). Each tile is clickable; the
/// selected item's card opens under the side that holds it (top-menu-and-game-pages.md section 8).
fn places_section(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, tree_force: Option<bool>, side: Side, acts: &mut Acts) {
    // Your entity / container tree — top-level entities (You, your
    // home, a vehicle, …), each a container with its own contents,
    // colour-coded by kind so "what is where" reads at a glance. The
    // spine is data-driven (data/places/seed.json → state.places); the
    // live backpack contents inject at the node marked kind:"backpack".
    // No place data → flat backpack fallback.
    // ── You & places (collapsible), drawn once per side since 2026-12-19 ──
    let header = match side { Side::You => t("inventory.backpack"), Side::Home => t("inventory.storage") };
    crate::gui::widgets::tint_section::frame(ui, theme, crate::gui::widgets::tint_section::Tint::Green, |ui| {
    if widgets::section_disclosure(ui, theme, ("inv_sec", side.id()), header, tree_force) {
    ui.add_space(theme.spacing_xs);

    // Nested-container inventory (operator 2026-06-22): each place renders
    // as a card with item TILES + its child containers nested inside, so
    // "what is where" reads spatially (person -> shirt -> pocket -> wallet)
    // and multiple inventories are visible at once. Live backpack items
    // inject at the kind:"backpack" node; seeded items live in any
    // container's `items`. Clicking a tile selects it; its card shows below.
    let mut places_out = PlacesOut::default();
    let placed_sel = with_placed_sel(|s| *s);
    // Container list computed ONCE for the whole tree render — both the
    // right-click tile menus and the detail-card dropdowns feed from it.
    let tree_containers = crate::gui::collect_containers(&state.homes.places);
    if !state.homes.places.is_empty() {
        let places = state.homes.places.clone();
        let laws = crate::gui::laws::install();
        let your_place = match laws.chosen(&state.prefs.settings.place) {
            "" => String::new(),
            id => laws.jurisdiction_name(id),
        };
        for (i, place) in places.iter().enumerate().filter(|(_, p)| side.holds(p)) {
            draw_container(
                ui,
                theme,
                &state.prefs.item_registry,
                place,
                &state.world.inventory_items,
                &state.build.placed_items,
                // A built chest is addressed by its id, not its
                // index (crate::gui::place_path), so its contents
                // stay put as other things are built.
                &crate::gui::place_path(i, place),
                state.acting.selected_slot,
                placed_sel,
                &tree_containers,
                &your_place,
                &mut places_out,
            );
            ui.add_space(theme.spacing_xs);
        }
    } else if side == Side::Home {
        ui.label(RichText::new(t("inventory.storage_empty")).color(theme.text_muted()));
    } else if state.world.inventory_items.iter().all(|s| s.is_none()) {
        ui.label(
            RichText::new(t("inventory.backpack_empty"))
                .color(theme.text_muted()),
        );
    } else {
        // No place spine: a single flat backpack grid of tiles. (No
        // containers exist without a spine, so no context menu here.) Chunked
        // by hand, as every row of tiles is (cards_per_row says why).
        let held: Vec<usize> = state.world.inventory_items.iter().enumerate().filter_map(|(i, s)| s.as_ref().map(|_| i)).collect();
        for row in held.chunks(cards_per_row(ui, ITEM_TILE_W + 8.0, 1)) {
            ui.horizontal_top(|ui| {
                for &i in row {
                    if let Some(it) = &state.world.inventory_items[i] {
                        if item_tile(ui, theme, &state.prefs.item_registry, &it.name, &it.item_id, it.quantity, state.acting.selected_slot == Some(i)).clicked() {
                            places_out.clicked_slot = Some(i);
                        }
                    }
                }
            });
        }
    }

    // Apply tile clicks to selection (toggle); live + placed are exclusive,
    // and either clears the garden selection.
    if let Some(i) = places_out.clicked_slot {
        state.acting.selected_slot = if state.acting.selected_slot == Some(i) { None } else { Some(i) };
        state.homes.garden_selection = None;
        with_placed_sel(|s| *s = None);
    }
    if let Some(idx) = places_out.clicked_placed {
        with_placed_sel(|s| *s = if *s == Some(idx) { None } else { Some(idx) });
        state.acting.selected_slot = None;
        state.homes.garden_selection = None;
    }

    // Right-click transfer actions from the tiles (v0.736). Same three
    // mechanisms as the detail cards below, just triggered at the tile.
    if let Some((i, target)) = places_out.stash_slot.take() {
        if let Some(Some(it)) = state.world.inventory_items.get(i) {
            let it = it.clone();
            state.acting.pending_inventory_transfers.push(humanity_systems::inventory::TransferOp {
                item_id: it.item_id.clone(),
                qty: it.quantity,
                add: false,
                wear: it.wear,
                quality: it.quality,
                age_s: it.age_s,
            });
            // Food goes into storage at the age it had (first-hour audit S6).
            state.build.placed_items.push(humanity_systems::inventory::placed::PlacedItem {
                key: it.item_id,
                name: it.name,
                qty: it.quantity,
                container: target,
                wear: it.wear,
                quality: it.quality,
                age_s: it.age_s,
            });
            if state.acting.selected_slot == Some(i) {
                state.acting.selected_slot = None;
            }
        }
    }
    if let Some(idx) = places_out.take_placed.take() {
        if let Some(pi) = state.build.placed_items.get(idx).cloned() {
            state.acting.pending_inventory_transfers.push(humanity_systems::inventory::TransferOp {
                item_id: pi.key,
                qty: pi.qty,
                add: true,
                wear: pi.wear,
                quality: pi.quality,
                age_s: pi.age_s,
            });
            state.build.placed_items.remove(idx);
            with_placed_sel(|s| *s = None);
        }
    } else if let Some((idx, target)) = places_out.move_placed.take() {
        if let Some(p) = state.build.placed_items.get_mut(idx) {
            p.container = target;
        }
    }

    // The selected item's card, shown once below the section. A live
    // backpack item gets the full action card; a placed item gets an
    // inspect card + a "Move to" menu (the organize-layer transfer).
    if let (Some(i), true) = (state.acting.selected_slot, Side::of_backpack(&state.homes.places) == side) {
        if let Some(Some(it)) = state.world.inventory_items.get(i) {
            let it = it.clone();
            let containers = crate::gui::collect_containers(&state.homes.places);
            let mut stash_to: Option<String> = None;
            ui.add_space(theme.spacing_xs);
            widgets::card(ui, theme, |ui| {
                draw_item_card(ui, theme, &it, Some(&mut acts.item), &state.world_dev.quality_levels, &state.prefs.item_registry);
                // Stash the whole stack OUT of the live backpack into a
                // container (the backpack <-> container half of transfer).
                if !containers.is_empty() {
                    ui.add_space(theme.spacing_xs);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(t("inventory.stash_to"))
                                .size(theme.font_size_small)
                                .color(theme.text_secondary()),
                        );
                        egui::ComboBox::from_id_salt("backpack_stash_to")
                            .selected_text(t("inventory.stash_where"))
                            .show_ui(ui, |ui| {
                                for (p, label) in &containers {
                                    if ui.selectable_label(false, label.as_str()).clicked() {
                                        stash_to = Some(p.clone());
                                    }
                                }
                            });
                    });
                }
            });
            if let Some(target) = stash_to {
                state.acting.pending_inventory_transfers.push(humanity_systems::inventory::TransferOp {
                    item_id: it.item_id.clone(),
                    qty: it.quantity,
                    add: false,
                    wear: it.wear,
                    quality: it.quality,
                    age_s: it.age_s,
                });
                // Food goes into storage at the age it had (first-hour audit S6).
                state.build.placed_items.push(humanity_systems::inventory::placed::PlacedItem {
                    key: it.item_id.clone(),
                    name: it.name.clone(),
                    qty: it.quantity,
                    container: target,
                    wear: it.wear,
                    quality: it.quality,
                    age_s: it.age_s,
                });
                state.acting.selected_slot = None;
            }
        }
    } else if let Some(idx) = with_placed_sel(|s| *s).filter(|idx| state.build.placed_items.get(*idx).is_none_or(|pi| Side::of_path(&state.homes.places, &pi.container) == side)) {
        if let Some(pi) = state.build.placed_items.get(idx).cloned() {
            let synth = crate::gui::GuiItemSlot {
                name: pi.name.clone(),
                item_id: pi.key.clone(),
                quantity: pi.qty,
                wear: pi.wear,
                quality: pi.quality,
                age_s: pi.age_s,
            };
            let containers = crate::gui::collect_containers(&state.homes.places);
            let mut move_to: Option<String> = None;
            let mut take_to_backpack = false;
            ui.add_space(theme.spacing_xs);
            widgets::card(ui, theme, |ui| {
                draw_item_card(ui, theme, &synth, None, &state.world_dev.quality_levels, &state.prefs.item_registry);
                ui.add_space(theme.spacing_xs);
                // Wraps: the combo and the button are wider than a narrow column (2026-12-19).
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(t("inventory.move_to"))
                            .size(theme.font_size_small)
                            .color(theme.text_secondary()),
                    );
                    let cur = containers
                        .iter()
                        .find(|(p, _)| *p == pi.container)
                        .map(|(_, l)| l.clone())
                        .unwrap_or_else(|| t("inventory.move_here").to_string());
                    egui::ComboBox::from_id_salt("placed_move_to")
                        .selected_text(cur)
                        .show_ui(ui, |ui| {
                            for (p, label) in &containers {
                                if *p != pi.container
                                    && ui.selectable_label(false, label.as_str()).clicked()
                                {
                                    move_to = Some(p.clone());
                                }
                            }
                        });
                    // Pull this item INTO the live backpack.
                    if widgets::secondary_button(ui, theme, t("inventory.take_to_backpack")) {
                        take_to_backpack = true;
                    }
                });
            });
            if take_to_backpack {
                // Food arrives in the backpack as old as it was in storage (S6).
                state.acting.pending_inventory_transfers.push(humanity_systems::inventory::TransferOp {
                    item_id: pi.key.clone(),
                    qty: pi.qty,
                    add: true,
                    wear: pi.wear,
                    quality: pi.quality,
                    age_s: pi.age_s,
                });
                // Remember where it came from: a full backpack sends
                // the rest back here (lib.rs, after the tick).
                state.acting.pending_take_origins.push(pi.clone());
                state.build.placed_items.remove(idx);
                with_placed_sel(|s| *s = None);
            } else if let Some(target) = move_to {
                if let Some(p) = state.build.placed_items.get_mut(idx) {
                    p.container = target;
                }
            }
        } else {
            with_placed_sel(|s| *s = None);
        }
    }

    } // ── end You & places ──
    });
}

/// The garden: the grow machines and their crops (draw_garden_section).
fn garden_section(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, tree_force: Option<bool>, tree_default_open: bool, acts: &mut Acts) {
    // ── GARDEN (collapsible) — numbered SLOT rows per tower; click a
    //    slot to expand its multi-row plant card. The Dev seed/grow
    //    buttons sit in the body. Closes before the Mining divider. ──
    crate::gui::widgets::tint_section::frame(ui, theme, crate::gui::widgets::tint_section::Tint::Cyan, |ui| {
    if widgets::section_disclosure(ui, theme, ("inv_sec", "garden"), t("inventory.garden"), tree_force) { // i18n-exempt: "garden" is the section's id
    draw_garden_section(ui, theme, state, tree_force, tree_default_open, &mut acts.garden);
    } // ── end Garden ──
    });
}

/// Mining: the asteroids in range, the map, and the drone.
fn mining_section(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, tree_force: Option<bool>) {
    // ── Mining (collapsible) — commission drones to fetch ore from
    //    finite asteroids. Closes before the panel's scroll area. ──
    crate::gui::widgets::tint_section::frame(ui, theme, crate::gui::widgets::tint_section::Tint::Magenta, |ui| {
    if widgets::section_disclosure(ui, theme, ("inv_sec", "mining"), t("inventory.mining"), tree_force) { // i18n-exempt: "mining" is the section's id
    ui.add_space(theme.spacing_xs);
    if state.homes.asteroids.is_empty() {
        ui.label(RichText::new(t("inventory.no_asteroids")).color(theme.text_muted()));
    } else {
        let drone_active = state.homes.drone_active;
        ui.label(
            RichText::new(if drone_active {
                t("inventory.drone_out_on_run")
            } else {
                t("inventory.pick_asteroid")
            })
            .size(theme.font_size_small)
            .color(theme.text_muted()),
        );
        ui.add_space(theme.spacing_xs);
        // Asteroid CARDS: class swatch + name + kind + what is left; click
        // one to open its per-asteroid mining modal (matching the garden tiles).
        // As many across as fit at ASTEROID_CARD_LEAST points each, three at most (a fixed three
        // ran past a narrow column, 2026-12-19).
        let acols = cards_per_row(ui, ASTEROID_CARD_LEAST, 1).min(3);
        let asts = state.homes.asteroids.clone();
        ui.columns(acols, |cols| {
            for (i, ast) in asts.iter().enumerate() {
                let c = &mut cols[i % acols];
                if asteroid_card(c, theme, ast) && !drone_active {
                    with_mining_edit(|m| m.open = Some(ast.id.clone()));
                }
                c.add_space(theme.spacing_sm);
            }
        });
        ui.add_space(theme.spacing_sm);
        draw_mining_map(ui, theme, &asts, &state.homes.drones);
        // Unified map (v0.688): this mini-map is a preview; the
        // Maps page carries the same Home marker, asteroid fan,
        // and drone dot on the REAL solar-system map.
        if ui.link(RichText::new(t("inventory.open_full_map")).size(theme.font_size_small).color(theme.accent())).clicked() {
            state.go(crate::gui::GuiPage::Maps, crate::gui::How::From);
        }
    }
    ui.add_space(theme.spacing_xs);
    draw_drone_rows(ui, theme, state, tree_force);
    } // ── end Mining ──
    });
}

/// Vehicles: every vehicle of yours in the world, with Summon and Follow; only while there is one
/// or a machine is making one.
fn vehicles_section(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, tree_force: Option<bool>, acts: &mut Acts) -> bool {
    // ── Vehicles (collapsible, Stage 3 v0.680) — every vehicle standing
    //    in the world: deploy/factory output. Summon one and it DRIVES
    //    itself to you; watch it come or walk alongside. ──
    if state.homes.vehicles.is_empty() && state.acting.factory_status.is_empty() {
        return false;
    }
    {
        crate::gui::widgets::tint_section::frame(ui, theme, crate::gui::widgets::tint_section::Tint::Red, |ui| {
        if widgets::section_disclosure(ui, theme, ("inv_sec", "vehicles"), t("inventory.vehicles"), tree_force) { // i18n-exempt: "vehicles" is the section's id
            ui.add_space(theme.spacing_xs);
            // Live production lines (v0.681): what every auto machine is
            // doing RIGHT NOW and, when idle, exactly why ("waiting for
            // Steel Beads 170 kg") -- the operator's "no idea on percentages
            // or stages" feedback (2026-07-03).
            for line in &state.acting.factory_status {
                use humanity_systems::crafting::auto_lines::AutoState;
                let running = matches!(line.state, AutoState::Working { .. } | AutoState::Starting);
                let doing = super::your_home::auto_state_words(Some(&line.state)).1;
                ui.label(
                    RichText::new(tf("crafting.line", &[("recipe", &line.recipe_name), ("doing", &doing)]))
                        .size(theme.font_size_small)
                        .color(if running { theme.accent() } else { theme.text_secondary() }),
                );
            }
            if !state.acting.factory_status.is_empty() {
                ui.add_space(theme.spacing_xs);
            }
            ui.label(
                RichText::new(t("inventory.vehicles_intro"))
                    .size(theme.font_size_small)
                    .color(theme.text_muted()),
            );
            ui.add_space(theme.spacing_xs);
            let vehicles = state.homes.vehicles.clone();
            for v in &vehicles {
                ui.horizontal(|ui| {
                    widgets::row_cell(ui, theme.cell_name_width, |ui| {
                        ui.label(
                            RichText::new(&v.name)
                                .size(theme.font_size_small)
                                .strong()
                                .color(theme.text_primary()),
                        );
                    });
                    widgets::row_cell(ui, theme.cell_short_width, |ui| {
                        ui.label(
                            RichText::new(format!("{:.0} m", v.distance))
                                .size(theme.font_size_small)
                                .color(theme.text_secondary()),
                        );
                    });
                    if v.in_transit {
                        ui.label(
                            RichText::new(t("inventory.vehicle_en_route"))
                                .size(theme.font_size_small)
                                .color(theme.accent()),
                        );
                        // Stage 3: watch the delivery -- chase-cam until
                        // you move or it arrives.
                        if widgets::compact_button(ui, theme, t("inventory.vehicle_follow"), widgets::ButtonVariant::Secondary) {
                            acts.follow_vehicle = Some(v.bits);
                        }
                    } else if v.distance > 6.0 {
                        if widgets::compact_button(ui, theme, t("inventory.vehicle_summon"), widgets::ButtonVariant::Primary) {
                            acts.summon_vehicle = Some(v.bits);
                        }
                    } else {
                        ui.label(
                            RichText::new(t("inventory.vehicle_parked"))
                                .size(theme.font_size_small)
                                .color(theme.text_muted()),
                        );
                    }
                });
            }
        }
        });
    } // ── end Vehicles ──
    true
}
