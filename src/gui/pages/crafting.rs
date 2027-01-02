//! The recipe book: what the Workshop page's columns draw (pages/workshop.rs, 2026-12-24; Avatar's Crafting column
//! from 2026-12-19, and a page of its own before that). [`kind_picker`] over [`draw_recipes`], the list; and
//! [`draw_making`], the chosen recipe over what is under way.

use egui::{Color32, RichText, CornerRadius, ScrollArea, Stroke};
use crate::gui::home_acts::{self, Surface};
use crate::gui::{names, GuiState, GuiRecipe};
use humanity_core::i18n::{t, t_dyn, tf};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, with_hint, Hint};
use humanity_systems::crafting::home_store::Draw;
use std::cell::RefCell;

// Crafting categories are loaded from `data/crafting/categories.json` into
// `GuiState.crafting_categories` at startup.

/// Map display categories to data categories for matching.
fn category_matches(filter: &str, recipe_cat: &str) -> bool {
    filter.eq_ignore_ascii_case(recipe_cat)
}

/// An item's name as this page shows it, from its id in a recipe (gui/names.rs).
pub(crate) fn item_name(state: &GuiState, id: &str) -> String {
    names::item(&state.prefs.item_registry, id)
}

/// An item's picture before its name (`gui/item_pictures.rs`), as tall as a line of text.
fn item_picture(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, id: &str) {
    let pictures = crate::gui::item_pictures::Pictures::now(ui.ctx());
    widgets::thing_tile::in_line(ui, theme, theme.font_size_body * 1.3, pictures.item(&state.prefs.item_registry, id));
}

/// Fixed-width column cell for the recipe-list table, so columns line up row to
/// row. Content is left-aligned + vertically centered within the cell, which keeps its whole
/// width however short its words (a cell as wide as its words put no column under its heading).
fn col(ui: &mut egui::Ui, w: f32, content: impl FnOnce(&mut egui::Ui)) {
    ui.allocate_ui_with_layout(egui::Vec2::new(w, 18.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_width(w);
        content(ui);
    });
}

// Recipe-table column widths (shared by the header + every row so they align).
const CRAFT_NAME_W: f32 = 246.0;
const CRAFT_TIME_W: f32 = 46.0;
const CRAFT_STATION_W: f32 = 118.0;
/// "Smelting and metallurgy 1" whole: cut short, it lost the level, the part a person looks for.
const CRAFT_SKILL_W: f32 = 170.0;
/// The least left for the materials.
const CRAFT_MATERIALS_W: f32 = 260.0;

/// Sidebar sentinel for the blueprint-building section (v0.746): not a recipe
/// category, so it can never collide with data/crafting/categories.json.
const STRUCTURES_CATEGORY: &str = "__structures";

/// An item in the craft queue.
struct CraftQueueItem {
    recipe_name: String,
    craft_time: f32,
    elapsed: f32,
}

/// Page-local state for the crafting UI.
struct CraftPageState {
    search: String,
    queue: Vec<CraftQueueItem>,
    last_frame_time: f64,
}

impl Default for CraftPageState {
    fn default() -> Self {
        Self {
            search: String::new(),
            queue: Vec::new(),
            last_frame_time: 0.0,
        }
    }
}

thread_local! {
    static LOCAL: RefCell<CraftPageState> = RefCell::new(CraftPageState::default());
}

fn with_local<R>(f: impl FnOnce(&mut CraftPageState) -> R) -> R {
    LOCAL.with(|s| f(&mut s.borrow_mut()))
}

/// Which recipes the list draws from: the Workshop's part and the bench chosen on it.
pub(crate) struct Scope<'a> {
    /// The benches whose recipes it shows ([`station_of`]).
    pub stations: Vec<&'a str>,
    /// Whether it offers Structures, the pieces a person builds in the world by hand.
    pub structures: bool,
}

impl Scope<'_> {
    fn holds(&self, r: &GuiRecipe) -> bool {
        self.stations.contains(&station_of(r))
    }
}

/// What [`station_of`] calls a recipe that needs no bench.
pub(crate) const BY_HAND: &str = "none";

/// The bench a recipe is made at, by the id the recipes name it with, or [`BY_HAND`].
pub(crate) fn station_of(r: &GuiRecipe) -> &str {
    match r.station_required.trim() {
        "" => BY_HAND,
        s => s,
    }
}

/// Whether the list has `r` to show before anything is typed: never what a machine is only set to, and of what the
/// recycler takes apart, only what the person has, and only once a kind or a bench is chosen (`narrowed`).
pub(crate) fn listed(state: &GuiState, r: &GuiRecipe, narrowed: bool) -> bool {
    !r.choice && (!r.takes_apart() || (narrowed && r.inputs.iter().all(|(id, _)| count_in_inventory(state, id) > 0)))
}

/// At the start of a frame that draws the recipe book: the queue's timers move on.
pub(crate) fn begin(ctx: &egui::Context) {
    tick_queue(ctx);
}

/// At its end: more frames while something is being made.
pub(crate) fn end(ctx: &egui::Context) {
    repaint_while_crafting(ctx);
}

/// The chosen recipe with its Craft button or its machine, then what is under way.
pub(crate) fn draw_making(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    if let Some(idx) = state.acting.craft_selected {
        if let Some(recipe) = state.acting.craft_recipes.get(idx).cloned() {
            widgets::card(ui, theme, |ui| draw_recipe_detail(ui, theme, state, &recipe));
        } else {
            state.acting.craft_selected = None;
        }
    } else if state.acting.craft_selected_category.as_deref() != Some(STRUCTURES_CATEGORY) {
        ui.label(RichText::new(t("crafting.select_recipe")).size(theme.font_size_body).color(theme.text_muted()));
    }
    ui.add_space(theme.spacing_sm);
    queue_rows(ui, theme, state);
}

