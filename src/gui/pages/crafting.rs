//! Crafting page — full crafting interface with sidebar categories, recipe list,
//! detail panel, and craft queue with progress bars.

use egui::{Color32, Frame, RichText, CornerRadius, ScrollArea, Stroke};
use crate::gui::{GuiState, GuiRecipe};
use humanity_core::i18n::{t, tf};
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

/// Prettify a raw item/station id like "iron_ore_0" into "Iron Ore" for display.
pub(crate) fn pretty_id(id: &str) -> String {
    id.trim_end_matches(|c: char| c == '_' || c.is_ascii_digit())
        .split('_')
        .filter(|s| !s.is_empty())
        .map(|w| {
            let mut ch = w.chars();
            ch.next()
                .map(|f| f.to_uppercase().collect::<String>() + ch.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Fixed-width column cell for the recipe-list table, so columns line up row to
/// row. Content is left-aligned + vertically centered within the cell.
fn col(ui: &mut egui::Ui, w: f32, content: impl FnOnce(&mut egui::Ui)) {
    ui.allocate_ui_with_layout(
        egui::Vec2::new(w, 18.0),
        egui::Layout::left_to_right(egui::Align::Center),
        content,
    );
}

// Recipe-table column widths (shared by the header + every row so they align).
const CRAFT_NAME_W: f32 = 190.0;
const CRAFT_TIME_W: f32 = 46.0;
const CRAFT_STATION_W: f32 = 118.0;
const CRAFT_SKILL_W: f32 = 96.0;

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
    /// One-shot: `Some(true/false)` forces every category group open/closed for a
    /// single frame (the Expand-all / Collapse-all buttons), then clears so the
    /// groups return to per-header user control.
    force_groups_open: Option<bool>,
}

impl Default for CraftPageState {
    fn default() -> Self {
        Self {
            search: String::new(),
            queue: Vec::new(),
            last_frame_time: 0.0,
            force_groups_open: None,
        }
    }
}

thread_local! {
    static LOCAL: RefCell<CraftPageState> = RefCell::new(CraftPageState::default());
}

fn with_local<R>(f: impl FnOnce(&mut CraftPageState) -> R) -> R {
    LOCAL.with(|s| f(&mut s.borrow_mut()))
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    // Advance queue timers
    let now = ctx.input(|i| i.time);
    with_local(|local| {
        let dt = if local.last_frame_time > 0.0 {
            (now - local.last_frame_time) as f32
        } else {
            0.0
        };
        local.last_frame_time = now;
        for item in &mut local.queue {
            item.elapsed += dt;
        }
        local.queue.retain(|item| item.elapsed < item.craft_time);
    });

    // Where the three columns do not fit side by side (a phone held upright), one at a time across
    // the whole width, with the craft queue still along the bottom (widgets/one_pane.rs).
    if let Some(pane) = widgets::one_pane::chosen(ctx, theme, PANES_PAGE, &PANES, &COLUMNS, 1) {
        draw_queue_panel(ctx, theme, state);
        let (category_before, recipe_before) = (state.craft_selected_category.clone(), state.craft_selected);
        let frame = if pane == 0 {
            Frame::NONE.fill(theme.bg_sidebar()).inner_margin(theme.panel_margin)
        } else {
            Frame::NONE.fill(theme.bg_panel()).inner_margin(theme.card_padding)
        };
        ctx.root_ui(|root| egui::CentralPanel::default().frame(frame).show(root, |ui| match pane {
            0 => draw_categories(ui, theme, state),
            1 => draw_recipes(ui, theme, state),
            _ => draw_detail(ui, theme, state),
        }));
        // A kind chosen opens its recipes, and a recipe chosen opens its details.
        if pane == 0 && state.craft_selected_category != category_before {
            widgets::one_pane::show_pane(ctx, PANES_PAGE, 1);
        } else if pane == 1 && state.craft_selected.is_some() && state.craft_selected != recipe_before {
            widgets::one_pane::show_pane(ctx, PANES_PAGE, 2);
        }
        repaint_while_crafting(ctx);
        return;
    }

    // Left sidebar: recipe categories
    ctx.root_ui(|root| egui::Panel::left("craft_categories")
        .default_size(160.0)
        .resizable(false)
        .frame(Frame::NONE.fill(theme.bg_sidebar()).inner_margin(theme.panel_margin))
        .show(root, |ui| {
            draw_categories(ui, theme, state);
        }));

    // ── Right panel: selected recipe detail (full height, resizable) ──
    // A SidePanel has a real bounded height, so the detail fills the screen instead
    // of collapsing to its content height (the old in-CentralPanel layout relied on
    // ui.available_height(), which came back tiny and cramped everything).
    ctx.root_ui(|root| egui::Panel::right("craft_detail_panel")
        .default_size(480.0)
        .min_size(300.0)
        .resizable(true)
        .frame(Frame::NONE.fill(theme.bg_panel()).inner_margin(theme.card_padding))
        .show(root, |ui| {
            draw_detail(ui, theme, state);
        }));

    draw_queue_panel(ctx, theme, state);

    // ── Center: recipe list (fills the remaining space) ──
    ctx.root_ui(|root| egui::CentralPanel::default()
        .frame(Frame::NONE.fill(theme.bg_panel()).inner_margin(theme.card_padding))
        .show(root, |ui| {
            draw_recipes(ui, theme, state);
        }));

    repaint_while_crafting(ctx);
}

/// The columns, for a window too narrow for them side by side: their words and hints (keys).
const PANES: [widgets::one_pane::Pane; 3] = [
    widgets::one_pane::Pane { word: "crafting.categories", hint: "crafting.pane_categories_hint" },
    widgets::one_pane::Pane { word: "crafting.pane_recipes", hint: "crafting.pane_recipes_hint" },
    widgets::one_pane::Pane { word: "crafting.pane_details", hint: "crafting.pane_details_hint" },
];
const PANES_PAGE: &str = "crafting";
/// The narrowest each column can be read at side by side: the categories panel, the recipe list
/// and the chosen recipe (its panel's least width).
const COLUMNS: [f32; 3] = [160.0, 300.0, 300.0];

/// Ask for frames while something is being crafted, so its progress bar moves.
fn repaint_while_crafting(ctx: &egui::Context) {
    with_local(|local| {
        if !local.queue.is_empty() {
            ctx.request_repaint();
        }
    });
}

/// The categories column: All, Structures and the data-driven groups of categories.
fn draw_categories(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ui.label(
        RichText::new(t("crafting.categories"))
            .size(theme.font_size_heading)
            .color(theme.text_primary()),
    );
    ui.add_space(theme.spacing_xs);
    ui.horizontal(|ui| {
        if widgets::Button::ghost(t("crafting.expand_all"))
            .size(widgets::ButtonSize::Small)
            .hint("crafting.expand_all_hint")
            .show(ui, theme)
        {
            with_local(|l| l.force_groups_open = Some(true));
        }
        if widgets::Button::ghost(t("crafting.collapse_all"))
            .size(widgets::ButtonSize::Small)
            .hint("crafting.collapse_all_hint")
            .show(ui, theme)
        {
            with_local(|l| l.force_groups_open = Some(false));
        }
    });
    ui.add_space(theme.spacing_xs);

    ScrollArea::vertical().show(ui, |ui| {
        // Data-driven collapsible group -> category tree (from
        // data/crafting/categories.json). Snapshot the current selection into
        // a local + defer the new selection, so no `state` borrow straddles
        // the nested collapsing-header closures.
        let current = state.craft_selected_category.clone();
        let groups = state.crafting_category_groups.clone();
        let mut newly_selected: Option<Option<String>> = None;

        if ui
            .selectable_label(
                current.is_none(),
                RichText::new(t("crafting.all"))
                    .size(theme.font_size_body)
                    .color(theme.text_primary()),
            )
            .hint("crafting.all_hint")
            .clicked()
        {
            newly_selected = Some(None);
        }
        // Structures (v0.746, ladder rung 2): blueprint BUILDING —
        // timed, material-consuming construction in the world, not an
        // inventory recipe. Sentinel category; the center panel branches.
        if ui
            .selectable_label(
                current.as_deref() == Some(STRUCTURES_CATEGORY),
                RichText::new(t("crafting.structures"))
                    .size(theme.font_size_body)
                    .color(theme.text_primary()),
            )
            .hint("crafting.structures_hint")
            .clicked()
        {
            newly_selected = Some(Some(STRUCTURES_CATEGORY.to_string()));
        }
        ui.add_space(theme.spacing_xs);

        // Expand-all / Collapse-all: consume the one-shot flag so it forces
        // every group this frame, then reverts to user control.
        let force_open = with_local(|l| l.force_groups_open.take());
        for group in &groups {
            egui::CollapsingHeader::new(
                RichText::new(&group.name)
                    .size(theme.font_size_small)
                    .color(theme.text_secondary()),
            )
            .id_salt(&group.name)
            .open(force_open)
            .default_open(true)
            .show(ui, |ui| {
                for cat in &group.categories {
                    let selected = current.as_deref() == Some(cat.as_str());
                    if ui
                        .selectable_label(
                            selected,
                            RichText::new(cat)
                                .size(theme.font_size_body)
                                .color(theme.text_primary()),
                        )
                        .hint("crafting.category_hint")
                        .clicked()
                    {
                        newly_selected = Some(Some(cat.clone()));
                    }
                }
            })
            .header_response
            .hint("crafting.group_hint");
        }

        if let Some(sel) = newly_selected {
            state.craft_selected_category = sel;
            state.craft_selected = None;
        }
    });
}

/// The chosen recipe's column (its details and its Craft button), or a line asking for one.
fn draw_detail(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ScrollArea::vertical()
        .id_salt("craft_detail")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if let Some(idx) = state.craft_selected {
                if let Some(recipe) = state.craft_recipes.get(idx).cloned() {
                    draw_recipe_detail(ui, theme, state, &recipe);
                } else {
                    state.craft_selected = None;
                }
            } else {
                ui.add_space(theme.spacing_xl);
                ui.centered_and_justified(|ui| {
                    ui.label(
                        RichText::new(t("crafting.select_recipe"))
                            .size(theme.font_size_body)
                            .color(theme.text_muted()),
                    );
                });
            }
        });
}

/// The craft queue along the bottom of the page.
fn draw_queue_panel(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    // ── Bottom strip: craft queue ──
    ctx.root_ui(|root| egui::Panel::bottom("craft_queue")
        .resizable(false)
        .min_size(72.0)
        .frame(Frame::NONE.fill(theme.bg_sidebar()).inner_margin(theme.card_padding))
        .show(root, |ui| {
            ui.label(
                RichText::new(t("crafting.craft_queue"))
                    .size(theme.font_size_heading)
                    .color(theme.text_primary()),
            );
            ui.add_space(theme.spacing_xs);
            with_local(|local| {
                if local.queue.is_empty() {
                    ui.label(
                        RichText::new(t("crafting.no_active_crafts"))
                            .size(theme.font_size_small)
                            .color(theme.text_muted()),
                    );
                } else {
                    for item in &local.queue {
                        ui.horizontal(|ui| {
                            ui.set_min_width(200.0);
                            ui.label(
                                RichText::new(&item.recipe_name)
                                    .size(theme.font_size_small)
                                    .color(theme.text_primary()),
                            );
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
            if !state.craft_status.is_empty() {
                ui.label(
                    RichText::new(&state.craft_status)
                        .size(theme.font_size_small)
                        .color(theme.success()),
                );
            }
        }));
}

/// The recipe list: the title, the filter box, then the chosen category's recipes (or the
/// blueprints, for Structures).
fn draw_recipes(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    // Owned filter/search read first, so no borrow of `state` straddles the mutable closures
    // below. `craft_selected_category` = None means "All" (no category filter).
    let filter_cat: Option<String> = state.craft_selected_category.clone();
    let search_term = with_local(|local| local.search.to_lowercase());

    ui.label(
        RichText::new(t("crafting.title"))
            .size(theme.font_size_title)
            .color(theme.text_primary()),
    );
    ui.add_space(theme.spacing_sm);
    with_local(|local| {
        with_hint(ui, "crafting.filter_hint", |ui| widgets::search_bar(ui, theme, &mut local.search, t("crafting.filter_placeholder")));
    });
    // Dev/creative provisioning (the "develop as if 100% unlocked" posture):
    // stock the player with one stack of every recipe input (raws AND
    // intermediates) so EVERY recipe is craftable in one click right now.
    // Dev play mode + cheats switch, both required (task #50 gate).
    if state.dev_cheats_active(theme)
        && widgets::Button::primary(t("crafting.dev_stock")).hint("crafting.dev_stock_hint").show(ui, theme)
    {
        state.dev_stock_materials = true;
        state.craft_status = t("crafting.dev_stocking").to_string();
    }
    if state.dev_cheats_active(theme) {
        ui.add_space(theme.spacing_sm);
    }

    // ── Structures (v0.746, ladder rung 2): the blueprint-building
    // branch. Each blueprint lists its material cost (have/need, the
    // backpack and, at the home, its storage) and a Build button
    // that puts the piece in hand for placing in the world (2026-09-27,
    // engine/build_place.rs). ConstructionSystem's status line shows above.
    if filter_cat.as_deref() == Some(STRUCTURES_CATEGORY) {
        // How placing works (2026-09-27, engine/build_place.rs), with
        // the player's own keys.
        let key = |a| humanity_core::input::bindings::pretty_key_name(state.keybinds.pair(a).0);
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
        if !state.build_status.is_empty() {
            ui.label(
                RichText::new(&state.build_status)
                    .size(theme.font_size_small)
                    .color(theme.success()),
            );
            ui.add_space(theme.spacing_xs);
        }
        let blueprints = state.blueprints.clone();
        ScrollArea::vertical()
            .id_salt("build_blueprint_list")
            .auto_shrink([false, false])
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
                                RichText::new(format!("· {}", bp.category))
                                    .size(theme.font_size_small)
                                    .color(theme.text_muted()),
                            );
                            if !bp.provides.is_empty() {
                                ui.label(
                                    RichText::new(tf("crafting.provides", &[("what", &bp.provides)]))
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
                                        &[("stations", &bp.stations.join(t("crafting.and_separator")))],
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
                                        state.pending_build = Some(bp.id.clone());
                                        state.build_status = tf("crafting.placing", &[("name", &bp.name)]);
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
                                format!("{} {}/{}", id, have, qty)
                            })
                            .collect::<Vec<_>>()
                            .join(", ");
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
    // Materials (widest, have/need + what it makes).
    ui.horizontal(|ui| {
        let h = |ui: &mut egui::Ui, w: f32, label: &str| {
            col(ui, w, |ui| {
                ui.label(RichText::new(label).size(theme.font_size_small).color(theme.text_muted()).strong());
            });
        };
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
    ui.separator();

    ScrollArea::vertical()
        .id_salt("craft_recipe_list")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let filtered: Vec<(usize, GuiRecipe)> = state
                .craft_recipes
                .iter()
                .enumerate()
                .filter(|(_, r)| {
                    filter_cat.as_deref().map_or(true, |f| category_matches(f, &r.category))
                })
                .filter(|(_, r)| {
                    search_term.is_empty()
                        || r.name.to_lowercase().contains(&search_term)
                        || r.id.to_lowercase().contains(&search_term)
                })
                .map(|(i, r)| (i, r.clone()))
                .collect();

            if filtered.is_empty() {
                ui.add_space(theme.spacing_md);
                ui.label(
                    RichText::new(t("crafting.no_match"))
                        .color(theme.text_muted()),
                );
            }

            for (idx, recipe) in &filtered {
                let is_selected = state.craft_selected == Some(*idx);
                let fill = if is_selected { theme.bg_card() } else { Color32::TRANSPARENT };
                let stroke = if is_selected {
                    Stroke::new(1.0_f32, theme.accent())
                } else {
                    Stroke::NONE
                };

                let frame = egui::Frame::NONE
                    .fill(fill)
                    .corner_radius(CornerRadius::same(3))
                    .stroke(stroke)
                    .inner_margin(egui::Margin::symmetric(4, 3));

                // One aligned row per recipe (was two lines). Fixed-width
                // columns via `col`; Materials takes the remaining width.
                let inner = frame.show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        col(ui, CRAFT_NAME_W, |ui| {
                            ui.add(egui::Label::new(
                                RichText::new(&recipe.name).size(theme.font_size_body).color(theme.text_primary()),
                            ).truncate());
                        });
                        col(ui, CRAFT_TIME_W, |ui| {
                            ui.label(
                                RichText::new(tf("crafting.seconds", &[("n", &recipe.craft_time_sec)]))
                                    .size(theme.font_size_small)
                                    .color(theme.text_muted()),
                            );
                        });
                        col(ui, CRAFT_STATION_W, |ui| {
                            let st = if recipe.station_required.is_empty() || recipe.station_required == "none" {
                                "-".to_string()
                            } else {
                                pretty_id(&recipe.station_required)
                            };
                            ui.add(egui::Label::new(
                                RichText::new(st).size(theme.font_size_small).color(theme.text_secondary()),
                            ).truncate());
                        });
                        col(ui, CRAFT_SKILL_W, |ui| {
                            let sk = match &recipe.skill_required {
                                Some(s) if recipe.skill_level > 0 => format!("{} {}", pretty_id(s), recipe.skill_level),
                                _ => "-".to_string(),
                            };
                            ui.add(egui::Label::new(
                                RichText::new(sk).size(theme.font_size_small).color(theme.text_muted()),
                            ).truncate());
                        });
                        // Materials (widest, remaining): inputs have/need + output.
                        let mats = recipe.inputs.iter().map(|(id, qty)| {
                            let have = count_in_inventory(state, id);
                            format!("{} {}/{}", pretty_id(id), have, qty)
                        }).collect::<Vec<_>>().join(", ");
                        let outs = recipe.outputs.iter().map(|(id, qty)| {
                            if *qty > 1 {
                                tf("crafting.item_count", &[("item", &pretty_id(id)), ("n", qty)])
                            } else {
                                pretty_id(id)
                            }
                        }).collect::<Vec<_>>().join(", ");
                        let line = match (mats.is_empty(), outs.is_empty()) {
                            (false, false) => tf("crafting.makes_with", &[("materials", &mats), ("outputs", &outs)]),
                            (true, false) => tf("crafting.makes", &[("outputs", &outs)]),
                            (false, true) => mats,
                            (true, true) => String::new(),
                        };
                        ui.add(egui::Label::new(
                            RichText::new(line).size(theme.font_size_small).color(theme.text_muted()),
                        ).truncate());
                    });
                });
                if inner.response.interact(egui::Sense::click()).hint("crafting.recipe_row_hint").clicked() {
                    state.craft_selected = Some(*idx);
                }
                ui.add_space(1.0);
            }
        });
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
        t("crafting.hand_craftable")
    } else {
        &recipe.station_required
    };
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("crafting.station_label")).size(theme.font_size_small).color(theme.text_muted()));
        ui.label(RichText::new(station).size(theme.font_size_small).color(theme.text_primary()));
    });
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("crafting.craft_time_label")).size(theme.font_size_small).color(theme.text_muted()));
        ui.label(
            RichText::new(tf("crafting.seconds", &[("n", &recipe.craft_time_sec)]))
                .size(theme.font_size_small)
                .color(theme.text_primary()),
        );
    });

    ui.add_space(theme.spacing_md);

    // Ingredients: per input, how many come from the backpack and how many
    // from home storage (BUG-147: a craft draws on both, backpack first), and
    // what is still missing. The split is the craft's own (`draw_for`).
    let not_here = storage_not_here(state);
    let draws: Vec<(String, u32, Draw)> =
        recipe.inputs.iter().map(|(id, qty)| (id.clone(), *qty, draw_for(state, id, *qty))).collect();
    widgets::card_with_header(ui, theme, t("crafting.ingredients"), |ui| {
        let small = |s: String, c| RichText::new(s).size(theme.font_size_small).color(c);
        for (item_id, qty, d) in &draws {
            let ok = d.short == 0;
            ui.horizontal(|ui| {
                ui.label(RichText::new(pretty_id(item_id)).size(theme.font_size_body).color(theme.text_primary()));
                ui.label(small(
                    tf("crafting.in_backpack_count", &[("n", &in_backpack(state, item_id))]),
                    theme.text_secondary(),
                ));
                if not_here.is_none() {
                    ui.label(small(
                        tf("crafting.in_home_storage_count", &[("n", &in_home_storage(state, item_id))]),
                        theme.text_secondary(),
                    ));
                }
                if d.tap > 0 {
                    ui.label(small(tf("crafting.from_tanks", &[("n", &d.tap)]), theme.text_secondary()));
                }
                ui.label(small(tf("crafting.needs_qty", &[("n", qty)]), if ok { theme.success() } else { theme.danger() }));
                if !ok {
                    ui.label(small(tf("crafting.short_count", &[("n", &d.short)]), theme.danger()));
                }
            });
        }
        let short: Vec<String> = draws
            .iter()
            .filter(|(_, _, d)| d.short > 0)
            .map(|(id, _, d)| tf("crafting.more_item", &[("n", &d.short), ("item", &pretty_id(id))]))
            .collect();
        if !short.is_empty() {
            ui.add_space(theme.spacing_xs);
            let held = if not_here.is_none() { t("crafting.held_both") } else { t("crafting.held_backpack") };
            ui.label(small(
                tf("crafting.not_enough", &[("list", &short.join(", ")), ("held", &held)]),
                theme.danger(),
            ));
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
                ui.horizontal(|ui| {
                    ui.label(RichText::new(pretty_id(tool)).size(theme.font_size_body).color(theme.text_primary()));
                    ui.label(RichText::new(t(words)).size(theme.font_size_small).color(if have { theme.success() } else { theme.danger() }));
                });
            }
        });
    }

    ui.add_space(theme.spacing_sm);

    // Where the result goes (BUG-147): into the backpack when it fits; what
    // does not goes to home storage, which is there only at the home; a
    // vehicle the game drives rolls out in front of you.
    let free_l = (state.carry.input.volume_capacity_l - state.carry.input.volume_l).max(0.0);
    let too_big = !recipe.rolls_out && recipe.output_volume_l > free_l && state.carry.input.volume_capacity_l > 0.0;
    let size = format!("{:.0}", recipe.output_volume_l);
    let free = format!("{:.0}", free_l);
    let destination = if recipe.rolls_out {
        t("crafting.rolls_out").to_string()
    } else if too_big && not_here.is_none() {
        tf("crafting.too_big_home", &[("size", &size), ("free", &free)])
    } else if too_big {
        tf("crafting.too_big_nowhere", &[("size", &size), ("free", &free)])
    } else {
        t("crafting.into_backpack").to_string()
    };
    let no_room = too_big && not_here.is_some();
    widgets::card_with_header(ui, theme, t("crafting.produces"), |ui| {
        for (item_id, qty) in &recipe.outputs {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(tf("crafting.item_count", &[("item", &pretty_id(item_id)), ("n", qty)]))
                        .size(theme.font_size_body)
                        .color(theme.text_primary()),
                );
            });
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
        state.home_machines.is_none() || state.stations_here.contains(machine_type)
    };
    let missing_tool = recipe.tools.iter().find(|tool| !tool_place(state, recipe, tool).0).cloned();
    // Power (2026-09-26): lib.rs publishes the electric station types that
    // have no powered machine, mirroring CraftingSystem::station_unpowered.
    let unpowered = recipe
        .station_required
        .strip_suffix("_0")
        .map_or(false, |t| state.unpowered_station_types.contains(t));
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
    if recipe.graded && !state.quality_levels.levels.is_empty() {
        use humanity_systems::crafting::quality::{score, skill_factor};
        let (lvl, max) = recipe
            .skill_required
            .as_ref()
            .and_then(|s| state.skills.iter().find(|k| &k.id == s))
            .map_or((1, 1), |k| (k.level, k.mastery_level));
        let f = skill_factor(lvl, max);
        let q = &state.quality_levels;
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
            state.pending_craft_recipe = Some(recipe.id.clone());
            // A dish goes with the heat and time its cooking card set (None: the station picks).
            state.pending_cook_choice = crate::gui::pages::cooking_panel::choice_for(state, &recipe.id);
            // A preserving procedure goes with the method and time its card set (none: the station picks).
            crate::gui::pages::preserving_panel::send_choice(state, &recipe.id);
            state.craft_status = tf("crafting.crafting_status", &[("name", &recipe.name)]);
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
            tf(key, &[("tool", &pretty_id(tool))])
        } else if unpowered {
            let station = recipe.station_required.trim_end_matches("_0").replace('_', " ");
            match &state.stations_where {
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
                .blueprints
                .iter()
                .find(|b| b.stations.iter().any(|s| s == machine_type))
                .map(|b| b.name.clone());
            let station = machine_type.replace('_', " ");
            use humanity_systems::construction::StationsWhere;
            match (&state.stations_where, buildable) {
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

/// Player's current level in a skill (from the live `GuiState::skills` synced from
/// the ECS PlayerSkills), 0 if the skill isn't tracked yet (no XP earned).
fn player_skill_level(state: &GuiState, skill_id: &str) -> u32 {
    state
        .skills
        .iter()
        .find(|s| s.id == skill_id)
        .map(|s| s.level)
        .unwrap_or(0)
}

/// Display name for a skill id — the live skill's name if the player has it,
/// else a capitalised fallback of the id (so under-level requirements still read).
fn skill_display_name(state: &GuiState, skill_id: &str) -> String {
    if let Some(s) = state.skills.iter().find(|s| s.id == skill_id) {
        return s.name.clone();
    }
    let mut chars = skill_id.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// How many of an item the backpack holds.
fn in_backpack(state: &GuiState, item_id: &str) -> u32 {
    state
        .inventory_items
        .iter()
        .filter_map(|slot| slot.as_ref())
        .filter(|item| item.item_id == item_id)
        .map(|item| item.quantity)
        .sum()
}

/// How many home storage holds, where a craft here can reach it (BUG-147):
/// aboard, with the home on this ship.
fn in_home_storage(state: &GuiState, item_id: &str) -> u32 {
    if state.home_storage_here {
        state.home_stock.get(item_id).copied().unwrap_or(0)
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
    if !state.home_storage_here {
        return 0;
    }
    state
        .tap_litres
        .get(item_id)
        .filter(|l| **l > 0.0)
        .map_or(0, |l| (state.water_stored_l.max(0.0) / l + 1e-4).floor() as u32)
}

/// Where `need` of an input would come from: the same split the craft makes
/// (CraftingSystem::plan_inputs, crafting::home_store::Draw).
fn draw_for(state: &GuiState, item_id: &str, need: u32) -> Draw {
    Draw::of(need, in_backpack(state, item_id), in_home_storage(state, item_id), from_tanks(state, item_id))
}

/// Everything a craft here can use of an item: backpack, home storage and
/// tanks together.
fn count_in_inventory(state: &GuiState, item_id: &str) -> u32 {
    in_backpack(state, item_id) + in_home_storage(state, item_id) + from_tanks(state, item_id)
}

/// The Play hub's Crafting card (pages/play.rs, 2026-11-11): how many recipes there are and for
/// how many of them the backpack, home storage and tanks hold every input now (the station and
/// the skill are the recipe's own page's to say). Creative mode needs no materials.
pub(crate) fn hub_summary(state: &GuiState) -> Vec<String> {
    let total = state.craft_recipes.len();
    let mut lines = vec![tf("play.hub.crafting_recipes", &[("count", &total.to_string())])];
    if state.creative_mode {
        lines.push(t("play.hub.crafting_creative").to_string());
    } else if total > 0 {
        let ready = state.craft_recipes.iter().filter(|r| r.inputs.iter().all(|(id, n)| count_in_inventory(state, id) >= *n)).count();
        lines.push(tf("play.hub.crafting_ready", &[("count", &ready.to_string())]));
    }
    lines
}

/// Why home storage does not count where the player is, or None.
fn storage_not_here(state: &GuiState) -> Option<&'static str> {
    use humanity_systems::crafting::home_store::{not_here_reason, words};
    not_here_reason(&state.stations_where, state.home_storage_here).map(words)
}