/// Advance the queue's timers by the time since the last frame that drew the recipe book.
fn tick_queue(ctx: &egui::Context) {
    let now = ctx.input(|i| i.time);
    with_local(|local| {
        let dt = if local.last_frame_time > 0.0 { (now - local.last_frame_time) as f32 } else { 0.0 };
        local.last_frame_time = now;
        for item in &mut local.queue {
            item.elapsed += dt;
        }
        local.queue.retain(|item| item.elapsed < item.craft_time);
    });
}

/// Ask for frames while something is being crafted, so its progress bar moves.
fn repaint_while_crafting(ctx: &egui::Context) {
    with_local(|local| {
        if !local.queue.is_empty() {
            ctx.request_repaint();
        }
    });
}

/// Which recipes the list shows: All, Structures (the blueprints built in the world), or one kind,
/// under its group's name (data/crafting/categories.json). Only the kinds `scope` has a recipe of are offered.
pub(crate) fn kind_picker(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, scope: &Scope) {
    let current = state.acting.craft_selected_category.clone();
    let shown = match current.as_deref() {
        None => t("crafting.all").to_string(),
        Some(STRUCTURES_CATEGORY) => t("crafting.structures").to_string(),
        Some(c) => names::kind(c),
    };
    let groups = state.prefs.crafting_category_groups.clone();
    let mut picked: Option<Option<String>> = None;
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t("crafting.categories")).size(theme.font_size_small).color(theme.text_secondary()));
        egui::ComboBox::from_id_salt("craft_kind")
            .selected_text(shown)
            .show_ui(ui, |ui| {
                if ui.selectable_label(current.is_none(), t("crafting.all")).hint("crafting.all_hint").clicked() {
                    picked = Some(None);
                }
                if scope.structures
                    && ui
                        .selectable_label(current.as_deref() == Some(STRUCTURES_CATEGORY), t("crafting.structures"))
                        .hint("crafting.structures_hint")
                        .clicked()
                {
                    picked = Some(Some(STRUCTURES_CATEGORY.to_string()));
                }
                let has = |cat: &&String| state.acting.craft_recipes.iter().any(|r| !r.choice && category_matches(cat, &r.category) && scope.holds(r));
                for group in &groups {
                    let kinds: Vec<&String> = group.categories.iter().filter(has).collect();
                    if kinds.is_empty() {
                        continue;
                    }
                    ui.separator();
                    ui.label(RichText::new(&group.name).size(theme.font_size_small).color(theme.text_muted()));
                    for cat in kinds {
                        if ui.selectable_label(current.as_deref() == Some(cat.as_str()), names::kind(cat)).hint("crafting.category_hint").clicked() {
                            picked = Some(Some(cat.clone()));
                        }
                    }
                }
            })
            .response
            .hint("crafting.kind_hint");
    });
    if let Some(sel) = picked {
        state.acting.craft_selected_category = sel;
        state.acting.craft_selected = None;
    }
}

/// The craft queue: each craft under way with its time left, the last craft's status line, then what
/// is on the home's machines' lists.
fn queue_rows(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ui.label(RichText::new(t("crafting.craft_queue")).size(theme.font_size_body).strong().color(theme.text_primary()));
    let makers: Vec<_> = state.homes.makers.iter().filter(|m| !m.list.is_empty()).cloned().collect();
    with_local(|local| {
        if local.queue.is_empty() && makers.is_empty() {
            ui.label(RichText::new(t("crafting.no_active_crafts")).size(theme.font_size_small).color(theme.text_muted()));
        } else {
            for item in &local.queue {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(&item.recipe_name).size(theme.font_size_small).color(theme.text_primary()));
                    let progress = (item.elapsed / item.craft_time).clamp(0.0, 1.0);
                    let remaining = (item.craft_time - item.elapsed).max(0.0);
                    ui.add(
                        egui::ProgressBar::new(progress)
                            .fill(theme.accent())
                            .text(tf("crafting.seconds_remaining", &[("s", &format!("{:.1}", remaining))])),
                    );
                });
            }
        }
    });
    if !state.acting.craft_status.is_empty() {
        ui.label(RichText::new(&state.acting.craft_status).size(theme.font_size_small).color(theme.success()));
    }
    for m in &makers {
        let Some(id) = m.ids.first() else { continue };
        ui.add_space(theme.spacing_xs);
        machine_line(ui, theme, state, m);
        if let Some(act) = home_acts::list_control(ui, theme, id, &m.list) {
            state.homes.home_acts.send(Surface::Crafting, act, None);
        }
    }
}

/// One of the home's machines and what it is doing: "Metal Printer: Working: 40%, Print Hammer".
fn machine_line(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, m: &humanity_systems::home_view::AutoMachine) {
    use crate::gui::pages::your_home::{auto_words, machine_name};
    let (_, mut words) = auto_words(m);
    if !m.doing.is_empty() {
        words = format!("{words}{}{}", t("common.list_separator"), m.doing);
    }
    ui.add(egui::Label::new(RichText::new(humanity_core::i18n::labelled(machine_name(state, &m.machine), words)).size(theme.font_size_small).color(theme.text_secondary())).wrap());
}

/// Making a recipe on the home's own machine: which machine, what it is doing, how many are on its
/// list, and the button that puts more there. Nothing for a recipe no machine of this home runs by
/// itself, but the reason where only a machine could make it.
fn draw_on_machine(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, recipe: &GuiRecipe) {
    let maker = home_acts::maker_of(state, &recipe.station_required, &recipe.id).map(|(id, m)| (id.to_string(), m.clone()));
    let Some((id, m)) = maker else {
        if recipe.by_machine {
            // Before any world is open nothing is known of a home, and a machine the ship shares is in none.
            let (words, colour) = if crate::gui::pages::workshop::shared(&recipe.station_required) {
                (t("crafting.by_shared_machine").to_string(), theme.text_secondary())
            } else if state.homes.home_machines.is_none() {
                (t("crafting.by_machine").to_string(), theme.text_secondary())
            } else {
                (tf("crafting.needs_printer", &[("station", &names::station(state, &recipe.station_required))]), theme.danger())
            };
            ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(colour)).wrap());
        }
        return;
    };
    widgets::card_with_header(ui, theme, t("crafting.on_machine"), |ui| {
        machine_line(ui, theme, state, &m);
        let listed = m.list.iter().find(|o| o.recipe == recipe.id).map_or(0, |o| o.left);
        if listed > 0 {
            ui.label(RichText::new(tf("crafting.on_list", &[("n", &listed)])).size(theme.font_size_small).color(theme.text_secondary()));
        }
        if let Some(act) = home_acts::order_control(ui, theme, &id, recipe, listed) {
            state.homes.home_acts.send(Surface::Crafting, act, None);
        }
        home_acts::draw_refusal(ui, theme, state, Surface::Crafting);
    });
    ui.add_space(theme.spacing_md);
}

/// The recipe list: the filter box, then the chosen kind's recipes (or the blueprints, for
/// Structures), the list down to the column's foot and scrolling on its own. Where the column is wide
/// (the TV) a recipe is one aligned row (Name, Time, Station, Skill, Materials); narrower, two
/// lines: its name, then its time, station, skill and materials.
pub(crate) fn draw_recipes(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, scope: &Scope) {
    // Owned filter/search read first, so no borrow of `state` straddles the mutable closures
    // below. `craft_selected_category` = None means "All" (no category filter).
    let filter_cat: Option<String> = state.acting.craft_selected_category.clone();
    let search_term = with_local(|local| local.search.to_lowercase());

    with_local(|local| {
        with_hint(ui, "crafting.filter_hint", |ui| widgets::search_bar(ui, theme, &mut local.search, t("crafting.filter_placeholder")));
    });
    // ── Structures (v0.746, ladder rung 2): the blueprint-building
    // branch. Each blueprint lists its material cost (have/need, the
    // backpack and, at the home, its storage) and a Build button
    // that puts the piece in hand for placing in the world (2026-09-27,
    // engine/build_place.rs). ConstructionSystem's status line shows above.
    if filter_cat.as_deref() == Some(STRUCTURES_CATEGORY) {
        // How placing works (2026-09-27, engine/build_place.rs), with
        // the player's own keys.
        let key = |a| humanity_core::input::bindings::pretty_key_name(state.prefs.keybinds.pair(a).0);
        ui.label(
            RichText::new(tf(
                "crafting.build_help",
                &[
                    ("turn", &key(humanity_core::input::bindings::GameAction::ToggleRoof)),
                    ("build", &key(humanity_core::input::bindings::GameAction::Interact)),
                    ("remove", &key(humanity_core::input::bindings::GameAction::AttackSwing)),
                ],
            ))
            .size(theme.font_size_small)
            .color(theme.text_secondary()),
        );
        ui.add_space(theme.spacing_xs);
        if !state.build.build_status.is_empty() {
            ui.label(
                RichText::new(&state.build.build_status)
                    .size(theme.font_size_small)
                    .color(theme.success()),
            );
            ui.add_space(theme.spacing_xs);
        }
        let blueprints = state.build.blueprints.clone();
        ScrollArea::vertical()
            .id_salt("build_blueprint_list")
            .auto_shrink([false, true])
            .show(ui, |ui| {
                if blueprints.is_empty() {
                    ui.label(
                        RichText::new(t("crafting.no_blueprints"))
                            .color(theme.text_muted()),
                    );
                }
                for bp in &blueprints {
                    if !search_term.is_empty()
                        && !bp.name.to_lowercase().contains(&search_term)
                        && !bp.id.to_lowercase().contains(&search_term)
                    {
                        continue;
                    }
                    let frame = egui::Frame::NONE
                        .fill(Color32::TRANSPARENT)
                        .corner_radius(CornerRadius::same(3))
                        .stroke(Stroke::new(1.0_f32, theme.border()))
                        .inner_margin(6.0);
                    frame.show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(&bp.name)
                                    .size(theme.font_size_body)
                                    .color(theme.text_primary()),
                            );
                            ui.label(
                                RichText::new(format!("· {}", names::kind(&bp.category)))
                                    .size(theme.font_size_small)
                                    .color(theme.text_muted()),
                            );
                            if !bp.provides.is_empty() {
                                ui.label(
                                    RichText::new(tf("crafting.provides", &[("what", &names::kind(&bp.provides).to_lowercase())]))
                                        .size(theme.font_size_small)
                                        .color(theme.accent()),
                                );
                            }
                            // What it unlocks once built: the station recipes
                            // that name these machine types.
                            if !bp.stations.is_empty() {
                                ui.label(
                                    RichText::new(tf(
                                        "crafting.works_as",
                                        &[("stations", &bp.stations.iter().map(|s| names::station(state, s).to_lowercase()).collect::<Vec<_>>().join(t("crafting.and_separator")))],
                                    ))
                                        .size(theme.font_size_small)
                                        .color(theme.text_secondary()),
                                );
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if with_hint(ui, "crafting.build_hint", |ui| widgets::compact_button(
                                        ui,
                                        theme,
                                        t("crafting.build"),
                                        widgets::ButtonVariant::Primary,
                                    )) {
                                        state.acting.pending_build = Some(bp.id.clone());
                                        state.build.build_status = tf("crafting.placing", &[("name", &bp.name)]);
                                    }
                                    ui.label(
                                        RichText::new(tf("crafting.seconds", &[("n", &bp.build_time)]))
                                            .size(theme.font_size_small)
                                            .color(theme.text_muted()),
                                    );
                                },
                            );
                        });
                        let mats: String = bp
                            .materials
                            .iter()
                            .map(|(id, qty)| {
                                let have = count_in_inventory(state, id);
                                format!("{} {}/{}", item_name(state, id), humanity_core::amount::amount(id, have), humanity_core::amount::amount(id, *qty))
                            })
                            .collect::<Vec<_>>()
                            .join(t("common.list_separator"));
                        if !mats.is_empty() {
                            ui.label(
                                RichText::new(mats)
                                    .size(theme.font_size_small)
                                    .color(theme.text_muted()),
                            );
                        }
                    });
                    ui.add_space(2.0);
                }
            });
        return;
    }

    // Column header (fixed, above the scroll so it stays put). Single-row
    // columnar layout (operator 2026-07-13): Name / Time / Station / Skill /
    // Materials (widest, have/need + what it makes). Only where the row fits.
    let wide = ui.available_width() >= CRAFT_NAME_W + CRAFT_TIME_W + CRAFT_STATION_W + CRAFT_SKILL_W + CRAFT_MATERIALS_W;
    if wide { ui.horizontal(|ui| {
        let h = |ui: &mut egui::Ui, w: f32, label: &str| {
            col(ui, w, |ui| {
                ui.label(RichText::new(label).size(theme.font_size_small).color(theme.text_muted()).strong());
            });
        };
        ui.add_space(5.0); // a row's margin and outline
        h(ui, CRAFT_NAME_W, t("crafting.col_recipe"));
        h(ui, CRAFT_TIME_W, t("crafting.col_time"));
        h(ui, CRAFT_STATION_W, t("crafting.col_station"));
        h(ui, CRAFT_SKILL_W, t("crafting.col_skill"));
        // What "have" counts (BUG-147): home storage too, at home.
        let have = if storage_not_here(state).is_none() {
            t("crafting.have_backpack_home")
        } else {
            t("crafting.have_backpack")
        };
        // Truncated to the room left, as each row's materials are (whole on hover): on a narrow
        // window the header ran past the list's edge.
        ui.add(egui::Label::new(
            RichText::new(tf("crafting.materials_header", &[("have", &have)]))
                .size(theme.font_size_small)
                .color(theme.text_muted())
                .strong(),
        ).truncate());
    });
    ui.separator(); }

    ScrollArea::vertical()
        .id_salt("craft_recipe_list")
        .auto_shrink([false, true])
        .show(ui, |ui| {
            let filtered: Vec<(usize, GuiRecipe)> = state
                .acting.craft_recipes
                .iter()
                .enumerate()
                .filter(|(_, r)| scope.holds(r))
                // Everything can be taken apart: its own kind and the recycler list what the person has, and a
                // search finds the rest.
                .filter(|(_, r)| listed(state, r, filter_cat.is_some() || scope.stations.len() == 1) || (!r.choice && !search_term.is_empty()))
                .filter(|(_, r)| {
                    filter_cat.as_deref().map_or(true, |f| category_matches(f, &r.category))
                })
                .filter(|(_, r)| {
                    search_term.is_empty()
                        || r.name.to_lowercase().contains(&search_term)
                        || r.id.to_lowercase().contains(&search_term)
                        || r.find.contains(&search_term)
                })
                .map(|(i, r)| (i, r.clone()))
                .collect();

            if filtered.is_empty() {
                ui.add_space(theme.spacing_md);
                ui.label(
                    RichText::new(if search_term.is_empty() && state.acting.craft_recipes.iter().any(|r| r.takes_apart() && scope.holds(r) && filter_cat.as_deref().is_none_or(|f| category_matches(f, &r.category))) {
                        t("crafting.nothing_to_recycle")
                    } else {
                        t("crafting.no_match")
                    })
                        .color(theme.text_muted()),
                );
            }

            // Every row is as tall as the first, so of about a thousand only those in view are drawn.
            let mut row_h = None;
            for (idx, recipe) in &filtered {
                let place = egui::vec2(ui.available_width(), row_h.unwrap_or(0.0));
                if row_h.is_some() && !ui.is_rect_visible(egui::Rect::from_min_size(ui.cursor().min, place)) {
                    ui.allocate_space(place);
                    ui.add_space(1.0);
                    continue;
                }
                let is_selected = state.acting.craft_selected == Some(*idx);
                let frame = row_frame(theme, is_selected);

                // One aligned row per recipe (was two lines). Fixed-width
                // columns via `col`; Materials takes the remaining width. In a
                // narrow column, two lines instead (draw_recipes' notes).
                let inner = frame.show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let made = recipe.makes().first().map(|(id, _)| id.clone()).unwrap_or_default();
                    if !wide {
                        ui.horizontal(|ui| {
                            item_picture(ui, theme, state, &made);
                            ui.add(egui::Label::new(RichText::new(&recipe.name).size(theme.font_size_body).color(theme.text_primary())).truncate());
                        });
                        let (station, skill) = station_and_skill(state, recipe);
                        let mut facts = vec![time_words(recipe.craft_time_sec)];
                        facts.extend([station, skill].into_iter().filter(|w| w != "-"));
                        ui.add(egui::Label::new(RichText::new(facts.join(" · ")).size(theme.font_size_small).color(theme.text_secondary())).truncate());
                        ui.add(egui::Label::new(RichText::new(materials_line(state, recipe)).size(theme.font_size_small).color(theme.text_muted())).truncate());
                        return;
                    }
                    ui.horizontal(|ui| {
                        col(ui, CRAFT_NAME_W, |ui| {
                            item_picture(ui, theme, state, &made);
                            ui.add(egui::Label::new(
                                RichText::new(&recipe.name).size(theme.font_size_body).color(theme.text_primary()),
                            ).truncate());
                        });
                        col(ui, CRAFT_TIME_W, |ui| {
                            ui.label(
                                RichText::new(time_words(recipe.craft_time_sec))
                                    .size(theme.font_size_small)
                                    .color(theme.text_muted()),
                            );
                        });
                        let (station, skill) = station_and_skill(state, recipe);
                        col(ui, CRAFT_STATION_W, |ui| {
                            ui.add(egui::Label::new(
                                RichText::new(station).size(theme.font_size_small).color(theme.text_secondary()),
                            ).truncate());
                        });
                        col(ui, CRAFT_SKILL_W, |ui| {
                            ui.add(egui::Label::new(
                                RichText::new(skill).size(theme.font_size_small).color(theme.text_muted()),
                            ).truncate());
                        });
                        // Materials (widest, remaining): inputs have/need + output.
                        ui.add(egui::Label::new(
                            RichText::new(materials_line(state, recipe)).size(theme.font_size_small).color(theme.text_muted()),
                        ).truncate());
                    });
                });
                row_h.get_or_insert(inner.response.rect.height());
                if inner.response.interact(egui::Sense::click()).hint("crafting.recipe_row_hint").clicked() {
                    state.acting.craft_selected = Some(*idx);
                }
                ui.add_space(1.0);
            }
        });
}

/// A row of the list, and of the Workshop's benches: the chosen one on the card colour with an accent outline.
/// An outline takes room, so every row has one and only the chosen one's is seen: a taller chosen row pushed the rest
/// down, and as the first row it would set the height of all.
pub(crate) fn row_frame(theme: &Theme, on: bool) -> egui::Frame {
    let (fill, edge) = if on { (theme.bg_card(), theme.accent()) } else { (Color32::TRANSPARENT, Color32::TRANSPARENT) };
    egui::Frame::NONE
        .fill(fill)
        .corner_radius(CornerRadius::same(3))
        .stroke(Stroke::new(1.0_f32, edge))
        .inner_margin(egui::Margin::symmetric(4, 3))
}

/// How long a craft takes, as people say it: "30s", "4.3 min", "18 h". One decimal under ten and none above, so a
/// print's 14.436 seconds read as 14, and never nothing at all. The website's recipe book says the same
/// (`timeWords`, web/pages/crafting-app.js).
fn time_words(secs: f32) -> String {
    let one = |n: f32| if n < 10.0 && (n * 10.0).round() % 10.0 != 0.0 { format!("{n:.1}") } else { n.round().to_string() };
    if secs < 120.0 {
        tf("crafting.seconds", &[("n", &one(secs.max(0.1)))])
    } else if secs < 7200.0 {
        tf("crafting.minutes", &[("n", &one(secs / 60.0))])
    } else {
        tf("crafting.hours", &[("n", &one(secs / 3600.0))])
    }
}

/// A recipe's station and skill as the list shows them, "-" for none.
fn station_and_skill(state: &GuiState, recipe: &GuiRecipe) -> (String, String) {
    let station = if recipe.station_required.is_empty() || recipe.station_required == "none" {
        "-".to_string()
    } else {
        names::station(state, &recipe.station_required)
    };
    let skill = match &recipe.skill_required {
        Some(s) if recipe.skill_level > 0 => format!("{} {}", skill_display_name(state, s), recipe.skill_level),
        _ => "-".to_string(),
    };
    (station, skill)
}

impl GuiRecipe {
    /// Is it a thing taken apart by the recycler (`systems::recycling`)?
    pub fn takes_apart(&self) -> bool {
        self.category == humanity_systems::recycling::CATEGORY
    }

    /// Everything it makes with its amount, what it is for first and the parts under one added in:
    /// 0.16 g of gold, then 37 kg of slag.
    pub fn makes(&self) -> Vec<(String, f64)> {
        let mut all: Vec<(String, f64)> = self.outputs.iter().map(|(id, n)| (id.clone(), f64::from(*n))).collect();
        for (id, part) in &self.parts {
            match all.iter_mut().find(|(o, _)| o == id) {
                Some((_, n)) => *n += part,
                None => all.push((id.clone(), *part)),
            }
        }
        all.sort_by_key(|(id, _)| *id != self.product);
        all
    }
}

/// A recipe's materials as the list shows them: each input's have and need, and what it makes.
fn materials_line(state: &GuiState, recipe: &GuiRecipe) -> String {
    let mats = recipe.inputs.iter().map(|(id, qty)| {
        let have = count_in_inventory(state, id);
        format!("{} {}/{}", item_name(state, id), humanity_core::amount::amount(id, have), humanity_core::amount::amount(id, *qty))
    }).collect::<Vec<_>>().join(t("common.list_separator"));
    let outs = recipe.makes().iter().map(|(id, qty)| {
        if *qty != 1.0 {
            tf("crafting.item_count", &[("item", &item_name(state, id)), ("n", &humanity_core::amount::badge_part(id, *qty))])
        } else {
            item_name(state, id)
        }
    }).collect::<Vec<_>>().join(t("common.list_separator"));
    match (mats.is_empty(), outs.is_empty()) {
        (false, false) => tf("crafting.makes_with", &[("materials", &mats), ("outputs", &outs)]),
        (true, false) => tf("crafting.makes", &[("outputs", &outs)]),
        (false, true) => mats,
        (true, true) => String::new(),
    }
}

fn draw_recipe_detail(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, recipe: &GuiRecipe) {
    ui.label(
        RichText::new(&recipe.name)
            .size(theme.font_size_heading)
            .color(theme.accent()),
    );
    if !recipe.description.is_empty() {
        ui.label(
            RichText::new(&recipe.description)
                .color(theme.text_secondary()),
        );
    }
    ui.add_space(theme.spacing_sm);

    // Station & time
    let station = if recipe.station_required.is_empty() {
        t("crafting.hand_craftable").to_string()
    } else {
        names::station(state, &recipe.station_required)
    };
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t("crafting.station_label")).size(theme.font_size_small).color(theme.text_muted()));
        ui.label(RichText::new(station).size(theme.font_size_small).color(theme.text_primary()));
    });
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t("crafting.craft_time_label")).size(theme.font_size_small).color(theme.text_muted()));
        ui.label(
            RichText::new(time_words(recipe.craft_time_sec))
                .size(theme.font_size_small)
                .color(theme.text_primary()),
        );
    });

    ui.add_space(theme.spacing_md);

    // Ingredients: per input, how many come from the backpack and how many
    // from home storage (BUG-147: a craft draws on both, backpack first), and
    // what is still missing. The split is the craft's own (`draw_for`).
    let machine = recipe.by_machine;
    let not_here = if machine { None } else { storage_not_here(state) };
    let draws: Vec<(String, u32, Draw)> =
        recipe.inputs.iter().map(|(id, qty)| (id.clone(), *qty, draw_for(state, recipe, id, *qty))).collect();
    widgets::card_with_header(ui, theme, t("crafting.ingredients"), |ui| {
        let small = |s: String, c| RichText::new(s).size(theme.font_size_small).color(c);
        // Each amount whole on one line, going to the next where it does not fit ("needs 158 / kg" until 2026-12-24).
        let whole = |s: String, c| egui::Label::new(small(s, c)).extend();
        for (item_id, qty, d) in &draws {
            let ok = d.short == 0;
            ui.horizontal_wrapped(|ui| {
                item_picture(ui, theme, state, item_id);
                ui.label(RichText::new(item_name(state, item_id)).size(theme.font_size_body).color(theme.text_primary()));
                if machine {
                    ui.add(whole(tf("crafting.stored_count", &[("n", &humanity_core::amount::amount(item_id, stored(state, item_id)))]), theme.text_secondary()));
                } else {
                    ui.add(whole(
                        tf("crafting.in_backpack_count", &[("n", &humanity_core::amount::amount(item_id, in_backpack(state, item_id)))]),
                        theme.text_secondary(),
                    ));
                }
                if not_here.is_none() && !machine {
                    ui.add(whole(
                        tf("crafting.in_home_storage_count", &[("n", &humanity_core::amount::amount(item_id, in_home_storage(state, item_id)))]),
                        theme.text_secondary(),
                    ));
                }
                if d.tap > 0 {
                    ui.add(whole(tf("crafting.from_tanks", &[("n", &humanity_core::amount::amount(item_id, d.tap))]), theme.text_secondary()));
                }
                ui.add(whole(tf("crafting.needs_qty", &[("n", &humanity_core::amount::amount(item_id, *qty))]), if ok { theme.success() } else { theme.danger() }));
                if !ok {
                    ui.add(whole(tf("crafting.short_count", &[("n", &humanity_core::amount::amount(item_id, d.short))]), theme.danger()));
                }
            });
        }
        let short: Vec<String> = draws
            .iter()
            .filter(|(_, _, d)| d.short > 0)
            .map(|(id, _, d)| tf("crafting.more_item", &[("n", &humanity_core::amount::amount(id, d.short)), ("item", &item_name(state, id))]))
            .collect();
        if !short.is_empty() {
            ui.add_space(theme.spacing_xs);
            let held = if machine {
                t("crafting.held_storage")
            } else if not_here.is_none() {
                t("crafting.held_both")
            } else {
                t("crafting.held_backpack")
            };
            ui.label(small(
                tf("crafting.not_enough", &[("list", &short.join(t("common.list_separator"))), ("held", &held)]),
                theme.danger(),
            ));
        }
        if machine && draws.iter().any(|(id, _, _)| in_backpack(state, id) > 0) {
            ui.label(small(t("crafting.storage_only").to_string(), theme.text_muted()));
        }
        if let Some(why) = not_here {
            ui.label(small(tf("crafting.storage_not_here", &[("why", &why)]), theme.text_muted()));
        }
    });

    // Hand tools (2026-09-26): carried in the backpack, worn by each craft.
    if !recipe.tools.is_empty() {
        ui.add_space(theme.spacing_sm);
        widgets::card_with_header(ui, theme, t("crafting.tools"), |ui| {
            for tool in &recipe.tools {
                let (have, words) = tool_place(state, recipe, tool);
                ui.horizontal_wrapped(|ui| {
                    item_picture(ui, theme, state, tool);
                    ui.label(RichText::new(item_name(state, tool)).size(theme.font_size_body).color(theme.text_primary()));
                    ui.label(RichText::new(t(words)).size(theme.font_size_small).color(if have { theme.success() } else { theme.danger() }));
                });
            }
        });
    }

    ui.add_space(theme.spacing_sm);

    // Where the result goes (BUG-147): into the backpack when it fits; what
    // does not goes to home storage, which is there only at the home; a
    // vehicle the game drives rolls out in front of you.
    let free_l = (state.world.carry.input.volume_capacity_l - state.world.carry.input.volume_l).max(0.0);
    let too_big = !recipe.rolls_out && recipe.output_volume_l > free_l && state.world.carry.input.volume_capacity_l > 0.0;
    let size = format!("{:.0}", recipe.output_volume_l);
    let free = format!("{:.0}", free_l);
    let destination = if recipe.by_machine && recipe.rolls_out {
        t("crafting.parks_at_home").to_string()
    } else if recipe.by_machine {
        t("crafting.into_home_storage").to_string()
    } else if recipe.rolls_out {
        t("crafting.rolls_out").to_string()
    } else if too_big && not_here.is_none() {
        tf("crafting.too_big_home", &[("size", &size), ("free", &free)])
    } else if too_big {
        tf("crafting.too_big_nowhere", &[("size", &size), ("free", &free)])
    } else {
        t("crafting.into_backpack").to_string()
    };
    let no_room = too_big && not_here.is_some() && !recipe.by_machine;
    widgets::card_with_header(ui, theme, t("crafting.produces"), |ui| {
        for (item_id, qty) in &recipe.makes() {
            ui.horizontal_wrapped(|ui| {
                item_picture(ui, theme, state, item_id);
                ui.label(
                    RichText::new(tf("crafting.item_count", &[("item", &item_name(state, item_id)), ("n", &humanity_core::amount::badge_part(item_id, *qty))]))
                        .size(theme.font_size_body)
                        .color(theme.text_primary()),
                );
            });
        }
        if !recipe.parts.is_empty() {
            ui.label(RichText::new(t("crafting.parts_kept")).size(theme.font_size_small).color(theme.text_secondary()));
        }
        // The bar a smith makes first, and where the rest of the weight went (`GuiRecipe::notes`).
        for line in &recipe.notes {
            ui.label(RichText::new(t_dyn(line)).size(theme.font_size_small).color(theme.text_secondary()));
        }
        ui.label(
            RichText::new(destination)
                .size(theme.font_size_small)
                .color(if no_room { theme.danger() } else { theme.text_secondary() }),
        );
    });

    // A dish's method, heat and time (cooking rung 1, 2026-11-21).
    crate::gui::pages::cooking_panel::draw(ui, theme, state, recipe);
    // A preserving procedure's method and time (preserving rung 1, 2026-11-21).
    crate::gui::pages::preserving_panel::draw(ui, theme, state, recipe);

    ui.add_space(theme.spacing_md);

    draw_on_machine(ui, theme, state, recipe);
    if recipe.by_machine {
        return;
    }

    // Craft button — gated by ingredients AND (#8b tech-unlock) the recipe's skill.
    let has_ingredients = draws.iter().all(|(_, _, d)| d.short == 0);
    // skill_level 0/1 = free starter tier (see CraftingSystem::meets_skill_requirement);
    // only level 2+ gates, so a fresh player can bootstrap each skill.
    let skill_ok = match &recipe.skill_required {
        Some(skill) if recipe.skill_level > 1 => {
            player_skill_level(state, skill) >= recipe.skill_level
        }
        _ => true,
    };
    // Station gate (v0.749, ladder rung 6): the named station machine must be
    // where the player is (strip the item-style _0 suffix to the machine
    // type): aboard, placed or built in the home; on a planet, built at the
    // site (2026-09-27). Mirrors CraftingSystem's authoritative check through
    // the one published set; fail-open when no home layout is loaded.
    let station_ok = if recipe.station_required.is_empty() || recipe.station_required == "none" {
        true
    } else {
        let machine_type = recipe
            .station_required
            .strip_suffix("_0")
            .unwrap_or(&recipe.station_required);
        state.homes.home_machines.is_none() || state.world.stations_here.contains(machine_type)
    };
    let missing_tool = recipe.tools.iter().find(|tool| !tool_place(state, recipe, tool).0).cloned();
    // Power (2026-09-26): lib.rs publishes the electric station types that
    // have no powered machine, mirroring CraftingSystem::station_unpowered.
    let unpowered = recipe
        .station_required
        .strip_suffix("_0")
        .map_or(false, |t| state.world.unpowered_station_types.contains(t));
    let can_craft = has_ingredients && missing_tool.is_none() && skill_ok && station_ok && !unpowered && !no_room;

    // Skill requirement line (shown in danger colour when the player is under-level).
    // Only for gated recipes (level 2+); level-1 recipes are the free starter tier.
    if let Some(skill) = &recipe.skill_required {
        if recipe.skill_level > 1 {
            let lvl = player_skill_level(state, skill);
            let color = if lvl >= recipe.skill_level {
                theme.text_muted()
            } else {
                theme.danger()
            };
            ui.label(
                RichText::new(tf(
                    "crafting.requires_skill",
                    &[
                        ("skill", &skill_display_name(state, skill)),
                        ("level", &recipe.skill_level),
                        ("yours", &lvl),
                    ],
                ))
                .size(theme.font_size_small)
                .color(color),
            );
            ui.add_space(theme.spacing_xs);
        }
    }
    // Expected grade of a hand-made durable good (2026-09-26): the band the
    // crafter's skill lands in, give or take the random spread.
    if recipe.graded && !state.world_dev.quality_levels.levels.is_empty() {
        use humanity_systems::crafting::quality::{score, skill_factor};
        let (lvl, max) = recipe
            .skill_required
            .as_ref()
            .and_then(|s| state.player.skills.iter().find(|k| &k.id == s))
            .map_or((1, 1), |k| (k.level, k.mastery_level));
        let f = skill_factor(lvl, max);
        let q = &state.world_dev.quality_levels;
        let lo = q.name(q.grade_for(score(f, 0.0))).unwrap_or("?").to_string();
        let hi = q.name(q.grade_for(score(f, 0.999))).unwrap_or("?").to_string();
        let text = if lo == hi {
            tf("crafting.expected_quality", &[("grade", &lo)])
        } else {
            tf("crafting.expected_quality_range", &[("low", &lo), ("high", &hi)])
        };
        ui.label(RichText::new(text).size(theme.font_size_small).color(theme.text_secondary()));
        ui.add_space(theme.spacing_xs);
    }

    ui.add_enabled_ui(can_craft, |ui| {
        if widgets::Button::primary(t("crafting.craft")).hint("crafting.craft_hint").show(ui, theme) {
            // Real craft: hand the recipe id to the ECS CraftingSystem (via the
            // main-loop bridge -> DataStore "craft_request"), which consumes inputs
            // and produces outputs on the player's actual inventory. The local queue
            // below is just a visual progress indicator.
            state.acting.pending_craft_recipe = Some(recipe.id.clone());
            // A dish goes with the heat and time its cooking card set (None: the station picks).
            state.acting.pending_cook_choice = crate::gui::pages::cooking_panel::choice_for(state, &recipe.id);
            // A preserving procedure goes with the method and time its card set (none: the station picks).
            crate::gui::pages::preserving_panel::send_choice(state, &recipe.id);
            state.acting.craft_status = tf("crafting.crafting_status", &[("name", &recipe.name)]);
            with_local(|local| {
                local.queue.push(CraftQueueItem {
                    recipe_name: recipe.name.clone(),
                    craft_time: recipe.craft_time_sec.max(1.0),
                    elapsed: 0.0,
                });
            });
        }
    });

    if !can_craft {
        ui.add_space(theme.spacing_xs);
        let msg = if !has_ingredients {
            // The Ingredients card above names what is short and from where.
            t("crafting.not_enough_ingredients").to_string()
        } else if no_room {
            tf("crafting.no_room", &[("why", &not_here.unwrap_or(t("crafting.make_room")))])
        } else if let Some(tool) = &missing_tool {
            let key = if recipe.tools_at_home.contains(tool) { "crafting.needs_tool_at_home" } else { "crafting.needs_tool" };
            tf(key, &[("tool", &item_name(state, tool))])
        } else if unpowered {
            let station = names::station(state, &recipe.station_required).to_lowercase();
            match &state.world.stations_where {
                // A station built on a planet is not on the home's grid
                // (construction::wire_built_stations), so say so.
                humanity_systems::construction::StationsWhere::Site(_) => {
                    tf("crafting.no_power_site", &[("station", &station)])
                }
                _ => tf("crafting.no_power", &[("station", &station)]),
            }
        } else if !skill_ok {
            t("crafting.skill_too_low").to_string()
        } else {
            // Name the structure that would serve, when one can be built,
            // so the message is a way forward and not only a wall.
            let machine_type = recipe.station_required.trim_end_matches("_0");
            let buildable = state
                .build.blueprints
                .iter()
                .find(|b| b.stations.iter().any(|s| s == machine_type))
                .map(|b| b.name.clone());
            let station = names::station(state, machine_type).to_lowercase();
            use humanity_systems::construction::StationsWhere;
            match (&state.world.stations_where, buildable) {
                (StationsWhere::Site(_), Some(name)) => {
                    tf("crafting.needs_station_site_build", &[("station", &station), ("name", &name)])
                }
                (StationsWhere::Site(_), None) => tf("crafting.needs_station_site", &[("station", &station)]),
                (StationsWhere::Nowhere, _) => tf("crafting.needs_station_nowhere", &[("station", &station)]),
                (StationsWhere::Home, Some(name)) => {
                    tf("crafting.needs_station_home_build", &[("station", &station), ("name", &name)])
                }
                (StationsWhere::Home, None) => tf("crafting.needs_station_home", &[("station", &station)]),
            }
        };
        ui.label(
            RichText::new(msg)
                .size(theme.font_size_small)
                .color(theme.danger()),
        );
    }
}

/// Player's current level in a skill (from the live `GuiState.player.skills` synced from
/// the ECS PlayerSkills), 0 if the skill isn't tracked yet (no XP earned).
fn player_skill_level(state: &GuiState, skill_id: &str) -> u32 {
    state
        .player.skills
        .iter()
        .find(|s| s.id == skill_id)
        .map(|s| s.level)
        .unwrap_or(0)
}

/// Display name for a skill id — the live skill's name if the player has it,
/// else its name by key, else a readable form of the id (so under-level requirements still read).
fn skill_display_name(state: &GuiState, skill_id: &str) -> String {
    if let Some(s) = state.player.skills.iter().find(|s| s.id == skill_id) {
        return s.name.clone();
    }
    let key = format!("skills.{skill_id}.name");
    if humanity_core::i18n::has(&key) { humanity_core::i18n::t_dyn(&key).to_string() } else { names::readable(skill_id) }
}

/// How many of an item the backpack holds.
fn in_backpack(state: &GuiState, item_id: &str) -> u32 {
    state
        .world.inventory_items
        .iter()
        .filter_map(|slot| slot.as_ref())
        .filter(|item| item.item_id == item_id)
        .map(|item| item.quantity)
        .sum()
}

/// How many home storage holds, wherever the player is.
fn stored(state: &GuiState, item_id: &str) -> u32 {
    state.homes.home_stock.get(item_id).copied().unwrap_or(0)
}

/// How many home storage holds, where a craft here can reach it (BUG-147):
/// aboard, with the home on this ship.
fn in_home_storage(state: &GuiState, item_id: &str) -> u32 {
    if state.homes.home_storage_here {
        stored(state, item_id)
    } else {
        0
    }
}

/// Whether a hand tool of `recipe` serves the craft here, and the words for where it is: the
/// backpack anywhere, or for a tool kept at home (a canner, 2026-11-21, tools.ron `at_home`) home
/// storage where it counts, the same rule the crafting system applies, so the page never greys a
/// craft the system would make or offers one it would refuse.
fn tool_place(state: &GuiState, recipe: &GuiRecipe, tool: &str) -> (bool, &'static str) {
    if in_backpack(state, tool) > 0 {
        return (true, "crafting.tool_in_backpack");
    }
    if !recipe.tools_at_home.iter().any(|t| t == tool) {
        return (false, "crafting.tool_not_in_backpack");
    }
    if in_home_storage(state, tool) > 0 {
        (true, "crafting.tool_in_home_storage")
    } else {
        (false, "crafting.tool_not_at_home")
    }
}

/// For a measure of tap water, what the home's tanks can supply
/// (2026-09-26); they count where the home's storage does.
fn from_tanks(state: &GuiState, item_id: &str) -> u32 {
    if !state.homes.home_storage_here {
        return 0;
    }
    state
        .world.tap_litres
        .get(item_id)
        .filter(|l| **l > 0.0)
        .map_or(0, |l| (state.world.water_stored_l.max(0.0) / l + 1e-4).floor() as u32)
}

/// Where `need` of an input would come from: the same split the craft makes
/// (CraftingSystem::plan_inputs, crafting::home_store::Draw), and for what only a machine makes, home
/// storage alone, wherever the player is: a machine never touches the backpack (BUG-150).
fn draw_for(state: &GuiState, recipe: &GuiRecipe, item_id: &str, need: u32) -> Draw {
    if recipe.by_machine {
        return Draw::of(need, 0, stored(state, item_id), from_tanks(state, item_id));
    }
    Draw::of(need, in_backpack(state, item_id), in_home_storage(state, item_id), from_tanks(state, item_id))
}

/// Everything a craft here can use of an item: backpack, home storage and
/// tanks together.
fn count_in_inventory(state: &GuiState, item_id: &str) -> u32 {
    in_backpack(state, item_id) + in_home_storage(state, item_id) + from_tanks(state, item_id)
}

/// Why home storage does not count where the player is, or None.
fn storage_not_here(state: &GuiState) -> Option<&'static str> {
    use humanity_systems::crafting::home_store::not_here_reason;
    not_here_reason(&state.world.stations_where, state.homes.home_storage_here).map(t)
}

#[cfg(test)]
#[path = "crafting_tests.rs"]
mod tests;
